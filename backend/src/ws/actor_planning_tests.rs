use super::{Fixture, TestResult, WallClock, attach};
use crate::{
    engine::{
        ids::{CommandId, HandId},
        nlhe::view::PlayerView,
        outcome::{GameOutcome, OutcomeIdentity, PayloadHash},
        traits::GameEngine,
    },
    protocol::events::{CommandStatus, ServerMessage},
    ws::{
        RoomHandle,
        actor::RoomActor,
        commands::Message,
        delivery::Delivery,
        game::RoomGame,
        ingress::MemberIngress,
        nlhe::NlheGame,
        settlement_port::SettlementRequest,
        transport::{Operation, WireRequest},
    },
};
use std::sync::{Arc, atomic::AtomicU64};
use tokio::sync::{mpsc, oneshot};
use uuid::Uuid;

fn assert_unpublished(
    actor: &RoomActor<NlheGame>,
    member: &RoomHandle,
    before: &PlayerView,
) -> TestResult {
    let snapshot = actor.snapshot(&member.session)?;
    assert!(snapshot.settling && snapshot.turn.is_none());
    assert!(snapshot.view.last_result.is_none());
    for (seat, original) in snapshot.view.seats.iter().zip(&before.seats) {
        assert_eq!(seat.player_id, original.player_id);
        assert_eq!(seat.stack, original.stack);
        assert_eq!(seat.inventory, original.inventory);
    }
    assert_eq!(snapshot.view.seats.len(), before.seats.len());
    let published = member.seat()?;
    let original = before
        .seats
        .iter()
        .find(|seat| seat.player_id == published.player_id)
        .ok_or("surviving seat")?;
    assert_eq!(published.stack, original.stack);
    assert_eq!(published.inventory, original.inventory);
    Ok(())
}

fn prepare_sliced_payout(
    actor: &mut RoomActor<NlheGame>,
    members: &[RoomHandle; 2],
    durable: &mut mpsc::Receiver<SettlementRequest>,
) -> Result<(RoomHandle, PlayerView), Box<dyn std::error::Error>> {
    actor.engine.enable_sliced_settlement();
    let (start_reply, mut start_result) = oneshot::channel();
    actor.dispatch(Message::Start(members[0].session.clone(), start_reply))?;
    start_result.try_recv()??;
    let view = actor.snapshot(&members[0].session)?.view;
    let big = view.blinds.ok_or("blinds")?.big;
    let leaver = members
        .iter()
        .find(|member| {
            view.seats.iter().any(|seat| {
                seat.seat == big && seat.player_id == member.session.principal().player_id()
            })
        })
        .ok_or("big blind")?;
    let survivor = members
        .iter()
        .find(|member| {
            member.identity() == leaver.identity()
                && member.session.principal() != leaver.session.principal()
        })
        .ok_or("small blind")?;
    let before = actor.snapshot(&survivor.session)?.view;
    let delivery = Arc::new(Delivery::new(leaver.session.clone()));
    let mut queued = None;
    MemberIngress::new(leaver.clone())?.seal_wire(&delivery, |seal| {
        queued = Some(Message::Wire(WireRequest {
            command: CommandId::from_uuid(Uuid::from_u128(60)).into(),
            session: leaver.session.clone(),
            operation: Operation::LeaveRoom(seal),
            delivery: Arc::clone(&delivery),
        }));
        Ok(())
    })?;
    actor.dispatch(queued.ok_or("queued leave")?)?;
    let ack: ServerMessage = serde_json::from_str(&delivery.pop().ok_or("leave ack")?)?;
    assert!(matches!(
        ack,
        ServerMessage::CommandResult {
            status: CommandStatus::Accepted {},
            ..
        }
    ));

    assert!(actor.engine.settlement_planning());
    actor.advance_settlement()?;
    assert!(
        actor.engine.settlement_planning(),
        "first bounded slice must remain unfinished"
    );
    assert!(actor.engine.pending_outcome().is_none());
    assert!(actor.frozen_hand.is_none());
    assert!(matches!(
        durable.try_recv(),
        Err(mpsc::error::TryRecvError::Empty)
    ));
    assert_unpublished(actor, survivor, &before)?;
    for _ in 0..10_000 {
        actor.advance_settlement()?;
        assert_unpublished(actor, survivor, &before)?;
        if !actor.engine.settlement_planning() {
            break;
        }
        assert!(actor.engine.pending_outcome().is_none());
        assert!(actor.frozen_hand.is_none());
        assert!(matches!(
            durable.try_recv(),
            Err(mpsc::error::TryRecvError::Empty)
        ));
    }
    assert!(
        !actor.engine.settlement_planning(),
        "bounded planning must finish"
    );
    Ok((survivor.clone(), before))
}

