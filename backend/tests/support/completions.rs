use openholdem_backend::{
    db::{
        Database,
        hands::{CompletedAt, CompletionMetadata, FrozenHand, IncarnationId},
        persistence::{CompletionHooks, WriteError, WriteStage},
    },
    engine::{
        ids::{HandId, PlayerId, RoomId, UserId},
        money::ChipAmount,
        outcome::{PayloadHash, PendingOutcome, Settlement},
        participants::{HandStart, Participant},
    },
};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};
use uuid::Uuid;

pub type TestResult = Result<(), Box<dyn std::error::Error>>;

pub const fn user(number: u128) -> UserId {
    UserId::from_uuid(Uuid::from_u128(number))
}
pub const fn player(number: u128) -> PlayerId {
    PlayerId::from_uuid(Uuid::from_u128(number + 100))
}

pub fn metadata() -> Result<CompletionMetadata, WriteError> {
    Ok(CompletionMetadata {
        room_id: RoomId::from_uuid(Uuid::from_u128(800)),
        incarnation_id: IncarnationId(Uuid::from_u128(900)),
        completed_at: CompletedAt::new(1_234_567_890)?,
    })
}

pub fn mixed_outcome(number: u128) -> Result<PendingOutcome, Box<dyn std::error::Error>> {
    let start = HandStart::new(
        HandId::from_uuid(Uuid::from_u128(number)),
        (1..=5)
            .map(|number| {
                Ok(Participant::new(
                    player(number),
                    (number != 5).then(|| user(number)),
                    ChipAmount::new(100)?,
                ))
            })
            .collect::<Result<_, openholdem_backend::engine::money::MoneyError>>()?,
    )?;
    let results = vec![
        Settlement::new(player(1), ChipAmount::new(70)?, ChipAmount::new(20)?).at_showdown(),
        Settlement::new(player(2), ChipAmount::new(180)?, ChipAmount::new(100)?).at_showdown(),
        Settlement::new(player(3), ChipAmount::new(100)?, ChipAmount::ZERO)
            .with_refund(ChipAmount::new(10)?),
        Settlement::new(player(4), ChipAmount::new(50)?, ChipAmount::ZERO),
        Settlement::new(player(5), ChipAmount::new(100)?, ChipAmount::ZERO),
    ];
    Ok(PendingOutcome::new(start, results, &PayloadHash::sha256)?)
}

pub fn mixed(number: u128) -> Result<Arc<FrozenHand>, Box<dyn std::error::Error>> {
    Ok(Arc::new(FrozenHand::new(
        metadata()?,
        &mixed_outcome(number)?,
    )?))
}

pub async fn seed(database: &Database) -> TestResult {
    for number in 1..=4 {
        sqlx::query("INSERT INTO users VALUES (?, ?, ?, '$argon2id$v=19$m=19456,t=2,p=1$c2FsdA$aGFzaA', 'Player')")
            .bind(user(number).to_string()).bind(player(number).to_string()).bind(format!("user{number}"))
            .execute(database.pool()).await?;
    }
    Ok(())
}

pub async fn totals(database: &Database) -> Result<(i64, i64, i64), sqlx::Error> {
    sqlx::query_as("SELECT (SELECT count(*) FROM completed_hands), (SELECT count(*) FROM hand_results), (SELECT coalesce(sum(hands_played), 0) FROM user_stats)")
        .fetch_one(database.pool()).await
}

#[derive(Debug, Clone)]
pub struct Fault {
    pub stage: WriteStage,
    pub once: Arc<AtomicBool>,
    pub visits: Arc<AtomicUsize>,
    pub ambiguous: bool,
}

impl Fault {
    pub fn at(stage: WriteStage) -> Self {
        Self {
            stage,
            once: Arc::new(AtomicBool::new(true)),
            visits: Arc::new(AtomicUsize::new(0)),
            ambiguous: false,
        }
    }
}

impl CompletionHooks for Fault {
    fn reach(
        &self,
        stage: WriteStage,
    ) -> impl std::future::Future<Output = Result<(), WriteError>> + Send {
        if stage == self.stage {
            self.visits.fetch_add(1, Ordering::SeqCst);
            if self.once.swap(false, Ordering::SeqCst) {
                return std::future::ready(Err(if self.ambiguous {
                    WriteError::AmbiguousAcknowledgement
                } else {
                    WriteError::InjectedFailure
                }));
            }
        }
        std::future::ready(Ok(()))
    }
}
