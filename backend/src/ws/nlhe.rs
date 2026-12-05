//! NLHE's typed synchronous room bridge. Generic orchestration knows no poker rules.

#[cfg(test)]
mod rebuy_tests;
mod room_game;

use super::{
    commands::ActorError,
    game::{RoomGame, SeatGrant},
    settings::RoomSettings,
};
use crate::engine::{
    chips::{ChangeTable, CirculatingCap, CustomSolverLease},
    errors::EngineError,
    ids::PlayerId,
    nlhe::{
        betting::{Action, ActionRequest, LegalActions},
        settlement::PreparedOutcome,
        state::{HandPreparation, NlheState},
        view::PlayerView,
    },
    outcome::OutcomeIdentity,
    participants::HandStart,
    traits::GameEngine,
};

/// Owned action with no borrowed solver or client-selected principal.
#[derive(Debug)]
pub struct NlheAction {
    /// Poker intent, using total-street target amounts.
    pub action: Action,
    /// Optional denomination counts; validated by the existing engine.
    pub selection: Option<Vec<u32>>,
}

/// Engine plus trusted prebuilt solvers, never serializable or mutably exposed.
#[derive(Debug)]
pub struct NlheGame {
    state: NlheState,
    solvers: Vec<ChangeTable>,
    custom_solver: Option<CustomSolverLease>,
}

impl NlheGame {
    /// Builds only cheap automatic tables; custom tables must be prepared off-runtime.
    /// # Errors
    /// Rejects malformed grants or absent/underbounded custom solvers.
    pub fn new(
        settings: &RoomSettings,
        grants: &[SeatGrant],
        custom_solver: Option<CustomSolverLease>,
    ) -> Result<Self, ActorError> {
        match (&settings.custom, &custom_solver) {
            (Some(denominations), Some(lease))
                if lease.table().denominations() == denominations
                    && lease.table().cap().value() == 1_000_000 => {}
            (None, None) => {}
            (Some(_), Some(_) | None) | (None, Some(_)) => {
                return Err(EngineError::IllegalAction.into());
            }
        }
        let solvers = if settings.visuals() && custom_solver.is_none() {
            let cap = CirculatingCap::new(1_000_000).map_err(|_| EngineError::IllegalAction)?;
            vec![
                ChangeTable::automatic(settings.bounds().maximum.value(), cap)
                    .map_err(|_| EngineError::IllegalAction)?,
            ]
        } else {
            Vec::new()
        };
        let mut engine = Self {
            state: NlheState::new(settings.seats(), settings.chips.clone(), None),
            solvers,
            custom_solver,
        };
        for grant in grants {
            engine.admit(grant.clone())?;
        }
        Ok(engine)
    }

    fn solver_tables(&self) -> impl Iterator<Item = &ChangeTable> {
        self.solvers
            .iter()
            .chain(self.custom_solver.iter().map(CustomSolverLease::table))
    }
}

impl GameEngine for NlheGame {
    type Action = NlheAction;
    type View = PlayerView;
    type LegalActions = LegalActions;
    type Outcome = PreparedOutcome;

    fn start_hand(&mut self, start: HandStart) -> Result<(), EngineError> {
        if self.prepare_start(start.hand_id())? != start {
            return Err(EngineError::ParticipantSnapshotMismatch);
        }
        let solvers: Vec<_> = self
            .solvers
            .iter()
            .chain(self.custom_solver.iter().map(CustomSolverLease::table))
            .collect();
        self.state
            .start_hand(HandPreparation::new(start.hand_id(), &solvers))
            .map_err(|_| EngineError::IllegalAction)
    }

    fn apply_action(&mut self, player: PlayerId, action: NlheAction) -> Result<(), EngineError> {
        let balance = self.balance(player)?;
        let solvers: Vec<_> = self
            .solvers
            .iter()
            .chain(self.custom_solver.iter().map(CustomSolverLease::table))
            .collect();
        let mut request = ActionRequest::new(action.action).with_settlement_solvers(&solvers);
        if let Some(inventory) = balance.inventory {
            let solver = solvers
                .iter()
                .copied()
                .find(|solver| solver.denominations() == inventory.denominations())
                .ok_or(EngineError::IllegalAction)?;
            request = request.with_solver(solver);
        }
        if let Some(selection) = &action.selection {
            request = request.with_selection(selection);
        }
        self.state
            .apply_action(player, request)
            .map_err(|_| EngineError::IllegalAction)
    }

    fn legal_actions(&self, player: PlayerId) -> Result<LegalActions, EngineError> {
        self.state
            .legal_actions(player)
            .map_err(|_| EngineError::IllegalAction)
    }

    fn project_for(&self, recipient: PlayerId) -> Result<PlayerView, EngineError> {
        self.state
            .project_for(recipient)
            .map_err(|_| EngineError::IllegalAction)
    }

    fn pending_outcome(&self) -> Option<&PreparedOutcome> {
        self.state.pending_outcome()
    }

    fn commit_outcome(&mut self, identity: OutcomeIdentity) -> Result<(), EngineError> {
        self.state.commit_outcome(identity)
    }
}

/// Typed adapter for trusted Rust consumers; WebSocket DTO routing is separate.
#[derive(Debug)]
pub struct NlheAdapter;

impl crate::protocol::adapter::RoomAdapter<NlheGame> for NlheAdapter {
    type ClientAction = NlheAction;
    type ClientView = PlayerView;
    fn decode_action(action: NlheAction) -> Result<NlheAction, EngineError> {
        Ok(action)
    }
    fn encode_view(view: PlayerView) -> PlayerView {
        view
    }
}
