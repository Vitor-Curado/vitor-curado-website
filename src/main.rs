use vitorcurado_server::{
    bootstrap::build_listener_and_app, cli::Cli, error::AppError,
    shutdown::graceful_shutdown_signal, telemetry::init_tracing,
};

use clap::Parser;
use dotenvy::dotenv;

#[tokio::main]
async fn main() -> Result<(), AppError> {
    dotenv().ok();

    let cli = Cli::parse();
    match cli.command {
        Some(command) => {
            vitorcurado_server::cli::run(command).await?;
        }

        None => {
            init_tracing();

            let (listener, app) = build_listener_and_app().await?;

            tracing::info!(
                addr = %listener.local_addr()?,
                "Server listening"
            );

            axum::serve(listener, app)
                .with_graceful_shutdown(graceful_shutdown_signal())
                .await?;

            tracing::info!("Server stopped");
        }
    }

    Ok(())
}
