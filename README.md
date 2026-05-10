# OpenFang Orchestrator 🤖📈

OpenFang Orchestrator is an asynchronous, event-driven Telegram Trading Bot Webhook microservice. It acts as the central brain, bridging user requests from Telegram to various Local and Cloud AI services to provide deep trading insights.

Originally written in Python (FastAPI), this project has been fully rewritten in **Rust** for maximum performance and memory safety.

## 🌟 Workflow Pipeline

1. **Receive Webhook**: Catches HTTP POST events from the Telegram Bot API (`POST /webhook`).
2. **Intent Extraction (Local AI)**: Sends the chat message to a Local LLM (**Ollama - Llama 3.2 8B**) to precisely extract the Trading Symbol (e.g., `BTCUSDT`, `EURUSD`).
3. **Tool Calling (MCP)**: Forwards the extracted symbol to a **TradingView MCP Server** over a Server-Sent Events (SSE) stream to fetch raw technical analysis data.
4. **Deep Insights (Cloud AI)**: Feeds the raw technical data into **Google Gemini 1.5 Pro** to generate a comprehensive analysis report, highlighting trends, support, and resistance levels.
5. **Persistence**: Saves the session context and analysis result to a **CloudNativePG (CNPG) PostgreSQL** database.
6. **Final Report**: Pushes the compiled markdown report back to the user via Telegram.

## 🛠 Tech Stack

- **Language**: Rust 🦀
- **Web Framework**: [Axum](https://github.com/tokio-rs/axum)
- **Async Runtime**: [Tokio](https://tokio.rs/)
- **Database ORM**: [SQLx](https://github.com/launchbadge/sqlx) (PostgreSQL)
- **HTTP Client**: [reqwest](https://github.com/seanmonstar/reqwest) & [reqwest-eventsource](https://github.com/jmagnuson/reqwest-eventsource)

## ⚙️ Environment Variables

The application relies on the following environment variables (which can be injected via `.env` for local dev or HashiCorp Vault / External Secrets Operator in Kubernetes):

| Variable | Description | Example |
| --- | --- | --- |
| `DATABASE_URL` | PostgreSQL connection string | `postgres://user:pass@localhost:5432/openfang` |
| `TELEGRAM_BOT_TOKEN` | Token for your Telegram Bot | `123456:ABC-DEF1234ghIkl-zyx57W2v1u123ew11` |
| `GEMINI_API_KEY` | Google AI Studio API Key | `AIzaSyB...` |
| `OLLAMA_URL` | URL of the Ollama service | `http://ollama.local-ai:11434` (Optional) |
| `MCP_TRADING_URL` | URL of the TradingView MCP | `http://mcp-trading.mcp-tools:8000` (Optional) |

## 🚀 Running Locally

1. Ensure you have Rust installed (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`).
2. Create a `.env` file in the root directory with the variables listed above.
3. Run the application:

   ```bash
   cargo run --release
   ```

4. The server will start on `http://0.0.0.0:3000`.

## 🐳 Docker Build

This project uses a multi-stage Dockerfile to keep the final image minimal.

```bash
docker build -t openfang-orchestrator:latest .
```

## 📖 Further Reading

For a detailed breakdown of how the migration to Rust was implemented, see the [Rust Rewrite Walkthrough](docs/walkthrough.md).
