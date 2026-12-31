//! Curated, revision-pinned MLX weights for oMLX. All network access is
//! user-initiated. oMLX skips hidden directories during model discovery.
use std::{
    ffi::CString,
    io,
    os::unix::{ffi::OsStrExt, fs::MetadataExt},
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
    time::Duration,
};

use reqwest::{header, Client, StatusCode};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::{
    fs::{self, File, OpenOptions},
    io::{AsyncReadExt, AsyncWriteExt, BufWriter},
    sync::oneshot,
};

use crate::{error::AppError, omlx};

#[derive(Deserialize)]
struct FileSpec {
    name: String,
    size: u64,
    sha256: String,
}

#[derive(Deserialize)]
struct Model {
    id: String,
    name: String,
    revision: String,
    files: Vec<FileSpec>,
}

static MODELS: LazyLock<Vec<Model>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("mlx/models.json")).expect("invalid bundled model list")
});

fn lookup(id: &str) -> Option<&'static Model> {
    MODELS.iter().find(|m| m.id == id)
}

fn root() -> PathBuf {
    std::env::home_dir()
        .expect("macOS user home")
        .join(".omlx/models")
}

impl Model {
    // oMLX accepts either <name> or <org>/<name>, using <name> as the API id.
    fn path(&self, root: &Path) -> PathBuf {
        let flat = root.join(self.id.rsplit('/').next().unwrap());
        let grouped = root.join(&self.id);
        if !flat.exists() && grouped.exists() {
            grouped
        } else {
            flat
        }
    }

    // Catalog requests may run once a second. Full hashes are checked before
    // publishing a completed download, never on the UI thread.
    fn complete(&self, path: &Path) -> bool {
        self.files.iter().all(|file| {
            path.join(&file.name)
                .metadata()
                .is_ok_and(|m| m.is_file() && m.len() == file.size)
        })
    }
}

pub fn known(id: &str) -> bool {
    lookup(id).is_some()
}

pub fn installed(id: &str) -> bool {
    lookup(id).is_some_and(|m| m.complete(&m.path(&root())))
}

pub fn model_dir(id: &str) -> PathBuf {
    lookup(id).expect("unvalidated model id").path(&root())
}

#[derive(Serialize)]
struct ModelInfo {
    id: &'static str,
    name: &'static str,
    bytes: u64,
    installed: bool,
}

#[derive(Serialize)]
pub struct Catalog {
    supported: bool,
    runtime_ready: bool,
    models: Vec<ModelInfo>,
    download: Option<Progress>,
}

#[derive(Clone, Serialize)]
struct Progress {
    id: &'static str,
    stage: &'static str,
    bytes: u64,
    total: u64,
}

struct Active {
    progress: Progress,
    cancel: Option<oneshot::Sender<()>>,
}

static ACTIVE: Mutex<Option<Active>> = Mutex::new(None);

pub fn catalog() -> Catalog {
    let root = root();
    Catalog {
        supported: omlx::supported(),
        runtime_ready: omlx::ready(),
        models: MODELS
            .iter()
            .map(|m| ModelInfo {
                id: &m.id,
                name: &m.name,
                bytes: m.files.iter().map(|f| f.size).sum(),
                installed: m.complete(&m.path(&root)),
            })
            .collect(),
        download: ACTIVE.lock().unwrap().as_ref().map(|a| a.progress.clone()),
    }
}

struct DownloadGuard;

impl DownloadGuard {
    fn start(model: &'static Model) -> Result<(Self, oneshot::Receiver<()>), AppError> {
        let mut slot = ACTIVE.lock().unwrap();
        if slot.is_some() {
            return Err(failure("Another model download is in progress."));
        }
        let (cancel, rx) = oneshot::channel();
        *slot = Some(Active {
            progress: Progress {
                id: &model.id,
                stage: "runtime",
                bytes: 0,
                total: 0,
            },
            cancel: Some(cancel),
        });
        Ok((Self, rx))
    }

    fn update(&self, stage: &'static str, bytes: u64, total: u64) {
        let mut slot = ACTIVE.lock().unwrap();
        let progress = &mut slot.as_mut().unwrap().progress;
        progress.stage = stage;
        progress.bytes = bytes;
        progress.total = total;
    }
}

impl Drop for DownloadGuard {
    fn drop(&mut self) {
        *ACTIVE.lock().unwrap() = None;
    }
}

pub fn cancel() {
    if let Some(tx) = ACTIVE
        .lock()
        .unwrap()
        .as_mut()
        .and_then(|a| a.cancel.take())
    {
        let _ = tx.send(());
    }
}

fn failure(detail: impl Into<String>) -> AppError {
    AppError::new("model_download").with_detail(detail)
}

fn disk(err: io::Error) -> AppError {
    failure(format!(
        "Could not save the model in ~/.omlx/models ({err})."
    ))
}

fn network(err: reqwest::Error) -> AppError {
    // Never emit the signed redirect URL returned by Hugging Face.
    failure(format!(
        "Could not download from Hugging Face ({}). Retry to resume.",
        err.without_url()
    ))
}

