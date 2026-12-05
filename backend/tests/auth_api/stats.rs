use super::support::{Fixture, TestResult, register};
use openholdem_backend::{
    db::{
        hands::{CompletedAt, CompletionMetadata, FrozenHand, IncarnationId},
        persistence::PersistenceCoordinator,
    },
    engine::{
        ids::{HandId, PlayerId, RoomId, UserId},
        money::ChipAmount,
        outcome::{PayloadHash, PendingOutcome, Settlement},
        participants::{HandStart, Participant},
    },
};
use std::sync::Arc;
use uuid::Uuid;

#[tokio::test]
async fn own_stats_extrema_use_each_users_committed_net_history() -> TestResult {
    let mut fixture = Fixture::new().await?;
    let bootstrap = fixture.get("/api/v1/session", None).await?;
    let alice = fixture.post("register", &bootstrap, register()).await?;
    let bootstrap = fixture.get("/api/v1/session", None).await?;
    let mut registration = register();
    *registration
        .get_mut("username")
        .ok_or("registration username")? = "Bob_02".into();
    let bob = fixture.post("register", &bootstrap, registration).await?;
    let mut identities = Vec::new();
    for session in [&alice, &bob] {
        identities.push((
            PlayerId::from_uuid(Uuid::parse_str(
                session
                    .field("/identity/playerId")?
                    .as_str()
                    .ok_or("player")?,
            )?),
            UserId::from_uuid(Uuid::parse_str(
                session.field("/identity/userId")?.as_str().ok_or("user")?,
            )?),
        ));
    }
    let writer = PersistenceCoordinator::start(fixture.database.clone());
    let amount = ChipAmount::new(9_007_199_254_740_993)?;
    for (number, delta) in [
        (1, 7_i64),
        (2, -13),
        (3, 9_007_199_254_740_993),
        (4, -19),
        (5, 0),
    ] {
        let start = HandStart::new(
            HandId::from_uuid(Uuid::from_u128(number)),
            identities
                .iter()
                .map(|&(player, user)| Participant::new(player, Some(user), amount))
                .collect(),
        )?;
        let results = identities
            .iter()
            .zip([delta, -delta])
            .map(|(&(player, _), net)| {
                let change = ChipAmount::new(net.unsigned_abs())?;
                let end = if net >= 0 {
                    amount.checked_add(change)?
                } else {
                    amount.checked_sub(change)?
                };
                Ok(Settlement::new(
                    player,
                    end,
                    if net > 0 { change } else { ChipAmount::ZERO },
                ))
            })
            .collect::<Result<Vec<_>, openholdem_backend::engine::money::MoneyError>>()?;
        let outcome = PendingOutcome::new(start, results, &PayloadHash::sha256)?;
        let hand = FrozenHand::new(
            CompletionMetadata {
                room_id: RoomId::from_uuid(Uuid::from_u128(800)),
                incarnation_id: IncarnationId(Uuid::from_u128(900)),
                completed_at: CompletedAt::new(1_000_000)?,
            },
            &outcome,
        )?;
        writer.client().try_submit(Arc::new(hand))?.wait().await?;
    }
    writer.shutdown().await?;

    for (session, win, loss, total_won, total_lost) in [
        (&alice, "9007199254740993", "19", "9007199254741000", "32"),
        (&bob, "19", "9007199254740993", "32", "9007199254741000"),
    ] {
        let response = fixture.get("/api/v1/me/stats", Some(session)).await?;
        assert_eq!(response.status, 200);
        assert_eq!(response.field("/protocolVersion")?, 1);
        assert_eq!(response.field("/stats/handsPlayed")?, "5");
        assert_eq!(response.field("/stats/biggestWin")?, win);
        assert_eq!(response.field("/stats/biggestLoss")?, loss);
        assert_eq!(response.field("/stats/chipsWon")?, total_won);
        assert_eq!(response.field("/stats/chipsLost")?, total_lost);
    }
    fixture.close().await
}
