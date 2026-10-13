//! Game-neutral bridge between explicit transport types and safe engine types.

use crate::engine::{errors::EngineError, ids::PlayerId, traits::GameEngine};

/// Statically binds a game's transport action and view to its engine.
///
/// Transport parsing must reject unknown fields before this boundary. Principal
/// identity comes from the authorized session, never from `ClientAction`.
/// Implementors receive only the engine's recipient projection for encoding.
pub trait RoomAdapter<Engine: GameEngine> {
    /// Explicit parsed transport action; no engine state or identity authority.
    type ClientAction;
    /// Explicit safe transport view; no blanket serialization of engine state.
    type ClientView;

    /// Converts a typed transport action into the game's action vocabulary.
    /// # Errors
    /// Rejects unsupported or invalid transport action combinations.
    fn decode_action(action: Self::ClientAction) -> Result<Engine::Action, EngineError>;

    /// Encodes only a projection already restricted to its recipient.
    fn encode_view(view: Engine::View) -> Self::ClientView;

    /// Routes an action using the separately authorized principal.
    /// # Errors
    /// Propagates conversion or engine rejection without bypassing validation.
    fn apply_action(
        engine: &mut Engine,
        principal: PlayerId,
        action: Self::ClientAction,
    ) -> Result<(), EngineError> {
        engine.apply_action(principal, Self::decode_action(action)?)
    }

    /// Projects before encoding; the adapter never receives unmasked engine state.
    /// # Errors
    /// Propagates recipient projection rejection.
    fn project_for(engine: &Engine, recipient: PlayerId) -> Result<Self::ClientView, EngineError> {
        engine.project_for(recipient).map(Self::encode_view)
    }
}
