use super::backend;
use backend::{
    engine::{
        errors::EngineError,
        ids::{HandId, PlayerId},
        lifecycle::HandLifecycle,
        outcome::{OutcomeIdentity, PayloadHash, PendingOutcome, Settlement},
        participants::HandStart,
        traits::GameEngine,
    },
    protocol::adapter::RoomAdapter,
    ws::{
        commands::ActorError,
        game::{RoomGame, SeatBalance, SeatGrant},
        settings::RoomSettings,
    },
};
use std::collections::BTreeMap;

#[derive(Debug, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Step {},
    Finish {},
}

#[derive(Debug, PartialEq, Eq)]
pub struct View {
    pub recipient: PlayerId,
    pub steps: u32,
    pub committed: bool,
}

#[derive(Debug, Default)]
pub struct FakeGame {
    seats: BTreeMap<PlayerId, SeatGrant>,
    lifecycle: HandLifecycle<PendingOutcome>,
    steps: u32,
}

impl FakeGame {
    pub fn new(_: &RoomSettings, grants: &[SeatGrant]) -> Result<Self, ActorError> {
        let mut engine = Self::default();
        for grant in grants {
            engine.admit(grant.clone())?;
        }
        Ok(engine)
    }
}

impl GameEngine for FakeGame {
    type Action = Action;
    type View = View;
    type LegalActions = ();
    type Outcome = PendingOutcome;

    fn start_hand(&mut self, start: HandStart) -> Result<(), EngineError> {
        self.lifecycle.start(start)?;
        self.steps = 0;
        Ok(())
    }
    fn apply_action(&mut self, player: PlayerId, action: Action) -> Result<(), EngineError> {
        self.legal_actions(player)?;
        match action {
            Action::Step {} => {
                self.steps += 1;
            }
            Action::Finish {} => {
                let start = self.lifecycle.playing()?.clone();
                let results = start
                    .participants()
                    .iter()
                    .map(|participant| {
                        Settlement::new(
                            participant.player_id(),
                            participant.starting_stack(),
                            backend::engine::money::ChipAmount::ZERO,
                        )
                    })
                    .collect();
                self.lifecycle
                    .resolve(PendingOutcome::new(start, results, &|_| {
                        PayloadHash::from_bytes([1; 32])
                    })?)?;
            }
        }
        Ok(())
    }
    fn legal_actions(&self, player: PlayerId) -> Result<(), EngineError> {
        if self.current_actor() != Some(player) {
            return Err(EngineError::IllegalAction);
        }
        Ok(())
    }
    fn project_for(&self, recipient: PlayerId) -> Result<View, EngineError> {
        self.balance(recipient)?;
        Ok(View {
            recipient,
            steps: self.steps,
            committed: self.lifecycle.committed().is_some(),
        })
    }
    fn pending_outcome(&self) -> Option<&PendingOutcome> {
        self.lifecycle.pending()
    }
    fn commit_outcome(&mut self, identity: OutcomeIdentity) -> Result<(), EngineError> {
        self.lifecycle.commit(identity)
    }
}

impl RoomGame for FakeGame {
    fn public_phase(&self) -> backend::protocol::dto::views::Phase {
        use backend::protocol::dto::views::Phase;
        if self.lifecycle.pending().is_some() {
            Phase::Settling {}
        } else if self.lifecycle.committed().is_some() {
            Phase::ResultDisplay {}
        } else if self.current_actor().is_some() {
            Phase::Preflop {}
        } else {
            Phase::Waiting {}
        }
    }

    fn admit(&mut self, grant: SeatGrant) -> Result<(), EngineError> {
        let player = grant.participant.player_id();
        if self.seats.contains_key(&player) {
            return Err(EngineError::DuplicatePlayer(player));
        }
        self.seats.insert(player, grant);
        Ok(())
    }
    fn release(&mut self, player: PlayerId) -> Result<SeatBalance, EngineError> {
        if self.lifecycle.playing().is_ok() || self.lifecycle.pending().is_some() {
            return Err(EngineError::HandInProgress);
        }
        let balance = self.balance(player)?;
        self.seats.remove(&player);
        Ok(balance)
    }
    fn prepare_start(&self, hand: HandId) -> Result<HandStart, EngineError> {
        HandStart::new(
            hand,
            self.seats.values().map(|seat| seat.participant).collect(),
        )
    }
    fn current_actor(&self) -> Option<PlayerId> {
        self.lifecycle
            .playing()
            .ok()?
            .participants()
            .first()
            .map(|player| player.player_id())
    }
    fn timeout_action((): ()) -> Action {
        Action::Step {}
    }
    fn balance(&self, player: PlayerId) -> Result<SeatBalance, EngineError> {
        let seat = self
            .seats
            .get(&player)
            .ok_or(EngineError::UnknownParticipant(player))?;
        Ok(SeatBalance {
            stack: seat.participant.starting_stack(),
            inventory: seat.inventory.clone(),
        })
    }
}

pub struct Adapter;
impl RoomAdapter<FakeGame> for Adapter {
    type ClientAction = Action;
    type ClientView = View;
    fn decode_action(action: Action) -> Result<Action, EngineError> {
        Ok(action)
    }
    fn encode_view(view: View) -> View {
        view
    }
}
