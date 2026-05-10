use reqwest::Client;
use reqwest_eventsource::{Event, EventSource};
use serde_json::json;
use futures::stream::StreamExt;
use tokio::sync::mpsc;

#[derive(Clone)]
pub struct McpClient {
    client: Client,
    base_url: String,
}

impl McpClient {
    pub fn new(client: Client) -> Self {
        let base_url = std::env::var("MCP_TRADING_URL")
            .unwrap_or_else(|_| "http://mcp-trading.mcp-tools:8000".to_string());
            
        Self { client, base_url }
    }

    pub async fn get_technical_data(&self, symbol: &str) -> anyhow::Result<String> {
        let sse_url = format!("{}/sse", self.base_url);
        let es = EventSource::get(sse_url);
        let base_url = self.base_url.clone();

        // Use an enum to distinguish SSE event types sent through the channel
        #[derive(Debug)]
        enum SseEvent {
            Endpoint(String),
            Result(serde_json::Value),
            Error(String),
        }

        let (tx, mut rx) = mpsc::channel::<SseEvent>(32);

        // Spawn a background task to continuously poll the SSE stream
        // so it never stalls while we await the HTTP POST.
        tokio::spawn(async move {
            let mut es = es;
            while let Some(event) = es.next().await {
                match event {
                    Ok(Event::Open) => {
                        tracing::debug!("MCP SSE Connection Open!");
                    }
                    Ok(Event::Message(message)) => {
                        tracing::debug!("MCP Message Event: {:#?}", message);
                        if message.event == "endpoint" {
                            let endpoint_url = message.data.trim_matches('"');
                            let full_url = if endpoint_url.starts_with("http") {
                                endpoint_url.to_string()
                            } else {
                                format!("{}{}", base_url, endpoint_url)
                            };
                            if tx.send(SseEvent::Endpoint(full_url)).await.is_err() {
                                break; // receiver dropped
                            }
                        } else if message.event == "message" {
                            match serde_json::from_str::<serde_json::Value>(&message.data) {
                                Ok(data) => {
                                    if tx.send(SseEvent::Result(data)).await.is_err() {
                                        break;
                                    }
                                }
                                Err(e) => {
                                    let _ = tx.send(SseEvent::Error(format!("JSON parse error: {}", e))).await;
                                    break;
                                }
                            }
                        }
                    }
                    Err(e) => {
                        tracing::error!("MCP SSE Error: {}", e);
                        let _ = tx.send(SseEvent::Error(format!("MCP SSE Error: {}", e))).await;
                        break;
                    }
                }
            }
        });

        // 1. Wait for the endpoint from the SSE stream
        let post_endpoint = loop {
            match rx.recv().await {
                Some(SseEvent::Endpoint(url)) => break url,
                Some(SseEvent::Error(e)) => anyhow::bail!(e),
                Some(_) => continue, // ignore unexpected events before endpoint
                None => anyhow::bail!("SSE stream closed before receiving MCP endpoint"),
            }
        };

        // 2. Prepare and send the JSON-RPC tool call
        let payload = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": {
                "name": "get_technical_analysis",
                "arguments": {
                    "symbol": symbol
                }
            }
        });

        let res = self.client.post(&post_endpoint)
            .json(&payload)
            .send()
            .await?;

        if !res.status().is_success() {
            anyhow::bail!("MCP POST Error: {}", res.status());
        }

        // 3. Wait for the JSON-RPC response from the SSE stream
        loop {
            match rx.recv().await {
                Some(SseEvent::Result(data)) => {
                    if data["id"] == 1 {
                        if let Some(result) = data.get("result") {
                            return Ok(result.to_string());
                        }
                    }
                    // Not our response, keep waiting
                }
                Some(SseEvent::Error(e)) => anyhow::bail!(e),
                Some(_) => continue,
                None => anyhow::bail!("SSE stream closed before receiving MCP tool call response"),
            }
        }
    }
}
