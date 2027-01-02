//! MSIX packaging (Windows).
//!
//! Generates an `AppxManifest.xml` from the delivery configuration, stages
//! the payload beside it, and packs everything into a `.msix` via
//! `MakeAppx.exe` (Windows SDK — detected on the machine, with install
//! guidance when absent).
//!
//! Signing story: an `.msix` must be signed to install. The free paths are
//! (a) distributing through the Microsoft Store, which signs the package
//! for you, or (b) a self-signed certificate whose public half is trusted
//! on the target machines. A real code-signing certificate removes the
//! trust dance but costs money — all three work through `shun sign`.

use std::fs;
use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use crate::error::ShunError;
use crate::payload::entry_path_is_unsafe;

/// MSIX packaging inputs resolved from the delivery config.
#[derive(Debug, Clone)]
pub struct MsixInputs<'a> {
    /// Identity Name — no spaces.
    pub identity_name: &'a str,
    /// Identity Publisher — must match the signing cert subject.
    pub publisher: &'a str,
    /// Display name (Start menu / Settings).
    pub display_name: &'a str,
    /// Package description.
    pub description: &'a str,
    /// Package version.
    pub version: &'a str,
    /// Payload-relative entry executable declared in the manifest.
    pub executable: &'a Path,
    /// Logo bytes written to `assets/logo.png` (optional).
    pub logo_png: Option<&'a [u8]>,
    /// Plate color (`#RRGGBB`) the caller flattened under the logo, also
    /// declared as `BackgroundColor`. `None` keeps `transparent` — Windows
    /// then plates the logo with the default system blue on surfaces that
    /// ignore transparency for packaged desktop apps.
    pub logo_background: Option<&'a str>,
}

/// Locates the newest `MakeAppx.exe` from the Windows SDK installations.
pub fn find_makeappx() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        let kits_root = std::env::var("ProgramFiles(x86)")
            .ok()
            .map(|root| Path::new(&root).join("Windows Kits").join("10").join("bin"))?;
        let mut versions: Vec<(Vec<u32>, String, PathBuf)> = fs::read_dir(&kits_root)
            .ok()?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .filter_map(|p| {
                let name = p.file_name()?.to_str()?.to_string();
                let key: Option<Vec<u32>> = name.split('.').map(|s| s.parse().ok()).collect();
                key.map(|k| (k, name, p))
            })
            .collect();
        versions.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        for (_, _, version) in versions.iter().rev() {
            for arch in ["x64", "arm64", "x86"] {
                let candidate = version.join(arch).join("makeappx.exe");
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        None
    }
    #[cfg(not(windows))]
    {
        None
    }
}

fn copy_payload_dir(source: &Path, staging: &Path) -> Result<(), ShunError> {
    if !source.is_dir() {
        return Err(ShunError::Config(format!(
            "MSIX payload directory {} does not exist",
            source.display()
        )));
    }
    for entry in WalkDir::new(source).follow_links(false) {
        let entry = entry.map_err(|e| ShunError::Config(format!("payload walk failed: {e}")))?;
        if entry.path() == source {
            continue;
        }
        let relative = entry
            .path()
            .strip_prefix(source)
            .map_err(|e| ShunError::Config(format!("payload walk drift: {e}")))?;
        if entry.file_type().is_symlink() {
            return Err(ShunError::Config(format!(
                "MSIX payload contains unsupported symlink: {}",
                relative.display()
            )));
        }
        if entry_path_is_unsafe(relative) {
            return Err(ShunError::Config(format!(
                "MSIX payload path escapes staging directory: {}",
                relative.display()
            )));
        }
        if !entry.file_type().is_file() {
            continue;
        }
        // MSIX manifests use forward-slash executable paths; keep the
        // staged file layout identical.
        let normalized = relative.to_string_lossy().replace('\\', "/");
        let target = staging.join(&normalized);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(entry.path(), &target)?;
    }
    Ok(())
}

/// Validates and pads a version string into an MSIX four-part numeric
/// version (`Major.Minor.Build.Revision`, each part in `0..=65535`).
///
/// Any SemVer pre-release (`-...`) or build metadata (`+...`) suffix is
/// stripped before validating numeric segments; more than four segments or
/// non-numeric segments fail loudly instead of emitting an invalid manifest.
fn normalize_msix_version(raw: &str) -> Result<String, ShunError> {
    let core = raw.trim().split(['-', '+']).next().unwrap_or("");
    if core.is_empty() {
        return Err(ShunError::Config(
            "MSIX package version must not be empty".into(),
        ));
    }
    let parts: Vec<&str> = core.split('.').collect();
    if parts.len() > 4 {
        return Err(ShunError::Config(format!(
            "MSIX package version `{raw}` has more than 4 numeric segments"
        )));
    }
    let mut segments: Vec<String> = Vec::with_capacity(4);
    for part in parts {
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
            return Err(ShunError::Config(format!(
                "MSIX package version `{raw}` contains non-numeric segment `{part}`"
            )));
        }
        let value: u16 = part.parse().map_err(|_| {
            ShunError::Config(format!(
                "MSIX package version `{raw}` segment `{part}` exceeds 65535"
            ))
        })?;
        segments.push(value.to_string());
    }
    while segments.len() < 4 {
        segments.push("0".to_string());
    }
    Ok(segments.join("."))
}

