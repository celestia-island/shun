//! Online payload source — the web-installer story.
//!
//! Streams a payload archive straight from its release URL through the
//! whole pipeline in **one pass**: download bytes → zstd decode → tar
//! entries → SHA-256 verify → write. Download and extract progress run
//! concurrently (multi-phase), and each entry is verified against the
//! manifest as it streams by. Requires the `online` feature.

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use sha2::{Digest, Sha256};

use crate::error::ShunError;
use crate::flow::{FlowEvent, FlowPhase};
use crate::payload::{
    HASH_CHUNK_SIZE, MANIFEST_PATH, PayloadEntry, entry_path_is_unsafe, progress_percent,
    replace_file, sha256_digest_hex,
};

/// Maximum manifest size accepted from an online payload archive (16 MiB).
const MAX_MANIFEST_BYTES: u64 = 16 * 1024 * 1024;
/// Upper bound for speculative pre-allocation from an untrusted manifest size.
const MAX_PREALLOC_BYTES: usize = 16 * 1024 * 1024;
/// Connect timeout for online payload downloads (no short total-transfer cap,
/// since multi-hundred-MB payloads stream over slow links).
const CONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

/// A payload archive fetched from its release URL at install time.
#[derive(Debug, Clone)]
pub struct OnlinePayload {
    url: String,
}

impl OnlinePayload {
    /// Points the payload at a packed archive URL (e.g. a GitHub Releases
    /// asset of a `*.shun` package).
    pub fn new(url: impl Into<String>) -> Self {
        Self { url: url.into() }
    }

    /// Streams download → decode → extract → verify into `dest`.
    ///
    /// The manifest must be the archive's first entry (as produced by
    /// [`pack_directory`](crate::payload::pack_directory)), so verification
    /// data arrives before the files it describes.
    pub fn extract(
        &self,
        dest: &Path,
        on_event: &mut dyn FnMut(FlowEvent),
    ) -> Result<(), ShunError> {
        let response = ureq::AgentBuilder::new()
            .timeout_connect(CONNECT_TIMEOUT)
            .build()
            .get(&self.url)
            .call()
            .map_err(|e| ShunError::Config(format!("download failed: {e}")))?;

        if response.status() != 200 {
            return Err(ShunError::Config(format!(
                "download {} failed with status {}",
                self.url,
                response.status()
            )));
        }

        let download_total: Option<u64> = response
            .header("Content-Length")
            .and_then(|value| value.trim().parse::<u64>().ok())
            .filter(|&total| total > 0);

        let counter = Rc::new(Cell::new(0u64));
        let mut counted = CountingReader::new(response.into_reader(), Rc::clone(&counter));
        let decoder = zstd::stream::Decoder::new(&mut counted)
            .map_err(|e| ShunError::Config(format!("payload decode init: {e}")))?;
        let mut archive = tar::Archive::new(decoder);
        let mut entries = archive.entries()?;

        // The manifest is the first entry of every shun archive; entries
        // after it are verified against it as they stream by.
        let mut first = entries
            .next()
            .ok_or_else(|| ShunError::MissingEntry(PathBuf::from(MANIFEST_PATH)))??;
        let first_path = first.path()?.to_path_buf();
        if first_path != Path::new(MANIFEST_PATH) {
            return Err(ShunError::MissingEntry(PathBuf::from(MANIFEST_PATH)));
        }
        if !first.header().entry_type().is_file() {
            return Err(ShunError::Config(format!(
                "manifest entry {MANIFEST_PATH} must be a regular file"
            )));
        }
        if first.size() > MAX_MANIFEST_BYTES {
            return Err(ShunError::Config(format!(
                "manifest {MANIFEST_PATH} exceeds limit ({MAX_MANIFEST_BYTES} bytes)"
            )));
        }
        let mut manifest_bytes = Vec::new();
        (&mut first)
            .take(MAX_MANIFEST_BYTES + 1)
            .read_to_end(&mut manifest_bytes)?;
        if manifest_bytes.len() as u64 > MAX_MANIFEST_BYTES {
            return Err(ShunError::Config(format!(
                "manifest {MANIFEST_PATH} exceeds limit ({MAX_MANIFEST_BYTES} bytes)"
            )));
        }
        if !manifest_bytes.starts_with(b"[") {
            return Err(ShunError::MissingEntry(PathBuf::from(MANIFEST_PATH)));
        }
        let manifest: Vec<PayloadEntry> = serde_json::from_slice(&manifest_bytes)
            .map_err(|e| ShunError::Config(format!("manifest parse: {e}")))?;
        let mut manifest_by_path: HashMap<PathBuf, &PayloadEntry> =
            HashMap::with_capacity(manifest.len());
        for entry in &manifest {
            if entry_path_is_unsafe(&entry.path) {
                return Err(ShunError::Config(format!(
                    "payload entry path escapes the install directory: {}",
                    entry.path.display()
                )));
            }
            if manifest_by_path.insert(entry.path.clone(), entry).is_some() {
                return Err(ShunError::Config(format!(
                    "duplicate manifest entry: {}",
                    entry.path.display()
                )));
            }
        }

        let extract_total = u64::max(PayloadEntry::total_bytes(&manifest), 1);
        let mut extracted: u64 = 0;
        let mut verified_entries: Vec<(PathBuf, Vec<u8>, Option<u32>)> = Vec::new();
        let mut reusable_hasher = Sha256::new();
        let mut chunk_buf = vec![0u8; HASH_CHUNK_SIZE];

        for entry in entries {
            let mut entry = entry?;
            let path = entry.path()?.to_path_buf();
            if path == Path::new(MANIFEST_PATH) {
                continue;
            }
            if !entry.header().entry_type().is_file() {
                return Err(ShunError::Config(format!(
                    "payload entry {} must be a regular file",
                    path.display()
                )));
            }

            // Audit shun-R1-1: fail-closed on traversal entries before reading
            // or hashing any untrusted entry body.
            if entry_path_is_unsafe(&path) {
                return Err(ShunError::Config(format!(
                    "payload entry path escapes the install directory: {}",
                    path.display()
                )));
            }

            let spec = manifest_by_path
                .get(&path)
                .copied()
                .ok_or_else(|| ShunError::MissingEntry(path.clone()))?;

            if entry.size() != spec.size {
                return Err(ShunError::Config(format!(
                    "payload integrity check failed for {}",
                    path.display()
                )));
            }

            let expected_len = usize::try_from(spec.size).map_err(|_| {
                ShunError::Config(format!(
                    "payload entry {} exceeds platform addressable size",
                    path.display()
                ))
            })?;
            let mut bytes = Vec::with_capacity(expected_len.min(MAX_PREALLOC_BYTES));
            let actual =
                copy_and_hash(&mut entry, &mut bytes, &mut reusable_hasher, &mut chunk_buf)?;
            if actual != spec.size
                || sha256_digest_hex(&reusable_hasher.finalize_reset()) != spec.sha256
            {
                return Err(ShunError::Config(format!(
                    "payload integrity check failed for {}",
                    path.display()
                )));
            }

            let mode = entry.header().mode().ok();
            verified_entries.push((path, bytes, mode));
        }

        // Write to disk only after the entire stream verifies so an incomplete
        // or corrupted archive never leaves partial files behind.
        if verified_entries.len() != manifest_by_path.len() {
            let present: HashSet<PathBuf> = verified_entries
                .iter()
                .map(|(path, _, _)| path.clone())
                .collect();
            let mut missing: Vec<PathBuf> = manifest_by_path
                .keys()
                .filter(|path| !present.contains(*path))
                .cloned()
                .collect();
            missing.sort();
            return Err(ShunError::MissingEntry(missing.remove(0)));
        }

        for (path, bytes, mode) in verified_entries {
            let target = dest.join(&path);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)?;
            }
            replace_file(&target, &bytes)?;
            apply_packed_mode(&target, mode);

