//! Poker engine and application services for OpenHoldem.
//!
//! The engine is independent of the HTTP, WebSocket, and database adapters.

pub mod api;
pub mod auth;
pub mod chip_service;
pub mod config;
pub mod db;
pub mod engine;
pub mod protocol;
pub mod ws;
