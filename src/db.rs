use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::env;

#[derive(Clone)]
pub struct Db {
    pub pool: PgPool,
}

impl Db {
    pub async fn new() -> anyhow::Result<Self> {
        let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(&database_url)
            .await?;

        // Simple automatic migration for session table
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS sessions (
                chat_id BIGINT PRIMARY KEY,
                context JSONB NOT NULL,
                updated_at TIMESTAMPTZ DEFAULT NOW()
            );
            "#,
        )
        .execute(&pool)
        .await?;

        Ok(Self { pool })
    }

    pub async fn get_session(&self, chat_id: i64) -> anyhow::Result<Option<serde_json::Value>> {
        let row = sqlx::query(
            r#"SELECT context FROM sessions WHERE chat_id = $1"#,
        )
        .bind(chat_id)
        .fetch_optional(&self.pool)
        .await?;

        if let Some(r) = row {
            use sqlx::Row;
            let context: serde_json::Value = r.try_get("context")?;
            Ok(Some(context))
        } else {
            Ok(None)
        }
    }

    pub async fn save_session(&self, chat_id: i64, context: serde_json::Value) -> anyhow::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO sessions (chat_id, context, updated_at)
            VALUES ($1, $2, NOW())
            ON CONFLICT (chat_id)
            DO UPDATE SET context = $2, updated_at = NOW();
            "#,
        )
        .bind(chat_id)
        .bind(context)
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
}
