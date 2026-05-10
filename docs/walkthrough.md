# OpenFang Orchestrator - Rust Rewrite Walkthrough

I have successfully converted the OpenFang Orchestrator from Python (FastAPI) to a complete Rust (Axum) application.

Here is a breakdown of what was implemented:

### 1. **Project Initialization**

- Initialized a new Rust binary project using `cargo init`.
- Added dependencies to `Cargo.toml` (`axum`, `tokio`, `sqlx`, `reqwest`, `serde`, `reqwest-eventsource`, etc.).

### 2. **Database (CNPG) Setup**

- Created `src/db.rs` which initializes a `PgPool` with `sqlx`.
- Implemented an automatic query on startup to create the `sessions` table:

```sql
CREATE TABLE IF NOT EXISTS sessions (
    chat_id BIGINT PRIMARY KEY,
    context JSONB NOT NULL,
    updated_at TIMESTAMPTZ DEFAULT NOW()
);
```

- Added `.get_session()` and `.save_session()` for fast memory persistence.

### 3. **API Clients Implementation**

- **Ollama Client (`src/ollama.rs`)**: Uses `reqwest` to post a prompt to the local `llama3.2:8b` API asking for symbol extraction.
- **MCP Client (`src/mcp.rs`)**: Implements an SSE connection using `reqwest-eventsource` to listen to the TradingView MCP server, extracts the POST endpoint, calls `tools/call`, and waits for the message event result.
- **Gemini Client (`src/gemini.rs`)**: Sends raw technical data to the Google Gemini API to analyze trends and get deep insights.
- **Telegram Client (`src/telegram.rs`)**: Simple wrapper to parse Incoming Updates and send Telegram replies using the `sendMessage` endpoint.

### 4. **Pipeline Orchestration (`src/webhook.rs`)**

The `POST /webhook` endpoint handles everything asynchronously via `tokio::spawn`:

1. **Receive Webhook**: Extracts `chat_id` and `text`.
2. **Intent Extraction**: Calls Ollama to extract the `symbol`.
3. **Tool Call**: Posts to the MCP server with the `symbol`.
4. **Deep Insight**: Sends the raw MCP output to Gemini for final analysis.
5. **Persistence**: Saves the context and result to the CNPG Database.
6. **Final Report**: Sends the Gemini markdown response back to the user via Telegram.

### 5. **Git Commits Strategy**

I separated all the logic piece by piece into isolated Git commits as requested:

- `chore: add rust dependencies for axum, sqlx, reqwest`
- `feat: add sqlx database module with session storage table creation`
- `feat: setup axum webhook and telegram API wrapper`
- `feat: implement ollama api client for intent extraction`
- `feat: implement tradingview mcp client over sse`
- `feat: implement gemini client for deep insights`
- `feat: assemble pipeline logic combining ollama, mcp, and gemini`
- `chore: add Dockerfile and documentation`

### Next Steps

- You can build the image using: `docker build -t openfang-orchestrator:latest .`
- Make sure `DATABASE_URL`, `TELEGRAM_BOT_TOKEN`, `OLLAMA_URL`, `MCP_TRADING_URL`, and `GEMINI_API_KEY` are provided to the Pod from Vault / ESO.
