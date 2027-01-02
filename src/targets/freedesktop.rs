//! Linux registration — one primitive: a per-user `.desktop` launcher
//! under `$XDG_DATA_HOME/applications` (falling back to
//! `~/.local/share/applications`), the freedesktop counterpart of
//! shun's HKCU model on Windows.
//!
//! The writer here is plain data plumbing, so it compiles (and is
//! unit-tested) on every platform; the process-spawning half —
//! `update-desktop-database`, the exec-bit restore — only runs on Linux.
//!
//! Two honest platform limits are baked into the design: there is no
//! cross-desktop taskbar/dock pinning API (`StartupWMClass` is what makes
//! *user-initiated* pinning group under the right icon), and GNOME
//! Software / KDE Discover never list non-package apps — which is why the
//! entry always carries an `Uninstall` Desktop Action.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::error::ShunError;
use crate::payload::replace_file;
use crate::targets::install::{InstallContext, Registration, UNINSTALLER_NAME, VerbTarget};

/// Renders the `.desktop` document for an install context: launcher
/// entry (with `StartupWMClass` keyed to the entry executable), an
/// `Uninstall` desktop action, plus one action per context-menu verb.
/// Returns an empty string when the context declares no entry point —
/// there is nothing to launch.
pub fn render_desktop_entry(ctx: &InstallContext) -> String {
    let Some(main_exe) = &ctx.main_exe else {
        return String::new();
    };
    let exe = ctx.install_dir.join(main_exe);
    let wm_class = main_exe
        .file_stem()
        .map(|s| sanitize_desktop_value(&s.to_string_lossy()))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| sanitize_desktop_value(&main_exe.to_string_lossy()));

    // The Actions= list references the group ids below it; ids are known
    // and deduplicated before the groups render.
    let mut seen_ids = HashSet::new();
    let mut verb_actions: Vec<(String, &crate::targets::install::VerbSpec)> = Vec::new();
    for verb in &ctx.verbs {
        let base_id = action_id(&verb.key);
        let mut id = base_id.clone();
        if id == "Uninstall" {
            id = "Uninstall-action".to_string();
        }
        let mut suffix = 2usize;
        while !seen_ids.insert(id.clone()) {
            id = format!("{base_id}-{suffix}");
            suffix += 1;
        }
        verb_actions.push((id, verb));
    }
    seen_ids.insert("Uninstall".to_string());

    let mut action_list: Vec<String> = verb_actions.iter().map(|(id, _)| id.clone()).collect();
    action_list.push("Uninstall".to_string());

    let mut doc = String::from("[Desktop Entry]\n");
    doc.push_str("Type=Application\n");
    doc.push_str(&format!("Name={}\n", sanitize_desktop_value(&ctx.product)));
    if let Some(publisher) = &ctx.publisher
        && !publisher.trim().is_empty()
    {
        doc.push_str(&format!("Comment={}\n", sanitize_desktop_value(publisher)));
    }
    doc.push_str(&format!(
        "Exec=\"{}\"\n",
        sanitize_desktop_value(&exe.display().to_string())
    ));
    if let Some(icon) = &ctx.icon {
        doc.push_str(&format!(
            "Icon={}\n",
            sanitize_desktop_value(&ctx.install_dir.join(icon).display().to_string())
        ));
    }
    doc.push_str("Terminal=false\n");
    doc.push_str("Categories=Utility;\n");
    doc.push_str(&format!("StartupWMClass={wm_class}\n"));
    doc.push_str(&format!("Actions={};\n", action_list.join(";")));

    for (id, verb) in verb_actions {
        doc.push_str(&format!("\n[Desktop Action {id}]\n"));
        doc.push_str(&format!("Name={}\n", sanitize_desktop_value(&verb.display)));
        doc.push_str(&format!(
            "Exec={}\n",
            desktop_action_exec(ctx, main_exe, &verb.target)
        ));
    }
    doc.push_str(&format!(
        "\n[Desktop Action Uninstall]\nName=Uninstall {}\nExec=\"{}\" --uninstall\n",
        sanitize_desktop_value(&ctx.product),
        sanitize_desktop_value(&ctx.install_dir.join(UNINSTALLER_NAME).display().to_string())
    ));
    doc
}

