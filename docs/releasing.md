# Releasing msi-path-guard

## Prepare a version

1. Set the version in the root workspace and refresh Cargo.lock. Keep the toolchain
   and minimum Rust version aligned. Update the dependency and release link in
   [the integration example](../README.md).
2. Collect [changelog fragments](../changelog.d/README.md) under a dated version heading,
   remove only the entries included in this release and review the release notes.
3. Run the [contribution checks](../CONTRIBUTING.md#verification). Regenerate
   THIRD-PARTY-NOTICES.md with `cargo about generate --locked --fail about.hbs -o THIRD-PARTY-NOTICES.md`
   using cargo-about 0.9.2. Review changed licences and attributions.
4. Commit and push the reviewed changes. Verify the signed commit and confirm that
   the Linux checks and both native Windows MSI lifecycle jobs passed on that commit.

## Package and sign

Work from a clean checkout of the verified main commit. Prepare a short tag message
and release notes in separate files outside the checkout. Use the version from the
workspace. For example, with `$version` set to `0.1.0`, run the following in PowerShell.

```powershell
$tag = "v$version"
git verify-commit HEAD
./.github/scripts/test-crate.ps1
cargo publish --locked -p msi-path-guard --dry-run
git tag -s $tag -F $tagMessage HEAD
git verify-tag $tag
```

Check each exit status before proceeding. Inspect the archive listed by the verification script.
Only Rust modules under src, Cargo
metadata, the README and both licences belong in the crate. Check the actual archive
against the tracked files and scan the expanded files for secrets and local paths.
Distribute the WiX integration and examples separately through the GitHub release. Keep the release tag local
until the package and release files agree.

## Publish and verify

- Run `cargo publish --locked -p msi-path-guard` once. The registry version is
  permanent. Download the published crate and compare its SHA-256 with the package
  and [sparse index](https://index.crates.io/ms/i-/msi-path-guard).
  Read the newline-delimited records, select the exact `vers`, require `yanked` to
  be false and compare `cksum` with the downloaded crate. This check is independent
  of REST version-list pagination. Check installation in an independent Rust project.
- Create a ZIP with `git archive` from the signed tag containing the WiX directory,
  Rust example, smoke-test script, protocol and licences. Include the commit ID in
  the release notes. Write SHA256SUMS for the ZIP and crate. Sign it with
  `gpg --armor --detach-sign`.
- Push only the reviewed tag with `git push origin "refs/tags/$tag"`. Publish the
  release with `gh release create $tag --verify-tag --title "msi-path-guard $tag" --notes-file $notes $zip $crate $checksums $signature`.
  Verify the public release points at the signed tag and check all downloaded
  assets against the signed checksums.
- If publication stops after a successful registry upload, resume from that version
  and commit. Corrections to published code require a new version and tag.
