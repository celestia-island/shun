//! Optional payload attachments — named companion resources (asset packs)
//! declared in the delivery manifest and fetchable at install time.
//!
//! The manifest (`[[package.metadata.shun.attachments]]`) declares each
//! attachment with a dest prefix and an online archive URL. Full builds
//! pack the attachment into the installer payload, where its entries
//! already sit under the dest prefix — nothing to download. Lite builds
//! embed only the declaration, and the runtime shell offers
//! [`download`] as the way to fetch the resource instead, streamed
//! through the same download → decode → verify pipeline as online
//! installers. Requires the `online` feature.

use std::path::Path;

use crate::ShunError;
use crate::config::{AttachmentConfig, ShunConfig};
use crate::flow::FlowEvent;
use crate::payload::{ArchivePayload, entry_path_is_unsafe, path_anchors_outside};
#[cfg(feature = "online")]
use crate::payload_online::OnlinePayload;

/// One manifest-declared attachment resolved against the embedded payload.
pub struct ResolvedAttachment {
    /// The manifest declaration.
    pub config: AttachmentConfig,

    /// True when the embedded payload already carries the dest subtree
    /// (full build) — nothing to download.
    pub included: bool,
}

/// Resolves every declared attachment against the embedded payload.
pub fn resolve(config: &ShunConfig, payload: &ArchivePayload) -> Vec<ResolvedAttachment> {
    config
        .attachments
        .iter()
        .map(|config| ResolvedAttachment {
            included: payload.has_prefix(&config.dest),
            config: config.clone(),
        })
        .collect()
}

/// Validates and resolves `<install_dir>/<dest>` for an attachment,
/// refusing absolute paths, Windows drive/UNC prefixes, NUL bytes, or
/// `..` traversal components that would escape `install_dir`.
pub(crate) fn attachment_dest_dir(
    install_dir: &Path,
    dest: &Path,
) -> Result<std::path::PathBuf, ShunError> {
    if dest.as_os_str().is_empty()
        || entry_path_is_unsafe(dest)
        || path_anchors_outside(dest)
        || dest.as_os_str().to_string_lossy().contains('\0')
    {
        return Err(ShunError::Config(format!(
            "attachment destination escapes install directory: {}",
            dest.display()
        )));
    }
    Ok(install_dir.join(dest))
}

/// Streams the attachment's online archive into `<install_dir>/<dest>`.
/// The archive's payload root IS the dest content — pack the attachment
/// directory directly (`shun pack models/ models.shun`), no staging
/// prefix needed — and every entry is verified against the archive's own
/// manifest, so extraction lands the files exactly where full builds
/// place them.
#[cfg(feature = "online")]
pub fn download(
    attachment: &AttachmentConfig,
    install_dir: &Path,
    on_event: &mut dyn FnMut(FlowEvent),
) -> Result<(), ShunError> {
    let dest = attachment_dest_dir(install_dir, &attachment.dest)?;
    OnlinePayload::new(attachment.online.url.clone()).extract(&dest, on_event)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::config::AttachmentOnlineConfig;

    fn attachment(dest: &str) -> AttachmentConfig {
        AttachmentConfig {
            key: "voices".into(),
            title: "Voice pack".into(),
            dest: PathBuf::from(dest),
            size: Some(1024),
            online: AttachmentOnlineConfig {
                url: "http://127.0.0.1:1/voices.shun".into(),
            },
        }
    }

    #[test]
    fn attachment_dest_accepts_nested_relative_subtrees() {
        let root = Path::new("/opt/app");
        assert_eq!(
            attachment_dest_dir(root, Path::new("models")).unwrap(),
            root.join("models")
        );
        assert_eq!(
            attachment_dest_dir(root, Path::new("assets/voices")).unwrap(),
            root.join("assets/voices")
        );
    }

    #[test]
    fn attachment_dest_rejects_escaping_or_empty_paths() {
        let root = Path::new("/opt/app");
        for bad in [
            "",
            "/",
            "/etc/shun",
            "..",
            "../escape",
            "models/../../escape",
            r"..\escape",
            r"C:\temp\models",
            r"\\server\share\models",
            "bad\0dest",
        ] {
            let err = attachment_dest_dir(root, Path::new(bad)).unwrap_err();
            assert!(
                matches!(err, ShunError::Config(_)),
                "expected Config error for {bad:?}, got {err:?}"
            );
        }
    }

    #[test]
    fn download_refuses_traversal_before_network_access() {
        let dir = tempfile::tempdir().unwrap();
        let bad = attachment("../outside");
        let err = download(&bad, dir.path(), &mut |_| {}).unwrap_err();
        assert!(matches!(err, ShunError::Config(msg) if msg.contains("escapes")));
    }

    #[test]
    fn resolve_marks_included_only_when_payload_carries_dest_prefix() {
        let src = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(src.path().join("models")).unwrap();
        std::fs::write(src.path().join("models").join("v1.bin"), b"weights").unwrap();
        let archive = crate::payload::pack_directory(src.path()).unwrap();
        let payload = ArchivePayload::from_bytes(&archive).unwrap();

        let manifest_dir = tempfile::tempdir().unwrap();
        let manifest = manifest_dir.path().join("Cargo.toml");
        std::fs::write(
            &manifest,
            r#"
[package]
name = "attach-demo"
version = "0.1.0"

[package.metadata.shun]
product = "AttachDemo"
payload = "payload"

[[package.metadata.shun.attachments]]
key = "models"
title = "Model pack"
dest = "models"
[package.metadata.shun.attachments.online]
url = "http://127.0.0.1:1/models.shun"

[[package.metadata.shun.attachments]]
key = "voices"
title = "Voice pack"
dest = "voices"
[package.metadata.shun.attachments.online]
url = "http://127.0.0.1:1/voices.shun"
"#,
        )
        .unwrap();
        let cfg = ShunConfig::from_cargo_manifest(&manifest).unwrap();
        let resolved = resolve(&cfg, &payload);
        assert_eq!(resolved.len(), 2);
        let models = resolved.iter().find(|r| r.config.key == "models").unwrap();
        let voices = resolved.iter().find(|r| r.config.key == "voices").unwrap();
        assert!(models.included);
        assert!(!voices.included);
    }
}
