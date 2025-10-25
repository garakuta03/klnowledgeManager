use super::{ParsedContent, ResourceParser};
use crate::models::ResourceType;
use async_trait::async_trait;
use pdf_extract::extract_text;

#[allow(dead_code)]
pub struct PDFParser;

#[allow(dead_code)]
impl PDFParser {
    pub fn new() -> Self {
        PDFParser
    }
}

#[async_trait]
impl ResourceParser for PDFParser {
    fn supported_types(&self) -> Vec<ResourceType> {
        vec![ResourceType::PDF]
    }

    async fn parse(&self, data: &[u8], _resource_type: ResourceType) -> Result<ParsedContent, String> {
        // 一時ファイルに保存
        let temp_path = std::env::temp_dir().join(format!("temp_{}.pdf", uuid::Uuid::new_v4()));
        std::fs::write(&temp_path, data)
            .map_err(|e| format!("Failed to write temp file: {}", e))?;

        // テキスト抽出
        let text = extract_text(&temp_path)
            .map_err(|e| format!("PDF extraction failed: {}", e))?;

        // ファイル名を抽出（実際にはファイル名を別途渡す必要がある）
        let title = "Untitled PDF".to_string();

        // 一時ファイル削除
        let _ = std::fs::remove_file(temp_path);

        // 簡易的なメタデータ
        let metadata = serde_json::json!({
            "page_count": null,  // pdfiumなどを使えば取得可能
            "file_size": data.len(),
        });

        Ok(ParsedContent {
            title,
            text,
            metadata,
        })
    }
}

// 汎用テキスト抽出関数（後方互換性のため）
pub fn extract_text_from_pdf(pdf_data: &[u8]) -> Result<String, String> {
    let temp_path = std::env::temp_dir().join("temp.pdf");
    std::fs::write(&temp_path, pdf_data)
        .map_err(|e| format!("Failed to write temp file: {}", e))?;

    let text = extract_text(&temp_path)
        .map_err(|e| format!("PDF extraction failed: {}", e))?;

    let _ = std::fs::remove_file(temp_path);

    Ok(text)
}
