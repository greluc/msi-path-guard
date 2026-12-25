// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2026 the P4KX contributors

use crate::installer::binding::Binding;
use crate::installer::fault::Fault;
use crate::installer::reservation;
use crate::installer::reservation_identity::Identity;
use crate::installer::state::Store;

/// A store that also keeps the latest proposal, outside the ownership state.
pub(crate) trait ProposalStore: Store {
    fn record_proposal(&mut self, binding: Binding) -> Result<(), Self::Error>;
}

/// Records a binding that a later reservation can take up. It blocks no other invocation.
pub(crate) fn propose<S: ProposalStore>(
    store: &mut S,
    identity: Identity,
) -> Result<Binding, S::Error> {
    let binding = reservation::available(&store.load()?.state, identity)?;
    store.record_proposal(binding)?;
    Ok(binding)
}

/// Reserves with the captured binding, unless another invocation has advanced the sequence.
pub(crate) fn reserve<S: Store>(store: &mut S, proposed: Binding) -> Result<(), S::Error> {
    let observed = store.load()?;
    let identity = Identity {
        product: proposed.product,
        package: proposed.package,
        nonce: proposed.nonce,
    };
    if reservation::available(&observed.state, identity)? != proposed {
        return Err(Fault::WrongTransaction.into());
    }
    reservation::create_at(store, &observed, identity)?;
    Ok(())
}
