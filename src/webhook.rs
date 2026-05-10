use axum::{
    extract::{State, Json},
    routing::post,
    Router,
};
use std::sync::Arc;

use crate::db::Db;
use crate::telegram::{Update, TelegramClient, SendMessageRequest};
use crate::ollama::OllamaClient;
use crate::mcp::McpClient;
use crate::gemini::GeminiClient;

pub struct AppState {
    pub db: Db,
    pub telegram: TelegramClient,
    pub ollama: OllamaClient,
    pub mcp: McpClient,
    pub gemini: GeminiClient,
}

pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/webhook", post(webhook_handler))
        .with_state(state)
}

async fn webhook_handler(
    State(state): State<Arc<AppState>>,
    Json(update): Json<Update>,
) -> &'static str {
    tracing::info!("Received update: {:?}", update);

    if let Some(msg) = update.message {
        let chat_id = msg.chat.id;
        
        if let Some(text) = msg.text {
            tokio::spawn(async move {
                if let Err(e) = process_message(state, chat_id, text).await {
                    tracing::error!(chat_id, "process_message failed: {:?}", e);
                }
            });
        }
    }

    "OK"
}

async fn process_message(state: Arc<AppState>, chat_id: i64, text: String) -> anyhow::Result<()> {
    // 1. Intent Extraction (Ollama)
    tracing::info!("Extracting symbol for chat {} with text '{}'", chat_id, text);
    let symbol = state.ollama.extract_intent(&text).await?;
    tracing::info!("Extracted Symbol: {}", symbol);

    if symbol.is_empty() {
        let req = SendMessageRequest {
            chat_id,
            text: "Could not extract a trading symbol from your message.".to_string(),
            parse_mode: None,
        };
        state.telegram.send_message(req).await?;
        return Ok(());
    }

    // Send a "Processing..." message
    let req = SendMessageRequest {
        chat_id,
        text: format!("Processing analysis for symbol: {}...", symbol),
        parse_mode: None,
    };
    let _ = state.telegram.send_message(req).await;

    // 2. Tool Calling (MCP TradingView)
    tracing::info!("Fetching technical data for {}", symbol);
    let raw_data = state.mcp.get_technical_data(&symbol).await?;
    tracing::debug!("Raw Data: {}", raw_data);

    // 3. Deep Insights (Gemini)
    tracing::info!("Getting deep insights from Gemini for {}", symbol);
    let analysis = state.gemini.analyze_data(&symbol, &raw_data).await?;

    // 4. Save Session (CNPG)
    let session_context = serde_json::json!({
        "last_symbol": symbol,
        "last_analysis": analysis,
        "timestamp": chrono::Utc::now(),
    });
    if let Err(e) = state.db.save_session(chat_id, session_context).await {
        tracing::error!("Failed to save session for chat {}: {}", chat_id, e);
    }

    // 5. Final Report (Telegram)
    let req = SendMessageRequest {
        chat_id,
        text: analysis,
        parse_mode: Some("Markdown".to_string()),
    };
    state.telegram.send_message(req).await?;

    Ok(())
}
