//! Digest sidecar files — `<artifact>.sha256` beside a build artifact.
//!
//! `shun build` writes one next to every artifact it publishes, AFTER
//! code signing has changed the artifact's bytes (a signature always
//! does — that is the point of hashing last), so a release feed can
//! publish `installer.exe` + `installer.exe.sha256` and a downloader
//! ([`crate::update::fetch_verified`]) can check what it got.
//!
//! The format is the `sha256sum` one, spelled by the release workflow
//! (`.github/workflows/release.yml`):
//!
//! ```text
//! <lowercase-hex>  <file name>\n
//! ```
//!
//! — lowercase hex, exactly TWO spaces, the file name with no
//! directory, one trailing `\n`. Both helpers here are pure so the
//! format is pinned by tests on any host: the Windows-only installer
//! lane cannot be built on Linux CI, but its sidecar spelling can.

use std::path::Path;

use sha2::{Digest, Sha256};

/// The sidecar path for an artifact: `installer.exe` →
/// `installer.exe.sha256` (appended to the WHOLE name, extension kept —
/// a `.shun` package gets `<product>.shun.sha256`).
pub fn sidecar_path(artifact: &Path) -> std::path::PathBuf {
    let name = artifact
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    artifact.with_file_name(format!("{name}.sha256"))
}

/// The sidecar BODY for an artifact whose bytes hashed to `digest`.
///
/// `digest` is a digest already computed elsewhere (by the streaming
/// [`file_sha256_hex`] or by a caller's own hasher); the file name is
/// the artifact's — never a path, so the sidecar is relocatable and
/// `sha256sum -c` works in the download directory.
pub fn sidecar_body(digest: &str, artifact: &Path) -> String {
    let name = artifact
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    format!("{digest}  {name}\n")
}

/// Streams `path` through SHA-256 in fixed-size chunks, returning the
/// lowercase hex digest — the same spelling [`sidecar_body`] expects.
/// Constant memory: an installer is hashed, never loaded.
pub fn file_sha256_hex(path: &Path) -> Result<String, std::io::Error> {
    use std::io::Read;

    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; crate::payload::HASH_CHUNK_SIZE];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(crate::payload::sha256_digest_hex(&hasher.finalize()))
}

/// Writes `<artifact>.sha256` for an already-built artifact, hashing it
/// as it sits on disk NOW (call this after signing). Returns the sidecar
/// path written.
pub fn write_sidecar(artifact: &Path) -> Result<std::path::PathBuf, std::io::Error> {
    let digest = file_sha256_hex(artifact)?;
    let sidecar = sidecar_path(artifact);
    std::fs::write(&sidecar, sidecar_body(&digest, artifact))?;
    Ok(sidecar)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// sha256 of `b"shun sidecar fixture\n"`, computed independently
    /// with `sha256sum` on the same literal.
    const FIXTURE_SHA256: &str = "72c28d6662f72028028c4d6d2794a595f3942eee51f7927a3052ded6c2f62cee";

    #[test]
    fn sidecar_path_appends_to_the_whole_name() {
        assert_eq!(
            sidecar_path(Path::new("dist/shun-demo-0.1.0-x64-setup.exe")),
            Path::new("dist/shun-demo-0.1.0-x64-setup.exe.sha256")
        );
        // The extension stays — a package sidecar is not `x.sha256`.
        assert_eq!(
            sidecar_path(Path::new("out/shun-demo.shun")),
            Path::new("out/shun-demo.shun.sha256")
        );
        assert_eq!(
            sidecar_path(Path::new("installer.exe")),
            Path::new("installer.exe.sha256")
        );
    }

    #[test]
    fn sidecar_body_is_the_sha256sum_spelling() {
        let body = sidecar_body(FIXTURE_SHA256, Path::new("dist/app-setup.exe"));
        assert_eq!(
            body,
            "72c28d6662f72028028c4d6d2794a595f3942eee51f7927a3052ded6c2f62cee  app-setup.exe\n"
        );
        // Exactly two spaces, no directory, one trailing newline.
        let (digest, rest) = body.split_at(64);
        assert!(
            digest
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        );
        assert_eq!(rest, "  app-setup.exe\n");
        assert_eq!(body.lines().count(), 1);
    }

    #[test]
    fn file_sha256_matches_an_independent_implementation() {
        let dir = tempfile::tempdir().unwrap();
        let artifact = dir.path().join("built.exe");
        std::fs::write(&artifact, b"shun sidecar fixture\n").unwrap();
        assert_eq!(file_sha256_hex(&artifact).unwrap(), FIXTURE_SHA256);
    }

    #[test]
    fn write_sidecar_round_trips_through_its_own_format() {
        let dir = tempfile::tempdir().unwrap();
        let artifact = dir.path().join("built.exe");
        std::fs::write(&artifact, b"shun sidecar fixture\n").unwrap();

        let sidecar = write_sidecar(&artifact).unwrap();
        assert_eq!(sidecar, artifact.with_file_name("built.exe.sha256"));
        let body = std::fs::read_to_string(&sidecar).unwrap();
        assert_eq!(body, sidecar_body(FIXTURE_SHA256, &artifact));
        // The recorded digest is the artifact's one — no path in the
        // body, so `sha256sum -c` works from the download directory.
        assert_eq!(
            body,
            "72c28d6662f72028028c4d6d2794a595f3942eee51f7927a3052ded6c2f62cee  built.exe\n"
        );
        assert!(body.ends_with('\n'));
        assert_eq!(body.lines().count(), 1);
    }

    #[test]
    fn hashing_follows_the_bytes_not_the_name() {
        // The sidecar never describes an earlier artifact: hashing an
        // overwritten file yields the NEW digest.
        let dir = tempfile::tempdir().unwrap();
        let artifact = dir.path().join("built.exe");
        std::fs::write(&artifact, b"shun sidecar fixture\n").unwrap();
        let before = file_sha256_hex(&artifact).unwrap();
        std::fs::write(&artifact, b"shun sidecar fixture\nsigned").unwrap();
        let after = file_sha256_hex(&artifact).unwrap();
        assert_ne!(before, after);
    }

    #[test]
    fn sidecar_path_handles_bare_and_multi_dot_names() {
        assert_eq!(
            sidecar_path(Path::new("installer")),
            std::path::PathBuf::from("installer.sha256")
        );
        assert_eq!(
            sidecar_path(Path::new("dist/app-1.2.3.tar.gz")),
            std::path::PathBuf::from("dist/app-1.2.3.tar.gz.sha256")
        );
    }
}
