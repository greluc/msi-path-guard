# Integrating the PATH helper with WiX

Use a per-user x64 or ARM64 package with one local component owning the directory to add
to PATH. Build a Windows GUI helper for that architecture with a static MSVC runtime, as
in [the Rust example](../examples/path-helper.rs). Keep the same installer ID for every
version and architecture in an upgrade family. Unrelated products need distinct IDs.

## Package setup

1. Copy [path-guard.wxi](path-guard.wxi) beside your package source. Inside `Package`,
   use `MajorUpgrade` with `Schedule="afterInstallInitialize"` and include the fragment
   once. Set `PathGuardInstallerId` to the exact ID passed to Rust's `InstallerId::try_new`.
2. The defaults track the `Application` component and `APPLICATIONFOLDER` directory.
   Define `PathGuardComponent` and `PathGuardDirectory` before the include to use other IDs.

```xml
<?define PathGuardInstallerId = "ExampleTools"?>
<?include path-guard.wxi?>
```

3. Pass the helper executable to WiX with `-d "PathGuardHelper=$helper"`. The include
   embeds it in the MSI Binary table. Leave PATH out of the Environment table.
4. Run [Set-PathGuardPackageCode.ps1](Set-PathGuardPackageCode.ps1) with
   `-Path <new.msi>` after linking and before validation, signing or hashing.
   It copies the actual SummaryInformation PackageCode into a private MSI property.

The include schedules FindRelatedProducts and AppSearch in the execute sequence and
suppresses both in the UI sequence. Review any existing searches or sequence overrides.
Keep rollback enabled. Only the environment notifications can fail without aborting
the transaction. Reserve `HKCU\Software\<id>-Installer\PathOwnership` in the 64-bit
Registry view for the helper, including after uninstall.

## Packages with dialogs

The include suppresses the UI searches by default, so a package that runs a UI sequence fails
at `PathGuardRequireBinding`. Define `PathGuardDialogs` before the include if the package has
dialogs, for example from WixToolset.UI.wixext.

```xml
<?define PathGuardInstallerId = "ExampleTools"?>
<?define PathGuardDialogs = "yes"?>
<?include path-guard.wxi?>
```

FindRelatedProducts and AppSearch then also run in the UI sequence, at 25 and 400. A search
result that the execute sequence needs has to be a secure public property. The same package
still installs silently. This needs a helper that knows `propose` and `reserve-proposed`.
Leave the definition out of packages without dialogs, whose MSI tables stay as they are.

## Build the example

From the repository root in PowerShell 7 with WiX 7 on PATH and its extension
WixToolset.UI.wixext installed, point `$helper` at the compiled `path-helper.exe` and
`$output` at a new temporary directory.

```powershell
./.github/scripts/test-msi.ps1 -Helper $helper -Directory $output
```

The script builds and validates [example.wxs](example.wxs) with and without dialogs. It
installs nothing. Its `ExampleRollback` action is a test hook. Keep it out of production
packages. The optional `-Smoke` switch exercises rollback, install, repair, major upgrade and uninstall on an
acknowledged disposable GitHub-hosted Windows runner.
