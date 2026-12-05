//! Hand lifecycle, seating, and committed table state.

mod completion;
mod hand;
mod rebuy;
pub use hand::{HandPlayer, HandState};
pub use rebuy::RebuyError;

use super::{
    betting::{BettingError, BettingRound, progress},
    deal::Deal,
    deck::{Deck, DeckError},
    seating::{Availability, Positions, SeatIndex, SeatedPlayer, SeatingError},
    settlement::{PreparedOutcome, SettlementError, SettlementPlan, TerminalPreparation},
};
use crate::engine::{
    chips::{ChangeTable, ChipConfig, ChipError},
    errors::EngineError,
    ids::HandId,
    lifecycle::HandLifecycle,
    money::{ChipAmount, MoneyError},
    outcome::GameOutcome,
    participants::HandStart,
    types::{MAX_ROOM_CIRCULATING_VALUE, SeatCount},
};
use rand::{TryCryptoRng, rngs::OsRng};

/// One hand identity and its borrowed, off-runtime prepared inventory solvers.
#[derive(Debug, Clone, Copy)]
pub struct HandPreparation<'a> {
    hand_id: HandId,
    solvers: &'a [&'a ChangeTable],
}

impl<'a> HandPreparation<'a> {
    /// Binds a fresh identity to prepared tables; numeric-only hands use an empty slice.
    #[must_use]
    pub const fn new(hand_id: HandId, solvers: &'a [&'a ChangeTable]) -> Self {
        Self { hand_id, solvers }
    }
}

