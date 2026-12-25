### Added

- Support installers with dialogs. Define `PathGuardDialogs` before including
  `path-guard.wxi`. Packages without the definition keep their MSI tables and
  need no change.
- Provide `InstallerId::proposal_key` and the helper commands `propose` and
  `reserve-proposed`, which such installers use.
