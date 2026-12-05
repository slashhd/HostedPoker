//! Loopback-only application launcher.

mod app;

#[tokio::main]
async fn main() -> std::process::ExitCode {
    match app::run().await {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("OpenHoldem startup or shutdown failed: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}
