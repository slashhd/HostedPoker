use super::SettlementError;
use crate::engine::{
    ids::PlayerId,
    money::{ChipAmount, MoneyError},
    nlhe::{
        betting::BettingEnd,
        evaluator::{HandRank, evaluate_seven},
        pots::{ContributionLayer, Pot, contribution_layers},
        state::HandState,
    },
    settlement::Settlement,
};
use std::num::NonZeroU64;

pub(super) fn distribute(
    hand: &HandState,
    terminal: BettingEnd,
) -> Result<(Vec<Pot>, Vec<Settlement>), SettlementError> {
    let ranked = rankings(hand, terminal)?;
    let mut credits = vec![(ChipAmount::ZERO, ChipAmount::ZERO); hand.players().len()];
    let mut pots = Vec::new();
    for layer in contribution_layers(hand)? {
        match layer {
            ContributionLayer::Refund { player_id, amount } => {
                let index = hand
                    .players()
                    .iter()
                    .position(|player| player.participant().player_id() == player_id)
                    .ok_or(SettlementError::InvalidTerminal)?;
                let credit = credits
                    .get_mut(index)
                    .ok_or(SettlementError::InvalidTerminal)?;
                credit.1 = credit.1.checked_add(amount)?;
            }
            ContributionLayer::Pot(pot) => {
                let winners = winners(hand, &pot, &ranked)?;
                let count = NonZeroU64::new(
                    u64::try_from(winners.len()).map_err(|_| MoneyError::OutOfRange)?,
                )
                .ok_or(SettlementError::InvalidTerminal)?;
                let share = pot.amount().value() / count.get();
                let remainder = pot.amount().value() % count.get();
                for (order, index) in winners.into_iter().enumerate() {
                    let extra = u64::from(
                        u64::try_from(order).map_err(|_| MoneyError::OutOfRange)? < remainder,
                    );
                    let amount = ChipAmount::new(share)?.checked_add(ChipAmount::new(extra)?)?;
                    let credit = credits
                        .get_mut(index)
                        .ok_or(SettlementError::InvalidTerminal)?;
                    credit.0 = credit.0.checked_add(amount)?;
                }
                pots.push(pot);
            }
        }
    }
    let results = hand
        .players()
        .iter()
        .zip(credits)
        .map(|(player, (award, refund))| {
            let end = player.stack().checked_add(award)?.checked_add(refund)?;
            let result =
                Settlement::new(player.participant().player_id(), end, award).with_refund(refund);
            Ok(match terminal {
                BettingEnd::Showdown if player.is_live() => result.at_showdown(),
                BettingEnd::Showdown | BettingEnd::Uncontested(_) => result,
            })
        })
        .collect::<Result<_, SettlementError>>()?;
    Ok((pots, results))
}

fn rankings(
    hand: &HandState,
    terminal: BettingEnd,
) -> Result<Vec<(PlayerId, Option<HandRank>)>, SettlementError> {
    hand.players()
        .iter()
        .filter(|player| player.is_live())
        .map(|player| {
            let identity = player.participant().player_id();
            let rank = match terminal {
                BettingEnd::Uncontested(winner) => {
                    if winner != identity {
                        return Err(SettlementError::InvalidTerminal);
                    }
                    None
                }
                BettingEnd::Showdown => {
                    let [flop_first, flop_second, flop_third, turn, river] = hand.deal().board()
                    else {
                        return Err(SettlementError::InvalidTerminal);
                    };
                    let [first, second] = hand
                        .deal()
                        .hole_cards(player.seat())
                        .ok_or(SettlementError::InvalidTerminal)?;
                    Some(evaluate_seven(&[
                        *first,
                        *second,
                        *flop_first,
                        *flop_second,
                        *flop_third,
                        *turn,
                        *river,
                    ])?)
                }
            };
            Ok((identity, rank))
        })
        .collect()
}

fn winners(
    hand: &HandState,
    pot: &Pot,
    ranked: &[(PlayerId, Option<HandRank>)],
) -> Result<Vec<usize>, SettlementError> {
    let best = ranked
        .iter()
        .filter(|(identity, _)| pot.eligible().contains(identity))
        .map(|(_, rank)| *rank)
        .max()
        .ok_or(SettlementError::InvalidTerminal)?;
    let mut winners: Vec<_> = hand
        .players()
        .iter()
        .enumerate()
        .filter(|(_, player)| {
            let identity = player.participant().player_id();
            pot.eligible().contains(&identity) && ranked.contains(&(identity, best))
        })
        .map(|(index, _)| index)
        .collect();
    winners.sort_unstable_by_key(|index| {
        hand.players()
            .get(*index)
            .map(|player| (player.seat() <= hand.positions().button(), player.seat()))
    });
    Ok(winners)
}
