# Security policy

## Reporting a vulnerability

Use [private vulnerability reporting](https://github.com/greluc/msi-path-guard/security/advisories/new)
to contact the maintainer. Alternatively, email [lucas.greuloch@gmail.com](mailto:lucas.greuloch@gmail.com) privately with
the subject `msi-path-guard security report`. Keep sensitive details out of public
issues, pull requests and CI logs. Please coordinate disclosure with the maintainer
so affected installers can be updated.

Include the helper version or revision, Windows version, CPU, affected installer
action and the impact. Describe the minimum steps needed to reproduce the problem
using synthetic data. Include a sanitised error message or exit status if available.
Keep real PATH values, user names, Registry exports, invocation bindings, private
installer packages and credentials out of the report.

## Scope

Report problems involving the Rust library, WiX integration, build workflows or
[release artefacts](https://github.com/greluc/msi-path-guard/releases). Examples include
one product changing another product's ownership state, unexpected writes outside
the [documented Registry locations](../docs/msi-protocol.md), and rollback removing
an unrelated PATH entry.

For ordinary integration questions, see the [WiX guide](../wix/README.md).
