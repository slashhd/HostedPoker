use super::{
    rooms::TestResult,
    support::{self, Harness},
};

#[tokio::test]
async fn repeated_client_closes_release_reservations_without_affecting_other_principal()
-> TestResult {
    let mut harness = Harness::new().await?;
    let mut other = harness.connect(1).await?;
    support::hello(&mut other, &harness.tokens[1]).await?;
    for _ in 0..5 {
        let mut socket = harness.connect(0).await?;
        support::hello(&mut socket, &harness.tokens[0]).await?;
        socket.close(None).await?;
        support::closed(&mut socket).await?;
    }
    support::subscribe(&mut other, harness.identity()).await?;
    harness.close().await
}
