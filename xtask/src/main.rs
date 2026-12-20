// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2026 the msi-path-guard contributors

//! Runs the repository checks for the Windows MSI helper.

mod check;
mod licences;
mod manifests;
mod sources;

use std::io;
use std::path::Path;
use std::process::ExitCode;

use crate::check::Check;

fn main() -> io::Result<ExitCode> {
    use std::io::Write as _;

    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or_else(|| io::Error::other("expected xtask below the workspace root"))?;
    let check = Check::parse(std::env::args().skip(1))?;
    let mut violations = Vec::new();
    if check.includes(Check::Licences) {
        licences::check(root, &mut violations)?;
    }
    if check.includes(Check::Toolchain) || check.includes(Check::Lints) {
        manifests::check(root, check, &mut violations)?;
    }
    if check.includes(Check::Spdx)
        || check.includes(Check::FileSize)
        || check.includes(Check::Lints)
    {
        sources::check(root, check, &mut violations)?;
    }

    if violations.is_empty() {
        return Ok(ExitCode::SUCCESS);
    }
    let mut output = io::stderr().lock();
    for violation in violations {
        writeln!(output, "{violation}")?;
    }
    Ok(ExitCode::FAILURE)
}
