// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2026 the msi-path-guard contributors

use std::fs;
use std::io;
use std::path::Path;

pub(crate) fn check(root: &Path, violations: &mut Vec<String>) -> io::Result<()> {
    for name in ["LICENSE-MIT", "LICENSE-APACHE"] {
        let plain = fs::read_to_string(root.join(name))?;
        let markdown = fs::read_to_string(root.join(format!("{name}.md")))?;
        if !same_words(&plain, &markdown) {
            violations.push(format!("{name}.md differs in wording from {name}"));
        }
    }
    Ok(())
}

fn same_words(plain: &str, markdown: &str) -> bool {
    let words = markdown.lines().flat_map(|line| {
        let trimmed = line.trim_start();
        let body = trimmed.trim_start_matches('#');
        body.strip_prefix(' ').unwrap_or(trimmed).split_whitespace()
    });
    plain.split_whitespace().eq(words)
}

#[cfg(test)]
mod tests {
    use crate::licences;

    #[test]
    fn headings_and_line_wraps_preserve_the_words() {
        let plain = "Licence\n1. Terms\nTerms of use";
        assert!(licences::same_words(
            plain,
            "# Licence\n## 1. Terms\n\nTerms of\nuse\n"
        ));
        assert!(!licences::same_words(
            plain,
            "# Licence\n## Terms\nTerms of use"
        ));
        assert!(!licences::same_words(
            plain,
            "# Licence\n## 1. Terms\nTerms of use #"
        ));
    }
}
