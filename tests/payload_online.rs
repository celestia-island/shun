#![cfg(feature = "online")]

use std::io::{Read, Write};
use std::path::PathBuf;

use shun::payload::pack_directory;
use shun::payload_online::OnlinePayload;

/// A tiny HTTP/1.1 server serving exactly one GET response — enough to
/// exercise the online payload source without leaving the crate.
fn serve_one(body: Vec<u8>) -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            let n = stream.read(&mut buf).unwrap();
            if n == 0 {
                break;
            }
            request.extend_from_slice(&buf[..n]);
            if request.windows(4).any(|w| w == b"\r\n\r\n") {
                break;
            }
        }
        let header = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(header.as_bytes()).unwrap();
        stream.write_all(&body).unwrap();
    });
    format!("http://127.0.0.1:{port}/ShunDemo.shun")
}

#[test]
fn online_payload_streams_into_target() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let archive = pack_directory(&manifest_dir.join("examples/demo_payload")).unwrap();
    let url = serve_one(archive);

    let dest = tempfile::tempdir().unwrap();
    let mut phases = Vec::new();
    OnlinePayload::new(url)
        .extract(dest.path(), &mut |event| {
            if let shun::flow::FlowEvent::Progress { phase, .. } = event {
                phases.push(phase);
            }
        })
        .unwrap();

    for entry in ["README.txt", "data/sample.json"] {
        assert!(dest.path().join(entry).exists(), "missing {entry}");
    }
    // Multi-phase progress: network + local delivery both reported.
    assert!(phases.contains(&shun::flow::FlowPhase::Download));
    assert!(phases.contains(&shun::flow::FlowPhase::Extract));
}

#[test]
fn online_payload_rejects_wrong_content() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut archive = pack_directory(&manifest_dir.join("examples/demo_payload")).unwrap();
    archive.truncate(archive.len() / 2); // corrupt the stream
    let url = serve_one(archive);

    let dest = tempfile::tempdir().unwrap();
    let result = OnlinePayload::new(url).extract(dest.path(), &mut |_| {});
    // Truncated streams must surface an error, not a partial success.
    assert!(result.is_err());
}
fn serve_raw(status: u16, content_length: Option<usize>, body: Vec<u8>) -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            let n = stream.read(&mut buf).unwrap();
            if n == 0 {
                break;
            }
            request.extend_from_slice(&buf[..n]);
            if request.windows(4).any(|w| w == b"\r\n\r\n") {
                break;
            }
        }
        let cl_header = match content_length {
            Some(cl) => format!("Content-Length: {cl}\r\n"),
            None => String::new(),
        };
        let header = format!("HTTP/1.1 {status} Reason\r\n{cl_header}Connection: close\r\n\r\n");
        let _ = stream.write_all(header.as_bytes());
        let _ = stream.write_all(&body);
    });
    format!("http://127.0.0.1:{port}/ShunDemo.shun")
}

fn pack_single_tar_zstd(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut tar_bytes = Vec::new();
    {
        let mut builder = tar::Builder::new(&mut tar_bytes);
        for (name, data) in entries {
            let mut header = tar::Header::new_gnu();
            header.set_size(data.len() as u64);
            header.set_mode(0o755);
            header.set_cksum();
            builder.append_data(&mut header, name, *data).unwrap();
        }
        builder.finish().unwrap();
    }
    zstd::stream::encode_all(&tar_bytes[..], 3).unwrap()
}

#[test]
fn online_payload_handles_zero_content_length_and_rejects_non_200() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let archive = pack_directory(&manifest_dir.join("examples/demo_payload")).unwrap();

    // Content-Length: 0 must return an error cleanly, never divide-by-zero panic.
    let zero_cl_url = serve_raw(200, Some(0), archive.clone());
    let dest0 = tempfile::tempdir().unwrap();
    assert!(
        OnlinePayload::new(zero_cl_url)
            .extract(dest0.path(), &mut |_| {})
            .is_err()
    );

    // Connection-close stream without Content-Length reports indeterminate
    // progress while streaming and completes at 100%.
    let no_cl_url = serve_raw(200, None, archive);
    let dest = tempfile::tempdir().unwrap();
    let mut download_percents = Vec::new();
    OnlinePayload::new(no_cl_url)
        .extract(dest.path(), &mut |event| {
            if let shun::flow::FlowEvent::Progress {
                phase: shun::flow::FlowPhase::Download,
                percent,
                ..
            } = event
            {
                download_percents.push(percent);
            }
        })
        .unwrap();
    assert!(dest.path().join("README.txt").is_file());
    assert!(download_percents.contains(&None));
    assert_eq!(download_percents.last(), Some(&Some(100)));

    let non_200 = serve_raw(204, Some(0), Vec::new());
    let dest2 = tempfile::tempdir().unwrap();
    assert!(
        OnlinePayload::new(non_200)
            .extract(dest2.path(), &mut |_| {})
            .is_err()
    );
}

#[test]
fn online_payload_rejects_missing_manifest_missing_entry_and_traversal() {
    let sha_hello = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
    let no_manifest = pack_single_tar_zstd(&[("other.txt", b"hello")]);
    let dest = tempfile::tempdir().unwrap();
    let url = serve_one(no_manifest);
    assert!(
        OnlinePayload::new(url)
            .extract(dest.path(), &mut |_| {})
            .is_err()
    );

    let manifest_missing_file = serde_json::to_vec(&serde_json::json!([
        { "path": "present.txt", "size": 5, "sha256": sha_hello },
        { "path": "absent.txt", "size": 5, "sha256": sha_hello }
    ]))
    .unwrap();
    let incomplete = pack_single_tar_zstd(&[
        ("shun-manifest.json", &manifest_missing_file),
        ("present.txt", b"hello"),
    ]);
    let url = serve_one(incomplete);
    let dest = tempfile::tempdir().unwrap();
    assert!(
        OnlinePayload::new(url)
            .extract(dest.path(), &mut |_| {})
            .is_err()
    );
    assert!(!dest.path().join("present.txt").exists());

    let manifest_escape = serde_json::to_vec(&serde_json::json!([
        { "path": "../escape.txt", "size": 5, "sha256": sha_hello }
    ]))
    .unwrap();
    let hostile = pack_single_tar_zstd(&[("shun-manifest.json", &manifest_escape)]);
    let url = serve_one(hostile);
    let dest = tempfile::tempdir().unwrap();
    let err = OnlinePayload::new(url)
        .extract(dest.path(), &mut |_| {})
        .unwrap_err();
    assert!(err.to_string().contains("escapes"));

    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::PermissionsExt;
        let manifest_ok = serde_json::to_vec(&serde_json::json!([
            { "path": "bin/run.sh", "size": 5, "sha256": sha_hello }
        ]))
        .unwrap();
        let archive = pack_single_tar_zstd(&[
            ("shun-manifest.json", &manifest_ok),
            ("bin/run.sh", b"hello"),
        ]);
        let url = serve_one(archive);
        let dest = tempfile::tempdir().unwrap();
        OnlinePayload::new(url)
            .extract(dest.path(), &mut |_| {})
            .unwrap();
        let mode = std::fs::metadata(dest.path().join("bin/run.sh"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o755);
    }
}
