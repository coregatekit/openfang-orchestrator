use reqwest::Client;
use reqwest_eventsource::{Event, EventSource};
use serde_json::json;
use futures::stream::StreamExt;

#[derive(Clone)]
pub struct McpClient {
    client: Client,
    base_url: String,
}

impl McpClient {
    pub fn new() -> Self {
        let base_url = std::env::var("MCP_TRADING_URL")
            .unwrap_or_else(|_| "http://mcp-trading.mcp-tools:8000".to_string());
            
        Self {
            client: Client::new(),
            base_url,
        }
    }

    pub async fn get_technical_data(&self, symbol: &str) -> anyhow::Result<String> {
        let sse_url = format!("{}/sse", self.base_url);
        let mut es = EventSource::get(sse_url);

        let mut post_endpoint = None;

        // First, read the connection endpoint from the SSE stream
        while let Some(event) = es.next().await {
            match event {
                Ok(Event::Open) => tracing::debug!("MCP SSE Connection Open!"),
                Ok(Event::Message(message)) => {
                    tracing::debug!("MCP Message Event: {:#?}", message);
                    if message.event == "endpoint" {
                        let endpoint_url = message.data.trim_matches('"'); // basic parsing
                        // Ensure it's a full URL or append it
                        post_endpoint = Some(if endpoint_url.starts_with("http") {
                            endpoint_url.to_string()
                        } else {
                            format!("{}{}", self.base_url, endpoint_url)
                        });
                        break;
                    }
                }
                Err(e) => {
                    tracing::error!("MCP SSE Error: {}", e);
                    anyhow::bail!("MCP SSE Error: {}", e);
                }
            }
        }

        let post_endpoint = post_endpoint.ok_or_else(|| anyhow::anyhow!("Did not receive MCP endpoint"))?;

        // Prepare JSON-RPC payload for calling tool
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

        // Send POST request with the tool call
        let res = self.client.post(&post_endpoint)
            .json(&payload)
            .send()
            .await?;

        if !res.status().is_success() {
            anyhow::bail!("MCP POST Error: {}", res.status());
        }

        // Wait for the JSON-RPC response on the SSE stream
        while let Some(event) = es.next().await {
            if let Ok(Event::Message(message)) = event {
                if message.event == "message" {
                    let data: serde_json::Value = serde_json::from_str(&message.data)?;
                    if data["id"] == 1 {
                        // Extract the result (tool call result text)
                        if let Some(result) = data.get("result") {
                            return Ok(result.to_string());
                        }
                    }
                }
            }
        }

        anyhow::bail!("Did not receive response from MCP tool call")
    }
}
