// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2026 the P4KX contributors

/// A product family's fixed, per-user Registry locations.
#[derive(Debug)]
pub struct InstallerId {
    #[cfg(all(windows, feature = "native-fixtures"))]
    pub(crate) parent: String,
    state: String,
    binding: String,
    proposal: String,
}

impl PartialEq for InstallerId {
    fn eq(&self, other: &Self) -> bool {
        self.state.eq_ignore_ascii_case(&other.state)
    }
}

impl Eq for InstallerId {}

/// A product identifier outside the supported ASCII grammar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidInstallerId;

impl std::fmt::Display for InvalidInstallerId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(
            "invalid installer ID (expected 1–64 ASCII letters, digits or internal - and _)",
        )
    }
}

impl std::error::Error for InvalidInstallerId {}

impl InstallerId {
    /// Derives the Registry keys from one stable, case-insensitive product identifier.
    ///
    /// # Errors
    /// Rejects IDs outside 1–64 ASCII letters, digits, hyphens and underscores or without
    /// an alphanumeric first and last byte.
    pub fn try_new(id: &str) -> Result<Self, InvalidInstallerId> {
        const MAX_ID_BYTES: usize = 64;
        let bytes = id.as_bytes();
        if bytes.len() > MAX_ID_BYTES
            || !bytes.first().is_some_and(u8::is_ascii_alphanumeric)
            || !bytes.last().is_some_and(u8::is_ascii_alphanumeric)
            || !bytes
                .iter()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        {
            return Err(InvalidInstallerId);
        }

        let parent = format!(r"Software\{id}-Installer");
        let state = format!(r"{parent}\PathOwnership");
        let binding = format!(r"{state}\Invocation");
        let proposal = format!(r"{state}\Proposal");
        Ok(Self {
            #[cfg(all(windows, feature = "native-fixtures"))]
            parent,
            state,
            binding,
            proposal,
        })
    }

    /// Returns the HKCU subkey for the ownership journal and sequence in the 64-bit view.
    #[must_use]
    pub fn state_key(&self) -> &str {
        &self.state
    }

    /// Returns the HKCU subkey for the MSI search for `Binding` in the 64-bit view.
    #[must_use]
    pub fn binding_key(&self) -> &str {
        &self.binding
    }

    /// Returns the HKCU subkey for the MSI search for a proposed `Binding` in the 64-bit view.
    #[must_use]
    pub fn proposal_key(&self) -> &str {
        &self.proposal
    }
}

#[cfg(test)]
mod tests {
    use super::{InstallerId, InvalidInstallerId};

    #[test]
    fn product_families_use_distinct_stable_keys() -> Result<(), InvalidInstallerId> {
        let first = InstallerId::try_new("P4KX")?;
        assert_eq!(first.state_key(), r"Software\P4KX-Installer\PathOwnership");
        assert_eq!(
            first.binding_key(),
            r"Software\P4KX-Installer\PathOwnership\Invocation"
        );
        assert_eq!(
            first.proposal_key(),
            r"Software\P4KX-Installer\PathOwnership\Proposal"
        );
        let second = InstallerId::try_new("ExampleTools")?;
        assert_eq!(
            second.binding_key(),
            r"Software\ExampleTools-Installer\PathOwnership\Invocation"
        );
        assert_ne!(first, second);
        assert!(InstallerId::try_new("Example-Tools_2").is_ok());
        assert!(InstallerId::try_new(&"a".repeat(64)).is_ok());
        Ok(())
    }

    #[test]
    fn case_only_variants_share_one_registry_namespace() -> Result<(), InvalidInstallerId> {
        let mixed = InstallerId::try_new("ExampleTools")?;
        let lower = InstallerId::try_new("exampletools")?;
        assert_eq!(mixed, lower);
        assert!(
            mixed
                .binding_key()
                .eq_ignore_ascii_case(lower.binding_key())
        );
        Ok(())
    }

    #[test]
    fn an_id_cannot_select_an_arbitrary_registry_path() {
        for id in [
            "",
            ".",
            "..",
            r"a\b",
            "a/b",
            "a\0b",
            "a.b",
            "_a",
            "a-",
            "a b",
            "Ä",
            &"a".repeat(65),
        ] {
            assert_eq!(
                InstallerId::try_new(id),
                Err(InvalidInstallerId),
                "accepted {id:?}"
            );
        }
    }
}
