use crate::engine::{
    ids::{HandId, PlayerId},
    money::{ChipAmount, MoneyError, NetDelta},
    nlhe::settlement::PreparedOutcome,
    outcome::GameOutcome,
};

/// Card-free public accounting retained independently of the current lifecycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommittedResult {
    /// The durably acknowledged hand, which can differ from the current hand.
    pub hand_id: HandId,
    /// Only public balances and awards; no registered-account mapping or hash.
    pub players: Vec<PlayerResult>,
}

/// One participant's committed public result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerResult {
    /// Original dealt principal.
    pub player_id: PlayerId,
    /// Stack after acknowledged awards and refunds.
    pub end_stack: ChipAmount,
    /// Signed whole-hand change, not gross winnings.
    pub net: NetDelta,
    /// Positive pot shares only.
    pub award: ChipAmount,
    /// Unmatched contribution returned separately.
    pub unmatched_refund: ChipAmount,
}

impl CommittedResult {
    pub(in crate::engine::nlhe) fn from_committed(
        outcome: &PreparedOutcome,
    ) -> Result<Self, MoneyError> {
        let settlement = outcome.settlement();
        let players = settlement
            .start()
            .participants()
            .iter()
            .zip(settlement.results())
            .map(|(participant, result)| {
                Ok(PlayerResult {
                    player_id: result.player_id(),
                    end_stack: result.end_stack(),
                    net: NetDelta::between(participant.starting_stack(), result.end_stack())?,
                    award: result.award(),
                    unmatched_refund: result.refund(),
                })
            })
            .collect::<Result<_, MoneyError>>()?;
        Ok(Self {
            hand_id: settlement.identity().hand_id(),
            players,
        })
    }
}
