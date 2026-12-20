# Working on msi-path-guard

Read the [contribution guide](CONTRIBUTING.md) and [glossary](CONTEXT.md).
Use British English. Keep the Rust API, [MSI protocol](docs/msi-protocol.md) and
[WiX integration](wix/README.md) consistent. Record decisions in [docs/adr](docs/adr/).

## Rust and safety

- Read the [Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html)
  afresh for each Rust task. Skip rules marked `[chrome]`. Ask the owner about genuine
  conflicts. Each deviation needs explicit approval and an ADR.
- Use the pinned toolchain and strict workspace lints. Keep modules small, with one
  responsibility and narrow interfaces. Split Rust files before they exceed 400 lines
  excluding the three-line SPDX header. Preserve existing notices. For new Rust files
  use the header in [xtask/src/main.rs](xtask/src/main.rs).
- Preserve rustdoc contracts and safety notes. Keep technical comments short and
  specific to current invariants. Put history in commits and follow-up work in issues.
  Use `#[expect(..., reason = "...")]` for justified lint exceptions.
- Keep `installer` free of unsafe code. The only direct Windows FFI belongs in the
  [pinned notifier](docs/adr/0002-bounded-environment-notification.md). Review any
  proposed change to that exception with the owner before changing its digest.
- Preserve exact PATH bytes, product isolation and matching rollback authority.
  Cover changes with synthetic regression tests. Run the
  [verification commands](CONTRIBUTING.md#verification) before pushing. Run `cargo xtask`
  in full for SPDX, file sizes, toolchain, licences, lints and the notifier digest.
- Local MSI checks stop after building and validating the package. Run `-Smoke` and
  native Registry fixtures only on acknowledged disposable Windows runners.
  Exclude `native-fixtures` from shipped binaries.

## Local agent workspace

On Windows use PowerShell 7 or later. Follow the local agent policy for worktrees
and scratch files. Keep TMP, TEMP and CARGO_TARGET_DIR inside the task directory.
Remove your scratch files when finished and your worktree after merge or abandonment.
Leave other agents' directories alone.

## Commits and publication

- Keep commits small and focused. Prepare each message in a file and run
  `git commit -S -s -F <file>`. Let Git generate the DCO sign-off from the author identity.
  Codex commits include `Co-Authored-By: Codex <Model> <noreply@openai.com>` with
  `<Model>` replaced by the actual model name. Pass issue and pull request bodies with
  `--body-file`.
- Check outgoing titles, bodies, templates, comments, commits and files. Keep GitHub
  references within `greluc/msi-path-guard`, except for required tooling and its
  configuration. Use project-relative links and synthetic examples.
- Keep real PATH values, invocation bindings, Registry exports and installer logs private.
  Use the [security policy](.github/SECURITY.md) for suspected vulnerabilities.
