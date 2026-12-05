use super::{Fixture, Result};
use openholdem_backend::ws::{
    actor::RoomActor, clock::TokioClock, nlhe::NlheGame, nlhe_transport::NlheTransport,
};
use serde_json::json;
use std::sync::Arc;

pub(super) const PASSWORD: &str = "retained room password";

pub(super) async fn full_room(f: &mut Fixture) -> Result {
    let first = f.http.fixture.guest().await?;
    let second = f.http.fixture.guest().await?;
    let mut creation = crate::rooms::creation("Full retained room", 2)?;
    creation.password = Some(openholdem_backend::auth::Password::room(PASSWORD)?);
    let owner = f
        .http
        .fixture
        .registry
        .create(f.http.fixture.context(&first), creation)
        .await?
        .handle;
    let identity = owner.identity();
    let mut request = crate::rooms::join(identity);
    request.password = Some(openholdem_backend::auth::Password::room(PASSWORD)?);
    let member = f
        .http
        .fixture
        .registry
        .join(f.http.fixture.context(&second), request)
        .await?
        .handle;
    let (mut actor, handle, settlements) = RoomActor::attach(
        &owner,
        |settings, grants| NlheGame::new(settings, grants, None),
        Arc::new(TokioClock),
    )?;
    actor.enable_transport::<NlheTransport>(&handle)?;
    f.tokens = vec![first, second];
    f.room = Some(identity);
    f.table = Some(crate::support::Table {
        members: vec![owner, member],
        tokens: f.tokens.clone(),
        handle,
        task: tokio::spawn(actor.run()),
        settlements,
    });
    for index in 0..2 {
        f.sockets.push(
            crate::socket::connect(f.http.address, f.tokens.get(index).ok_or("token")?).await?,
        );
        f.command(index, json!({"type":"subscribe_room"})).await?;
    }
    Ok(())
}

pub(super) async fn join_request(
    f: &Fixture,
    token: &openholdem_backend::auth::SessionToken,
    password: Option<&str>,
) -> Result<(u16, String)> {
    let room = f.identity()?;
    let body = json!({"type":"join_room","protocolVersion":1,
        "commandId":uuid::Uuid::from_u128(900).to_string(),"roomId":room.room_id.to_string(),
        "password":password,"buyIn":"1000000"})
    .to_string();
    f.http.request(&format!(
        "POST /api/v1/rooms/{}/join HTTP/1.1\r\nHost: {}\r\nOrigin: https://poker.example\r\nContent-Type: application/json\r\nCookie: __Host-openholdem={}\r\nX-CSRF-Token: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        room.room_id, f.http.address, token.expose(), token.csrf().expose(), body.len()
    )).await
}
