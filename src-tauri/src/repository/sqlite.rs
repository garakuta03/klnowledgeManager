use crate::models::{Resource, ResourceType};
use crate::repository::{ResourceFilter, ResourceRepository};
use async_trait::async_trait;
use rusqlite::{Connection, Result};
use std::sync::{Arc, Mutex};

pub struct SQLiteRepository {
    conn: Arc<Mutex<Connection>>,
}

impl SQLiteRepository {
    pub fn new(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;

        // テーブル作成
        conn.execute(
            "CREATE TABLE IF NOT EXISTS resources (
                id TEXT PRIMARY KEY,
                resource_type TEXT NOT NULL,
                title TEXT NOT NULL,
                encrypted_content BLOB NOT NULL,
                iv TEXT NOT NULL,
                auth_tag TEXT NOT NULL,
                thumbnail BLOB,
                extracted_text TEXT,
                markdown_content TEXT,
                tags TEXT,
                metadata TEXT,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
            )",
            [],
        )?;

        // インデックス作成
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_resource_type ON resources(resource_type)",
            [],
        )?;

        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_tags ON resources(tags)",
            [],
        )?;

        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_created ON resources(created_at)",
            [],
        )?;

        // 全文検索用インデックス（FTS5）
        conn.execute(
            "CREATE VIRTUAL TABLE IF NOT EXISTS resources_fts USING fts5(
                id UNINDEXED,
                title,
                extracted_text,
                tags,
                content='resources',
                content_rowid='rowid'
            )",
            [],
        )?;

        // FTS5トリガー（自動更新）
        conn.execute(
            "CREATE TRIGGER IF NOT EXISTS resources_fts_insert AFTER INSERT ON resources BEGIN
                INSERT INTO resources_fts(rowid, id, title, extracted_text, tags)
                VALUES (new.rowid, new.id, new.title, new.extracted_text, new.tags);
            END",
            [],
        )?;

        conn.execute(
            "CREATE TRIGGER IF NOT EXISTS resources_fts_delete AFTER DELETE ON resources BEGIN
                DELETE FROM resources_fts WHERE rowid = old.rowid;
            END",
            [],
        )?;

        conn.execute(
            "CREATE TRIGGER IF NOT EXISTS resources_fts_update AFTER UPDATE ON resources BEGIN
                UPDATE resources_fts
                SET title = new.title,
                    extracted_text = new.extracted_text,
                    tags = new.tags
                WHERE rowid = new.rowid;
            END",
            [],
        )?;

        Ok(SQLiteRepository {
            conn: Arc::new(Mutex::new(conn)),
        })
    }
}