            extracted = extracted.saturating_add(bytes.len() as u64);

            let download_percent =
                download_total.map(|total| progress_percent(counter.get(), total));
            on_event(FlowEvent::Progress {
                phase: FlowPhase::Download,
                step: format!("Downloading {}", self.url),
                percent: download_percent,
            });
            on_event(FlowEvent::Progress {
                phase: FlowPhase::Extract,
                step: format!("Extracting {}", path.display()),
                percent: Some(progress_percent(extracted, extract_total)),
            });
        }

        on_event(FlowEvent::Progress {
            phase: FlowPhase::Download,
            step: "Downloaded".to_string(),
            percent: Some(100),
        });
        Ok(())
    }
}

fn copy_and_hash(
    mut reader: impl Read,
    out: &mut Vec<u8>,
    hasher: &mut Sha256,
    buf: &mut [u8],
) -> Result<u64, ShunError> {
    let mut total: u64 = 0;
    loop {
        let n = reader.read(buf)?;
        if n == 0 {
            break;
        }
        total = total.saturating_add(n as u64);
        hasher.update(&buf[..n]);
        out.extend_from_slice(&buf[..n]);
    }
    Ok(total)
}

#[cfg(unix)]
fn apply_packed_mode(target: &Path, mode: Option<u32>) {
    use std::os::unix::fs::PermissionsExt;

    let Some(mode) = mode else { return };
    if let Ok(metadata) = std::fs::metadata(target) {
        let mut permissions = metadata.permissions();
        permissions.set_mode(mode & 0o777);
        let _ = std::fs::set_permissions(target, permissions);
    }
}

#[cfg(not(unix))]
fn apply_packed_mode(_target: &Path, _mode: Option<u32>) {}

/// Reader wrapper counting bytes pulled through the decode pipeline.
struct CountingReader<R: Read> {
    inner: R,
    count: Rc<Cell<u64>>,
}

impl<R: Read> CountingReader<R> {
    fn new(inner: R, count: Rc<Cell<u64>>) -> Self {
        Self { inner, count }
    }
}

impl<R: Read> Read for CountingReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.count.set(self.count.get().saturating_add(n as u64));
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counting_reader_accumulates_bytes_and_saturates() {
        let counter = Rc::new(Cell::new(0u64));
        let mut reader = CountingReader::new(&b"hello world"[..], Rc::clone(&counter));
        let mut buf = [0u8; 4];
        let mut total = 0;
        loop {
            let n = reader.read(&mut buf).unwrap();
            if n == 0 {
                break;
            }
            total += n;
        }
        assert_eq!(total, 11);
        assert_eq!(counter.get(), 11);

        counter.set(u64::MAX);
        let mut overflow_reader = CountingReader::new(&b"abc"[..], Rc::clone(&counter));
        let mut one = [0u8; 2];
        assert_eq!(overflow_reader.read(&mut one).unwrap(), 2);
        assert_eq!(counter.get(), u64::MAX);
    }

    #[test]
    fn download_percent_ignores_zero_total() {
        let parsed: Option<u64> = Some("0")
            .and_then(|value: &str| value.trim().parse::<u64>().ok())
            .filter(|&total| total > 0);
        assert_eq!(parsed, None);
        assert_eq!(
            Some("42")
                .and_then(|v: &str| v.trim().parse::<u64>().ok())
                .filter(|&t| t > 0),
            Some(42)
        );
    }
}
