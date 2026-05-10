mod db;
mod telegram;
mod webhook;
mod ollama;
mod mcp;
mod gemini;

use std::sync::Arc;
use webhook::AppState;

use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing (logging)
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "openfang_orchestrator=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load environment variables from .env file if present
    dotenvy::dotenv().ok();

    tracing::info!("Initializing Database Connection...");
    let db = db::Db::new().await?;

    tracing::info!("Initializing shared HTTP client...");
    let http_client = reqwest::Client::new();

    tracing::info!("Initializing Telegram Client...");
    let telegram = telegram::TelegramClient::new(http_client.clone());
    
    tracing::info!("Initializing Ollama Client...");
    let ollama = ollama::OllamaClient::new(http_client.clone());
    
    tracing::info!("Initializing MCP Client...");
    let mcp = mcp::McpClient::new(http_client.clone());
    
    tracing::info!("Initializing Gemini Client...");
    let gemini = gemini::GeminiClient::new(http_client);

    let state = Arc::new(AppState { db, telegram, ollama, mcp, gemini });
    let app = webhook::create_router(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    tracing::info!("OpenFang Orchestrator listening on {}", listener.local_addr()?);
    
    axum::serve(listener, app).await?;

    Ok(())
}
