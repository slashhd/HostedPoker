//! Shared completion gate, with no poker, actor, networking or storage rules.

use super::{
    errors::EngineError,
    outcome::{GameOutcome, OutcomeIdentity},
    participants::HandStart,
};

#[derive(Debug)]
enum Phase<Outcome> {
    Idle,
    Playing(HandStart),
    Settling(Outcome),
    Committed(Outcome),
}

/// Owns exactly one current hand or immutable result.
///
/// This helper belongs inside an engine: only legal game progression may call
/// `resolve`. Actor-facing callers use `GameEngine`, which exposes no resolution
/// operation. Runtime receipt phases cannot be known statically by an actor.
#[derive(Debug)]
pub struct HandLifecycle<Outcome> {
    phase: Phase<Outcome>,
}

impl<Outcome> Default for HandLifecycle<Outcome> {
    fn default() -> Self {
        Self { phase: Phase::Idle }
    }
}

impl<Outcome: GameOutcome> HandLifecycle<Outcome> {
    /// Starts a validated game, without discarding active or pending state.
    /// The engine validates game-specific eligibility before calling this method.
    /// The room supplies globally fresh IDs; only the last ID is retained here.
    /// # Errors
    /// Rejects active/pending hands and reuse of the last completed hand ID.
    pub fn start(&mut self, start: HandStart) -> Result<(), EngineError> {
        match &self.phase {
            Phase::Idle => {}
            Phase::Playing(_) | Phase::Settling(_) => return Err(EngineError::HandInProgress),
            Phase::Committed(outcome) => {
                if outcome.settlement().identity().hand_id() == start.hand_id() {
                    return Err(EngineError::HandIdReused);
                }
            }
        }
        self.phase = Phase::Playing(start);
        Ok(())
    }

    /// Original hand-start facts while accepting game actions.
    /// # Errors
    /// Returns [`EngineError::HandNotPlaying`] outside active play.
    pub const fn playing(&self) -> Result<&HandStart, EngineError> {
        match &self.phase {
            Phase::Playing(start) => Ok(start),
            Phase::Idle | Phase::Settling(_) | Phase::Committed(_) => {
                Err(EngineError::HandNotPlaying)
            }
        }
    }

    /// Freezes the result after the game itself reaches lawful resolution.
    /// Does not credit or publicly finalize any award.
    /// # Errors
    /// Rejects out-of-phase resolution and any changed hand or participant facts.
    pub fn resolve(&mut self, outcome: Outcome) -> Result<(), EngineError> {
        if self.playing()? != outcome.settlement().start() {
            return Err(EngineError::ParticipantSnapshotMismatch);
        }
        self.phase = Phase::Settling(outcome);
        Ok(())
    }

    /// Internal immutable result awaiting persistence approval, not a public view.
    #[must_use]
    pub const fn pending(&self) -> Option<&Outcome> {
        match &self.phase {
            Phase::Settling(outcome) => Some(outcome),
            Phase::Idle | Phase::Playing(_) | Phase::Committed(_) => None,
        }
    }

    /// Result eligible for publication after exact-identity commit.
    #[must_use]
    pub const fn committed(&self) -> Option<&Outcome> {
        match &self.phase {
            Phase::Committed(outcome) => Some(outcome),
            Phase::Idle | Phase::Playing(_) | Phase::Settling(_) => None,
        }
    }

    /// Moves, rather than recomputes, the prepared outcome into committed state.
    /// The caller must first verify durable storage success; this identity is not
    /// an authorization token. Repeated receipts never commit twice.
    /// # Errors
    /// Rejects premature/double commits and mismatched hand IDs or payload hashes.
    pub fn commit(&mut self, identity: OutcomeIdentity) -> Result<(), EngineError> {
        match std::mem::replace(&mut self.phase, Phase::Idle) {
            Phase::Settling(outcome) => {
                if outcome.settlement().identity() != identity {
                    self.phase = Phase::Settling(outcome);
                    return Err(EngineError::OutcomeIdentityMismatch);
                }
                self.phase = Phase::Committed(outcome);
                Ok(())
            }
            phase @ (Phase::Idle | Phase::Playing(_) | Phase::Committed(_)) => {
                self.phase = phase;
                Err(EngineError::OutcomeNotPending)
            }
        }
    }
}
