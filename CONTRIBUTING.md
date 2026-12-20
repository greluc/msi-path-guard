# Contributing to msi-path-guard

Start with the [Rust example](examples/path-helper.rs), the [WiX guide](wix/README.md)
and the [MSI protocol](docs/msi-protocol.md). Use the [project vocabulary](CONTEXT.md)
when describing a change. The [code of conduct](CODE_OF_CONDUCT.md) applies to all
project spaces.

## Reporting a problem

Search open and closed issues before starting a new one. Use the
[issue forms](https://github.com/greluc/msi-path-guard/issues/new/choose) for bugs,
feature requests and maintenance tasks. Report suspected vulnerabilities
[privately](.github/SECURITY.md).

For an installer bug, include the helper version or commit, Windows version, CPU,
installer action and exit status. Replace personal paths with invented values that
preserve the separators, spelling and duplicates involved. For example, show how
`C:\A;;C:\Example;C:\B` changed after repair. Keep full PATH values, installation
logs, Registry exports and invocation bindings private.

## Contributor License Agreement

Before opening your first contribution, read the [individual CLA](CLA.md).
Follow [section 11](CLA.md#11-how-to-sign) to submit a signature pull request for
the [project roster](docs/cla-signatures.md). Wait for a maintainer to merge it.
Contributions on behalf of an organisation also require an entity agreement.
The DCO sign-off applies to each commit.

## Developing a change

Branch from `main` and keep each pull request focused on one concern. Discuss protocol
changes in an issue before implementing them. Record architectural decisions in
[docs/adr](docs/adr/) and keep the Rust API, WiX include and protocol guide consistent.

Use the [pinned toolchain](rust-toolchain.toml) and the Google Rust Style Guide.
Read the [repository instructions](AGENTS.md) before editing. Keep modules small and
give each a single responsibility. Preserve SPDX notices and add them to new Rust files.
Document public APIs, errors and invariants. Use short technical comments for details
the code cannot express. Give any lint exception a reason in `#[expect(...)]`.

The installer module forbids unsafe code. The only direct Windows FFI belongs in
the bounded environment notification. Keep the product identifier stable across
upgrades and architectures. Use distinct identifiers for independent products.

## Verification

Run the following checks from the repository root.

```powershell
cargo fmt --all --check
cargo clippy --workspace --locked --all-features --all-targets -- -D warnings
cargo test --workspace --locked --all-features
cargo xtask
cargo doc --locked --workspace --all-features --no-deps
```

CI treats rustdoc warnings as errors. Cover fixes with a regression test.
Use synthetic values and in-memory state for PATH edits, journal transitions and rollback.
For protocol changes, check compatibility with an existing journal and verify that stale
invocation bindings are rejected.

The [WiX example](wix/README.md) can be built and validated without installing it.
The `-Smoke` switch and raw Registry fixtures are for disposable, acknowledged
Windows runners only. Keep `native-fixtures` disabled in shipped helpers. When
reporting test results, distinguish compilation, MSI validation and actual lifecycle
tests on x64 and ARM64.

## Commits and pull requests

Write a short imperative subject in British English, starting with a capital letter
and ending without a full stop. Aim for 72 characters or fewer. Explain the reason
for the change in the body.

Sign each commit and add the Developer Certificate of Origin (DCO) sign-off. The
sign-off certifies that you have the right to submit the contribution under the
project's [MIT](LICENSE-MIT.md) or [Apache-2.0](LICENSE-APACHE.md) terms.
Check your Git author identity first. With `$messageFile` pointing to the prepared
commit message, run the following command.

```powershell
git commit -S -s -F $messageFile
```

Git derives the sign-off from your configured name and email address. Use the
[pull request template](.github/PULL_REQUEST_TEMPLATE.md), link the relevant issue
and describe any outstanding checks. For a user-visible change, add a
[changelog fragment](changelog.d/README.md) named `changelog.d/<issue>.md`.
Release assembly follows the [release guide](docs/releasing.md).
