// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2026 the P4KX contributors

use std::io;

use winreg::enums;
use winreg::transaction::Transaction;
use winreg::{RegKey, RegValue};

use super::super::{self as store, Stage};
use super::{FixtureGuard, FixtureImage, FixtureKeys, FixtureValue, KeyPresence};
use crate::InstallerId;

pub(super) fn capture(guard: &FixtureGuard) -> io::Result<FixtureImage> {
    guard.active()?;
    let transaction =
        Transaction::new().inspect_err(|source| report_capture_failure(Stage::Begin, source))?;
    let result = read(&guard.installer, &transaction)?;
    transaction
        .commit()
        .inspect_err(|source| report_capture_failure(Stage::Commit, source))?;
    Ok(result)
}

fn report_capture_failure(stage: Stage, source: &io::Error) {
    use std::io::Write as _;

    let _written = writeln!(io::stderr().lock(), "Registry capture {stage:?}: {source}");
}

pub(super) fn replace(
    guard: &FixtureGuard,
    expected: &FixtureImage,
    desired: &FixtureImage,
) -> io::Result<FixtureImage> {
    guard.active()?;
    expected.validate()?;
    desired.validate()?;
    let transaction = Transaction::new()?;
    if read(&guard.installer, &transaction)? != *expected {
        return Err(conflict("fixture image changed before replacement"));
    }
    let root = RegKey::predef(enums::HKEY_CURRENT_USER);
    let id = &guard.installer;
    let keys = desired.keys.values();
    let [environment, installer, ownership, invocation] = keys;
    ensure_key(&root, id.parent.as_str(), installer, &transaction)?;
    ensure_key(&root, store::ENVIRONMENT, environment, &transaction)?;
    ensure_key(&root, id.state_key(), ownership, &transaction)?;
    ensure_key(&root, id.binding_key(), invocation, &transaction)?;
    for (key, name, value) in [
        (store::ENVIRONMENT, store::PATH_VALUE, desired.path.as_ref()),
        (id.state_key(), store::STATE_VALUE, desired.state.as_ref()),
        (
            id.state_key(),
            store::SEQUENCE_VALUE,
            desired.sequence.as_ref(),
        ),
        (
            id.binding_key(),
            store::BINDING_VALUE,
            desired.binding.as_ref(),
        ),
    ] {
        write_value(&root, key, name, value, &transaction)?;
    }
    for (key, presence) in [
        (id.binding_key(), invocation),
        (id.state_key(), ownership),
        (id.parent.as_str(), installer),
        (store::ENVIRONMENT, environment),
    ] {
        if presence == KeyPresence::Absent {
            remove_empty(&root, key, &transaction)?;
        }
    }
    let after = read(&guard.installer, &transaction)?;
    if after != *desired {
        return Err(conflict(
            "native Registry did not retain the requested raw image",
        ));
    }
    guard.active()?;
    transaction.commit()?;
    Ok(after)
}

fn read(id: &InstallerId, transaction: &Transaction) -> io::Result<FixtureImage> {
    let root = RegKey::predef(enums::HKEY_CURRENT_USER);
    let environment = open(&root, store::ENVIRONMENT, transaction)?;
    let installer = open(&root, id.parent.as_str(), transaction)?;
    let state = open(&root, id.state_key(), transaction)?;
    let invocation = open(&root, id.binding_key(), transaction)?;
    let keys = FixtureKeys::try_new(
        presence(environment.as_ref()),
        presence(installer.as_ref()),
        presence(state.as_ref()),
        presence(invocation.as_ref()),
    )?;
    FixtureImage::try_new(
        keys,
        read_value(
            environment.as_ref(),
            store::PATH_VALUE,
            store::MAX_PATH_BYTES,
        )?,
        read_value(state.as_ref(), store::STATE_VALUE, store::MAX_STATE_BYTES)?,
        read_value(
            state.as_ref(),
            store::SEQUENCE_VALUE,
            store::MAX_STATE_BYTES,
        )?,
        read_value(
            invocation.as_ref(),
            store::BINDING_VALUE,
            crate::installer::binding::MAX_REGISTRY_BYTES,
        )?,
    )
}

const fn presence(key: Option<&RegKey>) -> KeyPresence {
    if key.is_some() {
        KeyPresence::Present
    } else {
        KeyPresence::Absent
    }
}

fn open(root: &RegKey, key: &str, transaction: &Transaction) -> io::Result<Option<RegKey>> {
    store::open_optional(root, key, transaction, Stage::ReadValue).map_err(io::Error::other)
}

fn read_value(
    key: Option<&RegKey>,
    name: &str,
    maximum: usize,
) -> io::Result<Option<FixtureValue>> {
    let Some(key) = key else {
        return Ok(None);
    };
    Ok(store::read_optional(key, name, maximum)
        .map_err(io::Error::other)?
        .map(|value| FixtureValue {
            kind: value.kind,
            bytes: value.bytes,
        }))
}

fn ensure_key(
    root: &RegKey,
    key: &str,
    presence: KeyPresence,
    transaction: &Transaction,
) -> io::Result<()> {
    if presence == KeyPresence::Present {
        root.create_subkey_transacted_with_flags(key, transaction, store::RIGHTS)?;
    }
    Ok(())
}

fn write_value(
    root: &RegKey,
    key: &str,
    name: &str,
    value: Option<&FixtureValue>,
    transaction: &Transaction,
) -> io::Result<()> {
    let Some(key) = open(root, key, transaction)? else {
        return if value.is_none() {
            Ok(())
        } else {
            Err(conflict("fixture value has no existing key"))
        };
    };
    value.map_or_else(
        || match key.delete_value(name) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            other => other,
        },
        |value| {
            key.set_raw_value(
                name,
                &RegValue {
                    vtype: value.kind.clone(),
                    bytes: value.bytes.as_slice().into(),
                },
            )
        },
    )
}

fn remove_empty(root: &RegKey, key: &str, transaction: &Transaction) -> io::Result<()> {
    let Some(opened) = open(root, key, transaction)? else {
        return Ok(());
    };
    let info = opened.query_info()?;
    if info.sub_keys != 0 || info.values != 0 {
        return Err(conflict(
            "fixture restoration retains an unrelated Registry key value or child",
        ));
    }
    drop(opened);
    root.delete_subkey_transacted_with_flags(key, transaction, enums::KEY_WOW64_64KEY)
}

fn conflict(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
