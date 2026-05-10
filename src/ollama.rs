use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct GenerateRequest {
    model: String,
    prompt: String,
    stream: bool,
}

#[derive(Deserialize)]
struct GenerateResponse {
    response: String,
}

#[derive(Clone)]
pub struct OllamaClient {
    client: Client,
    base_url: String,
}

impl OllamaClient {
    pub fn new() -> Self {
        let base_url = std::env::var("OLLAMA_URL")
            .unwrap_or_else(|_| "http://ollama.local-ai:11434".to_string());
            
        Self {
            client: Client::new(),
            base_url,
        }
    }

    pub async fn extract_intent(&self, text: &str) -> anyhow::Result<String> {
        let url = format!("{}/api/generate", self.base_url);
        
        let prompt = format!(
            "Extract the trading symbol from the following user message. Return ONLY the symbol (e.g. BTCUSDT, EURUSD). Message: '{}'", 
            text
        );

        let req = GenerateRequest {
            model: "llama3.2:8b".to_string(), // Adjust model name if needed
            prompt,
            stream: false,
        };

        let res = self.client.post(&url)
            .json(&req)
            .send()
            .await?;

        if !res.status().is_success() {
            anyhow::bail!("Ollama API Error: {}", res.status());
        }

        let gen_res: GenerateResponse = res.json().await?;
        Ok(gen_res.response.trim().to_string())
    }
}
