use super::{Action, FakeGame, backend};
use backend::{
    engine::{errors::EngineError, ids::PlayerId, outcome::PendingOutcome, traits::GameEngine},
    ws::game::{ActionOpportunity, HandDeparture, HandParticipation, RoomGame},
};

impl FakeGame {
    pub(super) fn depart_seat(&mut self, player: PlayerId) -> Result<HandDeparture, EngineError> {
        self.balance(player)?;
        let start = self.lifecycle.playing().ok().or_else(|| {
            self.lifecycle
                .pending()
                .or_else(|| self.lifecycle.committed())
                .map(PendingOutcome::start)
        });
        let Some(start) = start.filter(|start| {
            start
                .participants()
                .iter()
                .any(|participant| participant.player_id() == player)
        }) else {
            return Ok(HandDeparture {
                opportunity: ActionOpportunity::Preserved,
                participation: HandParticipation::Undealt,
            });
        };
        if self.lifecycle.playing().is_err() {
            return Ok(HandDeparture {
                opportunity: ActionOpportunity::Preserved,
                participation: HandParticipation::Frozen,
            });
        }
        if self.departed.contains(&player) {
            return Ok(HandDeparture {
                opportunity: ActionOpportunity::Preserved,
                participation: HandParticipation::Dealt,
            });
        }
        let before = self.current_actor();
        let remaining = start
            .participants()
            .iter()
            .filter(|participant| !self.departed.contains(&participant.player_id()))
            .count();
        if remaining == 2 {
            let actor = before.ok_or(EngineError::HandNotPlaying)?;
            self.apply_action(actor, Action::Finish {})?;
        }
        self.departed.insert(player);
        Ok(HandDeparture {
            opportunity: if before == self.current_actor() {
                ActionOpportunity::Preserved
            } else {
                ActionOpportunity::Replaced
            },
            participation: if self.lifecycle.pending().is_some() {
                HandParticipation::Frozen
            } else {
                HandParticipation::Dealt
            },
        })
    }
}
