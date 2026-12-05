//! Typed adaptation of an already masked projection. No authoritative engine input.

mod values;
pub(crate) fn public_phase(phase: crate::engine::nlhe::view::ViewPhase) -> views::Phase {
    values::phase(phase, None).0
}
use super::{
    dto::{scalars, views},
    errors::ProtocolError,
};
use crate::engine::{
    ids::PlayerId,
    nlhe::{
        betting::BettingError,
        evaluator::{Category, evaluate_seven},
        view::PlayerView,
    },
};
use views::HandCategory as Wire;

/// Actor-owned public identity metadata, not inferred from engine account mappings.
#[derive(Debug, Clone)]
pub struct SeatMetadata {
    /// Principal to which these facts belong.
    pub player_id: PlayerId,
    /// Public display label supplied by the room.
    pub display_name: String,
    /// Public guest badge.
    pub guest: bool,
    /// Current connection presence.
    pub connected: bool,
}

/// Existing DTO components for assembly into `RoomSnapshot` by the room owner.
///
/// Intentionally not a new serializable transport root. Room/session/clock fields
/// and persistence-failure overlays must come from the real owning service.
#[derive(Debug, Clone)]
pub struct ProjectedView {
    /// Current dealt hand, not the last completed hand.
    pub hand_id: Option<scalars::HandId>,
    /// Public blind roles frozen for the current dealt hand.
    pub blinds: Option<views::BlindSeats>,
    /// Public seats, with independently supplied identity metadata.
    pub seats: Vec<views::SeatView>,
    /// Already dealt community faces.
    pub board: Vec<views::VisibleCard>,
    /// Contribution pots, never prepared award shares.
    pub pots: Vec<views::PotView>,
    /// Physical chips held for this hand, including any unmatched contribution.
    pub pot_inventory: Option<Vec<super::dto::settings::ChipSelection>>,
    /// Engine progression before any actor-owned pause/failure overlay.
    pub phase: views::Phase,
    /// Acting principal; the actor supplies the actual turn ID and deadline.
    pub actor: Option<scalars::PlayerId>,
    /// Only this recipient's private cards and legal actions.
    pub recipient: views::RecipientView,
    /// Explicit approved public disclosure.
    pub showdown_reveals: Vec<views::ShowdownReveal>,
    /// Pending/committed accounting truth before any storage-failure overlay.
    pub settlement: views::SettlementStatus,
    /// Most recent acknowledged public result, independent of current hand.
    pub last_result: Option<views::CommittedResult>,
}

