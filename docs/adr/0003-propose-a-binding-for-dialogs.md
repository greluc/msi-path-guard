# Propose a binding for installers with dialogs

## Context

The include reserves an invocation and captures its binding through AppSearch in the execute
sequence. Once a UI sequence has run, Windows Installer skips AppSearch and
FindRelatedProducts there, so a package with dialogs never captures a binding and stops.

Reserving in the UI sequence would keep the reservation active while the user reads the
dialogs. A closed window or a restart would leave it behind and block the next installation.
Validation rule ICE27 rejects AppSearch after costing, so the reservation cannot move behind
the dialogs either.

## Decision

Add `propose`, which records a binding with a fresh nonce outside the ownership state, and
`reserve-proposed`, which reserves with it. The UI sequence proposes and captures. The execute
sequence reserves, and every later action uses the binding as before.

Compile the additional authoring only when a package defines `PathGuardDialogs`. A package
without it keeps its MSI tables, and the commands that it uses do not change. The journal
format stays at 4, so versions with and without dialogs can upgrade each other.

## Consequences

Abandoned dialogs leave a proposal in the Registry that nothing reads as authority. Two
windows of the same installer can both propose. The first to prepare wins, and the other
stops before it changes PATH. A package with dialogs and an older helper stops at `propose`.