#[tokio::test]
async fn sliced_exact_payout_waits_for_preparation_and_matching_durable_receipt() -> TestResult {
    let (fixture, service, _) = Fixture::with_service().await?;
    fixture
        .verify(move |fixture| {
            Box::pin(async move {
                // Each receipt is terminal, so exercise each identity case on a fresh actor.
                for receipt_case in 0..3 {
                    let (mut actor, members) = attach(fixture, &service).await?;
                    let (sender, mut durable) = mpsc::channel(1);
                    actor.enable_durable_settlements(
                        sender,
                        Arc::new(WallClock(AtomicU64::new(1234))),
                    );
                    let (survivor, before) =
                        prepare_sliced_payout(&mut actor, &members, &mut durable)?;
                    let request = durable.try_recv()?;
                    let frozen = request.frozen_hand().ok_or("durable payload")?;
                    let expected = request.outcome().identity();
                    assert_eq!(frozen.identity(), expected);
                    assert_eq!(frozen.metadata().room_id, survivor.identity().room_id);
                    assert_eq!(
                        frozen.metadata().incarnation_id.0,
                        survivor.identity().incarnation_id
                    );
                    assert_eq!(frozen.metadata().completed_at.seconds(), 1234);
                    assert_eq!(
                        actor
                            .engine
                            .pending_outcome()
                            .ok_or("prepared")?
                            .settlement(),
                        request.outcome()
                    );
                    actor.advance_settlement()?;
                    assert!(matches!(
                        durable.try_recv(),
                        Err(mpsc::error::TryRecvError::Empty)
                    ));
                    let receipt_identity = match receipt_case {
                        0 => OutcomeIdentity::new(
                            HandId::from_uuid(Uuid::nil()),
                            expected.payload_hash(),
                        ),
                        1 => {
                            let mut hash = *expected.payload_hash().as_bytes();
                            *hash.first_mut().ok_or("hash byte")? ^= 1;
                            OutcomeIdentity::new(expected.hand_id(), PayloadHash::from_bytes(hash))
                        }
                        2 => expected,
                        _ => unreachable!(),
                    };
                    let revision = actor.revision;
                    assert!(request.acknowledge(receipt_identity));
                    let completion = actor.settlement.wait().await;
                    actor.complete_settlement(completion)?;
                    if receipt_identity == expected {
                        assert_eq!(actor.revision, revision.checked_next()?);
                        assert!(actor.engine.pending_outcome().is_none());
                        assert!(actor.frozen_hand.is_none());
                        let expected_stack = actor
                            .settings
                            .bounds()
                            .starting
                            .checked_add(actor.settings.bounds().small_blind)?;
                        let published = survivor.seat()?;
                        assert_eq!(published.stack, expected_stack);
                        assert_eq!(
                            published.inventory.ok_or("published chips")?.value(),
                            expected_stack
                        );
                        let committed = actor.snapshot(&survivor.session)?;
                        assert!(!committed.settling);
                        assert!(committed.view.last_result.is_some());
                        assert_eq!(
                            committed.view.seats.first().ok_or("winner")?.stack,
                            expected_stack
                        );
                    } else {
                        assert_eq!(actor.revision, revision);
                        assert_eq!(
                            actor
                                .engine
                                .pending_outcome()
                                .ok_or("retained")?
                                .settlement()
                                .identity(),
                            expected
                        );
                        assert!(actor.frozen_hand.is_some());
                        assert_unpublished(&actor, &survivor, &before)?;
                    }
                }
                Ok(())
            })
        })
        .await
}
