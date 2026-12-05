use super::{
    codec, delivery::Delivery, handler::WsState, nlhe_transport::now, socket_budget::Reservation,
};
use crate::{
    auth::{CsrfToken, SessionLease, SessionToken},
    protocol::{
        dto::{ClientMessage, counts::V1, parse_client_message},
        events::ServerMessage,
    },
};
use axum::extract::ws::{Message, WebSocket};
use futures_util::{
    SinkExt, StreamExt,
    stream::{SplitSink, SplitStream},
};
use std::{sync::Arc, time::Duration};
use subtle::ConstantTimeEq;
use tokio::{
    sync::watch,
    time::{Instant, timeout},
};

mod activity;

pub(super) struct Accepted {
    pub state: WsState,
    pub session: SessionLease,
    pub csrf: CsrfToken,
    pub token: SessionToken,
    pub reservation: Reservation,
}

pub(super) async fn run(mut socket: WebSocket, mut accepted: Accepted) {
    let first = tokio::select! {
        biased;
        () = accepted.session.revoked() => return,
        message = timeout(Duration::from_secs(5), socket.recv()) => message,
    };
    let Ok(Some(Ok(Message::Text(text)))) = first else {
        return;
    };
    if accepted.reservation.consume().is_err() {
        return;
    }
    let Ok(ClientMessage::Hello { csrf_token, .. }) = parse_client_message(text.as_str()) else {
        return;
    };
    if !bool::from(
        accepted
            .csrf
            .expose()
            .as_bytes()
            .ct_eq(csrf_token.as_bytes()),
    ) || !accepted.session.is_valid()
    {
        return;
    }
    let delivery = Arc::new(Delivery::new(accepted.session.clone()));
    let Ok(server_time) = now() else {
        return;
    };
    delivery.push(&ServerMessage::Welcome {
        protocol_version: V1,
        player_id: accepted.session.principal().player_id().into(),
        server_time,
    });
    let (writer, reader) = socket.split();
    let (pong, last_pong) = watch::channel(Instant::now());
    let (activity, pending_activity) = watch::channel(());
    activity.send_replace(());
    let mut revocation = accepted.session.clone();
    tokio::select! {
        biased;
        () = revocation.revoked() => {},
        () = activity::renew(&accepted, pending_activity) => {},
        () = read(reader, &delivery, (&accepted, pong, activity)) => {},
        () = write(writer, &delivery, last_pong) => {},
    }
    delivery.close();
}

async fn read(
    mut reader: SplitStream<WebSocket>,
    delivery: &Arc<Delivery>,
    context: (&Accepted, watch::Sender<Instant>, watch::Sender<()>),
) {
    let (accepted, pong, activity) = context;
    while let Some(Ok(message)) = reader.next().await {
        if !delivery.is_open() || accepted.reservation.consume().is_err() {
            return;
        }
        match message {
            Message::Text(text) => match parse_client_message(text.as_str()) {
                Ok(message) => {
                    if !matches!(message, ClientMessage::Hello { .. }) {
                        activity.send_replace(());
                    }
                    if let Err(error) = accepted
                        .state
                        .check_command(&message)
                        .and_then(|()| codec::dispatch(message, &accepted.state, delivery))
                    {
                        codec::error(delivery, error);
                    }
                }
                Err(error) => codec::error(delivery, error),
            },
            Message::Pong(bytes) => {
                if bytes.as_ref() == b"openholdem" {
                    pong.send_replace(Instant::now());
                    activity.send_replace(());
                }
            }
            Message::Ping(_) => {}
            Message::Binary(_) | Message::Close(_) => return,
        }
    }
}

async fn write(
    mut writer: SplitSink<WebSocket, Message>,
    delivery: &Delivery,
    last_pong: watch::Receiver<Instant>,
) {
    let mut heartbeat = tokio::time::interval_at(
        Instant::now() + Duration::from_secs(15),
        Duration::from_secs(15),
    );
    heartbeat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        let message = tokio::select! {
            _ = heartbeat.tick() => {
                if last_pong.borrow().elapsed() >= Duration::from_secs(30) { return; }
                Message::Ping(b"openholdem".as_slice().into())
            },
            message = next(delivery) => match message { Some(text) => Message::Text(text.into()), None => return },
        };
        if !delivery.is_open() {
            return;
        }
        if !matches!(
            timeout(Duration::from_secs(5), writer.send(message)).await,
            Ok(Ok(()))
        ) {
            return;
        }
    }
}

async fn next(delivery: &Delivery) -> Option<String> {
    loop {
        let notified = delivery.ready.notified();
        if !delivery.is_open() {
            return None;
        }
        if let Some(text) = delivery.pop() {
            return Some(text);
        }
        notified.await;
    }
}
