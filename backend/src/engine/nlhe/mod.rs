//! No-limit Texas Hold'em is the only production game.
//!
//! Dealing, betting, settlement and recipient projections are implemented in their
//! owning tasks against `super::traits::GameEngine`; no placeholder game is run.

pub mod betting;
pub mod deal;
pub mod deck;
pub mod evaluator;
pub mod pots;
pub mod seating;
pub mod settlement;
pub mod state;
pub mod view;
