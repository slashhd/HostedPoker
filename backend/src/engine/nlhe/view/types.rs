use super::CommittedResult;
use crate::engine::{
    cards::Card,
    chips::Inventory,
    ids::{HandId, PlayerId},
    money::ChipAmount,
    nlhe::{
        betting::LegalActions,
        pots::Pot,
        seating::{Availability, SeatIndex, SeatedPlayer},
    },
    types::Street,
};

/// Engine progression only. Room pause, storage failure and clock belong to the actor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewPhase {
    /// No hand has started.
    Waiting,
    /// Betting is still live.
    Playing(Street),
    /// Betting ended; balances still exclude prepared awards.
    Settling,
    /// Exact prepared balances have been acknowledged and published.
    ResultDisplay,
}

/// Public participation, independent of next-hand availability for dealt players.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeatStatus {
    /// Undealt reservation or waiting player.
    Waiting,
    /// Explicit next-hand sit-out, not dealt in this hand.
    SittingOut,
    /// Live participant able to wager.
    Active,
    /// Folded participant, whose cards remain private.
    Folded,
    /// Live participant with no remaining wagerable stack.
    AllIn,
}

/// Public numeric seat facts; no account mapping or private cards.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicSeat {
    /// Stable physical index.
    pub seat: SeatIndex,
    /// Public principal, not a credential.
    pub player_id: PlayerId,
    /// Current hand participation or undealt availability.
    pub status: SeatStatus,
    /// Authoritative remaining balance, never pending final balance.
    pub stack: ChipAmount,
    /// Current-street contribution.
    pub street_commitment: ChipAmount,
    /// Held whole-hand contribution.
    pub hand_commitment: ChipAmount,
    /// Public remaining physical chips, when enabled.
    pub inventory: Option<Inventory>,
}

impl From<(SeatIndex, &SeatedPlayer)> for PublicSeat {
    fn from((seat, player): (SeatIndex, &SeatedPlayer)) -> Self {
        Self {
            seat,
            player_id: player.participant().player_id(),
            status: match player.availability {
                Availability::Ready | Availability::Waiting => SeatStatus::Waiting,
                Availability::SittingOut => SeatStatus::SittingOut,
            },
            stack: player.participant().starting_stack(),
            street_commitment: ChipAmount::ZERO,
            hand_commitment: ChipAmount::ZERO,
            inventory: player.inventory().cloned(),
        }
    }
}

/// Approved contested-showdown disclosure, never an arbitrary show request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShowdownReveal {
    /// Non-folded dealt principal.
    pub player_id: PlayerId,
    /// Exactly the participant's two cards.
    pub cards: [Card; 2],
}

/// Public forced-blind assignments frozen for the dealt hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlindSeats {
    /// Small-blind physical seat, also the button heads-up.
    pub small: SeatIndex,
    /// Big-blind physical seat, including short all-in blinds.
    pub big: SeatIndex,
}

/// Allowlisted engine projection. Only the protocol adapter serializes visible faces.
/// No authoritative state, dealing object or prepared outcome is reachable here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerView {
    /// Separately authorized recipient; authorization is the caller's responsibility.
    pub recipient: PlayerId,
    /// Current hand identity, distinct from the last committed result.
    pub hand_id: Option<HandId>,
    /// Dealt-hand blind roles, absent only when there is no hand.
    pub blinds: Option<BlindSeats>,
    /// Engine-owned progression.
    pub phase: ViewPhase,
    /// Public authoritative balances at stable occupied seats.
    pub seats: Vec<PublicSeat>,
    /// Already dealt community cards only.
    pub board: Vec<Card>,
    /// Contribution layers excluding unmatched excess, without awards.
    pub pots: Vec<Pot>,
    /// Actual physical chips held until settlement is committed, including excess.
    pub pot_inventory: Option<Inventory>,
    /// Dealt recipient's cards, even if folded; empty for undealt recipients.
    pub own_cards: Vec<Card>,
    /// Present only for this recipient's live action opportunity.
    pub legal_actions: Option<LegalActions>,
    /// Public acting principal without room turn identity or deadline.
    pub actor: Option<PlayerId>,
    /// All and only non-folded participants at terminal contested showdown.
    pub showdown_reveals: Vec<ShowdownReveal>,
    /// Last acknowledged result, retained across later hand starts and settlements.
    pub last_result: Option<CommittedResult>,
}