pub async fn download(id: &str) -> Result<(), AppError> {
    let model = lookup(id).ok_or_else(|| failure("Unknown model."))?;
    let (progress, cancelled) = DownloadGuard::start(model)?;
    tokio::select! {
        biased;
        _ = cancelled => Err(AppError::new("model_download_cancelled")),
        result = async {
            omlx::prepare(|stage, bytes, total| progress.update(stage, bytes, total)).await?;
            let client = Client::builder()
                .https_only(true)
                .connect_timeout(Duration::from_secs(15))
                .read_timeout(Duration::from_secs(60))
                .build().map_err(network)?;
            let source = format!("https://huggingface.co/{}/resolve/{}", model.id, model.revision);
            install(model, &root(), &client, &source, &progress).await
        } => result,
    }
}

async fn install(
    model: &Model,
    root: &Path,
    client: &Client,
    source: &str,
    progress: &DownloadGuard,
) -> Result<(), AppError> {
    let dest = model.path(root);
    if model.complete(&dest) {
        return Ok(());
    }
    if dest.try_exists().map_err(disk)? {
        return Err(failure(
            "A different or incomplete model already exists at this location. Move it aside first.",
        ));
    }

    let staged = root.join(format!(".skyphone-{}.part", model.revision));
    fs::create_dir_all(&staged).await.map_err(disk)?;
    if !fs::symlink_metadata(&staged).await.map_err(disk)?.is_dir() {
        return Err(failure("The staging folder cannot be a symlink."));
    }
    let size = model.files.iter().map(|f| f.size).sum();
    let mut total = 0;
    for file in &model.files {
        let path = staged.join(&file.name);
        let url = format!("{source}/{}", file.name);
        fetch(client, &url, file, &path, |n| {
            progress.update("weights", total + n, size)
        })
        .await?;
        total += file.size;
    }
    progress.update("checking", total, size);
    for file in &model.files {
        verify(&staged.join(&file.name), file).await?;
    }
    publish(&staged, &dest).map_err(disk)
}

async fn fetch(
    client: &Client,
    url: &str,
    spec: &FileSpec,
    path: &Path,
    progress: impl Fn(u64),
) -> Result<(), AppError> {
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)
        .await
        .map_err(disk)?;
    let meta = file.metadata().await.map_err(disk)?;
    if !meta.is_file() || meta.nlink() != 1 || meta.len() > spec.size {
        return Err(failure("Unexpected file in the model staging folder."));
    }
    let mut offset = meta.len();
    progress(offset);
    if offset == spec.size {
        return Ok(());
    }
    let mut request = client.get(url);
    if offset != 0 {
        request = request.header(header::RANGE, format!("bytes={offset}-"));
    }
    let mut response = request
        .send()
        .await
        .map_err(network)?
        .error_for_status()
        .map_err(network)?;
    match response.status() {
        StatusCode::OK if offset != 0 => {
            // Some mirrors ignore Range. Restart rather than appending duplicate data.
            file.set_len(0).await.map_err(disk)?;
            offset = 0;
        }
        StatusCode::OK => {}
        StatusCode::PARTIAL_CONTENT
            if response
                .headers()
                .get(header::CONTENT_RANGE)
                .is_some_and(|range| {
                    range == &format!("bytes {offset}-{}/{}", spec.size - 1, spec.size)
                }) => {}
        _ => return Err(failure("Unexpected byte range from Hugging Face.")),
    }
    let mut sink = BufWriter::with_capacity(512 * 1024, file);
    while let Some(chunk) = response.chunk().await.map_err(network)? {
        offset += chunk.len() as u64;
        if offset > spec.size {
            return Err(failure("Download exceeded the expected file size."));
        }
        sink.write_all(&chunk).await.map_err(disk)?;
        progress(offset);
    }
    sink.flush().await.map_err(disk)?;
    if offset < spec.size {
        return Err(failure("The download was interrupted. Retry to resume."));
    }
    Ok(())
}

async fn verify(path: &Path, spec: &FileSpec) -> Result<(), AppError> {
    let mut input = File::open(path).await.map_err(disk)?;
    let mut hash = Sha256::new();
    let mut buf = vec![0; 1024 * 1024];
    loop {
        let n = input.read(&mut buf).await.map_err(disk)?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
    }
    if format!("{:x}", hash.finalize()) != spec.sha256 {
        fs::remove_file(path).await.map_err(disk)?;
        return Err(failure(format!(
            "{} failed SHA-256 verification. Retry to download it again.",
            spec.name
        )));
    }
    Ok(())
}

fn publish(staged: &Path, dest: &Path) -> io::Result<()> {
    let from = CString::new(staged.as_os_str().as_bytes())?;
    let to = CString::new(dest.as_os_str().as_bytes())?;
    // SAFETY: both C strings live through this call. RENAME_EXCL makes the
    // same-volume rename atomic without overwriting any oMLX-managed folder.
    if unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_EXCL) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(test)]
mod tests;
