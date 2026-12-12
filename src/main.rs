use adapters::{AppConfig, telemetry};
use chronoa::error::AppError;
use clap::{Parser, Subcommand};

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Run,
}

#[tokio::main]
async fn main() -> Result<(), AppError> {
    let cli = Cli::parse();
    let config: AppConfig = AppConfig::new("../.env")?;
    telemetry(&config);
    //let cache = CacheEngine::new(&config).await?;
    //let db = AppDbPool::new(&config).await?;
    //let clock = AppClock::new();
    //let state = AppState { cache, db, clock };
    match &cli.command {
        Commands::Run => {}
    }
    Ok(())
}
