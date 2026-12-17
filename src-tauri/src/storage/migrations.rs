use rusqlite::{Connection, Result};

pub fn apply(connection: &Connection) -> Result<()> {
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );
        CREATE TABLE IF NOT EXISTS messages (
            id TEXT PRIMARY KEY,
            channel_id TEXT NOT NULL,
            author TEXT NOT NULL,
            body TEXT NOT NULL,
            timestamp TEXT NOT NULL,
            cached_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );
        CREATE INDEX IF NOT EXISTS idx_messages_channel_timestamp
            ON messages(channel_id, cached_at DESC);
        CREATE TABLE IF NOT EXISTS cache_index (
            key TEXT PRIMARY KEY,
            size_bytes INTEGER NOT NULL DEFAULT 0,
            last_accessed TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );"
    )
}
