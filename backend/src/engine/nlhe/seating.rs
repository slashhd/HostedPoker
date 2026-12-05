//! Stable physical seats and moving-active-button cash-table positions.

use crate::engine::{chips::Inventory, participants::Participant};

/// Invalid physical seating or too few eligible players.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SeatingError {
    /// Seat is outside the configured table or the 0..10 domain.
    #[error("invalid seat index")]
    InvalidSeat,
    /// Positions need at least two distinct eligible seats.
    #[error("at least two distinct eligible seats required")]
    InvalidParticipants,
    /// Numeric stack and physical inventory disagree.
    #[error("inventory does not equal stack")]
    InventoryMismatch,
}

/// Zero-based physical index, never compacted when seats become vacant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SeatIndex(usize);

impl SeatIndex {
    /// Parses an index in the largest supported ten-seat table.
    /// # Errors
    /// Returns [`SeatingError::InvalidSeat`] for indices above nine.
    pub const fn new(value: usize) -> Result<Self, SeatingError> {
        if value < 10 {
            Ok(Self(value))
        } else {
            Err(SeatingError::InvalidSeat)
        }
    }

    /// Stable zero-based index.
    #[must_use]
    pub const fn value(self) -> usize {
        self.0
    }
}

/// Eligibility for the next hand; changing it never rewrites a dealt hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Availability {
    /// Ready to participate with a positive stack.
    Ready,
    /// Has not elected to play yet.
    Waiting,
    /// Explicitly excluded until sitting back in.
    SittingOut,
}

/// Authorized room facts before a hand, including optional physical chips.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeatedPlayer {
    pub(super) participant: Participant,
    pub(super) inventory: Option<Inventory>,
    pub(super) availability: Availability,
}

impl SeatedPlayer {
    /// Checks physical/numeric agreement without reapplying admission minimums.
    /// Existing stacks may lawfully be shorter than either blind.
    /// # Errors
    /// Rejects an inventory whose value differs from the supplied stack.
    pub fn new(
        participant: Participant,
        inventory: Option<Inventory>,
        availability: Availability,
    ) -> Result<Self, SeatingError> {
        if inventory
            .as_ref()
            .is_some_and(|chips| chips.value() != participant.starting_stack())
        {
            return Err(SeatingError::InventoryMismatch);
        }
        Ok(Self {
            participant,
            inventory,
            availability,
        })
    }

    /// Frozen identity mapping and pre-hand balance supplied by the room.
    #[must_use]
    pub const fn participant(&self) -> Participant {
        self.participant
    }

    /// Physical inventory, absent in numeric-only rooms.
    #[must_use]
    pub const fn inventory(&self) -> Option<&Inventory> {
        self.inventory.as_ref()
    }

    /// Explicit next-hand availability, independent of the current stack.
    #[must_use]
    pub const fn availability(&self) -> Availability {
        self.availability
    }

    /// Whether this seat may be dealt into the next hand.
    #[must_use]
    pub const fn eligible(&self) -> bool {
        let ready = match self.availability {
            Availability::Ready => true,
            Availability::Waiting | Availability::SittingOut => false,
        };
        ready && self.participant.starting_stack().value() > 0
    }
}

/// Position anchors from a successfully started hand.
///
/// First hand: lowest eligible index is button. Later multiway hands move the
/// button to the next eligible seat clockwise. For heads-up, advance the BB
/// clockwise from the prior BB and give the other seat button/SB. This includes
/// transitions from multiway and avoids repeating the surviving BB. No dead
/// button, missed-blind debt or tournament penalty is imposed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Positions {
    button: SeatIndex,
    small_blind: SeatIndex,
    big_blind: SeatIndex,
}

impl Positions {
    /// Computes cash-table positions over distinct eligible physical indices.
    /// # Errors
    /// Rejects fewer than two seats or any duplicate seat.
    pub fn advance(active: &[SeatIndex], previous: Option<Self>) -> Result<Self, SeatingError> {
        let mut seats = active.to_vec();
        seats.sort_unstable();
        seats.dedup();
        if seats.len() < 2 || seats.len() != active.len() {
            return Err(SeatingError::InvalidParticipants);
        }
        let first = *seats.first().ok_or(SeatingError::InvalidParticipants)?;
        let next = |anchor| {
            seats
                .iter()
                .copied()
                .find(|seat| *seat > anchor)
                .unwrap_or(first)
        };
        let (button, small_blind, big_blind) = if seats.len() == 2 {
            let big_blind = previous.map_or_else(|| next(first), |prior| next(prior.big_blind));
            let button = next(big_blind);
            (button, button, big_blind)
        } else {
            let button = previous.map_or(first, |prior| next(prior.button));
            let small_blind = next(button);
            (button, small_blind, next(small_blind))
        };
        Ok(Self {
            button,
            small_blind,
            big_blind,
        })
    }

    /// Button; also the small blind when heads-up.
    #[must_use]
    pub const fn button(self) -> SeatIndex {
        self.button
    }
    /// Forced small-blind seat.
    #[must_use]
    pub const fn small_blind(self) -> SeatIndex {
        self.small_blind
    }
    /// Forced big-blind seat, even when its stack cannot cover the full blind.
    #[must_use]
    pub const fn big_blind(self) -> SeatIndex {
        self.big_blind
    }
    /// First positional preflop candidate is the SB at every table size;
    /// betting skips players unable to act.
    #[must_use]
    pub const fn preflop_first(self) -> SeatIndex {
        self.small_blind
    }
    /// First positional postflop candidate; the house rule starts with the SB,
    /// including heads-up. Betting skips players unable to act.
    #[must_use]
    pub const fn postflop_first(self) -> SeatIndex {
        self.small_blind
    }

    /// One clockwise orbit left of button; heads-up BB receives the first card.
    #[must_use]
    pub fn dealing_order(self, active: &[SeatIndex]) -> Vec<SeatIndex> {
        let mut seats = active.to_vec();
        seats.sort_unstable_by_key(|seat| (seat.0 <= self.button.0, seat.0));
        seats
    }
}
