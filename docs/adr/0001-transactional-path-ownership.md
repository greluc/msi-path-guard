# Transactional ownership of one per-user PATH entry

## Context

An MSI may find its directory on PATH before installation. The user can also edit PATH
during maintenance. A blind removal could delete an entry the user supplied, and restoring
an entire old snapshot could discard unrelated edits. Major upgrades and rollback need to
identify both the current owner and the particular invocation that made a change.

## Decision

Give each product family a stable installer ID and one private directory. Compare entries
as exact UTF-16 bytes. Borrow a unique existing entry or record the before and after values
of an insertion. On removal, restore the original value when the insertion is unchanged.
Otherwise remove only an unambiguous owned entry, preserving other edits.

Keep a write-ahead journal in the current user's 64-bit Registry view. Bind each invocation
to its ProductCode, actual PackageCode, sequence and a fresh random nonce. Reserve before
costing and seal the intent after component actions and the directory are known. Compare
and replace PATH, journal, sequence and active binding together in a Registry transaction.
Retain the latest committed receipt for matching rollback if a later commit action fails.

## Consequences

Repair can reacquire a missing entry. An upgrade can transfer ownership from one declared
predecessor. Independent products need distinct IDs and directories. Ambiguity, a stale
callback or an inconsistent journal stops the operation. An interruption can leave state
requiring explicit recovery. The installer must preserve this state across uninstall and
keep MSI rollback enabled.

The [MSI protocol](../msi-protocol.md) specifies the commands, recovery limits and
process statuses.
