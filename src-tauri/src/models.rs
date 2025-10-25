use serde::{Deserialize, Serialize};

// リソースタイプ（拡張可能）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ResourceType {
    PDF,
    WebClip,           // Phase 3
    TwitterFavorite,   // Phase 3
    DeepResearch,      // Phase 3
    Note,              // Phase 3
}

impl ResourceType {
    pub fn as_str(&self) -> &str {
        match self {
            ResourceType::PDF => "pdf",
            ResourceType::WebClip => "web_clip",
            ResourceType::TwitterFavorite => "twitter_favorite",
            ResourceType::DeepResearch => "deep_research",
            ResourceType::Note => "note",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "pdf" => Some(ResourceType::PDF),
            "web_clip" => Some(ResourceType::WebClip),
            "twitter_favorite" => Some(ResourceType::TwitterFavorite),
            "deep_research" => Some(ResourceType::DeepResearch),
            "note" => Some(ResourceType::Note),
            _ => None,
        }
    }
}

// 統合リソースモデル
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resource {
    pub id: String,
    pub resource_type: ResourceType,
    pub title: String,
    pub encrypted_content: Vec<u8>,  // 暗号化されたコンテンツ
    pub iv: String,
    pub auth_tag: String,
    pub thumbnail: Option<Vec<u8>>,
    pub extracted_text: String,       // 検索用テキスト
    pub markdown_content: Option<String>,
    pub tags: String,                 // JSON array
    pub metadata: String,             // JSON object (リソースタイプ別)
    pub created_at: String,
    pub updated_at: String,
}

// PDFメタデータ
#[derive(Debug, Serialize, Deserialize)]
pub struct PDFMetadata {
    pub filename: String,
    pub page_count: Option<u32>,
    pub file_size: u64,
    pub document_type: String,
    pub date: Option<String>,
    pub amount: Option<String>,
    pub company: Option<String>,
}

// Webクリップメタデータ (Phase 3)
#[allow(dead_code)]
#[derive(Debug, Serialize, Deserialize)]
pub struct WebClipMetadata {
    pub url: String,
    pub title: String,
    pub author: Option<String>,
    pub site_name: Option<String>,
    pub clipped_at: String,
}

// Twitterお気に入りメタデータ (Phase 3)
#[allow(dead_code)]
#[derive(Debug, Serialize, Deserialize)]
pub struct TwitterMetadata {
    pub tweet_id: String,
    pub author: String,
    pub author_handle: String,
    pub tweet_url: String,
    pub liked_at: String,
    pub retweet_count: u32,
    pub like_count: u32,
}

// ディープリサーチメタデータ (Phase 3)
#[allow(dead_code)]
#[derive(Debug, Serialize, Deserialize)]
pub struct ResearchMetadata {
    pub query: String,
    pub sources_count: u32,
    pub research_date: String,
    pub topics: Vec<String>,
}

// 汎用メタデータ（どのタイプにも使える）
#[allow(dead_code)]
#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ResourceMetadata {
    PDF(PDFMetadata),
    WebClip(WebClipMetadata),
    Twitter(TwitterMetadata),
    Research(ResearchMetadata),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AnalysisResult {
    pub tags: Vec<String>,
    pub metadata: serde_json::Value,  // 柔軟に対応
    pub confidence: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LLMProvider {
    pub name: String,
    pub base_url: String,
    pub api_key: Option<String>,
    pub model: String,
}

// 検索結果 (Phase 2で使用)
#[allow(dead_code)]
#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResult {
    pub resource: Resource,
    pub score: f32,              // 関連度スコア
    pub matched_text: String,    // マッチしたテキスト
}
