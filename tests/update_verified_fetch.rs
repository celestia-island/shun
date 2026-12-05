//! [`fetch_verified`] against local mirrors: a digest-pinned download goes
//! through a same-directory temp file and an atomic rename, and every
//! refusal leaves the destination exactly as it was
//! (MUT:verified-download-surface — the eleven tests below are that
//! surface; each one targets one refusal arm).

#![cfg(feature = "online")]

use std::io::{Read, Write};
use std::path::Path;

use shun::update::fetch_verified;

/// sha256 of `ARTIFACT_BYTES`, computed independently with `sha256sum`
/// on the same literal.
const ARTIFACT_SHA256: &str = "72c28d6662f72028028c4d6d2794a595f3942eee51f7927a3052ded6c2f62cee";
const ARTIFACT_BYTES: &[u8] = b"shun sidecar fixture\n";

/// One canned response: status, body, and the `Content-Length` to
/// announce when it is deliberately not the body's (a truncated stream).
struct Answer {
    status: u16,
    body: Vec<u8>,
    announced: Option<usize>,
    truncate_after: Option<usize>,
}

impl Answer {
    fn ok(body: &[u8]) -> Self {
        Self {
            status: 200,
            body: body.to_vec(),
            announced: Some(body.len()),
            truncate_after: None,
        }
    }
}

/// A tiny HTTP/1.1 server answering exactly one GET with `answer`.
fn serve(answer: Answer) -> String {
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
        let reason = if answer.status == 200 {
            "OK"
        } else if answer.status == 404 {
            "Not Found"
        } else {
            "Server Error"
        };
        let announced = answer.announced.unwrap_or(answer.body.len());
        let header = format!(
            "HTTP/1.1 {} {reason}\r\nContent-Length: {announced}\r\nConnection: close\r\n\r\n",
            answer.status
        );
        stream.write_all(header.as_bytes()).unwrap();
        let body = match answer.truncate_after {
            Some(cut) => &answer.body[..cut.min(answer.body.len())],
            None => &answer.body[..],
        };
        let _ = stream.write_all(body);
        // Dropping the stream closes the connection: a body shorter than
        // its announced Content-Length arrives as a short / cut stream.
    });
    format!("http://127.0.0.1:{port}/app-setup.exe")
}

/// Whether `dir` still holds any of the downloader's temp files — the
/// cleanup contract on every refusal path.
fn stray_temp_files(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".part"))
        .collect()
}

#[test]
fn verified_bytes_land_and_replace_nothing_they_cannot_prove() {
    let url = serve(Answer::ok(ARTIFACT_BYTES));
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("app-setup.exe");

    fetch_verified(&url, ARTIFACT_SHA256, &destination).expect("the pinned digest matches");
    assert_eq!(std::fs::read(&destination).unwrap(), ARTIFACT_BYTES);
    // The temp file was renamed away, not left behind.
    assert!(stray_temp_files(dir.path()).is_empty());
}

#[test]
fn an_existing_destination_is_replaced_only_by_verified_bytes() {
    let url = serve(Answer::ok(ARTIFACT_BYTES));
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("app-setup.exe");
    std::fs::write(&destination, b"older build").unwrap();

    fetch_verified(&url, ARTIFACT_SHA256, &destination).unwrap();
    assert_eq!(std::fs::read(&destination).unwrap(), ARTIFACT_BYTES);
    assert!(stray_temp_files(dir.path()).is_empty());
}

#[test]
fn a_wrong_digest_is_refused_and_the_destination_is_untouched() {
    let url = serve(Answer::ok(ARTIFACT_BYTES));
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("app-setup.exe");
    let original = b"older build, must survive";
    std::fs::write(&destination, original).unwrap();

    // One flipped nibble of an otherwise well-formed pin.
    let wrong = format!("{}0", &ARTIFACT_SHA256[..63]);
    let error = fetch_verified(&url, &wrong, &destination).expect_err("digest mismatch");
    assert!(error.to_string().contains("sha256 mismatch"), "{error}");
    assert_eq!(std::fs::read(&destination).unwrap(), original);
    assert!(stray_temp_files(dir.path()).is_empty());
}

#[test]
fn a_wrong_digest_never_creates_the_destination() {
    let url = serve(Answer::ok(ARTIFACT_BYTES));
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("app-setup.exe");

    let wrong = format!("{}0", &ARTIFACT_SHA256[..63]);
    assert!(fetch_verified(&url, &wrong, &destination).is_err());
    assert!(!destination.exists());
    assert!(stray_temp_files(dir.path()).is_empty());
}

#[test]
fn a_truncated_stream_is_refused() {
    // Content-Length promises the whole artifact, the body stops short.
    let url = serve(Answer {
        status: 200,
        body: ARTIFACT_BYTES.to_vec(),
        announced: Some(ARTIFACT_BYTES.len()),
        truncate_after: Some(ARTIFACT_BYTES.len() / 2),
    });
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("app-setup.exe");

    assert!(fetch_verified(&url, ARTIFACT_SHA256, &destination).is_err());
    assert!(!destination.exists());
    assert!(stray_temp_files(dir.path()).is_empty());
}

