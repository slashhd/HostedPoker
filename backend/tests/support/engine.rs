use openholdem_backend::engine::{
    errors::EngineError,
    ids::{HandId, PlayerId, UserId},
    lifecycle::HandLifecycle,
    money::ChipAmount,
    outcome::{OutcomeIdentity, PayloadHash, PendingOutcome, Settlement},
    participants::{HandStart, Participant},
    traits::GameEngine,
};
use std::collections::BTreeMap;
use uuid::Uuid;

pub const fn player(number: u128) -> PlayerId {
    PlayerId::from_uuid(Uuid::from_u128(number))
}

pub const fn hand(number: u128) -> HandId {
    HandId::from_uuid(Uuid::from_u128(number))
}

pub fn start(number: u128) -> Result<HandStart, EngineError> {
    HandStart::new(
        hand(number),
        vec![
            Participant::new(
                player(1),
                Some(UserId::from_uuid(Uuid::from_u128(11))),
                ChipAmount::new(100)?,
            ),
            Participant::new(player(2), None, ChipAmount::new(100)?),
        ],
    )
}

pub fn outcome(start: HandStart) -> Result<PendingOutcome, EngineError> {
    let results = start
        .participants()
        .iter()
        .map(|participant| {
            Settlement::new(
                participant.player_id(),
                participant.starting_stack(),
                ChipAmount::ZERO,
            )
        })
        .collect();
    PendingOutcome::new(start, results, &test_hash)
}

pub fn test_hash(bytes: &[u8]) -> PayloadHash {
    use std::hash::{DefaultHasher, Hasher};
    let mut hasher = DefaultHasher::new();
    hasher.write(bytes);
    let mut digest = [0; 32];
    for chunk in digest.as_chunks_mut::<8>().0 {
        chunk.copy_from_slice(&hasher.finish().to_be_bytes());
    }
    PayloadHash::from_bytes(digest)
}

#[derive(Debug, Clone, Copy)]
pub enum Action {
    Complete,
    Transfer,
    Invalid,
}

#[derive(Debug, PartialEq, Eq)]
pub struct View {
    pub recipient: PlayerId,
    pub completed: bool,
    pub stack: ChipAmount,
    pub private_value: Option<u32>,
}

#[derive(Debug, Default)]
pub struct FakeEngine {
    pub lifecycle: HandLifecycle<PendingOutcome>,
    pub private_values: BTreeMap<PlayerId, u32>,
}

impl GameEngine for FakeEngine {
    type Action = Action;
    type View = View;
    type LegalActions = bool;
    type Outcome = PendingOutcome;

    fn start_hand(&mut self, start: HandStart) -> Result<(), EngineError> {
        self.lifecycle.start(start)
    }

    fn apply_action(&mut self, player: PlayerId, action: Action) -> Result<(), EngineError> {
        let start = self.lifecycle.playing()?;
        start.participant(player)?;
        match action {
            Action::Complete => self.lifecycle.resolve(outcome(start.clone())?),
            Action::Transfer => {
                let results = start
                    .participants()
                    .iter()
                    .map(|participant| {
                        let (stack, award) = if participant.player_id() == player {
                            (150, 100)
                        } else {
                            (50, 0)
                        };
                        Ok(Settlement::new(
                            participant.player_id(),
                            ChipAmount::new(stack)?,
                            ChipAmount::new(award)?,
                        ))
                    })
                    .collect::<Result<Vec<_>, EngineError>>()?;
                self.lifecycle
                    .resolve(PendingOutcome::new(start.clone(), results, &test_hash)?)
            }
            Action::Invalid => Err(EngineError::IllegalAction),
        }
    }

    fn legal_actions(&self, player: PlayerId) -> Result<bool, EngineError> {
        self.lifecycle.playing()?.participant(player)?;
        Ok(true)
    }

    fn project_for(&self, recipient: PlayerId) -> Result<View, EngineError> {
        let stack = self.lifecycle.committed().map_or_else(
            || {
                let start = match self.lifecycle.pending() {
                    Some(outcome) => outcome.start(),
                    None => self.lifecycle.playing()?,
                };
                Ok(start.participant(recipient)?.starting_stack())
            },
            |outcome| {
                outcome
                    .results()
                    .iter()
                    .find(|result| result.player_id() == recipient)
                    .map(|result| result.end_stack())
                    .ok_or(EngineError::UnknownParticipant(recipient))
            },
        )?;
        Ok(View {
            recipient,
            completed: self.lifecycle.committed().is_some(),
            stack,
            private_value: self.private_values.get(&recipient).copied(),
        })
    }

    fn pending_outcome(&self) -> Option<&PendingOutcome> {
        self.lifecycle.pending()
    }

    fn commit_outcome(&mut self, identity: OutcomeIdentity) -> Result<(), EngineError> {
        self.lifecycle.commit(identity)
    }
}

pub fn finish<Engine: GameEngine>(engine: &mut Engine) -> Result<(), EngineError> {
    use openholdem_backend::engine::outcome::GameOutcome;
    let identity = engine
        .pending_outcome()
        .ok_or(EngineError::OutcomeNotPending)?
        .settlement()
        .identity();
    engine.commit_outcome(identity)
}
