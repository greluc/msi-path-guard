# msi-path-guard

Build a small, product-specific Windows MSI helper in Rust. It adds one directory to the
current user's PATH and tracks whether the installer owns that exact entry. Repair, major
upgrade, rollback and uninstall use the same transaction protocol.

## Integrate a Rust project

Add a binary target to your workspace. Pin the library in its Cargo.toml and commit
Cargo.lock. Use the [matching release](https://github.com/greluc/msi-path-guard/releases/tag/v0.2.0)
for the WiX files. The repository uses SHA-256 Git objects. Cargo 1.100.1 can consume the
published package directly.

```toml
[dependencies]
msi-path-guard = "=0.2.0"
```

Use [the example binary](https://github.com/greluc/msi-path-guard/blob/v0.2.0/examples/path-helper.rs) as your entry point.

```rust
#![cfg_attr(windows, windows_subsystem = "windows")]

use msi_path_guard::{InstallerId, InvalidInstallerId};

fn main() -> Result<(), InvalidInstallerId> {
    let installer = InstallerId::try_new("ExampleTools")?;
    std::process::exit(msi_path_guard::run(&installer));
}
```

Replace `ExampleTools` in Rust and WiX with the same stable ID. Pick a distinct ID and
directory for each independently installed product. Keep the ID unchanged across upgrades
and CPU architectures. Registry keys are case-insensitive. IDs accept 1–64 ASCII letters
and digits with internal hyphens or underscores. The helper takes its ID from your binary,
so MSI properties cannot redirect its journal.

From the tagged repository checkout, build just the helper with the static MSVC runtime for the package's native architecture.
For example, in PowerShell, use the following commands for x64. For
ARM64 set the target to `aarch64-pc-windows-msvc` on an ARM64 runner.

```powershell
$target = 'x86_64-pc-windows-msvc'
$previous = $env:RUSTFLAGS
try {
    $env:RUSTFLAGS = '-Ctarget-feature=+crt-static'
    cargo build --locked --release -p path-helper --target $target
    if ($LASTEXITCODE) { throw 'Helper build failed.' }
} finally {
    $env:RUSTFLAGS = $previous
}
./.github/scripts/test-msi.ps1 -Helper "target/$target/release/path-helper.exe" -Directory "$env:TEMP/path-guard-example"
```

This builds the sample MSI in a new directory. Follow the [WiX instructions](https://github.com/greluc/msi-path-guard/blob/v0.2.0/wix/README.md)
to embed your own executable and stamp the real PackageCode before signing. Use the WiX
files from the same release as the Rust dependency. The helper runs from the MSI Binary
table, even when the application files have already been removed.

## Behaviour and limits

- The helper prepends the exact directory when missing. A unique existing match is borrowed.
  It never removes a borrowed entry. It refuses to guess between duplicate exact matches.
- With no intervening edits, removal restores the original value's presence, Registry type
  and raw bytes. After a foreign edit it removes only its own unique entry and one delimiter.
  Paths are compared as UTF-16 bytes. Case, trailing separators and environment variables
  are significant.
- State lives under `HKCU\Software\<id>-Installer\PathOwnership` in the 64-bit Registry view.
  The PATH value, journal, sequence and invocation binding are updated transactionally.
  A completed journal stays available to a matching rollback callback.
- Each invocation binds the ProductCode, actual PackageCode, sequence and fresh random nonce.
  If execution stops during reservation, a subsequent run can return `0x50000001`. Preserve
  the journal and binding. A recovery tool must use the exact reserved binding. There is no
  timeout that takes ownership from another installation.
- Notification is a separate, bounded `WM_SETTINGCHANGE` operation. Its failure is diagnostic.
  All transaction operations require success. Already-running shells may retain their old PATH.
- Only per-user Windows packages are supported. Validate the install, repair, rollback,
  upgrade and uninstall flows for your own product on disposable systems. Never ship
  the opt-in `native-fixtures` feature, which supports raw Registry tests on hosted runners.

## Development

Start with the [contribution guide](https://github.com/greluc/msi-path-guard/blob/v0.2.0/CONTRIBUTING.md#verification) for the pinned Rust
toolchain, lints, tests and `cargo xtask`. Rust tests use in-memory state. The Windows CI
jobs also exercise an example MSI on fresh x64 and ARM64 runners. The only direct
Windows FFI in the crate is the bounded environment notification. The installer module
forbids unsafe code.

See the [protocol](https://github.com/greluc/msi-path-guard/blob/v0.2.0/docs/msi-protocol.md) for action ordering and exit codes,
the [changelog](https://github.com/greluc/msi-path-guard/blob/v0.2.0/CHANGELOG.md) for version history and the [release guide](https://github.com/greluc/msi-path-guard/blob/v0.2.0/docs/releasing.md)
for package verification. Report vulnerabilities [privately](https://github.com/greluc/msi-path-guard/blob/v0.2.0/.github/SECURITY.md).

## Licence

Derived from the P4KX contributors' transactional MSI helper. Distributed under
[MIT](https://github.com/greluc/msi-path-guard/blob/v0.2.0/LICENSE-MIT) or [Apache-2.0](https://github.com/greluc/msi-path-guard/blob/v0.2.0/LICENSE-APACHE) at your option.