fn validate_identity_name(name: &str) -> Result<(), ShunError> {
    let valid = !name.is_empty()
        && name.len() <= 50
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-'))
        && name.bytes().any(|b| b.is_ascii_alphanumeric())
        && !name.starts_with('.')
        && !name.ends_with('.')
        && !name.contains("..");
    if !valid {
        return Err(ShunError::Config(format!(
            "invalid MSIX identity name `{name}` (expected 1..=50 ASCII letters, digits, '.' or '-', alphanumeric, without leading/trailing or consecutive dots)"
        )));
    }
    Ok(())
}

/// Writes `AppxManifest.xml` and the logo asset into the staging directory.
pub fn write_manifest(staging: &Path, inputs: &MsixInputs<'_>) -> Result<(), ShunError> {
    validate_identity_name(inputs.identity_name)?;
    if inputs.publisher.trim().is_empty() {
        return Err(ShunError::Config("MSIX publisher must not be empty".into()));
    }
    if inputs.display_name.trim().is_empty() {
        return Err(ShunError::Config(
            "MSIX display name must not be empty".into(),
        ));
    }
    let exe_raw = inputs.executable.to_string_lossy();
    if inputs.executable.as_os_str().is_empty()
        || exe_raw.starts_with(['/', '\\'])
        || entry_path_is_unsafe(inputs.executable)
        || inputs.executable.is_absolute()
    {
        return Err(ShunError::Config(format!(
            "MSIX executable must be a safe payload-relative path, got {}",
            inputs.executable.display()
        )));
    }

    // MSIX Identity Version must be a four-part number (Major.Minor.Build.
    // Revision, 0..=65535 each).
    let msix_version = normalize_msix_version(inputs.version)?;
    let description = if inputs.description.is_empty() {
        format!("{} — delivered by shun", inputs.display_name)
    } else {
        inputs.description.to_string()
    };
    let background = inputs.logo_background.unwrap_or("transparent");
    let executable = xml_escape(&inputs.executable.to_string_lossy().replace('\\', "/"));
    let identity_name = xml_escape(inputs.identity_name);
    let publisher = xml_escape(inputs.publisher);
    let display = xml_escape(inputs.display_name);
    let description = xml_escape(&description);
    let background = xml_escape(background);
    let manifest = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
         xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10"
         xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities">
  <Identity Name="{identity_name}" Publisher="{publisher}" Version="{msix_version}" ProcessorArchitecture="x64" />
  <Properties>
    <DisplayName>{display}</DisplayName>
    <PublisherDisplayName>{publisher}</PublisherDisplayName>
    <Logo>assets/logo.png</Logo>
    <Description>{description}</Description>
  </Properties>
  <Resources>
    <Resource Language="en-us" />
  </Resources>
  <Dependencies>
    <TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.17763.0" MaxVersionTested="10.0.26100.0" />
  </Dependencies>
  <Capabilities>
    <rescap:Capability Name="runFullTrust" />
  </Capabilities>
  <Applications>
    <Application Id="App" Executable="{executable}" EntryPoint="Windows.FullTrustApplication">
      <uap:VisualElements DisplayName="{display}" Description="{description}" BackgroundColor="{background}" Square150x150Logo="assets/logo.png" Square44x44Logo="assets/logo.png" />
    </Application>
  </Applications>
</Package>
"#
    );

    let assets = staging.join("assets");
    fs::create_dir_all(&assets)?;
    if let Some(logo) = inputs.logo_png {
        fs::write(assets.join("logo.png"), logo)?;
    }
    fs::write(staging.join("AppxManifest.xml"), manifest)?;
    Ok(())
}

fn xml_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            // XML 1.0 forbids NUL and C0 control characters other than tab/LF/CR.
            c if (c as u32) < 0x20 && !matches!(c, '\t' | '\n' | '\r') => {}
            c => out.push(c),
        }
    }
    out
}

fn resolved_msix_path(out_msix: &Path) -> PathBuf {
    if out_msix
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("msix"))
    {
        out_msix.to_path_buf()
    } else {
        out_msix.with_extension("msix")
    }
}

/// Cleans up the temporary staging directory unless explicitly disarmed.
pub(crate) struct StagingDir {
    pub(crate) path: PathBuf,
    armed: bool,
}

