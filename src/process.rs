// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2026 the P4KX contributors

use crate::InstallerId;
#[cfg(windows)]
use crate::installer::api::{self, Error};
#[cfg(windows)]
use crate::notification_status;
#[cfg(windows)]
use crate::notification_windows;

/// Executes the MSI phase in the process arguments and returns its full Windows exit code.
/// Pass the result directly to `std::process::exit` to preserve native diagnostics.
#[cfg(windows)]
#[must_use]
pub fn run(installer: &InstallerId) -> i32 {
    use std::process::Termination as _;

    let mut observed = None;
    let result = api::execute(installer, std::env::args_os().skip(1), || {
        let notification = notification_windows::environment_changed();
        observed = notification_status::of(&notification);
        notification
    });
    let diagnostic = observed.or_else(|| {
        result
            .as_ref()
            .err()
            .and_then(Error::registry_process_status)
    });
    let status = notification_status::completed(result.is_ok(), diagnostic);
    let _reported = result.report();
    status
}

/// Returns a failure status without accessing the environment on unsupported platforms.
#[cfg(not(windows))]
#[must_use]
pub const fn run(_installer: &InstallerId) -> i32 {
    1
}