#[test]
fn a_truncated_stream_keeps_an_existing_destination() {
    let url = serve(Answer {
        status: 200,
        body: ARTIFACT_BYTES.to_vec(),
        announced: Some(ARTIFACT_BYTES.len()),
        truncate_after: Some(1),
    });
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("app-setup.exe");
    let original = b"older build";
    std::fs::write(&destination, original).unwrap();

    assert!(fetch_verified(&url, ARTIFACT_SHA256, &destination).is_err());
    assert_eq!(std::fs::read(&destination).unwrap(), original);
    assert!(stray_temp_files(dir.path()).is_empty());
}

#[test]
fn a_short_body_is_refused_even_when_its_digest_matches() {
    // MUT:short-body-eof — the refusal must come from the HTTP reader's
    // early-EOF handling (measured: relaxing to a clean EOF lands a valid
    // digest of an incomplete download and this reds).
    let short = b"short";
    let url = serve(Answer {
        status: 200,
        body: short.to_vec(),
        announced: Some(short.len() + 7),
        truncate_after: None,
    });
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("app-setup.exe");
    let short_digest = {
        let path = dir.path().join("short-input");
        std::fs::write(&path, short).unwrap();
        shun::sidecar::file_sha256_hex(&path).unwrap()
    };

    let error = fetch_verified(&url, &short_digest, &destination)
        .expect_err("the HTTP reader must reject its early EOF");
    assert!(
        error
            .to_string()
            .contains("response body closed before all bytes were read"),
        "unexpected refusal mechanism: {error}"
    );
    assert!(!destination.exists());
    assert!(stray_temp_files(dir.path()).is_empty());
}

#[test]
fn anything_other_than_a_complete_200_is_refused_without_touching_anything() {
    // MUT:no-offset-contract — a 206 without a Range/offset contract must
    // never be accepted as the whole artifact (measured: accepting it reds
    // this case).
    for status in [201u16, 204, 206, 404, 500] {
        let url = serve(Answer {
            status,
            body: b"gone".to_vec(),
            announced: Some(4),
            truncate_after: None,
        });
        let dir = tempfile::tempdir().unwrap();
        let destination = dir.path().join("app-setup.exe");

        let error = fetch_verified(&url, ARTIFACT_SHA256, &destination).expect_err("non-200");
        assert!(error.to_string().contains(&status.to_string()), "{error}");
        assert!(!destination.exists());
        assert!(stray_temp_files(dir.path()).is_empty());
    }
}

#[test]
fn a_malformed_pin_is_refused_before_any_network_use() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let url = format!("http://127.0.0.1:{port}/must-not-be-contacted");
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("app-setup.exe");

    // 63 characters, uppercase, a `sha256:` label, surrounding spaces:
    // all malformed — the pin must be exactly 64 lowercase hex chars.
    let malformed = [
        ARTIFACT_SHA256[..63].to_string(),
        ARTIFACT_SHA256.to_uppercase(),
        format!("sha256:{ARTIFACT_SHA256}"),
        format!(" {ARTIFACT_SHA256}"),
        String::new(),
    ];
    for pin in &malformed {
        assert!(
            fetch_verified(&url, pin, &destination).is_err(),
            "pin {pin:?} must be refused"
        );
        assert!(!destination.exists());
    }
    // A test that merely leaves a server parked on accept() would also pass
    // if the request were attempted and failed. Prove the negative instead:
    // no client connection arrived at the listener on any malformed pin.
    listener.set_nonblocking(true).unwrap();
    let error = listener
        .accept()
        .expect_err("no connection may be attempted");
    assert_eq!(error.kind(), std::io::ErrorKind::WouldBlock);
}

#[test]
fn a_missing_destination_directory_is_refused() {
    let url = serve(Answer::ok(ARTIFACT_BYTES));
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("absent").join("app-setup.exe");

    let error =
        fetch_verified(&url, ARTIFACT_SHA256, &destination).expect_err("no destination directory");
    assert!(error.to_string().contains("does not exist"), "{error}");
    assert!(!destination.exists());
}

#[test]
fn the_streamed_digest_matches_the_file_on_disk() {
    // A body larger than one read buffer, so the hashing sees several
    // chunks; the landed file must hash to the very pin it was given.
    let body: Vec<u8> = (0..(200 * 1024)).map(|i| (i % 251) as u8).collect();
    let digest = {
        // Hash locally through the crate's own public helper, then pin
        // THAT value — the download is accepted only if the streaming
        // hasher agrees with the local one.
        let path = std::env::temp_dir().join(format!("shun-fetch-{}.bin", std::process::id()));
        std::fs::write(&path, &body).unwrap();
        let digest = shun::sidecar::file_sha256_hex(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        digest
    };
    assert_eq!(digest.len(), 64);
    assert!(
        digest
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    );

    let url = serve(Answer::ok(&body));
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("app-setup.exe");
    fetch_verified(&url, &digest, &destination).unwrap();
    assert_eq!(std::fs::read(&destination).unwrap(), body);
    assert_eq!(
        shun::sidecar::file_sha256_hex(&destination).unwrap(),
        digest
    );
}
