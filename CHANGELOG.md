# Changelog

All notable changes to Ghost KDE are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 2026-06-14

### Added

- Opt-in translucent "glass" effect controlled by a single opacity knob:
  `--translucent` (defaults to 88% opacity) or `--opacity <0-100>` on `install`
  and `apply`, plus a `t` toggle in the TUI. The setting is stored in
  `config.toml` and reused by later `apply` runs.
- The glass knob drives Kvantum (`reduce_window_opacity`), Konsole
  (`Opacity`/`Blur`), the Aurorae titlebar (`fill-opacity`), the KWin Blur
  effect, a translucent Firefox `userChrome-glass.css`, and an opt-in Ghostty
  fragment (`ghost-glass.conf`).
- Tokyo Night color theme for Chromium/Brave/Chrome (load-unpacked), staged at
  `~/.local/share/ghost-kde/chrome-themes/<variant>/`. Color only — Chromium
  cannot render translucent chrome.

## [0.2.0]

### Changed

- Migrated to the Rust 2024 edition (requires Rust 1.90+).
- Updated all dependencies to current releases, verified against breaking
  changes: `ratatui` 0.28 → 0.30, `crossterm` → 0.29, `clap` → 4.6,
  `toml` 0.8 → 1.1, `dirs` 5 → 6, `walkdir` → 2.5.
- The `--version` flag now reports the crate version instead of a hardcoded
  string.
- Restructured documentation into topic folders under `docs/` with an index,
  getting-started guides, a command/component reference, and a troubleshooting
  guide.

### Fixed

- KDE Plasma 6 compatibility: reload KWin via `qdbus6` and write config with
  `kwriteconfig6` only (dropped the Plasma 5 `kwriteconfig5` fallback).
- Corrected the user config path fallback so it derives from the home directory
  instead of a literal `~/.config` that never expands.
- SDDM theme metadata now includes the required `Type`, `MainScript`,
  `ConfigFile`, `Theme-Id`, `Theme-API`, and `QtVersion` keys for Qt 6.
- Plasma desktop themes now carry effect settings in a Plasma 6 `plasmarc`
  file; removed the redundant Plasma 5 `metadata.desktop` files.
- Troubleshooting docs now use the Plasma 6 binaries `qdbus6`, `kquitapp6`,
  and `kstart6`.

### Security

- `cargo audit` reports 0 vulnerabilities and 0 warnings. The unmaintained
  `paste` and unsound `lru` advisories from `ratatui 0.28` were resolved by
  updating to `ratatui 0.30`.

### Removed

- Dropped unused dependencies: `thiserror`, `fs_extra`, `serde_json`, `tokio`.
- Removed dead code: an unused color struct, GTK path helpers, and unused
  struct fields and imports.

## [0.1.0]

- Initial release: CLI/TUI installer for the Tokyo Night theme suite on KDE
  Plasma 6, with Night, Storm, and Moon variants across 20 components.
