# MSI PATH protocol

A per-user MSI runs one embedded helper process per operation. The helper manages one
directory in the current user's PATH. See the [WiX integration guide](../wix/README.md)
for package authoring and [ADR 0001](adr/0001-transactional-path-ownership.md) for the
ownership decision.

## Identities and arguments

The binary fixes `InstallerId` at build time. Set `PathGuardInstallerId` in WiX to the
same ID across versions and architectures. Use distinct IDs and directories for separate
products. IDs accept 1–64 ASCII letters and digits with internal hyphens or underscores.
Registry keys are case-insensitive.

The [command parser](../src/installer/arguments.rs) accepts at most seven arguments after
the executable name, each at most 8,192 UTF-16 code units. Pass each field separately,
including empty fields. Command names and modes are case-sensitive.

| Command and positional fields | Effect |
| --- | --- |
| `reserve product package` | Reserve a fresh invocation at the current sequence N. |
| `propose product package` | Record a fresh binding for sequence N without reserving it. |
| `reserve-proposed product package binding` | Reserve with a proposed binding if the sequence is still N. |
| `seal ensure product package binding predecessor folder` | Fix the install, repair or upgrade intent. |
| `seal remove product package binding` | Fix the intent to release the current owner's entry. |
| `preflight product package binding` | Check that the matching reservation is sealed, without changing it. |
| `prepare product package binding` | Consume the sealed reservation and record receipt N+1 using the live PATH. |
| `apply product package binding` | Write the prepared PATH and ownership if the original values still match. |
| `commit product package binding` | Mark the applied receipt committed and retain its rollback data. |
| `rollback product package binding` | Cancel a reservation or compensate the matching receipt. |
| `cancel-reserved product package binding` | Cancel an unprepared reservation without advancing N. |
| `recover-reserved product package binding` | Replace the nonce on an active reservation. |
| `notify` | Send the environment notification without opening the Registry store. |

- `product` is the ProductCode. `package` is the actual PackageCode stamped from MSI
  SummaryInformation. Use non-zero GUIDs in `8-4-4-4-12` hexadecimal form, optionally
  enclosed in braces. Repair and removal require the owner's exact product and package.
- `predecessor` is an empty argument or one different ProductCode. An upgrade taking
  over an entry must name its recorded owner. A repair requires an empty argument.
- `folder` is an absolute drive or UNC directory with a final separator and a dot, for
  example `"C:\Example Tools\bin\."`. WiX passes `"[APPLICATIONFOLDER]."` by default.
  The helper strips just the final dot. A bare root, parent traversal and a semicolon
  in an entry are invalid.
- `binding` is the exact value captured for this invocation. Its wire form is
  `v1|N|product|package|nonce`. N is an unsigned 64-bit decimal without leading zeroes.
  The two codes use 32 lowercase hexadecimal digits each, without punctuation. The nonce
  uses 64 lowercase hexadecimal digits. Reservation and recovery require 32 fresh bytes
  from the operating system and reject an all-zero nonce.

## MSI execution order

The [WiX include](../wix/path-guard.wxi) resets the upgrade properties, runs
`FindRelatedProducts`, reserves the invocation and runs `AppSearch` before costing.
It copies `PATHGUARD_BINDING` once into the hidden private `PathGuardCapturedBinding`
and clears the search result. UI searches are suppressed. A detected downgrade skips
reservation. The outgoing MSI skips helper actions during major upgrade removal.

A package that defines `PathGuardDialogs` searches in the UI sequence, because Windows
Installer skips `FindRelatedProducts` and `AppSearch` in the execute sequence once a UI
sequence has run. Before costing, the UI sequence runs `propose` and captures the result in
the hidden public property `PATHGUARD_DIALOG_BINDING`. The execute sequence passes it to
`reserve-proposed` and then copies it into `PathGuardCapturedBinding`. Without a UI sequence
the property is empty and the package follows the order above.

A proposal is no authority. It blocks no other invocation, and the next one replaces it, so
a user can leave the dialogs open or end them at any time. It expires when another invocation
prepares, and a nonce that has reserved once cannot reserve again.

After `InstallValidate`, a missing binding fails the operation. Component action 3
seals ensure and action 2 seals removal. Both require rollback support. Other component
actions cancel the reservation. A second seal fails. Deferred prepare and apply use the
captured binding, as do the commit and rollback callbacks. Error and cancellation
handlers can clean up only after capture.

Commit and rollback each run `notify` after their checked transaction action, even when
PATH is unchanged. Rollback runs in reverse order. Only notifications ignore the exit code.

## State and ownership

The helper accesses HKCU in the 64-bit Registry view. The state key is
`Software\<id>-Installer\PathOwnership`. Keep it separate from application settings and
leave it intact on uninstall.

| Key and value | Type | Maximum size |
| --- | --- | --- |
| `Environment\Path` | Absent, `REG_SZ` or `REG_EXPAND_SZ` | 1 MiB |
| `StateV1` under the state key | `REG_BINARY`, journal format 4 | 16 MiB |
| `Sequence` under the state key | `REG_SZ`, canonical decimal with one NUL | 42 bytes |
| `Invocation\Binding` under the state key | `REG_SZ`, up to 154 UTF-16 code units plus one NUL | 310 bytes |
| `Proposal\Binding` under the state key | `REG_SZ`, as `Invocation\Binding` | 310 bytes |