/// Typed rejection of an atomic hand or roster change.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StartError {
    /// At least two ready positive stacks are required.
    #[error("insufficient eligible players")]
    InsufficientPlayers,
    /// Current dealt participants remain frozen until settlement.
    #[error("hand already in progress")]
    HandInProgress,
    /// An active hand's seat cannot be removed or reassigned.
    #[error("dealt participant is locked")]
    ParticipantLocked,
    /// An undealt seat was requested.
    #[error("unknown seat")]
    UnknownSeat,
    /// Physical blind payment needs a prebuilt matching change table.
    #[error("missing prepared inventory solver")]
    MissingSolver,
    /// The entire roster exceeds the finite room value cap.
    #[error("room circulating value limit exceeded")]
    CirculatingLimit,
    /// Invalid physical seating or inventory facts.
    #[error(transparent)]
    Seating(#[from] SeatingError),
    /// Invalid principal/account snapshot.
    #[error(transparent)]
    Participants(#[from] EngineError),
    /// Checked numeric arithmetic failed.
    #[error(transparent)]
    Money(#[from] MoneyError),
    /// Checked physical payment failed.
    #[error(transparent)]
    Chips(#[from] ChipError),
    /// Secure entropy or consuming deck failed.
    #[error(transparent)]
    Deck(#[from] DeckError),
    /// Initial blind-only betting progression failed before publication.
    #[error(transparent)]
    Betting(#[from] BettingError),
    /// Immediate blind-only resolution could not prepare exact final inventories.
    #[error(transparent)]
    Settlement(#[from] SettlementError),
}

/// Synchronous table state used by the room's poker engine.
///
/// During play, `hand` owns authoritative balances. `seats` retains admission /
/// next-hand metadata, not a second spendable balance. Exact-identity commit
/// synchronizes balances and retains prior positions before permitting start.
#[derive(Debug)]
pub struct NlheState {
    pub(super) seats: Vec<Option<SeatedPlayer>>,
    pub(super) config: ChipConfig,
    pub(super) hand: Option<HandState>,
    pub(super) previous: Option<Positions>,
    pub(super) lifecycle: HandLifecycle<PreparedOutcome>,
    pub(super) last_result: Option<super::view::CommittedResult>,
    pub(super) sliced_settlement: bool,
    pub(super) settlement_plan: Option<Box<SettlementPlan>>,
}

impl NlheState {
    /// Constructs between hands from validated settings and the last committed anchors.
    /// Use None before the first hand; an active table cannot be restarted by this API.
    #[must_use]
    pub fn new(count: SeatCount, config: ChipConfig, previous: Option<Positions>) -> Self {
        Self {
            seats: (0..count.value()).map(|_| None).collect(),
            config,
            hand: None,
            previous,
            lifecycle: HandLifecycle::default(),
            last_result: None,
            sliced_settlement: false,
            settlement_plan: None,
        }
    }

    /// Pre-hand membership facts and next-hand reservations at stable indices.
    #[must_use]
    pub fn seats(&self) -> &[Option<SeatedPlayer>] {
        &self.seats
    }
    /// Current immutable participant facts and authoritative dealt balances.
    #[must_use]
    pub const fn hand(&self) -> Option<&HandState> {
        self.hand.as_ref()
    }

    /// Changes an undealt seat, including reserving a vacancy during play.
    /// Leaving a dealt hand requires later betting/settlement handling, not erasure.
    /// # Errors
    /// Rejects active-seat replacement, out-of-range seats, duplicate identities or cap overflow.
    pub fn set_seat(
        &mut self,
        seat: SeatIndex,
        player: Option<SeatedPlayer>,
    ) -> Result<(), StartError> {
        if self.lifecycle.committed().is_none()
            && self
                .hand
                .as_ref()
                .is_some_and(|hand| hand.players().iter().any(|player| player.seat() == seat))
        {
            return Err(StartError::ParticipantLocked);
        }
        let mut candidate = self.seats.clone();
        *candidate
            .get_mut(seat.value())
            .ok_or(SeatingError::InvalidSeat)? = player;
        Self::validate_roster(&candidate)?;
        self.seats = candidate;
        Ok(())
    }

    /// Changes next-hand eligibility only; current participation remains frozen.
    /// # Errors
    /// Rejects out-of-range or vacant seats.
    pub fn set_availability(
        &mut self,
        seat: SeatIndex,
        availability: Availability,
    ) -> Result<(), StartError> {
        self.seats
            .get_mut(seat.value())
            .and_then(Option::as_mut)
            .ok_or(StartError::UnknownSeat)?
            .availability = availability;
        Ok(())
    }

    /// Starts with fallible OS-backed cryptographic entropy and prepared solvers.
    /// # Errors
    /// Refuses an active hand, invalid roster, insufficient players, payment or entropy failure without mutation.
    pub fn start_hand(&mut self, preparation: HandPreparation<'_>) -> Result<(), StartError> {
        self.start_hand_with_entropy(preparation, &mut OsRng)
    }

    /// Trusted constructor seam for entropy fixtures, never public seed configuration.
    /// Solvers are prepared by the service off runtime; this path never builds DP tables.
    /// # Errors
    /// Same atomic rejection contract as [`Self::start_hand`], including partial entropy failure.
    pub fn start_hand_with_entropy(
        &mut self,
        preparation: HandPreparation<'_>,
        entropy: &mut impl TryCryptoRng,
    ) -> Result<(), StartError> {
        if self.hand.is_some() && self.lifecycle.committed().is_none() {
            return Err(StartError::HandInProgress);
        }
        if self
            .lifecycle
            .committed()
            .is_some_and(|outcome| outcome.settlement().identity().hand_id() == preparation.hand_id)
        {
            return Err(EngineError::HandIdReused.into());
        }
        Self::validate_roster(&self.seats)?;
        let eligible = self
            .seats
            .iter()
            .enumerate()
            .filter_map(|(index, player)| {
                player
                    .as_ref()
                    .filter(|player| player.eligible())
                    .map(|player| (index, player))
            })
            .map(|(index, player)| Ok((SeatIndex::new(index)?, player)))
            .collect::<Result<Vec<_>, StartError>>()?;
        if eligible.len() < 2 {
            return Err(StartError::InsufficientPlayers);
        }
        let active: Vec<_> = eligible.iter().map(|(seat, _)| *seat).collect();
        let positions = Positions::advance(&active, self.previous)?;
        let snapshot = HandStart::new(
            preparation.hand_id,
            eligible
                .iter()
                .map(|(_, player)| player.participant())
                .collect(),
        )?;
        let mut players = Vec::with_capacity(eligible.len());
        for (seat, source) in eligible {
            let mut player = HandPlayer::new(seat, source);
            if seat == positions.small_blind() {
                player.post_blind(self.config.bounds().small_blind, preparation.solvers)?;
            }
            if seat == positions.big_blind() {
                player.post_blind(self.config.bounds().big_blind, preparation.solvers)?;
            }
            players.push(player);
        }
        let deal = Deal::new(
            Deck::with_entropy(entropy)?,
            &positions.dealing_order(&active),
        )?;
        let betting = BettingRound::new(self.config.bounds().big_blind, positions);
        let mut hand = HandState {
            snapshot,
            positions,
            players,
            deal,
            betting,
        };
        let players = hand.players.clone();
        progress(&mut hand, players, betting)?;
        let terminal =
            TerminalPreparation::at_terminal(&hand, preparation.solvers, self.sliced_settlement)?;
        let mut lifecycle = HandLifecycle::default();
        lifecycle.start(hand.snapshot.clone())?;
        let plan = match terminal {
            Some(TerminalPreparation::Ready(outcome)) => {
                lifecycle.resolve(outcome)?;
                None
            }
            Some(TerminalPreparation::Planning(plan)) => Some(plan),
            None => None,
        };
        self.lifecycle = lifecycle;
        self.settlement_plan = plan;
        self.hand = Some(hand);
        Ok(())
    }

    fn validate_roster(seats: &[Option<SeatedPlayer>]) -> Result<(), StartError> {
        let participants: Vec<_> = seats
            .iter()
            .flatten()
            .map(SeatedPlayer::participant)
            .collect();
        let total = participants
            .iter()
            .try_fold(ChipAmount::ZERO, |total, player| {
                total.checked_add(player.starting_stack())
            })?;
        if total.value() > MAX_ROOM_CIRCULATING_VALUE {
            return Err(StartError::CirculatingLimit);
        }
        if !participants.is_empty() {
            HandStart::new(HandId::from_uuid(uuid::Uuid::nil()), participants)?;
        }
        Ok(())
    }
}
