//! One silent H.264 MP4 per recording. The native encoder and all borrowed
//! JPEGs stay on the blocking recorder thread.
use std::ffi::{c_char, c_void, CString};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::ptr::NonNull;

use anyhow::{ensure, Context, Result};

unsafe extern "C" {
    fn skyphone_movie_new(path: *const c_char) -> *mut c_void;
    fn skyphone_movie_append(handle: *mut c_void, jpeg: *const u8, len: usize, ms: i64) -> bool;
    fn skyphone_movie_finish(handle: *mut c_void, ms: i64) -> bool;
    fn skyphone_movie_release(handle: *mut c_void);
}

pub(crate) struct MovieWriter(NonNull<c_void>);

impl MovieWriter {
    pub(crate) fn new(path: &Path) -> Result<Self> {
        ensure!(!path.try_exists()?, "Recording already exists");
        let path = CString::new(path.as_os_str().as_bytes())?;
        // SAFETY: AVFoundation copies the URL. We own the retained handle until Drop.
        let handle = unsafe { skyphone_movie_new(path.as_ptr()) };
        Ok(Self(
            NonNull::new(handle).context("Cannot create MP4 writer")?,
        ))
    }

    pub(crate) fn append(&mut self, jpeg: &[u8], timestamp_ms: u64) -> Result<()> {
        let time = timestamp_ms.try_into()?;
        // SAFETY: the native draw is synchronous and retains only decoded pixels.
        let accepted =
            unsafe { skyphone_movie_append(self.0.as_ptr(), jpeg.as_ptr(), jpeg.len(), time) };
        ensure!(accepted, "Cannot write screen frame to MP4");
        Ok(())
    }

    pub(crate) fn finish(self, duration_ms: u64) -> Result<()> {
        let end = duration_ms.try_into()?;
        // SAFETY: consuming self makes this the final use before Drop.
        let complete = unsafe { skyphone_movie_finish(self.0.as_ptr(), end) };
        ensure!(complete, "Cannot finalize MP4 recording");
        Ok(())
    }
}

impl Drop for MovieWriter {
    fn drop(&mut self) {
        // SAFETY: new acquired exactly one retained reference.
        unsafe { skyphone_movie_release(self.0.as_ptr()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{codecs::jpeg::JpegEncoder, Rgb, RgbImage};
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;

    fn jpeg(image: RgbImage) -> Vec<u8> {
        let mut data = Vec::new();
        JpegEncoder::new_with_quality(&mut data, 92)
            .encode_image(&image)
            .unwrap();
        data
    }

    #[test]
    fn rejects_existing_empty_and_invalid_sources() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("existing.mp4");
        std::fs::write(&file, b"untouched").unwrap();
        assert!(MovieWriter::new(&file).is_err());
        assert_eq!(std::fs::read(file).unwrap(), b"untouched");
        let empty = MovieWriter::new(&tmp.path().join("empty.mp4")).unwrap();
        assert!(empty.finish(800).is_err());
        let mut bad = MovieWriter::new(&tmp.path().join("bad.mp4")).unwrap();
        assert!(bad.append(b"not a JPEG", 0).is_err());
    }

    #[test]
    fn dropping_a_recording_discards_the_unfinished_movie() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("dropped.mp4");
        let frame = jpeg(RgbImage::from_pixel(160, 320, Rgb([24, 121, 196])));
        let mut recording = MovieWriter::new(&path).unwrap();
        recording.append(&frame, 0).unwrap();
        recording.append(&frame, 1).unwrap();
        assert!(recording.append(b"bad image", 40).is_err());
        drop(recording);
        // AVAssetWriter cancellation runs off the recording worker.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while path.try_exists().unwrap() {
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    #[test]
    fn mp4_decodes_with_exact_timing_preserved_orientation_and_no_audio() {
        let tmp = tempfile::tempdir().unwrap();
        let rotating = tmp.path().join("rotating.mp4");
        let still = tmp.path().join("静止画面.mp4");
        let portrait = jpeg(RgbImage::from_fn(160, 320, |_, y| {
            if y < 160 {
                Rgb([240, 0, 0])
            } else {
                Rgb([0, 0, 240])
            }
        }));
        let landscape = jpeg(RgbImage::from_pixel(320, 160, Rgb([0, 240, 0])));
        let mut movie = MovieWriter::new(&rotating).unwrap();
        movie.append(&portrait, 0).unwrap();
        movie.append(&landscape, 725).unwrap();
        movie.finish(2_000).unwrap();
        assert_eq!(
            std::fs::metadata(&rotating).unwrap().permissions().mode() & 0o777,
            0o600
        );
        let mut movie = MovieWriter::new(&still).unwrap();
        movie.append(&portrait, 0).unwrap();
        movie.finish(4_321).unwrap();

        // Read back real video samples with the system decoder. A single
        // unchanged screen must still play for the whole recording.
        let result = Command::new("/usr/bin/xcrun")
            .args(["swift", "-suppress-warnings", "-e", r#"
import AVFoundation
for path in CommandLine.arguments.dropFirst() {
    let asset = AVURLAsset(url: URL(fileURLWithPath: path))
    let video = asset.tracks(withMediaType: .video)[0]
    let codec = CMFormatDescriptionGetMediaSubType(video.formatDescriptions[0] as! CMFormatDescription)
    print(asset.tracks.count, codec == kCMVideoCodecType_H264, Int((asset.duration.seconds * 1000).rounded()))
    let reader = try AVAssetReader(asset: asset)
    let output = AVAssetReaderTrackOutput(track: video, outputSettings: [
        kCVPixelBufferPixelFormatTypeKey as String: kCVPixelFormatType_32BGRA])
    reader.add(output)
    reader.startReading()
    while let sample = output.copyNextSampleBuffer(), let frame = CMSampleBufferGetImageBuffer(sample) {
        CVPixelBufferLockBaseAddress(frame, .readOnly)
        defer { CVPixelBufferUnlockBaseAddress(frame, .readOnly) }
        let base = CVPixelBufferGetBaseAddress(frame)!.assumingMemoryBound(to: UInt8.self)
        func color(_ y: Int) -> String {
            let pixel = base + y * CVPixelBufferGetBytesPerRow(frame) + 80 * 4
            return pixel[2] > 170 ? "R" : pixel[1] > 170 ? "G" : pixel[0] > 170 ? "B" : "-"
        }
        print(Int((sample.presentationTimeStamp.seconds * 1000).rounded()),
              CVPixelBufferGetWidth(frame), CVPixelBufferGetHeight(frame), color(20), color(140), color(300))
    }
    print(reader.status == .completed)
}
"#])
            .args([rotating, still])
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(
            String::from_utf8(result.stdout)
                .unwrap()
                .lines()
                .collect::<Vec<_>>(),
            [
                "1 true 2000",
                "0 160 320 R R B",
                "725 160 320 - G -",
                "true",
                "1 true 4321",
                "0 160 320 R R B",
                "true",
            ]
        );
    }
}
