use crate::models::ResourceType;
use async_trait::async_trait;

// パーサートレイト
#[allow(dead_code)]
#[async_trait]
pub trait ResourceParser: Send + Sync {
    fn supported_types(&self) -> Vec<ResourceType>;
    async fn parse(&self, data: &[u8], resource_type: ResourceType) -> Result<ParsedContent, String>;
}

#[allow(dead_code)]
#[derive(Debug)]
pub struct ParsedContent {
    pub title: String,
    pub text: String,
    pub metadata: serde_json::Value,
}

// PDFパーサー
pub mod pdf;

// 将来追加するパーサー (Phase 3)
// pub mod web;
// pub mod twitter;
