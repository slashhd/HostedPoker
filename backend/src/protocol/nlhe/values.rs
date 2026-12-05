use super::{ProtocolError, SeatMetadata, views};
use crate::engine::{
    cards::Card,
    chips::Inventory,
    ids::HandId,
    money::ChipAmount,
    nlhe::{
        betting::LegalActions,
        view::{CommittedResult, PublicSeat, SeatStatus, ViewPhase},
    },
    types::Street,
};
use crate::protocol::dto::{counts::ChipCount, settings::ChipSelection};

pub(super) fn card(card: Card) -> Result<views::VisibleCard, ProtocolError> {
    let rank = match card.rank().value() {
        2..=9 => char::from(b'0' + card.rank().value()),
        10 => 'T',
        11 => 'J',
        12 => 'Q',
        13 => 'K',
        14 => 'A',
        _ => return Err(ProtocolError::Internal {}),
    };
    let suit = match card.suit().value() {
        0 => 'c',
        1 => 'd',
        2 => 'h',
        3 => 's',
        _ => return Err(ProtocolError::Internal {}),
    };
    views::VisibleCard::try_from(format!("{rank}{suit}")).map_err(|_| ProtocolError::Internal {})
}

pub(super) fn phase(
    phase: ViewPhase,
    hand_id: Option<HandId>,
) -> (views::Phase, views::SettlementStatus) {
    match phase {
        ViewPhase::Waiting => (views::Phase::Waiting {}, views::SettlementStatus::None {}),
        ViewPhase::Playing(street) => (
            match street {
                Street::Preflop => views::Phase::Preflop {},
                Street::Flop => views::Phase::Flop {},
                Street::Turn => views::Phase::Turn {},
                Street::River => views::Phase::River {},
            },
            views::SettlementStatus::None {},
        ),
        ViewPhase::Settling => (
            views::Phase::Settling {},
            hand_id.map_or(views::SettlementStatus::None {}, |hand_id| {
                views::SettlementStatus::Pending {
                    hand_id: hand_id.into(),
                }
            }),
        ),
        ViewPhase::ResultDisplay => (
            views::Phase::ResultDisplay {},
            hand_id.map_or(views::SettlementStatus::None {}, |hand_id| {
                views::SettlementStatus::Committed {
                    hand_id: hand_id.into(),
                }
            }),
        ),
    }
}

pub(super) fn seat_index(
    seat: crate::engine::nlhe::seating::SeatIndex,
) -> Result<crate::protocol::dto::counts::SeatIndex, ProtocolError> {
    crate::protocol::dto::counts::SeatIndex::try_from(
        u32::try_from(seat.value()).map_err(|_| ProtocolError::Internal {})?,
    )
    .map_err(|_| ProtocolError::Internal {})
}

pub(super) fn seat(
    seat: &PublicSeat,
    facts: &SeatMetadata,
) -> Result<views::SeatView, ProtocolError> {
    Ok(views::SeatView {
        player_id: seat.player_id.into(),
        seat_index: seat_index(seat.seat)?,
        display_name: facts.display_name.clone(),
        guest: facts.guest,
        connected: facts.connected,
        status: match seat.status {
            SeatStatus::Waiting => views::SeatStatus::Waiting {},
            SeatStatus::SittingOut => views::SeatStatus::SittingOut {},
            SeatStatus::Active => views::SeatStatus::Active {},
            SeatStatus::Folded => views::SeatStatus::Folded {},
            SeatStatus::AllIn => views::SeatStatus::AllIn {},
        },
        stack: seat.stack.into(),
        street_commitment: seat.street_commitment.into(),
        hand_commitment: seat.hand_commitment.into(),
        inventory: seat.inventory.as_ref().map(inventory).transpose()?,
    })
}

pub(super) fn inventory(chips: &Inventory) -> Result<Vec<ChipSelection>, ProtocolError> {
    chips
        .denominations()
        .values()
        .iter()
        .zip(chips.counts())
        .map(|(&value, &count)| {
            Ok(ChipSelection {
                denomination: ChipAmount::new(value)
                    .map_err(|_| ProtocolError::Internal {})?
                    .into(),
                count: ChipCount::try_from(count).map_err(|_| ProtocolError::Internal {})?,
            })
        })
        .collect()
}

pub(super) fn legal_actions(legal: Option<LegalActions>) -> Vec<views::LegalAction> {
    let Some(legal) = legal else {
        return Vec::new();
    };
    let mut actions = Vec::with_capacity(6);
    if legal.can_fold {
        actions.push(views::LegalAction::Fold {});
    }
    if legal.can_check {
        actions.push(views::LegalAction::Check {});
    }
    if let Some(debit) = legal.call_amount {
        actions.push(views::LegalAction::Call {
            debit: debit.into(),
        });
    }
    if let Some(bounds) = legal.bet_to {
        actions.push(views::LegalAction::Bet {
            minimum_to_amount: bounds.minimum().into(),
            maximum_to_amount: bounds.maximum().into(),
        });
    }
    if let Some(bounds) = legal.raise_to {
        actions.push(views::LegalAction::Raise {
            minimum_to_amount: bounds.minimum().into(),
            maximum_to_amount: bounds.maximum().into(),
        });
    }
    if let Some(to) = legal.all_in_to {
        actions.push(views::LegalAction::AllIn {
            to_amount: to.into(),
        });
    }
    actions
}

pub(super) fn result(result: CommittedResult) -> views::CommittedResult {
    views::CommittedResult {
        hand_id: result.hand_id.into(),
        players: result
            .players
            .into_iter()
            .map(|player| views::PlayerResult {
                player_id: player.player_id.into(),
                end_stack: player.end_stack.into(),
                net: player.net.into(),
                award: player.award.into(),
                unmatched_refund: player.unmatched_refund.into(),
            })
            .collect(),
    }
}
