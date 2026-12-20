// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2026 the msi-path-guard contributors

use std::fs;
use std::io;
use std::path::Path;

use toml::{Table, Value};

use crate::check::Check;

pub(crate) fn check(root: &Path, check: Check, violations: &mut Vec<String>) -> io::Result<()> {
    let mut manifest = read(&root.join("Cargo.toml"))?;
    let Some(Value::Table(mut workspace)) = manifest.remove("workspace") else {
        return Err(io::Error::other("Cargo.toml lacks [workspace]"));
    };
    if check.includes(Check::Toolchain) {
        let toolchain = read(&root.join("rust-toolchain.toml"))?;
        let pin = toolchain
            .get("toolchain")
            .and_then(|table| table.get("channel"))
            .and_then(Value::as_str);
        let version = workspace
            .get("package")
            .and_then(|table| table.get("rust-version"))
            .and_then(Value::as_str);
        if !matches!(pin, Some(channel) if exact_version(channel) && Some(channel) == version) {
            violations.push(
                "rust-toolchain.toml must pin the workspace rust-version as MAJOR.MINOR.PATCH"
                    .into(),
            );
        }
    }
    if check.includes(Check::Lints) {
        let xtask = read(&root.join("xtask/Cargo.toml"))?;
        if !matches!(
            xtask.get("lints").and_then(|table| table.get("workspace")),
            Some(Value::Boolean(true))
        ) {
            violations.push("xtask/Cargo.toml must inherit the workspace lints".into());
        }
        if !lints_match(workspace.remove("lints"), manifest.get("lints")) {
            violations.push(
                "Cargo.toml must repeat workspace lints with only unsafe_code changed \
                 from \"forbid\" to \"deny\""
                    .into(),
            );
        }
    }
    Ok(())
}

fn read(path: &Path) -> io::Result<Table> {
    let text = fs::read_to_string(path)?;
    text.parse()
        .map_err(|error| io::Error::other(format!("{}: {error}", path.display())))
}

fn exact_version(version: &str) -> bool {
    let mut parts = version.split('.');
    for _ in 0..3 {
        let Some(part) = parts.next() else {
            return false;
        };
        if part.is_empty()
            || (part.starts_with('0') && part.len() > 1)
            || !part.bytes().all(|byte| byte.is_ascii_digit())
        {
            return false;
        }
    }
    parts.next().is_none()
}

fn lints_match(workspace: Option<Value>, package: Option<&Value>) -> bool {
    let Some(mut expected) = workspace else {
        return false;
    };
    let Some(Value::String(level)) = expected
        .get_mut("rust")
        .and_then(|table| table.get_mut("unsafe_code"))
    else {
        return false;
    };
    if level != "forbid" {
        return false;
    }
    "deny".clone_into(level);
    package == Some(&expected)
}

#[cfg(test)]
mod tests {
    use toml::{Table, Value};

    use crate::manifests;

    #[test]
    fn only_a_full_compiler_version_is_a_pin() {
        assert!(manifests::exact_version("1.100.1"));
        for version in [
            "stable",
            "1.100",
            "1.100.1.0",
            "1.010.1",
            "1.100.",
            "1.100.1-beta",
        ] {
            assert!(
                !manifests::exact_version(version),
                "unexpected pin {version}"
            );
        }
    }

    #[test]
    fn the_only_lint_difference_is_the_native_exception() -> Result<(), toml::de::Error> {
        fn lints(level: &str, docs: &str) -> Result<Value, toml::de::Error> {
            let text = format!("rust.unsafe_code = '{level}'\nrust.missing_docs = '{docs}'");
            Ok(Value::Table(text.parse::<Table>()?))
        }

        let package = lints("deny", "deny")?;
        assert!(manifests::lints_match(
            Some(lints("forbid", "deny")?),
            Some(&package)
        ));
        assert!(!manifests::lints_match(
            Some(lints("deny", "deny")?),
            Some(&package)
        ));
        assert!(!manifests::lints_match(
            Some(lints("forbid", "warn")?),
            Some(&package)
        ));
        assert!(!manifests::lints_match(None, None));
        Ok(())
    }
}
