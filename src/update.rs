//! Update watch — mirror sources probed in order, with the declared
//! files resolved under the first reachable one.
//!
//! The delivery manifest (`[package.metadata.shun.update]`) declares a
//! list of mirror base URLs and a list of file names (`latest` version
//! markers, installer artifacts). [`resolve`] probes the sources in
//! order — a plain GET of the first file — and the first source that
//! answers wins for the whole pass: every declared file then resolves
//! to a URL under the winning base. The shell fetches those URLs
//! itself ([`fetch_text`]) or streams full artifacts through the online
//! payload pipeline ([`OnlinePayload`](crate::payload_online::OnlinePayload)).
//! [`fetch_verified`] additionally offers callers a digest gate for landing a
//! downloaded release asset. Requires the `online` feature.

use std::collections::{BTreeMap, HashSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::error::ShunError;
use crate::flow::{FlowEvent, FlowLog, FlowPhase};
use crate::payload::{HASH_CHUNK_SIZE, sha256_digest_hex};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// Maximum text marker size read by [`fetch_text`] (1 MiB).
const MAX_FETCH_TEXT_BYTES: u64 = 1024 * 1024;

/// The digest spelling [`fetch_verified`] accepts: exactly 64 lowercase
/// hex characters (no `sha256:` label, no surrounding whitespace, no
/// uppercase). The digest of a release must come from its signed
/// manifest, so a sloppy spelling is a producer bug, not something to
/// guess around.
fn pinned_sha256(expected: &str) -> Result<String, ShunError> {
    if expected.len() != 64
        || !expected
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(ShunError::Config(format!(
            "expected sha256 must be exactly 64 lowercase hex characters, got {expected:?}"
        )));
    }
    Ok(expected.to_string())
}

/// Streams `url` into `destination`, accepting the bytes only when they
/// hash to `expected_sha256` — the digest of the artifact as published
/// in the signed release manifest.
///
/// # Guarantees
///
/// * The body streams in fixed-size chunks: at most one 64 KiB buffer
///   plus the hasher state lives in memory at any instant, never the
///   whole artifact.
/// * Bytes land in a temp file beside `destination` (same directory, so
///   the final step is a same-filesystem `rename`), and that rename only
///   happens once the whole stream hashed to `expected_sha256`.
/// * Every failure — any status other than a complete 200 (including 206),
///   an I/O error or short body rejected by the HTTP reader, a digest
///   mismatch — returns before the rename.
///   `destination` is then either untouched
///   (an existing file keeps its bytes — it is never truncated or
///   opened for writing) or still absent, and the temp file is removed.
/// * An existing `destination` is replaced (atomically) on success, but
///   never overwritten by unverified bytes.
///
/// The digest is pinned by the call, not by this module: nothing static
/// lives here, because the current installer artifact's digest is a fact
/// about a release, not about an old client binary.
pub fn fetch_verified(
    url: &str,
    expected_sha256: &str,
    destination: &Path,
) -> Result<(), ShunError> {
    let expected = pinned_sha256(expected_sha256)?;

    // No destination directory means no place for the temp file either;
    // refuse up front instead of streaming a body into a dead end.
    if destination.file_name().is_none() {
        return Err(ShunError::Config(format!(
            "destination {} names no file to write",
            destination.display()
        )));
    }
    if destination.is_dir() {
        return Err(ShunError::Config(format!(
            "destination {} is a directory, not a file",
            destination.display()
        )));
    }
    if let Some(parent) = destination.parent().filter(|p| !p.as_os_str().is_empty()) {
        if !parent.is_dir() {
            return Err(ShunError::Config(format!(
                "destination directory {} does not exist",
                parent.display()
            )));
        }
    }

    let response = agent()
        .get(url)
        .call()
        .map_err(|e| ShunError::Config(format!("fetch {url}: {e}")))?;
    let status = response.status();
    if status != 200 {
        return Err(ShunError::Config(format!(
            "fetch {url}: unexpected status {status}"
        )));
    }
    // The temp file is scoped: drop removes it unless the rename below
    // consumes it — the cleanup runs on every error path, panic included.
    let mut temp = TempFile::create_beside(destination)?;
    let actual = copy_hashing(response.into_reader(), temp.file_mut())
        .map_err(|e| ShunError::Config(format!("fetch {url}: {e}")))?;
    if actual != expected {
        return Err(ShunError::Config(format!(
            "sha256 mismatch for {url}: expected {expected}, got {actual}"
        )));
    }
    temp.persist_as(destination)?;
    Ok(())
}

