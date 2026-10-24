use super::rooms::{self, Fixture, TestResult};
use openholdem_backend::{
    auth::SessionToken,
    engine::{ids::PlayerId, nlhe::betting::Action},
    ws::{
        RoomHandle,
        actor::RoomActor,
        clock::TokioClock,
        commands::{ActionContext, ActorError},
        mailbox::ActorHandle,
        nlhe::{NlheAction, NlheAdapter, NlheGame},
        settlement_port::SettlementRequest,
    },
};
use std::sync::Arc;
use tokio::{sync::mpsc, task::JoinHandle};

pub struct Table {
    pub members: Vec<RoomHandle>,
    pub tokens: Vec<SessionToken>,
    pub handle: ActorHandle<NlheGame>,
    pub task: JoinHandle<Result<(), ActorError>>,
    pub settlements: mpsc::Receiver<SettlementRequest>,
}

impl Table {
    pub async fn new(
        fixture: &mut Fixture,
        lobby_count: usize,
        total: usize,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let mut identities = Vec::new();
        for _ in 0..total {
            let token = fixture.guest().await?;
            let player = fixture
                .service
                .authenticate(token.clone())
                .await?
                .principal()
                .player_id();
            identities.push((player, token));
        }
        identities.sort_by_key(|identity| std::cmp::Reverse(identity.0));
        let tokens: Vec<_> = identities.into_iter().map(|(_, token)| token).collect();
        let request = rooms::creation("Chronology", 6)?;
        let owner = fixture
            .registry
            .create(
                fixture.context(tokens.first().ok_or("creator token")?),
                request,
            )
            .await?
            .handle;
        let mut members = vec![owner];
        let identity = members.first().ok_or("creator")?.identity();
        for token in tokens.iter().take(lobby_count).skip(1) {
            members.push(
                fixture
                    .registry
                    .join(fixture.context(token), rooms::join(identity))
                    .await?
                    .handle,
            );
        }
        let (mut actor, handle, settlements) = RoomActor::attach(
            members.first().ok_or("creator")?,
            |settings, grants| NlheGame::new(settings, grants, None),
            Arc::new(TokioClock),
        )?;
        actor.enable_transport::<openholdem_backend::ws::nlhe_transport::NlheTransport>(&handle)?;
        let task = tokio::spawn(actor.run());
        let mut table = Self {
            members,
            tokens,
            handle,
            task,
            settlements,
        };
        if let Err(error) = table
            .admit_remaining(fixture, lobby_count)
            .await
            .map_err(|error| error.to_string())
        {
            table.close().await?;
            return Err(error.into());
        }
        Ok(table)
    }

    async fn admit_remaining(&mut self, fixture: &Fixture, from: usize) -> TestResult {
        for index in from..self.tokens.len() {
            let context = fixture.context(self.token(index)?);
            let request = rooms::join(self.member(0)?.identity());
            let member = fixture.registry.join(context, request).await?.handle;
            self.members.push(member);
        }
        Ok(())
    }

    pub async fn fold(&self) -> TestResult {
        let observer = self
            .members
            .iter()
            .find(|member| member.seat().is_ok())
            .ok_or("observer")?;
        let snapshot = self.handle.snapshot::<NlheAdapter>(observer).await?;
        let turn = snapshot.turn.ok_or("turn")?;
        let member = self
            .members
            .iter()
            .find(|member| {
                member
                    .seat()
                    .is_ok_and(|seat| seat.player_id == turn.player)
            })
            .ok_or("acting member")?;
        self.handle
            .action::<NlheAdapter>(
                member,
                (
                    ActionContext {
                        room: snapshot.room,
                        revision: snapshot.revision,
                        hand: turn.hand,
                        turn: turn.id,
                    },
                    NlheAction {
                        action: Action::Fold,
                        selection: None,
                    },
                ),
            )
            .await?;
        Ok(())
    }

    pub fn member(&self, index: usize) -> Result<&RoomHandle, ActorError> {
        self.members.get(index).ok_or(ActorError::Invariant)
    }

    pub fn token(&self, index: usize) -> Result<&SessionToken, ActorError> {
        self.tokens.get(index).ok_or(ActorError::Invariant)
    }

    pub fn player(&self, index: usize) -> Result<PlayerId, ActorError> {
        Ok(self
            .member(index)?
            .seat()
            .map_err(|_| ActorError::Invariant)?
            .player_id)
    }

    pub async fn close(self) -> TestResult {
        self.task.abort();
        match self.task.await {
            Err(error) if error.is_cancelled() => Ok(()),
            Err(error) => Err(error.into()),
            Ok(result) => {
                result?;
                Err("actor exited before owned shutdown".into())
            }
        }
    }
}
