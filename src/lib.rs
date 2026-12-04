//! shun — a flow-driven payload delivery runtime.
//!
//! shun packages the *delivery* half of shipping desktop software: an
//! embeddable payload, a declarative flow (choose a mode, choose a target,
//! stream progress), and pluggable targets — an [`targets::install`] target
//! that performs direct per-platform registration (Windows: ARP entry,
//! shortcuts, Explorer verbs; Linux: `.desktop` launchers; macOS: `.app`
//! bundles) plus a portable mode that writes no system state at all, and a
//! [`targets::flash`] target that writes images to block devices with
//! post-write verification.
//!
//! The runtime shell (`shell/`, a Tauri front-end built on the celestia
//! hikari design system) and the build CLI both consume this crate; one
//! config document drives the three of them — see
//! [`config::ShunConfig`].
//!
//! # Cargo features
//!
//! `online` (default) ships the networked payload source; `cli` (default)
//! ships the build CLI's extras; and `scripting` (default) ships the embedded
//! duckscript interpreter behind
//! manifest `script` hooks. Embedded consumers building with
//! `default-features = false` keep none of the three — a lean dependency
//! graph with no scripting runtime, and a manifest that still declares
//! hooks then fails loudly at the flow boundary instead of silently
//! skipping them.
//!
//! # Status
//!
//! `0.2.x`: the config schema, flow model, payload pipeline, and install
//! target are exercised by three real consumers — the WoWSP installer
//! shell, shittim-chest local, and the evernight image flasher (which
//! lands the flash backend's block-device write path). APIs track the
//! three consumers between minor versions.

pub mod config;
pub mod env_probe;
pub mod error;
// The done-page confirmation's classified failures (application-control
// blocks, missing entry points) — the one shape every face renders.
pub mod failure;
pub mod flow;
// Help topics + the per-OS / per-distro official help URLs behind them
// (see the module docs for the embedded-vs-online guides contract).
pub mod help;
// Install-target filesystem probes: drive enumeration (fixed drives
// included, unlike the flash backend's removable-only list), writability
// probing, and conventional install-root candidates.
pub mod fs_probe;
pub mod msix;
pub mod payload;
// `<artifact>.sha256` sidecar spelling + streaming digest for the build
// CLI's published artifacts. Pure and always compiled, so the format is
// unit-tested on hosts that cannot build the Windows installer lane.
pub mod sidecar;
// The stamp container: generic shells made product-specific by appended
// data (see the module docs). It packs through the always-compiled
// payload pipeline, but its shells are only assembled by the online
// build flow — so the module itself stays behind the gate.
#[cfg(feature = "online")]
pub mod stamp;
// The online payload source rides the optional `ureq` dependency; without
// the feature the crate still builds for offline consumers (found by the
// evernight flasher integrating with default-features = false).
#[cfg(feature = "online")]
pub mod payload_online;
// Optional attachments (asset packs fetched at install time) download
// through the online pipeline, so they share the feature gate.
#[cfg(feature = "online")]
pub mod attachments;
#[cfg(feature = "online")]
pub mod license_sysl;
pub mod targets;
// Update watch: mirror sources probed in order, with the declared files
// resolved under the first reachable one. Probes and fetches ride the
// same optional `ureq` dependency as the online payload source.
#[cfg(feature = "online")]
pub mod update;
// Evergreen offline-installer delivery: discovery inside the payload,
// per-user staging, and the `/silent /install` runner the shell's
// install step uses on runtime-less machines (wizard consent; headless
// silent).
pub mod webview2;

pub mod wizard;

pub use error::ShunError;
