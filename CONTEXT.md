# msi-path-guard vocabulary

Use these terms in code, tests, issues and documentation. The [MSI protocol](docs/msi-protocol.md)
defines the command arguments, Registry values and process statuses.

## Product and directory

| Term | Meaning |
| --- | --- |
| Installer ID | Stable, case-insensitive identifier for one product family's Registry keys across versions and architectures. |
| ProductCode | MSI identity of the installed product. A major upgrade introduces a new ProductCode. |
| PackageCode | Identity of the individual MSI, taken from its SummaryInformation. |
| Predecessor | ProductCode of the product being replaced in a major upgrade. |
| PATH entry | One semicolon-delimited element of the current user's unexpanded PATH. |
| Lease | Exact directory bytes the product requests, including the final separator. |
| Owner | Product and package responsible for a lease and its claim. |
| Borrowed claim | A unique matching entry already existed. Releasing the claim leaves it in place. |
| Inserted claim | The helper added the entry and recorded the values before and after insertion. |

## One MSI invocation

| Term | Meaning |
| --- | --- |
| Invocation | One execution of the installer, spanning multiple helper processes. |
| Binding | The starting sequence, ProductCode, PackageCode and fresh random nonce captured for an invocation. |
| Reservation | Exclusive pending invocation. A neutral reservation fixes identity. A sealed reservation also fixes the requested action and any directory and predecessor. |
| Proposal | Recorded binding without exclusivity. Dialogs capture it, and the execute sequence reserves with it. |
| Sequence | Counter advanced once at preparation, including when a later rollback succeeds. |
| Journal | Durable record of the intended change, original values and current phase. |
| Receipt | The journal record identified by the captured sequence plus one and the matching caller. |
| Compensation | Reversing an applied or committed change while preserving unrelated edits. |
| Notification | A separate request for desktop applications to refresh their environment after commit or rollback. |
