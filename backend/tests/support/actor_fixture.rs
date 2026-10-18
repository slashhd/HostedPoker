use super::{
    fake,
    rooms::{self, Fixture},
};
use openholdem_backend::{
    engine::{
        ids::PlayerId,
        nlhe::{betting::Action, view::PlayerView},
    },
    ws::{
        RoomHandle,
        actor::RoomActor,
        clock::{MonotonicClock, TokioClock},
        commands::{ActionContext, ActorError, Snapshot},
        mailbox::ActorHandle,
        nlhe::{NlheAction, NlheAdapter, NlheGame},
        settlement_port::SettlementRequest,
    },
};
use std::sync::Arc;
use tokio::{sync::mpsc, task::JoinHandle};

pub async fn members(
    fixture: &mut Fixture,
    name: &str,
) -> Result<[RoomHandle; 2], Box<dyn std::error::Error>> {
    let owner = fixture.register(name).await?;
    let guest = fixture.guest().await?;
    let request = rooms::creation("Actor", 6)?;
    let room = fixture
        .registry
        .create(fixture.context(&owner), request)
        .await?;
    let member = fixture
        .registry
        .join(fixture.context(&guest), rooms::join(room.handle.identity()))
        .await?;
    assert!(matches!(
        fixture.service.mutate(rooms::logout(&owner)?).await,
        Err(openholdem_backend::auth::AuthError::Seated)
    ));
    Ok([room.handle, member.handle])
}

pub struct Poker {
    pub members: [RoomHandle; 2],
    pub handle: ActorHandle<NlheGame>,
    pub task: JoinHandle<Result<(), ActorError>>,
    pub settlements: mpsc::Receiver<SettlementRequest>,
}

impl Poker {
    pub async fn new(fixture: &mut Fixture) -> Result<Self, Box<dyn std::error::Error>> {
        Self::with_clock(fixture, Arc::new(TokioClock)).await
    }
    pub async fn with_clock(
        fixture: &mut Fixture,
        clock: Arc<dyn MonotonicClock>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let members = members(fixture, "ActorOwner").await?;
        let (actor, handle, settlements) = RoomActor::attach(
            &members[0],
            |settings, grants| NlheGame::new(settings, grants, Vec::new()),
            clock,
        )?;
        let task = tokio::spawn(actor.run());
        Ok(Self {
            members,
            handle,
            task,
            settlements,
        })
    }
    pub async fn start(&self) -> Result<Snapshot<PlayerView>, ActorError> {
        self.handle.start(&self.members[0]).await?;
        self.snapshot().await
    }
    pub async fn snapshot(&self) -> Result<Snapshot<PlayerView>, ActorError> {
        self.handle.snapshot::<NlheAdapter>(&self.members[0]).await
    }
    pub fn member(&self, player: PlayerId) -> Result<&RoomHandle, ActorError> {
        self.members
            .iter()
            .find(|member| member.seat().is_ok_and(|seat| seat.player_id == player))
            .ok_or(ActorError::Forbidden)
    }
    pub async fn act(
        &self,
        snapshot: &Snapshot<PlayerView>,
        action: Action,
    ) -> Result<openholdem_backend::engine::money::Revision, ActorError> {
        let turn = snapshot.turn.ok_or(ActorError::Stale)?;
        self.handle
            .action::<NlheAdapter>(
                self.member(turn.player)?,
                (
                    context(snapshot)?,
                    NlheAction {
                        action,
                        selection: None,
                    },
                ),
            )
            .await
    }
    pub async fn close(self) -> Result<(), Box<dyn std::error::Error>> {
        self.task.abort();
        assert!(self.task.await.is_err_and(|error| error.is_cancelled()));
        assert!(self.members[0].seat().is_err());
        Ok(())
    }
}

pub fn context<View>(snapshot: &Snapshot<View>) -> Result<ActionContext, ActorError> {
    let turn = snapshot.turn.ok_or(ActorError::Stale)?;
    Ok(ActionContext {
        room: snapshot.room,
        revision: snapshot.revision,
        hand: turn.hand,
        turn: turn.id,
    })
}

pub fn fake_member<'a>(
    members: &'a [RoomHandle],
    snapshot: &Snapshot<fake::View>,
) -> Result<&'a RoomHandle, ActorError> {
    let player = snapshot.turn.ok_or(ActorError::Stale)?.player;
    members
        .iter()
        .find(|member| member.seat().is_ok_and(|seat| seat.player_id == player))
        .ok_or(ActorError::Forbidden)
}
