# Bounded environment notification

## Context

A successful PATH write cannot make every running application refresh its environment.
A slow or vanished window must not determine whether an installer keeps its PATH change.

## Decision

Run `notify` as a separate, synchronous MSI action after checked commit or rollback.
Schedule the rollback notification first because rollback executes in reverse order.
Only these two notification actions ignore the process result. Neither accesses the
Registry store.

Send only `WM_SETTINGCHANGE` with zero `wParam` and a static NUL-terminated UTF-16
`Environment` payload. Enumerate at most 1,024 top-level window handles. Enumeration
and delivery share one 1,500 ms deadline. Each `SendMessageTimeoutW` call receives
the remaining whole milliseconds. Skip proven helper-process windows and reject
a current-thread recipient whose process ownership cannot be established.

The [Windows adapter](../../src/notification_windows.rs) isolates the direct Win32
calls and synchronous callback. The callback borrows its collection exclusively for
the lifetime of `EnumWindows`. The installer module forbids unsafe code. The package
copies the workspace lints with `unsafe_code` set to `deny` so the adapter alone can
apply its reviewed exception. The `ADR-0354` reference in the pinned adapter
identifies the originating review. This decision governs its use in this crate.

[The lint check](../../xtask/src/sources.rs) pins the adapter bytes to SHA-256
`ebcfa0e5481fad025cbd3cfd73b3e127c5508c7c87d34f1590e8f39ad03e6738`.
A change to this boundary requires review of the implementation and its safety
invariants before updating the pin.

## Consequences

The [process status](../msi-protocol.md#process-status) distinguishes native failures,
timeouts and incomplete enumeration. The deadline bounds the wait budget, without
guaranteeing an exact process duration. A vanished window or a skipped helper window
does not count as an acknowledgement. An existing shell may still need restarting.
