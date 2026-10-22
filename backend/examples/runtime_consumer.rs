//! Runnable public-library consumer using an isolated disposable database.
#[path = "../tests/runtime/fixture.rs"]
mod fixture;

use fixture::{Fixture, Result, creation, join};
use openholdem_backend::ws::nlhe::NlheAdapter;

#[tokio::main]
async fn main() -> Result {
    let mut app = Fixture::new().await?;
    let admin = app.guest().await?;
    let guest = app.guest().await?;
    let room = app
        .rooms
        .create(app.context(&admin), creation("Public runtime consumer")?)
        .await?;
    app.rooms
        .join(app.context(&guest), join(room.admission.handle.identity()))
        .await?;
    room.actor.start(&room.admission.handle).await?;
    let snapshot = room
        .actor
        .snapshot::<NlheAdapter>(&room.admission.handle)
        .await?;
    assert_eq!(snapshot.view.seats.len(), 2);
    assert!(snapshot.turn.is_some());
    let session = app.auth.authenticate(admin).await?;
    assert_eq!(app.registry.room_count(&session)?, 1);
    println!(
        "Public consumer: one shared registry, two live seats, real NLHE hand started; process={}",
        std::process::id()
    );
    app.close().await?;
    drop(app);
    assert!(
        room.actor
            .snapshot::<NlheAdapter>(&room.admission.handle)
            .await
            .is_err()
    );
    println!("Public consumer: shutdown joined actor and invalidated its command destination");
    Ok(())
}
