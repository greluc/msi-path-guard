// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2026 the P4KX contributors

//! Transactional per-user PATH management for Windows MSI custom actions.
//!
//! Use a fixed identifier across all versions and architectures of one product family.
//!
//! ```no_run
//! #![cfg_attr(windows, windows_subsystem = "windows")]
//! use msi_path_guard::{InstallerId, InvalidInstallerId};
//!
//! fn main() -> Result<(), InvalidInstallerId> {
//!     let installer = InstallerId::try_new("ExampleTools")?;
//!     std::process::exit(msi_path_guard::run(&installer));
//! }
//! ```

#[forbid(unsafe_code)]
mod installer;
mod installer_id;
#[cfg(any(windows, test))]
mod notification_recipient;
#[cfg(any(windows, test))]
mod notification_status;
#[cfg(windows)]
mod notification_windows;
mod process;

#[cfg(any(windows, test))]
use installer::notification;

#[cfg(all(windows, feature = "native-fixtures"))]
pub use installer::native_fixture;
pub use installer_id::{InstallerId, InvalidInstallerId};
pub use process::run;
