use crate::models::{Resource, ResourceType};
use async_trait::async_trait;

// DB操作の抽象トレイト
#[async_trait]
pub trait ResourceRepository: Send + Sync {
    async fn insert(&self, resource: &Resource) -> Result<(), String>;
    async fn get(&self, id: &str) -> Result<Resource, String>;
    async fn list(&self, filter: Option<ResourceFilter>) -> Result<Vec<Resource>, String>;
    async fn delete(&self, id: &str) -> Result<(), String>;
    async fn update_tags(&self, id: &str, tags: &str) -> Result<(), String>;
    async fn update_markdown(&self, id: &str, markdown: &str) -> Result<(), String>;
    async fn search(&self, query: &str, resource_types: Option<Vec<ResourceType>>) -> Result<Vec<Resource>, String>;
    async fn get_all_tags(&self) -> Result<Vec<String>, String>;
}

#[derive(Debug, Clone)]
pub struct ResourceFilter {
    pub resource_type: Option<ResourceType>,
    pub tags: Option<Vec<String>>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

// SQLite実装をインポート
pub mod sqlite;

// PostgreSQL実装（Phase 4）
// pub mod postgres;
