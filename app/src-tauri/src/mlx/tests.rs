use super::*;
use tokio::{io::AsyncBufReadExt, io::BufReader, net::TcpListener};

fn sample() -> Model {
    Model {
        id: "org/test".into(),
        name: "Test".into(),
        revision: "test".into(),
        files: vec![FileSpec {
            name: "model.safetensors".into(),
            size: 6,
            sha256: format!("{:x}", Sha256::digest(b"abcdef")),
        }],
    }
}

#[test]
fn catalog_is_pinned_and_ids_cannot_select_other_files() {
    for m in MODELS.iter() {
        assert!(known(&m.id));
        assert_eq!(m.revision.len(), 40);
        assert!(m.files.iter().any(|f| f.name.ends_with(".safetensors")));
        for f in &m.files {
            assert!(!f.name.contains('/') && !f.name.starts_with('.'));
            assert!(
                f.size > 0
                    && f.sha256.len() == 64
                    && f.sha256.bytes().all(|b| b.is_ascii_hexdigit())
            );
        }
    }
    assert!(!known("../../outside"));
    assert!(!installed("/tmp/model"));
}

#[test]
fn grouped_model_dirs_are_discovered_and_publishing_never_overwrites() {
    let tmp = tempfile::tempdir().unwrap();
    let model = sample();
    let path = tmp.path().join(&model.id);
    std::fs::create_dir_all(&path).unwrap();
    std::fs::write(path.join("model.safetensors"), b"abcdef").unwrap();
    assert_eq!(model.path(tmp.path()), path);
    assert!(model.complete(&path));
    let existing = tmp.path().join("existing");
    std::fs::create_dir(&existing).unwrap();
    assert!(publish(&path, &existing).is_err());
    assert!(model.complete(&path));
}

#[tokio::test]
async fn resumes_into_hidden_folder_verifies_and_publishes() {
    let (progress, cancelled) = DownloadGuard::start(&MODELS[0]).unwrap();
    assert!(DownloadGuard::start(&MODELS[1]).is_err());
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let model = sample();
    let staged = root.join(".skyphone-test.part");
    fs::create_dir(&staged).await.unwrap();
    let file = staged.join("model.safetensors");
    fs::write(&file, b"abc").await.unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let source = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut lines = BufReader::new(&mut socket).lines();
        let mut has_range = false;
        while let Some(line) = lines.next_line().await.unwrap() {
            if line.is_empty() {
                break;
            }
            has_range |= line.eq_ignore_ascii_case("range: bytes=3-");
        }
        assert!(has_range);
        socket.write_all(b"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 3-5/6\r\nContent-Length: 3\r\n\r\ndef").await.unwrap();
    });
    let client = Client::builder().no_proxy().build().unwrap();
    install(&model, root, &client, &source, &progress)
        .await
        .unwrap();
    server.await.unwrap();
    assert!(!staged.exists());
    assert!(model.complete(&model.path(root)));
    cancel();
    cancelled.await.unwrap();
    drop(progress);
    assert!(ACTIVE.lock().unwrap().is_none());
}

#[tokio::test]
async fn checksum_failure_discards_corrupt_part_only() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("model.safetensors");
    fs::write(&path, b"abc123").await.unwrap();
    assert!(verify(&path, &sample().files[0]).await.is_err());
    assert!(!path.exists());
}
