use super::{
    Result, observations,
    transitions::{self, Channels},
};
use crate::{
    socket,
    support::Table,
    wire::{self, require},
};
use futures_util::SinkExt;
use openholdem_backend::protocol::{
    dto::views::{CommittedResult, RoomSnapshot},
    events::{ChangeKind, ServerMessage},
};

pub async fn prior_commit(
    table: &mut Table,
    channels: &mut Channels<'_>,
) -> Result<Vec<CommittedResult>> {
    let pending = channels.open(table).await?;
    let request = transitions::request(table).await?;
    let identity = request.outcome().identity();
    require(
        request.acknowledge(identity),
        "prior exact fixture receipt delivered",
    )?;
    let mut results = Vec::new();
    for subscriber in &mut *channels.subscribers {
        let committed = observations::update(subscriber, ChangeKind::HandCompleted).await?;
        let result = committed.last_result.ok_or("prior committed result")?;
        require(
            result.hand_id.0 == identity.hand_id()
                && committed.revision.0
                    == pending
                        .first()
                        .ok_or("prior pending")?
                        .revision
                        .0
                        .checked_next()?,
            "prior acknowledged result observed before starting second hand",
        )?;
        results.push(result);
    }
    Ok(results)
}

pub async fn subscribe_lobby(channels: &mut Channels<'_>, view: &RoomSnapshot) -> Result {
    channels
        .lobby
        .send(tokio_tungstenite::tungstenite::Message::Text(
            serde_json::json!({"type":"subscribe_lobby", "protocolVersion":1,
            "commandId":"00000000-0000-0000-0000-000000000005"})
            .to_string()
            .into(),
        ))
        .await?;
    let ServerMessage::LobbySnapshot { part, .. } = socket::receive(channels.lobby).await? else {
        return Err("initial complete live lobby snapshot".into());
    };
    observations::lobby(&part, view)?;
    require(
        wire::accepted(channels.lobby).await? == part.revision.0,
        "live lobby ACK",
    )
}
