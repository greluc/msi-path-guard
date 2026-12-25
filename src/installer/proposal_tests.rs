// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2026 the P4KX contributors

use crate::installer::arguments::{Command, Invocation, Stage};
use crate::installer::binding::Binding;
use crate::installer::bound_phase;
use crate::installer::driver;
use crate::installer::fault::Fault;
use crate::installer::invocation_nonce::InvocationNonce;
use crate::installer::notification::{Report, Stop};
use crate::installer::proposal;
use crate::installer::raw_path::StringKind;
use crate::installer::reservation;
use crate::installer::reservation_identity::Identity;
use crate::installer::tests::{self, Memory, TestResult};

fn identity(byte: u8) -> Result<Identity, Fault> {
    Ok(Identity {
        product: 1,
        package: 101,
        nonce: InvocationNonce::from_bytes([byte; 32])?,
    })
}

fn store() -> Memory {
    tests::memory(tests::path(";A;;", StringKind::Expandable))
}

#[test]
fn an_abandoned_proposal_blocks_neither_a_reservation_nor_another_proposal() -> TestResult {
    let mut memory = store();
    let before = memory.state.clone();
    proposal::propose(&mut memory, identity(1)?)?;
    assert_eq!(memory.state, before, "a proposal is no ownership state");
    let latest = proposal::propose(&mut memory, identity(2)?)?;
    assert_eq!(
        memory.proposal,
        Some(latest),
        "the latest proposal is the one that MSI finds"
    );
    reservation::create(&mut memory, identity(3)?)?;
    Ok(())
}

#[test]
fn a_captured_proposal_reserves_like_an_early_reservation() -> TestResult {
    let mut proposed = store();
    let binding = proposal::propose(&mut proposed, identity(1)?)?;
    proposal::reserve(&mut proposed, binding)?;
    let mut early = store();
    assert_eq!(reservation::create(&mut early, identity(1)?)?, binding);
    assert_eq!(
        proposed.state, early.state,
        "both ways lead to the same journal"
    );
    Ok(())
}

#[test]
fn a_proposal_expires_once_another_invocation_has_prepared() -> TestResult {
    let mut memory = store();
    let binding = proposal::propose(&mut memory, identity(90)?)?;
    memory.state = tests::installed(memory.state.path.clone())?;
    let before = memory.state.clone();
    assert_eq!(
        proposal::reserve(&mut memory, binding),
        Err(Fault::WrongTransaction),
        "the sequence that the proposal names has passed"
    );
    assert_eq!(memory.state, before, "a refused proposal changes nothing");
    Ok(())
}

#[test]
fn a_reservation_blocks_proposals_and_captured_proposals() -> TestResult {
    let mut memory = store();
    let binding = proposal::propose(&mut memory, identity(1)?)?;
    reservation::create(&mut memory, identity(2)?)?;
    assert_eq!(
        proposal::reserve(&mut memory, binding),
        Err(Fault::PendingReservation)
    );
    assert_eq!(
        proposal::propose(&mut memory, identity(3)?),
        Err(Fault::PendingReservation),
        "the user learns of the block before answering any dialog"
    );
    Ok(())
}

#[test]
fn a_cancelled_proposal_cannot_reserve_again() -> TestResult {
    let mut memory = store();
    let binding = proposal::propose(&mut memory, identity(1)?)?;
    proposal::reserve(&mut memory, binding)?;
    let stage = Stage::Cancel;
    bound_phase::execute(&mut memory, Invocation { stage, binding })?;
    assert_eq!(
        proposal::reserve(&mut memory, binding),
        Err(Fault::InvalidNonce),
        "one nonce authorises one invocation"
    );
    Ok(())
}

#[test]
fn the_commands_draw_one_nonce_for_the_proposal_and_none_for_the_reservation() -> TestResult {
    let mut memory = store();
    let nonce = InvocationNonce::from_bytes([1; 32])?;
    let complete = || {
        Ok(Report {
            stop: Stop::Complete,
            acknowledged: 1,
            vanished: 0,
            excluded_own_process: 0,
            timed_out: 0,
        })
    };
    let propose = Command::Propose {
        product: 1,
        package: 101,
    };
    driver::execute(&mut memory, propose, || Ok(nonce), complete)?;
    let binding: Binding = memory.proposal.ok_or("missing proposal")?;
    driver::execute(
        &mut memory,
        Command::ReserveProposed(binding),
        || Err(crate::installer::invocation_nonce::NonceError::ReservedValue),
        complete,
    )?;
    let reserved = memory.state.reservation.as_ref().ok_or("not reserved")?;
    assert_eq!(reserved.binding(), binding);
    Ok(())
}
