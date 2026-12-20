// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2026 the msi-path-guard contributors

use std::fs;
use std::io;
use std::path::Path;

use crate::check::Check;

const MAX_LINES: usize = 400;
const HEADER_LINES: usize = 3;
const NOTIFIER: &str = "src/notification_windows.rs";
const NOTIFIER_SHA256: [u8; 32] = [
    0xeb, 0xcf, 0xa0, 0xe5, 0x48, 0x1f, 0xad, 0x02, 0x5c, 0xbd, 0x3c, 0xfd, 0x73, 0xb3, 0xe1, 0x27,
    0xc5, 0x50, 0x8c, 0x7c, 0x87, 0xd3, 0x4f, 0x15, 0x90, 0xe8, 0xf3, 0x9a, 0xd0, 0x3e, 0x67, 0x38,
];

pub(crate) fn check(root: &Path, check: Check, violations: &mut Vec<String>) -> io::Result<()> {
    if check.includes(Check::Lints) {
        use sha2::{Digest as _, Sha256};

        let source = fs::read(root.join(NOTIFIER))?;
        let actual: [u8; 32] = Sha256::digest(source).into();
        if actual != NOTIFIER_SHA256 {
            violations.push(format!(
                "{NOTIFIER}: unreviewed notification implementation ({actual:02x?})"
            ));
        }
        let library = fs::read_to_string(root.join("src/lib.rs"))?;
        if !has_attribute(&library, "#[forbid(unsafe_code)]", "mod installer;") {
            violations.push("src/lib.rs must forbid unsafe code in the installer module".into());
        }
        if !has_attribute(&library, "#[cfg(windows)]", "mod notification_windows;") {
            violations.push("src/lib.rs must gate the notification module on Windows".into());
        }
    }
    visit(root, root, check, violations)
}

fn visit(
    root: &Path,
    directory: &Path,
    check: Check,
    violations: &mut Vec<String>,
) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let file = entry.path();
        if kind.is_dir() {
            if !file.ends_with(".git") && !file.ends_with("target") {
                visit(root, &file, check, violations)?;
            }
        } else if kind.is_file() && file.extension().is_some_and(|ext| ext == "rs") {
            let text = fs::read_to_string(&file)?;
            inspect(file.trim_prefix(root), &text, check, violations);
        }
    }
    Ok(())
}

fn inspect(file: &Path, source: &str, check: Check, violations: &mut Vec<String>) {
    let header = has_header(source);
    if check.includes(Check::Spdx) && !header {
        violations.push(format!("{}: missing SPDX header", file.display()));
    }
    if check.includes(Check::FileSize) {
        let count = source
            .lines()
            .skip(if header { HEADER_LINES } else { 0 })
            .count();
        if count > MAX_LINES {
            violations.push(format!(
                "{}: {count} lines exceed the {MAX_LINES}-line limit",
                file.display()
            ));
        }
    }
    if check.includes(Check::Lints)
        && file != Path::new(NOTIFIER)
        && !file.starts_with("xtask")
        && source.lines().any(overrides_unsafe)
    {
        violations.push(format!(
            "{}: unsafe code lint override outside the notifier",
            file.display()
        ));
    }
}

fn has_header(text: &str) -> bool {
    let mut lines = text.lines();
    lines.next() == Some("// SPDX-License-Identifier: MIT OR Apache-2.0")
        && matches!(
            lines.next(),
            Some(
                "// SPDX-FileCopyrightText: 2026 the P4KX contributors"
                    | "// SPDX-FileCopyrightText: 2026 the msi-path-guard contributors"
            )
        )
        && lines.next() == Some("")
}

fn is_code(line: &str) -> bool {
    !line.is_empty() && !line.starts_with("//")
}

fn has_attribute(source: &str, attribute: &str, declaration: &str) -> bool {
    let mut previous = "";
    let lines = source.lines().map(str::trim).filter(|line| is_code(line));
    for line in lines {
        if line == declaration {
            return previous == attribute;
        }
        previous = line;
    }
    false
}

fn overrides_unsafe(line: &str) -> bool {
    let line = line.trim();
    is_code(line)
        && line.contains("unsafe_code")
        && !matches!(line, "#![forbid(unsafe_code)]" | "#[forbid(unsafe_code)]")
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::check::Check;
    use crate::sources;

    #[test]
    fn both_copyright_notices_require_the_dual_licence_and_blank_line() {
        for project in ["P4KX", "msi-path-guard"] {
            let header = format!(
                "// SPDX-License-Identifier: MIT OR Apache-2.0\r\n\
                 // SPDX-FileCopyrightText: 2026 the {project} contributors\r\n"
            );
            assert!(sources::has_header(&format!("{header}\r\nfn main() {{}}")));
            assert!(!sources::has_header(&format!("{header}fn main() {{}}")));
            assert!(!sources::has_header(&header.replace(" OR Apache-2.0", "")));
        }
    }

    #[test]
    fn the_source_limit_excludes_a_valid_header() {
        let mut source = String::from(
            "// SPDX-License-Identifier: MIT OR Apache-2.0\n\
             // SPDX-FileCopyrightText: 2026 the P4KX contributors\n\n",
        );
        source.push_str(&"fn f() {}\n".repeat(sources::MAX_LINES));
        let mut violations = Vec::new();
        let file = Path::new("src/sample.rs");
        sources::inspect(file, &source, Check::All, &mut violations);
        assert!(violations.is_empty(), "at the limit: {violations:?}");
        source.push_str("fn extra() {}");
        sources::inspect(file, &source, Check::All, &mut violations);
        assert_eq!(violations.len(), 1);
    }

    #[test]
    fn comments_cannot_supply_a_missing_or_misplaced_guard() {
        let guard = "#[forbid(unsafe_code)]";
        let module = "mod installer;";
        assert!(sources::has_attribute(
            &format!("{guard}\n\n{module}"),
            guard,
            module
        ));
        assert!(!sources::has_attribute(
            &format!("// {guard}\n{module}"),
            guard,
            module
        ));
        assert!(!sources::has_attribute(
            &format!("{guard}\nmod other;\n{module}"),
            guard,
            module
        ));
    }

    #[test]
    fn only_the_native_notifier_can_relax_the_lint() {
        let mut violations = Vec::new();
        for path in [sources::NOTIFIER, "src/installer/registry_store.rs"] {
            sources::inspect(
                Path::new(path),
                "#![expect(\n    unsafe_code,\n)]",
                Check::Lints,
                &mut violations,
            );
        }
        assert_eq!(violations.len(), 1);
        assert!(
            violations
                .iter()
                .any(|message| message.contains("registry_store.rs"))
        );
    }
}