impl StagingDir {
    fn create(parent: &Path, identity_name: &str) -> Result<Self, ShunError> {
        static NONCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let dir = if parent.as_os_str().is_empty() {
            Path::new(".")
        } else {
            parent
        };
        fs::create_dir_all(dir)?;
        let nonce = NONCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = dir.join(format!(
            ".{identity_name}.{}.{nonce}.msix-staging",
            std::process::id()
        ));
        fs::create_dir(&path)?;
        Ok(Self { path, armed: true })
    }
}

impl Drop for StagingDir {
    fn drop(&mut self) {
        if self.armed {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

/// Packs a staging directory into an `.msix` via `MakeAppx.exe`.
///
/// `makeappx` is located on the machine ([`find_makeappx`]); when absent
/// the error message carries install guidance.
pub fn pack(staging: &Path, out_msix: &Path) -> Result<(), ShunError> {
    let Some(makeappx) = find_makeappx() else {
        return Err(ShunError::Config(
            "MakeAppx.exe not found — install the Windows SDK (or the MSIX Packaging Tool) \
             to produce MSIX artifacts"
                .into(),
        ));
    };
    let out_msix = resolved_msix_path(out_msix);
    if let Some(parent) = out_msix.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    let status = std::process::Command::new(makeappx)
        .args(["pack", "/o", "/d"])
        .arg(staging)
        .arg("/p")
        .arg(&out_msix)
        .status()?;
    if !status.success() {
        return Err(ShunError::Config(format!(
            "makeappx failed (exit {status:?})"
        )));
    }
    Ok(())
}

/// Stages payload + manifest into a fresh temporary staging directory inside
/// `out_msix`'s parent directory, returning the guard so callers can pack
/// and automatically clean up on both success and failure.
pub(crate) fn stage_msix(
    payload_dir: &Path,
    out_msix: &Path,
    inputs: &MsixInputs<'_>,
) -> Result<(StagingDir, PathBuf), ShunError> {
    validate_identity_name(inputs.identity_name)?;
    let out_msix = resolved_msix_path(out_msix);
    let parent = out_msix
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let staging = StagingDir::create(parent, inputs.identity_name)?;
    copy_payload_dir(payload_dir, &staging.path)?;
    write_manifest(&staging.path, inputs)?;
    Ok((staging, out_msix))
}

/// One-shot MSIX artifact build: stage payload + manifest, pack, and remove
/// the temporary staging directory on exit.
pub fn build_msix(
    payload_dir: &Path,
    out_msix: &Path,
    inputs: &MsixInputs<'_>,
) -> Result<PathBuf, ShunError> {
    let (staging, out_msix) = stage_msix(payload_dir, out_msix, inputs)?;
    pack(&staging.path, &out_msix)?;
    Ok(out_msix)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_inputs<'a>() -> MsixInputs<'a> {
        MsixInputs {
            identity_name: "ShunDemo-Test",
            publisher: "CN=celestia-island",
            display_name: "ShunDemo & <friends>",
            description: r#"A "demo" <payload> & friends"#,
            version: "0.1.0",
            executable: Path::new(r"bin\shun-demo.exe"),
            logo_png: Some(&[0x89, b'P', b'N', b'G']),
            logo_background: Some("#0F172A"),
        }
    }

    #[test]
    fn normalize_msix_version_pads_and_strips_semver_suffixes() {
        assert_eq!(normalize_msix_version("1").unwrap(), "1.0.0.0");
        assert_eq!(normalize_msix_version("0.6.35").unwrap(), "0.6.35.0");
        assert_eq!(normalize_msix_version("1.2.3.4").unwrap(), "1.2.3.4");
        assert_eq!(
            normalize_msix_version("0.6.35-rc.1+build.42").unwrap(),
            "0.6.35.0"
        );
        assert_eq!(normalize_msix_version("001.002.003").unwrap(), "1.2.3.0");

        for bad in [
            "",
            "   ",
            "1.2.3.4.5",
            "1..2",
            "1.a.3",
            "65536.0.0",
            ".1.2",
            "1.2.",
            "-1.0.0",
        ] {
            assert!(
                normalize_msix_version(bad).is_err(),
                "expected version {bad:?} to fail"
            );
        }
    }

    #[test]
    fn validate_identity_name_accepts_msix_names_and_rejects_bad_ones() {
        assert!(validate_identity_name("ShunDemo-Test").is_ok());
        assert!(validate_identity_name("Contoso.App_1").is_err());
        assert!(validate_identity_name("Contoso.App-1").is_ok());
        assert!(validate_identity_name("").is_err());
        assert!(validate_identity_name("Has Space").is_err());
        assert!(validate_identity_name("../escape").is_err());
        assert!(validate_identity_name("..").is_err());
        assert!(validate_identity_name(".Hidden").is_err());
        assert!(validate_identity_name("a..b").is_err());
        assert!(validate_identity_name("---").is_err());
        assert!(validate_identity_name("a".repeat(51).as_str()).is_err());
    }

    #[test]
    fn write_manifest_escapes_all_fields_and_strips_illegal_xml_control_chars() {
        let staging = tempfile::tempdir().unwrap();
        let mut invalid = sample_inputs();
        invalid.identity_name = "A&B<1>";
        assert!(write_manifest(staging.path(), &invalid).is_err());
        assert_eq!(xml_escape("A&B<1>"), "A&amp;B&lt;1&gt;");
        assert_eq!(xml_escape("a\0b\x07c\t\n"), "abc\t\n");

        let mut valid_with_specials = sample_inputs();
        valid_with_specials.publisher = "O=Celestia & \"Partners\" <HQ>";
        valid_with_specials.description = "Desc\0 & \"quoted\" <tag>";
        valid_with_specials.executable = Path::new(r"bin\a&b.exe");
        write_manifest(staging.path(), &valid_with_specials).unwrap();
        let xml = fs::read_to_string(staging.path().join("AppxManifest.xml")).unwrap();
        assert!(xml.contains(r#"Publisher="O=Celestia &amp; &quot;Partners&quot; &lt;HQ&gt;""#));
        assert!(xml.contains(r#"Executable="bin/a&amp;b.exe""#));
        assert!(!xml.contains('\0'), "NUL bytes must never appear in XML");
    }

    #[test]
    fn write_manifest_rejects_escaping_or_absolute_executable() {
        let staging = tempfile::tempdir().unwrap();
        for bad_exe in [
            "",
            "../escape.exe",
            r"..\escape.exe",
            "/bin/app.exe",
            r"\\server\share\app.exe",
            r"C:\app.exe",
        ] {
            let mut inputs = sample_inputs();
            inputs.executable = Path::new(bad_exe);
            assert!(
                write_manifest(staging.path(), &inputs).is_err(),
                "expected executable {bad_exe:?} to fail"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn copy_payload_dir_rejects_symlinks_and_missing_source() {
        use std::os::unix::fs::symlink;

        let missing = tempfile::tempdir().unwrap();
        let staging = tempfile::tempdir().unwrap();
        assert!(copy_payload_dir(&missing.path().join("nope"), staging.path()).is_err());

        let src = tempfile::tempdir().unwrap();
        fs::write(src.path().join("real.txt"), b"ok").unwrap();
        symlink(src.path().join("real.txt"), src.path().join("link.txt")).unwrap();
        let err = copy_payload_dir(src.path(), staging.path()).unwrap_err();
        assert!(matches!(err, ShunError::Config(msg) if msg.contains("symlink")));
    }

    #[test]
    fn stage_msix_stages_payload_and_cleans_up_on_drop() {
        let src = tempfile::tempdir().unwrap();
        fs::create_dir_all(src.path().join("bin")).unwrap();
        fs::write(src.path().join("bin").join("shun-demo.exe"), b"MZ").unwrap();

        let out_dir = tempfile::tempdir().unwrap();
        let inputs = sample_inputs();
        let staging_path;
        {
            let (guard, out_msix) =
                stage_msix(src.path(), &out_dir.path().join("Demo.Package"), &inputs).unwrap();
            assert_eq!(out_msix, out_dir.path().join("Demo.msix"));
            staging_path = guard.path.clone();
            assert!(staging_path.join("AppxManifest.xml").is_file());
            assert!(staging_path.join("bin").join("shun-demo.exe").is_file());
            assert!(
                staging_path
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with(".ShunDemo-Test.")
            );
        }
        assert!(
            !staging_path.exists(),
            "temporary staging directory must be removed on drop"
        );

        // Invalid identity name fails before creating any staging directory.
        let mut bad_inputs = sample_inputs();
        bad_inputs.identity_name = "../escape";
        assert!(stage_msix(src.path(), &out_dir.path().join("Demo.msix"), &bad_inputs).is_err());
        assert_eq!(fs::read_dir(out_dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn resolved_msix_path_preserves_dots_and_adds_extension_once() {
        assert_eq!(
            resolved_msix_path(Path::new("dist/app.msix")),
            PathBuf::from("dist/app.msix")
        );
        assert_eq!(
            resolved_msix_path(Path::new("dist/app.MSIX")),
            PathBuf::from("dist/app.MSIX")
        );
        assert_eq!(
            resolved_msix_path(Path::new("dist/app")),
            PathBuf::from("dist/app.msix")
        );
        assert_eq!(
            resolved_msix_path(Path::new("dist/app.zip")),
            PathBuf::from("dist/app.msix")
        );
    }
}