/// Streams `reader` into `file` while hashing it, returning the lowercase
/// hex digest. The HTTP reader rejects an early EOF; even a transport that
/// accepted one cannot pass unless the truncated bytes match the pinned hash.
fn copy_hashing(mut reader: impl Read, out: &mut std::fs::File) -> Result<String, ShunError> {
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; HASH_CHUNK_SIZE];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        out.write_all(&buffer[..read])?;
    }
    out.flush()?;

    Ok(sha256_digest_hex(&hasher.finalize()))
}

/// A temp file next to its destination, removed on drop unless persisted.
struct TempFile {
    path: PathBuf,
    file: Option<std::fs::File>,
    armed: bool,
}

impl TempFile {
    /// Creates `<destination>.<pid>.<counter>.part` in the destination's
    /// directory and opens it exclusively (`create_new`), so no
    /// pre-planted file can be adopted as the download target.
    fn create_beside(destination: &Path) -> Result<Self, ShunError> {
        let name = destination
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let dir = destination
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        // The pid + counter pair keeps concurrent fetches into one
        // directory (a mirror pass, a test harness) from colliding.
        static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        for _ in 0..16 {
            let nonce = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path = dir.join(format!(".{name}.{}.{nonce}.part", std::process::id()));
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(file) => {
                    return Ok(Self {
                        path,
                        file: Some(file),
                        armed: true,
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(ShunError::Io(e)),
            }
        }
        Err(ShunError::Config(format!(
            "cannot create a temp file beside {}",
            destination.display()
        )))
    }

    fn file_mut(&mut self) -> &mut std::fs::File {
        self.file
            .as_mut()
            .expect("temporary file handle stays open until persistence")
    }

    /// Atomically renames the verified temp file onto `destination`.
    fn persist_as(mut self, destination: &Path) -> Result<(), ShunError> {
        // Close the handle before the rename (required on Windows). Flush to
        // disk first so a crash right after completion never leaves a
        // zero-length target file.
        let closed = self.file.take();
        let sync_res = closed.as_ref().map_or(Ok(()), std::fs::File::sync_all);
        drop(closed);
        if let Err(err) = sync_res {
            return Err(ShunError::Io(err));
        }
        replace_verified(&self.path, destination)?;
        self.armed = false;
        Ok(())
    }
}

/// Unix rename replaces the destination atomically. Windows rename does not:
/// without `MoveFileExW`, a valid update would fail whenever an older download
/// already exists — precisely the desktop self-update path this function owns.
#[cfg(not(windows))]
fn replace_verified(source: &Path, destination: &Path) -> Result<(), std::io::Error> {
    std::fs::rename(source, destination)
}

#[cfg(windows)]
fn replace_verified(source: &Path, destination: &Path) -> Result<(), std::io::Error> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
    };

