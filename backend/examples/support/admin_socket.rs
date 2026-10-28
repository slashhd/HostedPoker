#[path = "socket_transport.rs"]
mod transport;
pub use transport::*;

use openholdem_backend::protocol::{dto::views::Phase, events::ServerMessage};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub async fn phase(socket: &mut Socket) -> Result<Phase> {
    match receive(socket).await? {
        ServerMessage::RoomUpdated { snapshot, .. } => Ok(snapshot.phase),
        other => Err(format!("expected room update: {other:?}").into()),
    }
}
