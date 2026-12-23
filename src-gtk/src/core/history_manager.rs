use crate::core::app_data_dir;
use crate::core::error::AppError;
use crate::core::types::HistoryItem;
use rusqlite::{params, Connection};

pub fn open_db() -> Result<Connection, AppError> {
    let data_dir = app_data_dir();
    let db_path = data_dir.join("history.db");
    let conn = Connection::open(db_path)?;
    init_schema(&conn)?;
    Ok(conn)
}

pub fn init_schema_pub(conn: &Connection) -> Result<(), AppError> {
    init_schema(conn)
}

fn init_schema(conn: &Connection) -> Result<(), AppError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS history (
            id          TEXT PRIMARY KEY,
            url         TEXT NOT NULL,
            title       TEXT NOT NULL,
            thumbnail   TEXT,
            platform    TEXT NOT NULL,
            output_path TEXT NOT NULL,
            file_size   INTEGER,
            duration    REAL,
            completed_at INTEGER NOT NULL,
            config_json TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_history_completed_at ON history(completed_at DESC);",
    )?;
    Ok(())
}

pub fn insert_history(conn: &Connection, item: &HistoryItem) -> Result<(), AppError> {
    conn.execute(
        "INSERT OR REPLACE INTO history
         (id, url, title, thumbnail, platform, output_path, file_size, duration, completed_at, config_json)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
        params![
            item.id,
            item.url,
            item.title,
            item.thumbnail,
            item.platform,
            item.output_path,
            item.file_size,
            item.duration,
            item.completed_at,
            item.config_json,
        ],
    )?;
    Ok(())
}

pub fn get_history(
    conn: &Connection,
    page: u32,
    limit: u32,
) -> Result<Vec<HistoryItem>, AppError> {
    let offset = page * limit;
    let mut stmt = conn.prepare(
        "SELECT id, url, title, thumbnail, platform, output_path, file_size, duration, completed_at, config_json
         FROM history ORDER BY completed_at DESC LIMIT ?1 OFFSET ?2",
    )?;
    let items = stmt
        .query_map(params![limit, offset], |row| {
            Ok(HistoryItem {
                id: row.get(0)?,
                url: row.get(1)?,
                title: row.get(2)?,
                thumbnail: row.get(3)?,
                platform: row.get(4)?,
                output_path: row.get(5)?,
                file_size: row.get(6)?,
                duration: row.get(7)?,
                completed_at: row.get(8)?,
                config_json: row.get(9)?,
            })
        })?
        .filter_map(|r| r.ok())
        .collect();
    Ok(items)
}

pub fn clear_history(conn: &Connection) -> Result<(), AppError> {
    conn.execute("DELETE FROM history", [])?;
    Ok(())
}

pub fn delete_history_item(conn: &Connection, id: &str) -> Result<(), AppError> {
    conn.execute("DELETE FROM history WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn prune_older_than(conn: &Connection, cutoff_timestamp: i64) -> Result<(), AppError> {
    conn.execute(
        "DELETE FROM history WHERE completed_at < ?1",
        params![cutoff_timestamp],
    )?;
    Ok(())
}

pub fn search_history(conn: &Connection, query: &str) -> Result<Vec<HistoryItem>, AppError> {
    let pattern = format!("%{query}%");
    let mut stmt = conn.prepare(
        "SELECT id, url, title, thumbnail, platform, output_path, file_size, duration, completed_at, config_json
         FROM history WHERE title LIKE ?1 OR url LIKE ?1
         ORDER BY completed_at DESC LIMIT 100",
    )?;
    let items = stmt
        .query_map(params![pattern], |row| {
            Ok(HistoryItem {
                id: row.get(0)?,
                url: row.get(1)?,
                title: row.get(2)?,
                thumbnail: row.get(3)?,
                platform: row.get(4)?,
                output_path: row.get(5)?,
                file_size: row.get(6)?,
                duration: row.get(7)?,
                completed_at: row.get(8)?,
                config_json: row.get(9)?,
            })
        })?
        .filter_map(|r| r.ok())
        .collect();
    Ok(items)
}
