use super::{
    rooms::TestResult,
    support::{self, Harness},
};
use futures_util::SinkExt;
use serde_json::json;
use tokio_tungstenite::tungstenite::{Error, Message};

pub async fn bad_origin(harness: &Harness) -> TestResult {
    let mut request = harness.request(0)?;
    request
        .headers_mut()
        .insert("origin", "https://evil.example".parse()?);
    assert!(
        matches!(tokio_tungstenite::connect_async(request).await, Err(Error::Http(response)) if response.status() == 403)
    );
    Ok(())
}

#[tokio::test]
async fn no_identity_or_projection_before_csrf_hello() -> TestResult {
    let mut harness = Harness::new().await?;
    let mut socket = harness.connect(0).await?;
    socket.send(Message::Text(json!({"type":"hello","protocolVersion":1,"commandId":support::COMMAND,"csrfToken":"wrong"}).to_string().into())).await?;
    support::closed(&mut socket).await?;
    let mut socket = harness.connect(1).await?;
    socket.send(Message::Text(json!({"type":"subscribe_room","protocolVersion":1,"commandId":support::COMMAND,
        "roomId":harness.identity().room_id.to_string(),"incarnationId":harness.identity().incarnation_id.to_string()}).to_string().into())).await?;
    support::closed(&mut socket).await?;
    harness.close().await
}
