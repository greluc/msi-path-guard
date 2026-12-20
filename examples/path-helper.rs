// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2026 the P4KX contributors

//! Runs a per-user MSI custom action for the example product.

#![cfg_attr(windows, windows_subsystem = "windows")]
#![forbid(unsafe_code)]

use msi_path_guard::{InstallerId, InvalidInstallerId};

fn main() -> Result<(), InvalidInstallerId> {
    let installer = InstallerId::try_new("ExampleTools")?;
    std::process::exit(msi_path_guard::run(&installer));
}
