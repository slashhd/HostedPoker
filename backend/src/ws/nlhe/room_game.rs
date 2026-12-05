use super::{NlheAction, NlheGame};
use crate::{
    engine::{
        chips::CustomSolverLease,
        errors::EngineError,
        ids::{HandId, PlayerId},
        money::ChipAmount,
        nlhe::{
            betting::{Action, BettingPhase, LegalActions},
            seating::{Availability, SeatIndex, SeatedPlayer},
            state::{RebuyError, StartError},
            view::ViewPhase,
        },
        participants::HandStart,
        traits::GameEngine,
    },
    ws::game::{
        ActionOpportunity, HandDeparture, HandParticipation, RoomGame, SeatBalance, SeatGrant,
    },
};

impl RoomGame for NlheGame {
    fn enable_sliced_settlement(&mut self) {
        self.state.enable_sliced_settlement();
    }

    fn settlement_planning(&self) -> bool {
        self.state.settlement_planning()
    }

    fn advance_settlement(&mut self) -> Result<bool, crate::ws::commands::ActorError> {
        let solvers: Vec<_> = self
            .solvers
            .iter()
            .chain(self.custom_solver.iter().map(CustomSolverLease::table))
            .collect();
        self.state
            .advance_settlement(&solvers)
            .map_err(|error| crate::ws::commands::ActorError::SettlementPlanning(Box::new(error)))
    }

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
            return Err(EngineError::IllegalAction);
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

    fn rebuy(&mut self, player: PlayerId, amount: ChipAmount) -> Result<(), EngineError> {
        let index = self
            .state
            .seats()
            .iter()
            .position(|seat| {
                seat.as_ref()
                    .is_some_and(|seat| seat.participant().player_id() == player)
            })
            .ok_or(EngineError::UnknownParticipant(player))?;
        let seat = SeatIndex::new(index).map_err(|_| EngineError::IllegalAction)?;
        let solver = self
            .state
            .rebuy(seat, amount)
            .map_err(|error| match error {
                RebuyError::State(StartError::HandInProgress) => EngineError::HandInProgress,
                RebuyError::NonzeroStack
                | RebuyError::State(
                    StartError::InsufficientPlayers
                    | StartError::ParticipantLocked
                    | StartError::UnknownSeat
                    | StartError::MissingSolver
                    | StartError::CirculatingLimit
                    | StartError::Seating(_)
                    | StartError::Participants(_)
                    | StartError::Money(_)
                    | StartError::Chips(_)
                    | StartError::Deck(_)
                    | StartError::Betting(_)
                    | StartError::Settlement(_),
                ) => EngineError::IllegalAction,
            })?;
        if let Some(solver) = solver
            && !self.solver_tables().any(|retained| {
                retained.denominations() == solver.denominations() && retained.cap() >= solver.cap()
            })
        {
            self.solvers.push(solver);
        }
        Ok(())
    }

    fn depart_hand(&mut self, player: PlayerId) -> Result<HandDeparture, EngineError> {
        use crate::engine::nlhe::betting::{
            ActionOpportunity as NlheOpportunity, BettingError, DepartureOutcome,
        };

        let solvers: Vec<_> = self
            .solvers
            .iter()
            .chain(self.custom_solver.iter().map(CustomSolverLease::table))
            .collect();
        let outcome = self
            .state
            .depart_hand(player, &solvers)
            .map_err(|error| match error {
                BettingError::UnknownPlayer => EngineError::UnknownParticipant(player),
                BettingError::NoHand
                | BettingError::BettingComplete
                | BettingError::OutOfTurn
                | BettingError::CheckFacingWager
                | BettingError::CallWithoutWager
                | BettingError::BetFacingWager
                | BettingError::RaiseWithoutWager
                | BettingError::BelowMinimum
                | BettingError::InsufficientStack
                | BettingError::RaiseClosed
                | BettingError::DrySidePot
                | BettingError::UnexpectedPayment
                | BettingError::MissingSolver
                | BettingError::Chips(_)
                | BettingError::Money(_)
                | BettingError::Deck(_)
                | BettingError::Bounds(_)
                | BettingError::Settlement(_) => EngineError::IllegalAction,
            })?;
        let opportunity = match outcome.opportunity() {
            NlheOpportunity::Preserved => ActionOpportunity::Preserved,
            NlheOpportunity::Replaced => ActionOpportunity::Replaced,
        };
        let participation = match outcome {
            DepartureOutcome::Undealt => HandParticipation::Undealt,
            DepartureOutcome::Folded(_)
            | DepartureOutcome::AlreadyFolded
            | DepartureOutcome::AllIn
            | DepartureOutcome::Frozen => match self.state.public_phase() {
                ViewPhase::Waiting | ViewPhase::Playing(_) => HandParticipation::Dealt,
                ViewPhase::Settling | ViewPhase::ResultDisplay => HandParticipation::Frozen,
            },
        };
        Ok(HandDeparture {
            opportunity,
            participation,
        })
    }

    fn is_sitting_out(&self, player: PlayerId) -> Result<bool, EngineError> {
        let seat = self
            .state
            .seats()
            .iter()
            .flatten()
            .find(|seat| seat.participant().player_id() == player)
            .ok_or(EngineError::UnknownParticipant(player))?;
        Ok(seat.availability() == Availability::SittingOut)
    }

    fn set_sit_out(&mut self, player: PlayerId, sit_out: bool) -> Result<bool, EngineError> {
        let (index, seat) = self
            .state
            .seats()
            .iter()
            .enumerate()
            .filter_map(|(index, seat)| seat.as_ref().map(|seat| (index, seat)))
            .find(|(_, seat)| seat.participant().player_id() == player)
            .ok_or(EngineError::UnknownParticipant(player))?;
        let availability = if sit_out {
            Availability::SittingOut
        } else {
            Availability::Ready
        };
        let changed = seat.availability() != availability;
        let index = SeatIndex::new(index).map_err(|_| EngineError::IllegalAction)?;
        self.state
            .set_availability(index, availability)
            .map_err(|_| EngineError::IllegalAction)?;
        Ok(changed)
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