/// Converts only an allowlisted engine view, never a hand, deal or prepared outcome.
/// # Errors
/// Missing room metadata or impossible internal conversion returns sanitized `Internal`.
pub fn encode_view(
    view: PlayerView,
    metadata: &[SeatMetadata],
) -> Result<ProjectedView, ProtocolError> {
    let (phase, settlement) = values::phase(view.phase, view.hand_id);
    let board = view.board;
    Ok(ProjectedView {
        hand_id: view.hand_id.map(Into::into),
        blinds: view
            .blinds
            .map(|blinds| {
                Ok::<_, ProtocolError>(views::BlindSeats {
                    small: values::seat_index(blinds.small)?,
                    big: values::seat_index(blinds.big)?,
                })
            })
            .transpose()?,
        seats: view
            .seats
            .iter()
            .map(|seat| {
                let facts = metadata
                    .iter()
                    .find(|facts| facts.player_id == seat.player_id)
                    .ok_or(ProtocolError::Internal {})?;
                values::seat(seat, facts)
            })
            .collect::<Result<_, _>>()?,
        board: board
            .iter()
            .copied()
            .map(values::card)
            .collect::<Result<_, _>>()?,
        pots: view
            .pots
            .into_iter()
            .map(|pot| views::PotView {
                amount: pot.amount().into(),
                eligible_player_ids: pot.eligible().iter().copied().map(Into::into).collect(),
            })
            .collect(),
        pot_inventory: view
            .pot_inventory
            .as_ref()
            .map(values::inventory)
            .transpose()?,
        phase,
        actor: view.actor.map(Into::into),
        recipient: views::RecipientView {
            player_id: view.recipient.into(),
            own_cards: view
                .own_cards
                .into_iter()
                .map(values::card)
                .collect::<Result<_, _>>()?,
            legal_actions: values::legal_actions(view.legal_actions),
        },
        showdown_reveals: view
            .showdown_reveals
            .into_iter()
            .map(|reveal| {
                let [flop_first, flop_second, flop_third, turn, river] = board.as_slice() else {
                    return Err(ProtocolError::Internal {});
                };
                let [first, second] = reveal.cards;
                let rank = evaluate_seven(&[
                    *flop_first,
                    *flop_second,
                    *flop_third,
                    *turn,
                    *river,
                    first,
                    second,
                ])
                .map_err(|_| ProtocolError::Internal {})?;
                let category = match rank.category() {
                    Category::HighCard => Wire::HighCard {},
                    Category::Pair => Wire::Pair {},
                    Category::TwoPair => Wire::TwoPair {},
                    Category::ThreeOfAKind => Wire::ThreeOfAKind {},
                    Category::Straight => Wire::Straight {},
                    Category::Flush => Wire::Flush {},
                    Category::FullHouse => Wire::FullHouse {},
                    Category::FourOfAKind => Wire::FourOfAKind {},
                    Category::StraightFlush => Wire::StraightFlush {},
                };
                Ok(views::ShowdownReveal {
                    player_id: reveal.player_id.into(),
                    category,
                    cards: reveal
                        .cards
                        .into_iter()
                        .map(values::card)
                        .collect::<Result<_, _>>()?,
                })
            })
            .collect::<Result<_, ProtocolError>>()?,
        settlement,
        last_result: view.last_result.map(values::result),
    })
}

/// Removes diagnostic values from every betting rejection before transport encoding.
#[must_use]
pub const fn betting_error(error: &BettingError) -> ProtocolError {
    match error {
        BettingError::NoHand | BettingError::BettingComplete => ProtocolError::StaleHand {},
        BettingError::UnknownPlayer => ProtocolError::Forbidden {},
        BettingError::OutOfTurn => ProtocolError::StaleTurn {},
        BettingError::InsufficientStack => ProtocolError::InsufficientChips {},
        BettingError::UnexpectedPayment | BettingError::Chips(_) => {
            ProtocolError::InvalidPaymentSelection {}
        }
        BettingError::MissingSolver
        | BettingError::Money(_)
        | BettingError::Deck(_)
        | BettingError::Bounds(_)
        | BettingError::Settlement(_) => ProtocolError::Internal {},
        BettingError::CheckFacingWager
        | BettingError::CallWithoutWager
        | BettingError::BetFacingWager
        | BettingError::RaiseWithoutWager
        | BettingError::BelowMinimum
        | BettingError::RaiseClosed
        | BettingError::DrySidePot => ProtocolError::IllegalAction {},
    }
}

/// Sanitizes receipt/invariant failures, including errors containing account IDs.
#[must_use]
pub const fn engine_error(error: &crate::engine::errors::EngineError) -> ProtocolError {
    use crate::engine::errors::EngineError;
    match error {
        EngineError::UnknownParticipant(_) => ProtocolError::Forbidden {},
        EngineError::HandInProgress => ProtocolError::SettlementPending {},
        EngineError::HandNotPlaying | EngineError::HandIdReused => ProtocolError::StaleHand {},
        EngineError::IllegalAction | EngineError::InvalidBounds => ProtocolError::IllegalAction {},
        EngineError::EmptyParticipants
        | EngineError::DuplicatePlayer(_)
        | EngineError::DuplicateUser(_)
        | EngineError::ParticipantSnapshotMismatch
        | EngineError::OutcomeNotPending
        | EngineError::OutcomeIdentityMismatch
        | EngineError::ValueNotConserved
        | EngineError::InvalidCredits
        | EngineError::Money(_) => ProtocolError::Internal {},
    }
}