#[async_trait]
impl ResourceRepository for SQLiteRepository {
    async fn insert(&self, resource: &Resource) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO resources
            (id, resource_type, title, encrypted_content, iv, auth_tag, thumbnail, extracted_text, markdown_content, tags, metadata)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            rusqlite::params![
                resource.id,
                resource.resource_type.as_str(),
                resource.title,
                resource.encrypted_content,
                resource.iv,
                resource.auth_tag,
                resource.thumbnail,
                resource.extracted_text,
                resource.markdown_content,
                resource.tags,
                resource.metadata,
            ],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    async fn get(&self, id: &str) -> Result<Resource, String> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT * FROM resources WHERE id = ?1",
            [id],
            |row| {
                Ok(Resource {
                    id: row.get(0)?,
                    resource_type: ResourceType::from_str(row.get::<_, String>(1)?.as_str())
                        .ok_or(rusqlite::Error::InvalidQuery)?,
                    title: row.get(2)?,
                    encrypted_content: row.get(3)?,
                    iv: row.get(4)?,
                    auth_tag: row.get(5)?,
                    thumbnail: row.get(6)?,
                    extracted_text: row.get(7)?,
                    markdown_content: row.get(8)?,
                    tags: row.get(9)?,
                    metadata: row.get(10)?,
                    created_at: row.get(11)?,
                    updated_at: row.get(12)?,
                })
            },
        ).map_err(|e| e.to_string())
    }

    async fn list(&self, filter: Option<ResourceFilter>) -> Result<Vec<Resource>, String> {
        let conn = self.conn.lock().unwrap();

        let mut sql = "SELECT * FROM resources WHERE 1=1".to_string();

        if let Some(f) = &filter {
            if let Some(rt) = &f.resource_type {
                sql.push_str(&format!(" AND resource_type = '{}'", rt.as_str()));
            }
            if let Some(tags) = &f.tags {
                for tag in tags {
                    sql.push_str(&format!(" AND tags LIKE '%{}%'", tag));
                }
            }
            if let Some(date_from) = &f.date_from {
                sql.push_str(&format!(" AND created_at >= '{}'", date_from));
            }
            if let Some(date_to) = &f.date_to {
                sql.push_str(&format!(" AND created_at <= '{}'", date_to));
            }
        }

        sql.push_str(" ORDER BY created_at DESC");

        let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
        let resources = stmt.query_map([], |row| {
            Ok(Resource {
                id: row.get(0)?,
                resource_type: ResourceType::from_str(row.get::<_, String>(1)?.as_str())
                    .ok_or(rusqlite::Error::InvalidQuery)?,
                title: row.get(2)?,
                encrypted_content: row.get(3)?,
                iv: row.get(4)?,
                auth_tag: row.get(5)?,
                thumbnail: row.get(6)?,
                extracted_text: row.get(7)?,
                markdown_content: row.get(8)?,
                tags: row.get(9)?,
                metadata: row.get(10)?,
                created_at: row.get(11)?,
                updated_at: row.get(12)?,
            })
        }).map_err(|e| e.to_string())?;

        resources.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    async fn delete(&self, id: &str) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM resources WHERE id = ?1", [id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    async fn update_tags(&self, id: &str, tags: &str) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE resources SET tags = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
            rusqlite::params![tags, id],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    async fn update_markdown(&self, id: &str, markdown: &str) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE resources SET markdown_content = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
            rusqlite::params![markdown, id],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    async fn search(&self, query: &str, resource_types: Option<Vec<ResourceType>>) -> Result<Vec<Resource>, String> {
        let conn = self.conn.lock().unwrap();

        // FTS5を使用した全文検索
        let mut sql = "SELECT r.* FROM resources r
                      JOIN resources_fts fts ON r.rowid = fts.rowid
                      WHERE resources_fts MATCH ?1".to_string();

        if let Some(types) = resource_types {
            let types_str: Vec<String> = types.iter().map(|t| format!("'{}'", t.as_str())).collect();
            sql.push_str(&format!(" AND r.resource_type IN ({})", types_str.join(",")));
        }

        sql.push_str(" ORDER BY rank");

        let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
        let resources = stmt.query_map([query], |row| {
            Ok(Resource {
                id: row.get(0)?,
                resource_type: ResourceType::from_str(row.get::<_, String>(1)?.as_str())
                    .ok_or(rusqlite::Error::InvalidQuery)?,
                title: row.get(2)?,
                encrypted_content: row.get(3)?,
                iv: row.get(4)?,
                auth_tag: row.get(5)?,
                thumbnail: row.get(6)?,
                extracted_text: row.get(7)?,
                markdown_content: row.get(8)?,
                tags: row.get(9)?,
                metadata: row.get(10)?,
                created_at: row.get(11)?,
                updated_at: row.get(12)?,
            })
        }).map_err(|e| e.to_string())?;

        resources.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    async fn get_all_tags(&self) -> Result<Vec<String>, String> {
        let conn = self.conn.lock().unwrap();
        let resources = conn.prepare("SELECT tags FROM resources")
            .and_then(|mut stmt| {
                stmt.query_map([], |row| row.get::<_, String>(0))
                    .and_then(|rows| rows.collect::<Result<Vec<_>, _>>())
            })
            .map_err(|e| e.to_string())?;

        let mut all_tags: Vec<String> = Vec::new();
        for tags_json in resources {
            if let Ok(tags) = serde_json::from_str::<Vec<String>>(&tags_json) {
                all_tags.extend(tags);
            }
        }

        all_tags.sort();
        all_tags.dedup();

        Ok(all_tags)
    }
}
