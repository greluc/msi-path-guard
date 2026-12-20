// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2026 the P4KX contributors

use std::ffi::OsString;
use std::fmt;

use crate::InstallerId;
use crate::installer::driver::DriverError;
use crate::installer::fault::Fault;
use crate::installer::invocation_nonce::InvocationNonce;
use crate::installer::notification::{Failure, Report};
use crate::installer::registry_adapter::{AdapterFault, Registry};

/// A private installer failure retaining its typed original cause.
pub(crate) struct Error {
    kind: ErrorKind,
}

enum ErrorKind {
    Arguments(Fault),
    Operation(DriverError<AdapterFault>),
}

impl Error {
    /// Returns the private status of an outstanding reservation or a native Registry failure.
    #[must_use]
    pub(crate) fn registry_process_status(&self) -> Option<i32> {
        const PENDING_RESERVATION: i32 = 0x5000_0001;
        match &self.kind {
            ErrorKind::Operation(DriverError::Store(AdapterFault::Registry(error))) => {
                error.process_status()
            }
            ErrorKind::Operation(DriverError::Store(AdapterFault::Core(
                Fault::PendingReservation,
            ))) => Some(PENDING_RESERVATION),
            _ => None,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            ErrorKind::Arguments(error) => fmt::Display::fmt(error, formatter),
            ErrorKind::Operation(error) => fmt::Display::fmt(error, formatter),
        }
    }
}

impl fmt::Debug for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, formatter)
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.kind {
            ErrorKind::Arguments(error) => Some(error),
            ErrorKind::Operation(error) => Some(error),
        }
    }
}

/// Executes one private MSI phase with the fixed environment notifier.
///
/// # Errors
/// Returns malformed arguments, ownership, randomness, Registry or notification failures.
pub(crate) fn execute(
    installer: &InstallerId,
    arguments: impl IntoIterator<Item = OsString>,
    notify: impl FnMut() -> Result<Report, Failure>,
) -> Result<(), Error> {
    use std::os::windows::ffi::OsStrExt as _;
    let words = arguments.into_iter().map(|argument| {
        argument
            .encode_wide()
            .take(crate::installer::arguments::MAX_ARGUMENT_WORDS + 1)
            .collect()
    });
    let command = crate::installer::arguments::parse(words).map_err(|error| Error {
        kind: ErrorKind::Arguments(error),
    })?;
    crate::installer::driver::execute(
        &mut Registry { installer },
        command,
        InvocationNonce::generate,
        notify,
    )
    .map_err(|error| Error {
        kind: ErrorKind::Operation(error),
    })
}

#[cfg(test)]
mod tests {
    use super::{AdapterFault, DriverError, Error, ErrorKind};
    use crate::installer::fault::Fault;

    #[test]
    fn pending_reservations_have_a_distinct_process_status() {
        for (fault, status) in [
            (Fault::PendingReservation, Some(0x5000_0001)),
            (Fault::PendingTransaction, None),
            (Fault::WrongTransaction, None),
        ] {
            let error = Error {
                kind: ErrorKind::Operation(DriverError::Store(AdapterFault::Core(fault))),
            };
            assert_eq!(error.registry_process_status(), status, "{fault:?}");
        }
    }
}
