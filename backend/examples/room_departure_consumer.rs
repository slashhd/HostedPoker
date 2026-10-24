//! Public native departure exercised against authenticated remaining-player sockets.

#[path = "../tests/support/database.rs"]
mod database;
#[path = "../tests/support/rooms.rs"]
mod rooms;
#[path = "../tests/support/departure_fixture.rs"]
mod support;
#[path = "../tests/support/departure_wire.rs"]
mod wire;

#[tokio::main]
async fn main() -> rooms::TestResult {
    let mut fixture = rooms::Fixture::new().await?;
    let result = consume(&mut fixture)
        .await
        .map_err(|error| error.to_string());
    let fixture_cleanup = fixture.close().await.map_err(|error| error.to_string());
    drop(fixture);
    fixture_cleanup?;
    result?;
    println!(
        "actor joined; auth stopped; DB pool closed; registry, leases and temporary database dropped; native only, no wire leave or DB durability claim"
    );
    Ok(())
}

async fn consume(fixture: &mut rooms::Fixture) -> rooms::TestResult {
    let account = fixture.register("NativeDepartureConsumer").await?;
    drop(account);
    let mut table = support::Table::new(fixture, 2, 4).await?;
    let result = wire::exercise(fixture, &mut table)
        .await
        .map_err(|error| error.to_string());
    table.close().await?;
    result?;
    Ok(())
}
