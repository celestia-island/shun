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

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::error::ShunError;
use crate::flow::{FlowEvent, FlowLog, FlowPhase};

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
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        out.write_all(&buffer[..read])?;
    }
    out.flush()?;

    Ok(hex_lower(&hasher.finalize()))
}

/// Lowercase hex spelling of a digest.
fn hex_lower(digest: &[u8]) -> String {
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        hex.push_str(&format!("{byte:02x}"));
    }
    hex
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
        let dir = destination.parent().unwrap_or_else(|| Path::new(""));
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
        // Close the handle before the rename (required on Windows). The path
        // was opened once with create_new and is never reopened by pathname,
        // so a directory attacker cannot swap in a symlink between opens.
        let _ = self.file.take();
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
        if self.armed {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// The module's shared agent: a short timeout on every request, so an
/// unreachable mirror costs seconds instead of hanging the pass. Callers
/// fetching the resolved URLs (version markers, artifacts) reuse it.
pub fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(10))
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
    let files: Vec<String> = files
        .iter()
        .map(|file| file.trim().to_string())
        .filter(|file| !file.is_empty())
        .collect();
    if files.is_empty() {
        return None;
    }

    let agent = agent();
    for source in sources {
        let base = source.trim().trim_end_matches('/');
        if base.is_empty() {
            continue;
        }

        // The probe fetches the first file — update markers are tiny.
        let probe_url = format!("{base}/{}", files[0]);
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
                    files: files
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
/// trimmed string.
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
    response
        .into_string()
        .map(|text| text.trim().to_string())
        .map_err(|e| ShunError::Config(format!("fetch {url}: {e}")))
}

/// The host of a base URL: whatever sits between `://` and the first
/// `/` (no url crate for one label).
fn host_of(base: &str) -> &str {
    let rest = base.split_once("://").map(|(_, rest)| rest).unwrap_or(base);
    rest.split('/').next().unwrap_or(rest)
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
    }
}
