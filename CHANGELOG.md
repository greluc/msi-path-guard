# Changelog

## 0.2.0 – 2026-12-25

### Added

- Support installers with dialogs. Define `PathGuardDialogs` before including
  `path-guard.wxi`. Packages without the definition keep their MSI tables and
  need no change.
- Provide `InstallerId::proposal_key` and the helper commands `propose` and
  `reserve-proposed`, which such installers use.

## 0.1.0 – 2026-12-20

### Added

- Build a per-user Windows MSI PATH helper with a stable product identifier.
  Each product has its own Registry journal.
- Preserve borrowed entries and unrelated PATH edits across repair, major
  upgrades, rollback and uninstall.
- Integrate the Rust entry point with a WiX include, a PackageCode stamping
  script and a sample MSI for x64 and ARM64.
- Exercise synthetic Registry state in Rust tests and run native lifecycle
  checks on disposable Windows runners.
