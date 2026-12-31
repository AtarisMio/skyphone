//! Local, frame-scoped target hints for the visual model.
use std::ffi::{c_char, c_void, CStr};

use crate::error::AppError;

type Target = (u16, u16, String);

unsafe extern "C" {
    fn skyphone_detect_targets(
        jpeg: *const u8,
        length: usize,
        emit: unsafe extern "C" fn(*mut c_void, u16, u16, *const c_char),
        context: *mut c_void,
    ) -> bool;
}

unsafe extern "C" fn emit(context: *mut c_void, x: u16, y: u16, text: *const c_char) {
    // SAFETY: the native loop calls us synchronously with our unique Vec and
    // an NSString UTF8String borrowed only until this callback returns.
    let targets = unsafe { &mut *context.cast::<Vec<Target>>() };
    let label = unsafe { CStr::from_ptr(text) }.to_string_lossy();
    let label = label.trim();
    if !label.is_empty() && !label.contains(char::is_control) {
        targets.push((x, y, label.to_owned()));
    }
}

pub fn detect(jpeg: &[u8]) -> Result<Vec<Target>, AppError> {
    let mut targets: Vec<Target> = Vec::new();
    // SAFETY: neither the JPEG buffer nor the output pointer escapes the call.
    let ok = unsafe {
        skyphone_detect_targets(
            jpeg.as_ptr(),
            jpeg.len(),
            emit,
            std::ptr::from_mut(&mut targets).cast(),
        )
    };
    if !ok {
        return Err(AppError::new("model_inference"));
    }
    targets.sort_by_key(|&(x, y, _)| (y, x));
    targets.dedup();
    targets.truncate(40);
    Ok(targets)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{codecs::jpeg::JpegEncoder, Rgb, RgbImage};

    #[test]
    fn invalid_image_does_not_produce_a_hint() {
        assert_eq!(detect(b"invalid").unwrap_err().code, "model_inference");
    }

    #[test]
    fn locates_swapped_color_blocks_from_the_top_left() {
        for swapped in [false, true] {
            let red = Rgb([245u8, 20, 20]);
            let blue = Rgb([20, 40, 245]);
            let mut image = RgbImage::from_pixel(480, 960, Rgb([244; 3]));
            for (cx, cy, color) in [
                (360, 240, if swapped { blue } else { red }),
                (120, 720, if swapped { red } else { blue }),
            ] {
                for x in cx - 80..cx + 80 {
                    for y in cy - 80..cy + 80 {
                        image.put_pixel(x, y, color);
                    }
                }
            }
            let mut jpeg = vec![];
            JpegEncoder::new_with_quality(&mut jpeg, 78)
                .encode_image(&image)
                .unwrap();
            let targets = detect(&jpeg).unwrap();
            assert!(targets
                .windows(2)
                .all(|pair| { (pair[0].1, pair[0].0) <= (pair[1].1, pair[1].0) }));
            let colors = if swapped {
                ["blue", "red"]
            } else {
                ["red", "blue"]
            };
            for (cx, cy, label) in [(750, 250, colors[0]), (250, 750, colors[1])] {
                assert!(targets.iter().any(|(x, y, name)| name == label
                    && x.abs_diff(cx) < 10
                    && y.abs_diff(cy) < 10));
            }
        }
    }
}
