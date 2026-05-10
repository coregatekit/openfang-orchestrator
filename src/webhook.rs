use axum::{
    extract::{State, Json},
    routing::post,
    Router,
};
use std::sync::Arc;

use crate::db::Db;
use crate::telegram::{Update, TelegramClient, SendMessageRequest};

pub struct AppState {
    pub db: Db,
    pub telegram: TelegramClient,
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
            // For now, just echo the text back
            let req = SendMessageRequest {
                chat_id,
                text: format!("Echo: {}", text),
                parse_mode: None,
            };

            if let Err(e) = state.telegram.send_message(req).await {
                tracing::error!("Error sending message: {}", e);
            }
        }
    }

    "OK"
}
