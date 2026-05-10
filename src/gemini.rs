use reqwest::Client;
use serde_json::json;
use std::env;

#[derive(Clone)]
pub struct GeminiClient {
    client: Client,
    api_key: String,
}

impl GeminiClient {
    pub fn new() -> Self {
        let api_key = env::var("GEMINI_API_KEY").expect("GEMINI_API_KEY must be set");
        Self {
            client: Client::new(),
            api_key,
        }
    }

    pub async fn analyze_data(&self, symbol: &str, raw_data: &str) -> anyhow::Result<String> {
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-1.5-pro:generateContent?key={}",
            self.api_key
        );

        let prompt = format!(
            "You are an expert trading analyst. I have raw technical data for {}. Please analyze it, summarize the trends, identify support and resistance levels, and provide a clear, concise trading insight report suitable for a Telegram message.\n\nRaw Data:\n{}",
            symbol, raw_data
        );

        let payload = json!({
            "contents": [{
                "parts": [{"text": prompt}]
            }]
        });

        let res = self.client.post(&url)
            .json(&payload)
            .send()
            .await?;

        if !res.status().is_success() {
            let status = res.status();
            let body = res.text().await?;
            tracing::error!("Gemini API Error: {} - {}", status, body);
            anyhow::bail!("Gemini API Error: {}", status);
        }

        let res_json: serde_json::Value = res.json().await?;
        
        // Extract the generated text
        if let Some(text) = res_json["candidates"][0]["content"]["parts"][0]["text"].as_str() {
            Ok(text.to_string())
        } else {
            anyhow::bail!("Failed to parse Gemini response")
        }
    }
}
