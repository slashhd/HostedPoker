//! Explicit recipient projections, never complete engine state or pending outcomes.

use super::{
    counts::{OccupiedSeats, SeatIndex},
    scalars::{
        ChipAmount, HandId, IncarnationId, MovementId, NetDelta, PlayerId, Revision, RoomId,
        TurnId, UnixMillis,
    },
    settings::{ChipSelection, RoomSettings},
};

/// A visible card face; deck and engine card types are deliberately not exported.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[serde(try_from = "String", into = "String")]
#[ts(type = "string & { readonly __brand: 'VisibleCard' }")]
pub struct VisibleCard(String);

impl schemars::JsonSchema for VisibleCard {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "VisibleCard".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({"type": "string", "pattern": "^[2-9TJQKA][cdhs]$"})
    }
}

impl TryFrom<String> for VisibleCard {
    type Error = super::scalars::InvalidScalar;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_bytes() {
            [rank, suit] if b"23456789TJQKA".contains(rank) && b"cdhs".contains(suit) => {
                Ok(Self(value))
            }
            _ => Err(super::scalars::InvalidScalar),
        }
    }
}

impl From<VisibleCard> for String {
    fn from(value: VisibleCard) -> Self {
        value.0
    }
}

wire_enum!(Phase, "Public progression including the durable settlement gate.", {
    Waiting {}, Preflop {}, Flop {}, Turn {}, River {}, Settling {},
    ResultDisplay {}, Paused {}, PersistenceFailed {}, Closed {},
});
wire_enum!(SeatStatus, "Public participation, without any private card payload.", {
    Waiting {}, Active {}, Folded {}, AllIn {}, SittingOut {},
});
wire_struct!(SeatView, "Public seat with exact canonical balances; no hole cards.", {
    player_id: PlayerId, seat_index: SeatIndex, display_name: String, guest: bool,
    connected: bool, status: SeatStatus, stack: ChipAmount,
    street_commitment: ChipAmount, hand_commitment: ChipAmount,
    inventory: Option<Vec<ChipSelection>>,
});
wire_struct!(PotView, "Public pot value and eligibility; visuals never decide awards.", {
    amount: ChipAmount, eligible_player_ids: Vec<PlayerId>,
});
wire_struct!(BlindSeats, "Stable physical blind seats for the dealt hand, including short blinds.", {
    small: SeatIndex, big: SeatIndex,
});
wire_enum!(LegalAction, "Recipient-only legal actions with total-street betting bounds.", {
    Fold {}, Check {}, Call { debit: ChipAmount },
    Bet { minimum_to_amount: ChipAmount, maximum_to_amount: ChipAmount },
    Raise { minimum_to_amount: ChipAmount, maximum_to_amount: ChipAmount },
    AllIn { to_amount: ChipAmount },
});
wire_struct!(RecipientView, "Only the authorized recipient's cards and legal actions.", {
    player_id: PlayerId, own_cards: Vec<VisibleCard>, legal_actions: Vec<LegalAction>,
});
wire_struct!(ShowdownReveal, "Only an engine-approved post-betting showdown reveal.", {
    player_id: PlayerId, cards: Vec<VisibleCard>, category: HandCategory,
});
wire_enum!(HandCategory, "Best five-card category for a revealed showdown hand.", {
    HighCard {}, Pair {}, TwoPair {}, ThreeOfAKind {}, Straight {}, Flush {},
    FullHouse {}, FourOfAKind {}, StraightFlush {},
});
wire_struct!(TurnView, "Server-owned action opportunity and absolute deadline.", {
    turn_id: TurnId, player_id: PlayerId, deadline: UnixMillis,
});
wire_struct!(ResultHoldView, "Server-owned durable result hold; only active dealt members may vote.", {
    hand_id: HandId, deadline: UnixMillis, required_votes: OccupiedSeats,
    voted_player_ids: Vec<PlayerId>, can_vote: bool,
});
wire_enum!(SettlementStatus, "Pending settlements cannot carry final awards.", {
    None {}, Pending { hand_id: HandId }, Failed { hand_id: HandId }, Committed { hand_id: HandId },
});
wire_struct!(PlayerResult, "Public committed result, not a frozen persistence participant record.", {
    player_id: PlayerId, end_stack: ChipAmount, net: NetDelta,
    award: ChipAmount, unmatched_refund: ChipAmount,
});
wire_struct!(CommittedResult, "Published only after durable outcome acknowledgement.", {
    hand_id: HandId, players: Vec<PlayerResult>,
});
wire_enum!(ChipMovement, "Presentation-only movements with stable IDs; never balance authority.", {
    Contribution { movement_id: MovementId, player_id: PlayerId, amount: ChipAmount },
    Award { movement_id: MovementId, player_id: PlayerId, amount: ChipAmount },
    Refund { movement_id: MovementId, player_id: PlayerId, amount: ChipAmount },
});
wire_struct!(RoomSnapshot, "Recipient-specific full snapshot produced through `RoomAdapter::project_for`.", {
    room_id: RoomId, incarnation_id: IncarnationId, revision: Revision,
    settings: RoomSettings, access: super::access::RoomAccess, admin_id: PlayerId, seats: Vec<SeatView>,
    board: Vec<VisibleCard>, pots: Vec<PotView>, phase: Phase,
    pot_inventory: Option<Vec<ChipSelection>>,
    hand_id: Option<HandId>, blinds: Option<BlindSeats>, turn: Option<TurnView>, server_time: UnixMillis,
    recipient: RecipientView, showdown_reveals: Vec<ShowdownReveal>,
    settlement: SettlementStatus, last_result: Option<CommittedResult>, movements: Vec<ChipMovement>,
    result_hold: Option<ResultHoldView>,
});
wire_struct!(RoomSummary, "Discoverable public room metadata; protected rooms expose only a locked flag.", {
    room_id: RoomId, incarnation_id: IncarnationId, code: String, name: String,
    occupied_seats: OccupiedSeats, settings: RoomSettings, locked: bool, phase: Phase,
});
wire_struct!(LobbySnapshot, "Fresh public room discovery snapshot.", {
    revision: Revision, rooms: Vec<RoomSummary>,
});
