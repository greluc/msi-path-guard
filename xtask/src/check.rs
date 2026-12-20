// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2026 the msi-path-guard contributors

use std::io;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Check {
    All,
    Spdx,
    FileSize,
    Lints,
    Toolchain,
    Licences,
}

impl Check {
    pub(crate) fn parse(mut arguments: impl Iterator<Item = String>) -> io::Result<Self> {
        match (arguments.next().as_deref(), arguments.next()) {
            (None, None) => Ok(Self::All),
            (Some("spdx"), None) => Ok(Self::Spdx),
            (Some("file-size"), None) => Ok(Self::FileSize),
            (Some("lints"), None) => Ok(Self::Lints),
            (Some("toolchain"), None) => Ok(Self::Toolchain),
            (Some("licences"), None) => Ok(Self::Licences),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "usage: cargo xtask [spdx|file-size|lints|toolchain|licences]",
            )),
        }
    }

    pub(crate) fn includes(self, check: Self) -> bool {
        self == Self::All || self == check
    }
}

#[cfg(test)]
mod tests {
    use super::Check;

    #[test]
    fn runs_every_check_by_default_and_rejects_unknown_arguments() -> std::io::Result<()> {
        assert_eq!(Check::parse(std::iter::empty())?, Check::All);
        assert!(Check::parse(["unknown".into()].into_iter()).is_err());
        assert!(Check::parse(["spdx".into(), "extra".into()].into_iter()).is_err());
        Ok(())
    }
}
