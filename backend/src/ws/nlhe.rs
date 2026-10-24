//! NLHE's typed synchronous room bridge. Generic orchestration knows no poker rules.

use super::{
    commands::ActorError,
    game::{RoomGame, SeatBalance, SeatGrant},
    settings::RoomSettings,
};
use crate::engine::{
    chips::{ChangeTable, CirculatingCap, CustomSolverLease},
    errors::EngineError,
    ids::{HandId, PlayerId},
    nlhe::{
        betting::{Action, ActionRequest, BettingPhase, LegalActions},
        seating::{Availability, SeatIndex, SeatedPlayer},
        settlement::PreparedOutcome,
        state::{HandPreparation, NlheState},
        view::{PlayerView, ViewPhase},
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
    custom: bool,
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
        let mut engine = Self {
            state: NlheState::new(settings.seats(), settings.chips.clone(), None),
            solvers: Vec::new(),
            custom_solver,
            custom: settings.custom.is_some(),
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

impl RoomGame for NlheGame {
    fn public_phase(&self) -> crate::protocol::dto::views::Phase {
        crate::protocol::nlhe::public_phase(self.state.public_phase())
    }

    fn admit(&mut self, grant: SeatGrant) -> Result<(), EngineError> {
        let seat =
            SeatIndex::new(usize::try_from(grant.index).map_err(|_| EngineError::IllegalAction)?)
                .map_err(|_| EngineError::IllegalAction)?;
        if self
            .state
            .seats()
            .get(seat.value())
            .is_none_or(Option::is_some)
        {
            return Err(EngineError::IllegalAction);
        }
        if let Some(inventory) = &grant.inventory
            && !self.solver_tables().any(|solver| {
                solver.denominations() == inventory.denominations()
                    && solver.cap().value() >= 1_000_000
            })
        {
            if self.custom {
                return Err(EngineError::IllegalAction);
            }
            self.solvers.push(
                ChangeTable::automatic(
                    grant.participant.starting_stack().value(),
                    CirculatingCap::new(1_000_000).map_err(|_| EngineError::IllegalAction)?,
                )
                .map_err(|_| EngineError::IllegalAction)?,
            );
        }
        let player = SeatedPlayer::new(grant.participant, grant.inventory, Availability::Ready)
            .map_err(|_| EngineError::IllegalAction)?;
        self.state
            .set_seat(seat, Some(player))
            .map_err(|_| EngineError::IllegalAction)
    }

    fn release(&mut self, player: PlayerId) -> Result<SeatBalance, EngineError> {
        match self.state.public_phase() {
            ViewPhase::Waiting | ViewPhase::ResultDisplay => {}
            ViewPhase::Playing(_) | ViewPhase::Settling => return Err(EngineError::HandInProgress),
        }
        let index = self
            .state
            .seats()
            .iter()
            .position(|seat| {
                seat.as_ref()
                    .is_some_and(|seat| seat.participant().player_id() == player)
            })
            .ok_or(EngineError::UnknownParticipant(player))?;
        let balance = self.balance(player)?;
        let seat = SeatIndex::new(index).map_err(|_| EngineError::IllegalAction)?;
        self.state
            .set_seat(seat, None)
            .map_err(|_| EngineError::IllegalAction)?;
        Ok(balance)
    }

    fn prepare_start(&self, hand: HandId) -> Result<HandStart, EngineError> {
        if self.state.hand().is_some() && self.state.committed_outcome().is_none() {
            return Err(EngineError::HandInProgress);
        }
        HandStart::new(
            hand,
            self.state
                .seats()
                .iter()
                .flatten()
                .filter(|player| player.eligible())
                .map(SeatedPlayer::participant)
                .collect(),
        )
    }

    fn current_actor(&self) -> Option<PlayerId> {
        let hand = self.state.hand()?;
        match hand.betting().phase() {
            BettingPhase::Acting(seat) => hand
                .players()
                .iter()
                .find(|player| player.seat() == seat)
                .map(|player| player.participant().player_id()),
            BettingPhase::Complete(_) => None,
        }
    }

    fn timeout_action(legal: LegalActions) -> NlheAction {
        NlheAction {
            action: if legal.can_check {
                Action::Check
            } else {
                Action::Fold
            },
            selection: None,
        }
    }

    fn balance(&self, player: PlayerId) -> Result<SeatBalance, EngineError> {
        let view = self.project_for(player)?;
        let seat = view
            .seats
            .into_iter()
            .find(|seat| seat.player_id == player)
            .ok_or(EngineError::UnknownParticipant(player))?;
        Ok(SeatBalance {
            stack: seat.stack,
            inventory: seat.inventory,
        })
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
