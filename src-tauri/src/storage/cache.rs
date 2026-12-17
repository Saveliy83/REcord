use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::Path;

use super::migrations;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedMessage {
    pub id: String,
    pub channel_id: String,
    pub author: String,
    pub body: String,
    pub timestamp: String,
}

pub struct CacheDatabase(Connection);

impl CacheDatabase {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, String> {
        let connection = Connection::open(path).map_err(|error| error.to_string())?;
        migrations::apply(&connection).map_err(|error| error.to_string())?;
        Ok(Self(connection))
    }

    pub fn put_message(&self, message: &CachedMessage) -> Result<(), String> {
        self.0.execute(
            "INSERT INTO messages (id, channel_id, author, body, timestamp)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET body = excluded.body, timestamp = excluded.timestamp,
                 cached_at = CURRENT_TIMESTAMP",
            params![message.id, message.channel_id, message.author, message.body, message.timestamp],
        ).map(|_| ()).map_err(|error| error.to_string())
    }

    pub fn messages(&self, channel_id: &str) -> Result<Vec<CachedMessage>, String> {
        let mut statement = self.0.prepare(
            "SELECT id, channel_id, author, body, timestamp FROM messages
             WHERE channel_id = ?1 ORDER BY cached_at ASC"
        ).map_err(|error| error.to_string())?;
        let rows = statement.query_map([channel_id], |row| Ok(CachedMessage {
            id: row.get(0)?, channel_id: row.get(1)?, author: row.get(2)?,
            body: row.get(3)?, timestamp: row.get(4)?,
        })).map_err(|error| error.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|error| error.to_string())
    }

    pub fn clear(&self) -> Result<(), String> {
        self.0.execute("DELETE FROM messages", []).map(|_| ()).map_err(|error| error.to_string())
    }
}