    let source_wide: Vec<u16> = source.as_os_str().encode_wide().chain(Some(0)).collect();
    let destination_wide: Vec<u16> = destination
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect();
    // SAFETY: both buffers are NUL-terminated and remain alive for the call;
    // the flags select an atomic same-filesystem replacement with a flush.
    let replaced = unsafe {
        MoveFileExW(
            source_wide.as_ptr(),
            destination_wide.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if replaced == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

impl Drop for TempFile {
    fn drop(&mut self) {
        self.file.take();
        if self.armed {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// The module's shared agent: bounded connect + request timeouts so an
/// unreachable mirror costs seconds while slower links still finish.
/// Callers fetching the resolved URLs (version markers, artifacts) reuse it.
pub fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(CONNECT_TIMEOUT)
        .timeout(REQUEST_TIMEOUT)
        .build()
}

/// One mirror source base plus the files resolved under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedWatch {
    /// The winning mirror base URL (trailing slash trimmed).
    pub source: String,
    /// File name → absolute URL under the winning source.
    pub files: BTreeMap<String, String>,
}

/// Returns `true` when `base` carries an explicit `http://` or `https://`
/// scheme, an authority (host), and no whitespace or control characters.
fn is_valid_http_base(base: &str) -> bool {
    let Some(rest) = base
        .strip_prefix("https://")
        .or_else(|| base.strip_prefix("http://"))
    else {
        return false;
    };
    let authority = rest.split('/').next().unwrap_or("");
    !authority.is_empty() && !base.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// Normalizes a declared update file name: trims surrounding whitespace,
/// normalizes `\` to `/`, and rejects absolute paths, URL/query/fragment
/// delimiters, control characters, or `..` traversal segments.
fn normalize_update_file(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.starts_with('/') || trimmed.starts_with('\\') {
        return None;
    }
    let normalized = trimmed.replace('\\', "/");
    let stripped = normalized.trim_end_matches('/');
    if stripped.is_empty()
        || stripped.contains(['?', '#'])
        || stripped
            .chars()
            .any(|c| c.is_whitespace() || c.is_control())
        || stripped
            .split('/')
            .any(|seg| seg.is_empty() || seg == "." || seg == "..")
    {
        return None;
    }
    Some(stripped.to_string())
}

/// Probes the sources in order and resolves every declared file under
/// the first reachable one.
///
/// The probe is a plain `GET` of the first file (update markers are
/// tiny); a `200` answer makes the source the winner. Unreachable or
/// non-200 sources are skipped with a [`FlowLog::Warning`] record.
/// Returns `None` when no source answers — or when `sources` or `files`
/// is empty (both are normalized: trailing `/` trimmed, empty entries
/// skipped).
pub fn resolve(
    sources: &[String],
    files: &[String],
    on_event: &mut dyn FnMut(FlowEvent),
) -> Option<ResolvedWatch> {
    let mut seen_files = HashSet::new();
    let mut normalized_files = Vec::with_capacity(files.len());
    for file in files {
        if let Some(clean) = normalize_update_file(file)
            && seen_files.insert(clean.clone())
        {
            normalized_files.push(clean);
        }
    }
    if normalized_files.is_empty() {
        return None;
    }

    let agent = agent();
    for source in sources {
        let base = source.trim().trim_end_matches('/');
        if base.is_empty() {
            continue;
        }
        if !is_valid_http_base(base) {
            skip(
                on_event,
                base,
                "probe skipped: unsupported or malformed source URL",
            );
            continue;
        }

        // The probe fetches the first file — update markers are tiny.
        let probe_url = format!("{base}/{}", normalized_files[0]);
        on_event(FlowEvent::Progress {
            phase: FlowPhase::Download,
            step: format!("Checking {}", host_of(base)),
            percent: None,
        });
        match agent.get(&probe_url).call() {
            // ureq hands back 2xx as `Ok`; the probe wins on 200.
            Ok(response) if response.status() == 200 => {
                on_event(FlowEvent::Progress {
                    phase: FlowPhase::Download,
                    step: format!("Using {base} …"),
                    percent: None,
                });
                return Some(ResolvedWatch {
                    source: base.to_string(),
                    files: normalized_files
                        .iter()
                        .map(|file| (file.clone(), format!("{base}/{file}")))
                        .collect(),
                });
            }
            Ok(response) => skip(
                on_event,
                base,
                &format!("probe answered {}", response.status()),
            ),
            Err(ureq::Error::Status(status, _)) => {
                skip(on_event, base, &format!("probe answered {status}"));
            }
            Err(err) => skip(on_event, base, &format!("probe failed: {err}")),
        }
    }
    None
}

/// Records one skipped source as a warning — a non-fatal degradation the
/// shell should surface (mirroring the install flow's policy warnings).
fn skip(on_event: &mut dyn FnMut(FlowEvent), base: &str, reason: &str) {
    on_event(FlowEvent::Log {
        record: FlowLog::Warning {
            code: "update-source-skipped".to_string(),
            detail: format!("{base}: {reason}"),
        },
    });
}

/// Fetches a small text file (e.g. a `latest` version marker) as a
/// trimmed string, refusing responses larger than 1 MiB.
pub fn fetch_text(url: &str) -> Result<String, ShunError> {
    let response = agent()
        .get(url)
        .call()
        .map_err(|e| ShunError::Config(format!("fetch {url}: {e}")))?;
    if response.status() != 200 {
        return Err(ShunError::Config(format!(
            "fetch {url}: unexpected status {}",
            response.status()
        )));
    }
    let mut bytes = Vec::new();
    response
        .into_reader()
        .take(MAX_FETCH_TEXT_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| ShunError::Config(format!("fetch {url}: {e}")))?;
    if bytes.len() as u64 > MAX_FETCH_TEXT_BYTES {
        return Err(ShunError::Config(format!(
            "fetch {url}: response exceeds {MAX_FETCH_TEXT_BYTES} bytes"
        )));
    }
    let text =
        String::from_utf8(bytes).map_err(|e| ShunError::Config(format!("fetch {url}: {e}")))?;
    Ok(text.trim().to_string())
}

/// The host of a base URL: whatever sits between `://` and the first
/// `/`, stripping any embedded `user:pass@` userinfo, `?query`, or
/// `#fragment` so credentials never leak into progress steps.
fn host_of(base: &str) -> &str {
    let rest = base.split_once("://").map(|(_, rest)| rest).unwrap_or(base);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    match authority.rsplit_once('@') {
        Some((_, host)) => host,
        None => authority,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_of_extracts_the_host_label() {
        assert_eq!(
            host_of("https://mirror.example.test/files"),
            "mirror.example.test"
        );
        assert_eq!(host_of("http://127.0.0.1:8080"), "127.0.0.1:8080");
        assert_eq!(host_of("127.0.0.1:8080"), "127.0.0.1:8080");
        assert_eq!(
            host_of("https://user:secret@mirror.example.test:8443/releases?token=1#top"),
            "mirror.example.test:8443"
        );
        assert_eq!(
            host_of("https://mirror.example.test?foo=bar"),
            "mirror.example.test"
        );
    }

    #[test]
    fn valid_http_base_requires_http_scheme_and_host() {
        assert!(is_valid_http_base("https://mirror.example.test/releases"));
        assert!(is_valid_http_base("http://127.0.0.1:8080"));
        assert!(!is_valid_http_base("mirror.example.test"));
        assert!(!is_valid_http_base("ftp://mirror.example.test"));
        assert!(!is_valid_http_base("file:///tmp/mirror"));
        assert!(!is_valid_http_base("https://"));
        assert!(!is_valid_http_base("https://mirror.example.test/a b"));
        assert!(!is_valid_http_base("https://mirror.example.test\n"));
    }

    #[test]
    fn normalize_update_file_accepts_relative_and_rejects_unsafe() {
        assert_eq!(normalize_update_file("latest"), Some("latest".into()));
        assert_eq!(
            normalize_update_file("  releases/app.exe  "),
            Some("releases/app.exe".into())
        );
        assert_eq!(
            normalize_update_file(r"channel\stable\app.exe"),
            Some("channel/stable/app.exe".into())
        );
        assert_eq!(normalize_update_file("latest/"), Some("latest".into()));

        for bad in [
            "",
            "   ",
            "/",
            "/latest/",
            r"\latest",
            "..",
            "../evil.exe",
            "a/../../evil.exe",
            "./latest",
            "latest?foo=1",
            "latest#frag",
            "bad name.exe",
            "bad\nname.exe",
        ] {
            assert_eq!(
                normalize_update_file(bad),
                None,
                "expected invalid file name {bad:?} to be rejected"
            );
        }
    }

    #[test]
    fn resolve_skips_malformed_sources_deduplicates_and_filters_unsafe_files() {
        fn serve_ok(body: &'static str) -> String {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            std::thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                let mut req = Vec::new();
                let mut buf = [0u8; 1024];
                loop {
                    let n = stream.read(&mut buf).unwrap();
                    if n == 0 {
                        break;
                    }
                    req.extend_from_slice(&buf[..n]);
                    if req.windows(4).any(|w| w == b"\r\n\r\n") {
                        break;
                    }
                }
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(header.as_bytes());
            });
            format!("http://127.0.0.1:{port}")
        }

        let live = serve_ok("0.6.35\n");
        let mut events = Vec::new();
        let watch = resolve(
            &[
                "".into(),
                "ftp://mirror.example.test".into(),
                "not-a-url".into(),
                format!("{live}/"),
            ],
            &[
                " ../evil.exe ".into(),
                "latest".into(),
                " latest ".into(),
                "releases/app.exe".into(),
                "bad?x=1".into(),
            ],
            &mut |e| events.push(e),
        )
        .expect("valid mirror should win");

        assert_eq!(watch.source, live);
        assert_eq!(watch.files.len(), 2);
        assert_eq!(watch.files["latest"], format!("{live}/latest"));
        assert_eq!(
            watch.files["releases/app.exe"],
            format!("{live}/releases/app.exe")
        );
        assert!(events.iter().any(|e| matches!(
            e,
            FlowEvent::Log {
                record: FlowLog::Warning { code, .. }
            } if code == "update-source-skipped"
        )));

        assert!(resolve(&[live], &["../only-bad".into(), "".into()], &mut |_| {}).is_none());
    }

    #[test]
    fn fetch_verified_rejects_existing_directory_destination() {
        let dir = tempfile::tempdir().unwrap();
        let err = fetch_verified(
            "http://127.0.0.1:1/app.exe",
            "72c28d6662f72028028c4d6d2794a595f3942eee51f7927a3052ded6c2f62cee",
            dir.path(),
        )
        .unwrap_err();
        assert!(matches!(err, ShunError::Config(msg) if msg.contains("directory")));
    }

    #[test]
    fn fetch_text_rejects_oversized_response() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let oversized_len = (MAX_FETCH_TEXT_BYTES as usize) + 1;
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut req = Vec::new();
            let mut buf = [0u8; 1024];
            loop {
                let n = stream.read(&mut buf).unwrap();
                if n == 0 {
                    break;
                }
                req.extend_from_slice(&buf[..n]);
                if req.windows(4).any(|w| w == b"\r\n\r\n") {
                    break;
                }
            }
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {oversized_len}\r\nConnection: close\r\n\r\n"
            );
            if stream.write_all(header.as_bytes()).is_err() {
                return;
            }
            let chunk = vec![b'x'; 64 * 1024];
            let mut sent = 0usize;
            while sent < oversized_len {
                let remain = oversized_len - sent;
                let slice = &chunk[..remain.min(chunk.len())];
                if stream.write_all(slice).is_err() {
                    break;
                }
                sent += slice.len();
            }
        });
        let err = fetch_text(&format!("http://127.0.0.1:{port}/latest")).unwrap_err();
        assert!(matches!(err, ShunError::Config(msg) if msg.contains("exceeds")));
    }
}