The helper writes `Proposal\Binding` on its own and never reads it. Each other write compares
the first four values against the observed snapshot in one Registry transaction. A conflict, mismatched sequence, orphan binding, incompatible journal or
unavailable transaction fails the operation. There is no non-transactional fallback.
The native reader checks the key's largest value before reading and checks the returned
bytes afterwards. An oversized sibling can therefore block a read.

Entries are compared as exact UTF-16LE bytes, including case and trailing separators.
The helper preserves empty entries, unexpanded variables and all bytes from the first
NUL onwards. Odd byte lengths fail validation. A missing PATH becomes `REG_SZ` with one
NUL terminator. An existing value retains its type and terminator spelling.

- A unique pre-existing entry is borrowed. Releasing it leaves PATH untouched.
- A missing entry is prepended. The helper records the original and resulting values.
  If the result is unchanged, removal restores the original presence, type and bytes.
- After an intervening edit, removal splices out the unique owned entry and one adjoining
  separator when present. A missing entry needs no edit. An ambiguous lookup fails.
- Repair reacquires a missing entry. An upgrade can transfer a claim for the same
  directory or release the old claim and acquire the new directory in a single change.

## Interruption and recovery

The neutral and sealed reservation phases leave PATH untouched. Preparation records
the before and after values and clears the active binding. A matching rollback leaves
PATH untouched until apply. It can undo an applied or committed change, even after a
later commit action fails. Compensation uses the recorded claims and live PATH to
preserve intervening edits. Repeated matching rollback is harmless.

If execution stops between reserve and capture, MSI has no captured binding for cleanup.
A new reserve returns `0x50000001` while a reservation remains active. Preserve the
journal and identify the interrupted invocation before attempting recovery. Never adopt
an arbitrary current binding in an MSI callback.

Use `recover-reserved` with the original product, package and exact active binding.
Only the nonce changes. Capture the replacement `Invocation\Binding` before continuing
or cancelling the reservation. Old callbacks fail. Cancellation keeps a record allowing
only matching repeated cancellation or rollback until the next reservation.

Recovery cannot take over a prepared or applied receipt. Those phases still require the
original bound callbacks. There is no timeout, product-only override or automatic journal
reset. Keep bindings, PATH snapshots and raw installer logs private.

## Process status

Pass the full `i32` from `msi_path_guard::run` to `std::process::exit`. Read the actual
helper exit code when diagnosing a failure. Windows Installer translates action results
separately.

| Exit code | Meaning |
| --- | --- |
| `0` | Success |
| `1` | Generic failure, including invalid input, ownership conflict or unsupported platform |
| `0x50000001` | Active reservation blocks another reservation |
| `0x20000000` through `0x3fffffff` | Native notification error in the low 29 bits, including zero |
| `0x60000001` | Invalid notification clock |
| `0x60000002` | Current-thread recipient without proven helper-process ownership |
| `0x60000004` | Native notification error outside the encodable range |
| `0x60000101` | Enumeration completed with at least one timeout |
| `0x60000102` or `0x60000103` | Deadline reached without or with a timeout, respectively |
| `0x60000104` or `0x60000105` | Window limit reached without or with a timeout, respectively |

Registry I/O failures with a representable native code use
`0x40000000 | (stage << 24) | code`. The low 24 bits hold the Windows error. Stages
1 through 10 are Begin, OpenPath, OpenState, OpenBinding, ReadSize, ReadValue, WritePath,
WriteState, WriteBinding and Commit, in that order.

Notification sends `WM_SETTINGCHANGE` with the fixed `Environment` payload. Enumeration
and delivery share a 1,500 ms budget and a limit of 1,024 top-level windows. Proven
helper-process windows are skipped. Existing shells can retain their old environment.

## Verification and optional Registry fixture

Unit tests exercise the in-memory transitions, codecs and notification logic.
[The MSI test script](../.github/scripts/test-msi.ps1) builds and validates the packages
by default. Its `-Smoke` mode checks rollback, installation, repair, major upgrade and
uninstall on disposable Windows x64 and ARM64 runners, without dialogs and with the UI
sequence of a package that has them. It checks sequence, unexpanded
PATH, Registry type and sample file presence. Test each consuming product separately,
especially cross-architecture upgrades and interactions with other custom actions.

The optional Windows `native-fixtures` feature supports raw capture, PATH seeding and
restoration in a separate test harness. Keep it out of release binaries. Use a matching
GitHub-hosted Windows runner with an existing absolute task directory strictly beneath
`RUNNER_TEMP` and no reparse points along the path.

1. Compile with `MSI_PATH_GUARD_FIXTURE_SOURCE_REVISION` set to the checked-out
   `GITHUB_SHA`, a 40- or 64-character lowercase hexadecimal commit ID.
2. At run time, set `MSI_PATH_GUARD_NATIVE_REGISTRY_FIXTURE` to
   `msi-path-guard:<run>:<attempt>` using `GITHUB_RUN_ID` and `GITHUB_RUN_ATTEMPT`.
3. Open `FixtureGuard` with the task directory and installer ID. A `FixtureSession`
   rechecks the context, compares expected images and verifies writes by reading them
   back. `FixtureImage::inspect_core` decodes ownership metadata independently of PATH.

The fixture captures key presence and exact value types and bytes. It does not record
key permissions or unrelated values. The example smoke test uses a separate opt-in,
`MSI_PATH_GUARD_SMOKE=<run>:<attempt>`, and does not exercise the raw fixture.
