use super::backend;
use backend::{
    engine::{
        chips::ChipConfig,
        errors::EngineError,
        ids::{HandId, PlayerId},
        lifecycle::HandLifecycle,
        outcome::{OutcomeIdentity, PayloadHash, PendingOutcome, Settlement},
        participants::HandStart,
        traits::GameEngine,
    },
    ws::{
        commands::ActorError,
        game::{HandDeparture, RoomGame, SeatBalance, SeatGrant},
        settings::RoomSettings,
    },
};
use std::collections::{BTreeMap, BTreeSet};

#[path = "actor_fake_adapter.rs"]
mod adapter;
#[path = "actor_fake_departure.rs"]
mod departure;
#[path = "actor_fake_rebuy.rs"]
mod rebuy;
pub use adapter::Adapter;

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

#[derive(Debug)]
pub struct FakeGame {
    chips: ChipConfig,
    seats: BTreeMap<PlayerId, SeatGrant>,
    eligible: BTreeSet<PlayerId>,
    departed: BTreeSet<PlayerId>,
    lifecycle: HandLifecycle<PendingOutcome>,
    steps: u32,
}

impl FakeGame {
    pub fn new(settings: &RoomSettings, grants: &[SeatGrant]) -> Result<Self, ActorError> {
        let mut engine = Self {
            chips: settings.chip_config().clone(),
            seats: BTreeMap::new(),
            eligible: BTreeSet::new(),
            departed: BTreeSet::new(),
            lifecycle: HandLifecycle::default(),
            steps: 0,
        };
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
        self.departed.clear();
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
        self.eligible.insert(player);
        Ok(())
    }
    fn release(&mut self, player: PlayerId) -> Result<SeatBalance, EngineError> {
        if self.lifecycle.playing().is_ok() || self.lifecycle.pending().is_some() {
            return Err(EngineError::HandInProgress);
        }
        let balance = self.balance(player)?;
        self.seats.remove(&player);
        self.eligible.remove(&player);
        Ok(balance)
    }
    fn rebuy(
        &mut self,
        player: PlayerId,
        amount: backend::engine::money::ChipAmount,
    ) -> Result<(), EngineError> {
        self.rebuy_seat(player, amount)
    }
    fn depart_hand(&mut self, player: PlayerId) -> Result<HandDeparture, EngineError> {
        self.depart_seat(player)
    }
    fn is_sitting_out(&self, player: PlayerId) -> Result<bool, EngineError> {
        self.balance(player)?;
        Ok(!self.eligible.contains(&player))
    }
    fn set_sit_out(&mut self, player: PlayerId, sit_out: bool) -> Result<bool, EngineError> {
        self.balance(player)?;
        Ok(if sit_out {
            self.eligible.remove(&player)
        } else {
            self.eligible.insert(player)
        })
    }
    fn prepare_start(&self, hand: HandId) -> Result<HandStart, EngineError> {
        if self.lifecycle.playing().is_ok() || self.lifecycle.pending().is_some() {
            return Err(EngineError::HandInProgress);
        }
        HandStart::new(
            hand,
            self.seats
                .values()
                .filter(|seat| {
                    self.eligible.contains(&seat.participant.player_id())
                        && seat.participant.starting_stack().value() > 0
                })
                .map(|seat| seat.participant)
                .collect(),
        )
    }
    fn current_actor(&self) -> Option<PlayerId> {
        self.lifecycle
            .playing()
            .ok()?
            .participants()
            .iter()
            .find(|player| !self.departed.contains(&player.player_id()))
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
