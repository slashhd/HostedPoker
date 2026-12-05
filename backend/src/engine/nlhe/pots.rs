//! Contribution layers retain folded money but exclude folded eligibility.

use super::state::{HandPlayer, HandState};
use crate::engine::{
    ids::PlayerId,
    money::{ChipAmount, MoneyError},
};

#[cfg(test)]
mod dead_layers;

/// One independently contested contribution layer, excluding unmatched chips.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pot {
    pub(super) amount: ChipAmount,
    pub(super) eligible: Vec<PlayerId>,
}

impl Pot {
    /// Numeric value, independent of any synthetic display inventory.
    #[must_use]
    pub const fn amount(&self) -> ChipAmount {
        self.amount
    }

    /// Live contenders, including inherited dead money, in frozen physical seat order.
    #[must_use]
    pub fn eligible(&self) -> &[PlayerId] {
        &self.eligible
    }
}

/// A contested pot or a sole contributor's unmatched excess.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContributionLayer {
    /// At least two contributors; folded chips remain part of its value.
    Pot(Pot),
    /// Unmatched money is not a positive pot share or a win.
    Refund {
        /// Original contributor, regardless of current membership.
        player_id: PlayerId,
        /// Exact unmatched excess.
        amount: ChipAmount,
    },
}

/// Computes layers from authoritative whole-hand commitments, without awarding.
/// # Errors
/// Returns checked arithmetic errors rather than wrapping contribution totals.
pub fn contribution_layers(hand: &HandState) -> Result<Vec<ContributionLayer>, MoneyError> {
    let mut levels: Vec<_> = hand.players().iter().map(HandPlayer::committed).collect();
    levels.sort_unstable();
    levels.dedup();
    let mut previous = ChipAmount::ZERO;
    let mut layers: Vec<ContributionLayer> = Vec::with_capacity(levels.len());
    for level in levels.into_iter().filter(|level| *level > ChipAmount::ZERO) {
        let contributors: Vec<_> = hand
            .players()
            .iter()
            .filter(|player| player.committed() >= level)
            .collect();
        let width = level.checked_sub(previous)?;
        previous = level;
        let layer = match contributors.as_slice() {
            [player] => ContributionLayer::Refund {
                player_id: player.participant().player_id(),
                amount: width,
            },
            players => {
                let amount = width.checked_mul(
                    u64::try_from(players.len()).map_err(|_| MoneyError::OutOfRange)?,
                )?;
                let mut eligible: Vec<_> = players
                    .iter()
                    .filter(|player| player.is_live())
                    .map(|player| player.participant().player_id())
                    .collect();
                if eligible.is_empty() {
                    if let Some(ContributionLayer::Pot(lower)) = layers.last_mut() {
                        lower.amount = lower.amount.checked_add(amount)?;
                        continue;
                    }
                    // A live player who has not acted still contests dead blinds at level zero.
                    eligible = hand
                        .players()
                        .iter()
                        .filter(|player| player.is_live())
                        .map(|player| player.participant().player_id())
                        .collect();
                }
                ContributionLayer::Pot(Pot { amount, eligible })
            }
        };
        layers.push(layer);
    }
    Ok(layers)
}