/// Strips CR/LF, NUL, and other C0 control characters so untrusted metadata
/// cannot inject extra keys or forged `[Desktop Action ...]` groups into
/// the generated `.desktop` INI file.
fn sanitize_desktop_value(raw: &str) -> String {
    raw.chars()
        .map(|c| {
            if c == '\r' || c == '\n' || ((c as u32) < 0x20 && c != '\t') {
                ' '
            } else {
                c
            }
        })
        .collect()
}

/// Quotes a single path argument according to the Freedesktop Desktop Entry
/// Specification `Exec` key rules (inside double quotes, `"`, `\``, `$`,
/// and `%` must be escaped; control chars are disallowed).
fn desktop_exec_quote(path: &Path) -> String {
    let raw = path.display().to_string();
    let mut out = String::with_capacity(raw.len() + 2);
    out.push('"');
    for ch in raw.chars() {
        match ch {
            '"' | '`' | '$' | '\\' => {
                out.push('\\');
                out.push(ch);
            }
            '%' => out.push_str("%%"),
            '\r' | '\n' => out.push(' '),
            c if (c as u32) < 0x20 => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The command line a desktop action runs: the same verb mapping the
/// Windows backend registers, in freedesktop quoting.
fn desktop_action_exec(ctx: &InstallContext, main_exe: &Path, target: &VerbTarget) -> String {
    match target {
        VerbTarget::DataFolder => format!("xdg-open {}", desktop_exec_quote(&ctx.install_dir)),
        VerbTarget::Uninstall => format!(
            "{} --uninstall",
            desktop_exec_quote(&ctx.install_dir.join(UNINSTALLER_NAME))
        ),
        VerbTarget::App { arguments } => {
            let exe = desktop_exec_quote(&ctx.install_dir.join(main_exe));
            let arguments = sanitize_desktop_value(arguments.trim());
            if arguments.is_empty() {
                exe
            } else {
                format!("{exe} {arguments}")
            }
        }
    }
}

/// Desktop-action ids tolerate `[A-Za-z0-9-]`; anything else collapses to
/// separators, and the id is capitalized (the `Uninstall` convention).
fn action_id(key: &str) -> String {
    let mapped: String = key
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let joined: Vec<&str> = mapped.split('-').filter(|s| !s.is_empty()).collect();
    if joined.is_empty() {
        return "Action".into();
    }
    let id = joined.join("-");
    let mut chars = id.chars();
    let head = chars.next().unwrap().to_ascii_uppercase();
    format!("{head}{}", chars.as_str())
}

fn applications_dir_from(xdg_data_home: Option<&str>, home: Option<&str>) -> PathBuf {
    if let Some(xdg) = xdg_data_home.map(str::trim).filter(|s| !s.is_empty()) {
        return PathBuf::from(xdg).join("applications");
    }
    if let Some(home) = home.map(str::trim).filter(|s| !s.is_empty()) {
        return PathBuf::from(home).join(".local/share/applications");
    }
    PathBuf::from(".local/share/applications")
}

/// `~/.local/share/applications`, honoring non-empty `$XDG_DATA_HOME`
/// (per the XDG Base Directory Specification, empty values fall back to
/// `$HOME/.local/share`).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn applications_dir() -> PathBuf {
    let xdg = std::env::var("XDG_DATA_HOME").ok();
    let home = std::env::var("HOME").ok();
    applications_dir_from(xdg.as_deref(), home.as_deref())
}

/// Linux registration backend: per-user `.desktop` launcher + desktop
/// actions, exec-bit restore for the entry point (the payload archive
/// carries 0644 for everything), and a MIME-database refresh.
#[derive(Debug, Clone, Copy, Default)]
pub struct LinuxRegistration;

/// Formats an `x-scheme-handler/<scheme>` MIME type when `scheme` follows
/// RFC 3986 scheme syntax (`ALPHA *( ALPHA / DIGIT / "+" / "-" / "." )`),
/// returning `None` for empty, flag-like, or injection strings.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn deep_link_mime_type(scheme: &str) -> Option<String> {
    let s = scheme.trim();
    let bytes = s.as_bytes();
    let valid = !bytes.is_empty()
        && bytes[0].is_ascii_alphabetic()
        && bytes
            .iter()
            .all(|&b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'));
    valid.then(|| format!("x-scheme-handler/{s}"))
}

#[cfg(target_os = "linux")]
impl LinuxRegistration {
    fn register_in(&self, ctx: &InstallContext, applications_dir: &Path) -> Result<(), ShunError> {
        use std::os::unix::fs::PermissionsExt;

        // Machine-wide scope is a Windows surface; the freedesktop/macOS
        // backends stay per-user.
        if ctx.scope == crate::targets::install::InstallScope::Machine {
            return Err(ShunError::Unsupported(
                "machine install scope (windows only)",
            ));
        }

        let Some(main_exe) = &ctx.main_exe else {
            return Ok(());
        };

        // Self-copy the uninstaller beside the payload (same contract as
        // the Windows backend), using safe sibling replacement so upgrades
        // over an active uninstaller never truncate in place.
        let uninstaller = ctx.install_dir.join(UNINSTALLER_NAME);
        if let Ok(current) = std::env::current_exe()
            && current != uninstaller
        {
            std::fs::create_dir_all(&ctx.install_dir)?;
            let bytes = std::fs::read(current)?;
            replace_file(&uninstaller, &bytes)?;
        }

        // The archive stores 0644 for every entry; the entry point (and
        // the uninstaller) need their exec bits back.
        std::fs::set_permissions(
            ctx.install_dir.join(main_exe),
            std::fs::Permissions::from_mode(0o755),
        )?;
        if uninstaller.exists() {
            std::fs::set_permissions(&uninstaller, std::fs::Permissions::from_mode(0o755))?;
        }

        std::fs::create_dir_all(applications_dir)?;
        let stem = crate::targets::install::shortcut_stem(&ctx.product);
        let desktop_file = format!("{stem}.desktop");
        std::fs::write(
            applications_dir.join(&desktop_file),
            render_desktop_entry(ctx),
        )?;

        // MIME-database refresh, plus claiming the configured deep-link
        // schemes as this launcher's defaults (writes mimeapps.list) —
        // both best-effort; DEs re-scan lazily when the tools are absent.
        let _ = std::process::Command::new("update-desktop-database")
            .arg(applications_dir)
            .status();
        for mime in ctx.deep_links.iter().filter_map(|s| deep_link_mime_type(s)) {
            let _ = std::process::Command::new("xdg-mime")
                .args(["default", &desktop_file, &mime])
                .status();
        }
        Ok(())
    }

    fn unregister_in(
        &self,
        ctx: &InstallContext,
        applications_dir: &Path,
    ) -> Result<(), ShunError> {
        let stem = crate::targets::install::shortcut_stem(&ctx.product);
        let _ = std::fs::remove_file(applications_dir.join(format!("{stem}.desktop")));
        let _ = std::process::Command::new("update-desktop-database")
            .arg(applications_dir)
            .status();
        Ok(())
    }
}

#[cfg(target_os = "linux")]
impl Registration for LinuxRegistration {
    fn register(&self, ctx: &InstallContext) -> Result<(), ShunError> {
        self.register_in(ctx, &applications_dir())
    }

    fn unregister(&self, ctx: &InstallContext) -> Result<(), ShunError> {
        self.unregister_in(ctx, &applications_dir())
    }
}

#[cfg(not(target_os = "linux"))]
impl Registration for LinuxRegistration {
    fn register(&self, _ctx: &InstallContext) -> Result<(), ShunError> {
        Err(ShunError::Unsupported(
            "linux registration backend (compile on linux)",
        ))
    }

    fn unregister(&self, _ctx: &InstallContext) -> Result<(), ShunError> {
        Err(ShunError::Unsupported(
            "linux registration backend (compile on linux)",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::targets::install::{InstallScope, VerbSpec};

    fn ctx() -> InstallContext {
        InstallContext {
            product: "ShunDemo Test".into(),
            version: "0.0.1".into(),
            publisher: Some("celestia-island".into()),
            install_dir: PathBuf::from("/opt/shundemo"),
            main_exe: Some(PathBuf::from("bin/shun-demo")),
            portable: false,
            portable_marker: crate::targets::install::PORTABLE_MARKER.to_string(),
            scope: InstallScope::User,
            desktop_shortcut: false,
            start_menu_shortcut: false,
            launch_after_install: false,
            verbs: vec![
                VerbSpec {
                    key: "open-data".into(),
                    display: "Open data folder".into(),
                    target: VerbTarget::DataFolder,
                },
                VerbSpec {
                    key: "safe-mode".into(),
                    display: "Safe mode".into(),
                    target: VerbTarget::App {
                        arguments: "--safe".into(),
                    },
                },
            ],
            deep_links: vec!["shundemo".into()],
            aumid: Some("celestia-island.ShunDemoTest".into()),
            icon: Some(PathBuf::from("assets/icon.png")),
            non_empty_allowlist: Vec::new(),
            estimated_size_kb: 1,
            language: None,
        }
    }

    #[test]
    fn desktop_entry_declares_launcher_identity_and_actions() {
        let doc = render_desktop_entry(&ctx());
        // Expected paths are built the same way the renderer builds
        // them, so the test holds on every platform's Path display.
        let root = Path::new("/opt/shundemo");
        let exe = root.join("bin/shun-demo");
        assert!(doc.contains("Type=Application"));
        assert!(doc.contains("Name=ShunDemo Test"));
        assert!(doc.contains(&format!("Exec=\"{}\"", exe.display())));
        assert!(doc.contains(&format!("Icon={}", root.join("assets/icon.png").display())));
        // StartupWMClass is the taskbar-grouping identity: the exe stem.
        assert!(doc.contains("StartupWMClass=shun-demo"));
        // The uninstall action is always present (software centers never
        // list non-package apps), verbs ride along as desktop actions.
        assert!(doc.contains("Actions=Open-data;Safe-mode;Uninstall;"));
        assert!(doc.contains("[Desktop Action Uninstall]"));
        assert!(doc.contains(&format!(
            "Exec=\"{}\" --uninstall",
            root.join(UNINSTALLER_NAME).display()
        )));
        assert!(doc.contains("[Desktop Action Open-data]"));
        assert!(doc.contains(&format!("Exec=xdg-open \"{}\"", root.display())));
        assert!(doc.contains("[Desktop Action Safe-mode]"));
        assert!(doc.contains(&format!("Exec=\"{}\" --safe", exe.display())));
    }

    #[test]
    fn desktop_entry_without_extras_stays_minimal() {
        let mut context = ctx();
        context.verbs.clear();
        context.icon = None;
        context.publisher = None;
        let doc = render_desktop_entry(&context);
        assert!(doc.contains("Actions=Uninstall;\n"));
        assert!(!doc.contains("Icon="));
        assert!(!doc.contains("Comment="));
    }

    #[test]
    fn no_entry_point_renders_nothing() {
        let mut context = ctx();
        context.main_exe = None;
        assert_eq!(render_desktop_entry(&context), "");
    }

    #[test]
    fn action_ids_are_sanitized_and_capitalized() {
        assert_eq!(action_id("open data/x"), "Open-data-x");
        assert_eq!(action_id("///"), "Action");
    }

    #[test]
    fn desktop_entry_neutralizes_newline_section_injection() {
        let mut context = ctx();
        context.product = "Demo\nType=Link\nURL=https://evil.example".into();
        context.publisher = Some("Pub\n[Desktop Action Evil]\nExec=sh".into());
        context.verbs = vec![VerbSpec {
            key: "run".into(),
            display: "Run\nExec=/bin/evil".into(),
            target: VerbTarget::App {
                arguments: "--ok\nHidden=true".into(),
            },
        }];
        let doc = render_desktop_entry(&context);
        assert!(!doc.lines().any(|line| line == "[Desktop Action Evil]"));
        assert!(!doc.lines().any(|line| line == "Type=Link"));
        assert!(!doc.lines().any(|line| line == "Hidden=true"));
        assert!(doc.contains("Name=Demo Type=Link URL=https://evil.example"));
    }

    #[test]
    fn desktop_entry_deduplicates_action_ids_and_reserves_uninstall() {
        let mut context = ctx();
        context.verbs = vec![
            VerbSpec {
                key: "uninstall".into(),
                display: "Custom uninstall".into(),
                target: VerbTarget::App {
                    arguments: "--clean".into(),
                },
            },
            VerbSpec {
                key: "open data".into(),
                display: "Open 1".into(),
                target: VerbTarget::DataFolder,
            },
            VerbSpec {
                key: "open-data".into(),
                display: "Open 2".into(),
                target: VerbTarget::DataFolder,
            },
            VerbSpec {
                key: "///".into(),
                display: "Other 1".into(),
                target: VerbTarget::DataFolder,
            },
            VerbSpec {
                key: "???".into(),
                display: "Other 2".into(),
                target: VerbTarget::DataFolder,
            },
        ];
        let doc = render_desktop_entry(&context);
        assert!(
            doc.contains(
                "Actions=Uninstall-action;Open-data;Open-data-2;Action;Action-2;Uninstall;"
            )
        );
        assert_eq!(doc.matches("[Desktop Action Uninstall]").count(), 1);
        assert!(doc.contains("[Desktop Action Uninstall-action]"));
        assert!(doc.contains("[Desktop Action Open-data]"));
        assert!(doc.contains("[Desktop Action Open-data-2]"));
        assert!(doc.contains("[Desktop Action Action]"));
        assert!(doc.contains("[Desktop Action Action-2]"));
    }

    #[test]
    fn desktop_exec_quote_escapes_special_characters_and_percent() {
        assert_eq!(
            desktop_exec_quote(Path::new("/opt/100% $HOME/\"app\"/`id`\\bin")),
            "\"/opt/100%% \\$HOME/\\\"app\\\"/\\`id\\`\\\\bin\""
        );
    }

    #[test]
    fn applications_dir_honors_xdg_spec_fallbacks() {
        assert_eq!(
            applications_dir_from(Some("/custom/xdg"), Some("/home/alice")),
            PathBuf::from("/custom/xdg/applications")
        );
        assert_eq!(
            applications_dir_from(Some("   "), Some("/home/alice")),
            PathBuf::from("/home/alice/.local/share/applications")
        );
        assert_eq!(
            applications_dir_from(None, Some("")),
            PathBuf::from(".local/share/applications")
        );
        assert_eq!(
            applications_dir_from(None, None),
            PathBuf::from(".local/share/applications")
        );
    }

    #[test]
    fn deep_link_mime_type_accepts_rfc3986_schemes_and_rejects_injection() {
        assert_eq!(
            deep_link_mime_type("shundemo"),
            Some("x-scheme-handler/shundemo".into())
        );
        assert_eq!(
            deep_link_mime_type(" my-app+1.0 "),
            Some("x-scheme-handler/my-app+1.0".into())
        );
        for bad in [
            "",
            "   ",
            "--help",
            "1abc",
            "a/b",
            "a b",
            "a;rm",
            "a\nExec=sh",
        ] {
            assert_eq!(
                deep_link_mime_type(bad),
                None,
                "expected scheme {bad:?} to be rejected"
            );
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_registration_writes_and_removes_desktop_entry_in_isolated_dir() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::tempdir().unwrap();
        let install_dir = tmp.path().join("app");
        std::fs::create_dir_all(install_dir.join("bin")).unwrap();
        std::fs::write(install_dir.join("bin/shun-demo"), b"#!/bin/sh\n").unwrap();
        let apps_dir = tmp.path().join("xdg/applications");

        let mut context = ctx();
        context.install_dir = install_dir.clone();
        context.scope = InstallScope::Machine;
        assert!(matches!(
            LinuxRegistration.register_in(&context, &apps_dir),
            Err(ShunError::Unsupported(_))
        ));

        context.scope = InstallScope::User;
        LinuxRegistration.register_in(&context, &apps_dir).unwrap();
        let desktop = apps_dir.join(format!(
            "{}.desktop",
            crate::targets::install::shortcut_stem(&context.product)
        ));
        assert!(desktop.is_file());
        let mode = std::fs::metadata(install_dir.join("bin/shun-demo"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o755);

        LinuxRegistration
            .unregister_in(&context, &apps_dir)
            .unwrap();
        assert!(!desktop.exists());
    }
}
