// モジュール宣言
mod crypto;
mod repository;
mod llm;
mod markdown;
mod models;
mod parsers;

use crypto::Crypto;
use repository::{ResourceRepository, sqlite::SQLiteRepository};
use models::{Resource, ResourceType, PDFMetadata, LLMProvider};
use llm::{get_default_providers, LLMClient};
use parsers::pdf::extract_text_from_pdf;
use std::sync::{Arc, Mutex};
use tauri::State;
use uuid::Uuid;
use base64::{Engine as _, engine::general_purpose};

struct AppState {
    repo: Arc<dyn ResourceRepository>,
    crypto: Arc<Mutex<Crypto>>,
    llm_provider: Arc<Mutex<Option<LLMProvider>>>,
}

#[tauri::command]
async fn upload_pdf(
    filename: String,
    pdf_data: Vec<u8>,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let id = Uuid::new_v4().to_string();

    // 暗号化（スコープを分離してMutexGuardを確実に解放）
    let (encrypted, iv, tag) = {
        let crypto = state.crypto.lock().unwrap();
        crypto.encrypt(&pdf_data)?
    };

    // テキスト抽出
    let text = extract_text_from_pdf(&pdf_data)?;

    // LLM分析
    let llm_provider = state.llm_provider.lock().unwrap().clone();
    let (tags, metadata, markdown_content) = if let Some(provider) = llm_provider {
        let client = LLMClient::new(provider.clone());

        // タグ付けと分析
        let (tags_result, metadata_result) = match client.analyze_document(&text).await {
            Ok(result) => {
                let pdf_meta = PDFMetadata {
                    filename: filename.clone(),
                    page_count: None,
                    file_size: pdf_data.len() as u64,
                    document_type: result.metadata.get("document_type")
                        .and_then(|v| v.as_str())
                        .unwrap_or("不明")
                        .to_string(),
                    date: result.metadata.get("date")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    amount: result.metadata.get("amount")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    company: result.metadata.get("company")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                };

                (
                    serde_json::to_string(&result.tags).unwrap(),
                    serde_json::to_string(&pdf_meta).unwrap(),
                )
            },
            Err(_) => {
                let default_meta = PDFMetadata {
                    filename: filename.clone(),
                    page_count: None,
                    file_size: pdf_data.len() as u64,
                    document_type: "不明".to_string(),
                    date: None,
                    amount: None,
                    company: None,
                };

                (
                    serde_json::to_string(&Vec::<String>::new()).unwrap(),
                    serde_json::to_string(&default_meta).unwrap(),
                )
            },
        };

        // Markdown変換
        let markdown = markdown::convert_to_markdown(&text, &provider)
            .await
            .ok();

        (tags_result, metadata_result, markdown)
    } else {
        let default_meta = PDFMetadata {
            filename: filename.clone(),
            page_count: None,
            file_size: pdf_data.len() as u64,
            document_type: "不明".to_string(),
            date: None,
            amount: None,
            company: None,
        };

        (
            serde_json::to_string(&Vec::<String>::new()).unwrap(),
            serde_json::to_string(&default_meta).unwrap(),
            None,
        )
    };

    // リソース作成
    let resource = Resource {
        id: id.clone(),
        resource_type: ResourceType::PDF,
        title: filename.clone(),
        encrypted_content: encrypted,
        iv: general_purpose::STANDARD.encode(iv),
        auth_tag: general_purpose::STANDARD.encode(tag),
        thumbnail: None,
        extracted_text: text,
        markdown_content,
        tags,
        metadata,
        created_at: chrono::Utc::now().to_rfc3339(),
        updated_at: chrono::Utc::now().to_rfc3339(),
    };

    // DB保存
    state.repo.insert(&resource).await?;

    Ok(id)
}

#[tauri::command]
async fn get_resource(
    id: String,
    state: State<'_, AppState>,
) -> Result<Resource, String> {
    state.repo.get(&id).await
}

#[tauri::command]
async fn get_content_bytes(
    id: String,
    state: State<'_, AppState>,
) -> Result<Vec<u8>, String> {
    let resource = state.repo.get(&id).await?;

    let crypto = state.crypto.lock().unwrap();
    let iv = general_purpose::STANDARD.decode(&resource.iv).map_err(|e| e.to_string())?;
    let tag = general_purpose::STANDARD.decode(&resource.auth_tag).map_err(|e| e.to_string())?;

    crypto.decrypt(&resource.encrypted_content, &iv, &tag)
}

#[tauri::command]
async fn list_resources(
    resource_type: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<Resource>, String> {
    let filter = resource_type.and_then(|rt| {
        ResourceType::from_str(&rt).map(|t| {
            repository::ResourceFilter {
                resource_type: Some(t),
                tags: None,
                date_from: None,
                date_to: None,
            }
        })
    });

    state.repo.list(filter).await
}

#[tauri::command]
async fn search_resources(
    query: String,
    state: State<'_, AppState>,
) -> Result<Vec<Resource>, String> {
    state.repo.search(&query, None).await
}

#[tauri::command]
async fn delete_resource(
    id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state.repo.delete(&id).await
}

#[tauri::command]
async fn update_tags(
    id: String,
    tags: Vec<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let tags_json = serde_json::to_string(&tags).unwrap();
    state.repo.update_tags(&id, &tags_json).await
}

#[tauri::command]
async fn regenerate_markdown(
    id: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let resource = state.repo.get(&id).await?;

    let llm_provider = state.llm_provider.lock().unwrap().clone();
    if let Some(provider) = llm_provider {
        let markdown = markdown::convert_to_markdown(&resource.extracted_text, &provider).await?;
        state.repo.update_markdown(&id, &markdown).await?;
        Ok(markdown)
    } else {
        Err("LLMプロバイダーが設定されていません".to_string())
    }
}

#[tauri::command]
async fn get_all_tags(
    state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
    state.repo.get_all_tags().await
}

#[tauri::command]
async fn get_providers() -> Result<Vec<LLMProvider>, String> {
    Ok(get_default_providers())
}

#[tauri::command]
async fn set_provider(
    provider: LLMProvider,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut llm_provider = state.llm_provider.lock().unwrap();
    *llm_provider = Some(provider);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // DBパスの設定
    let db_path = std::env::current_dir()
        .unwrap()
        .join("knowledge.db");

    let repo = Arc::new(
        SQLiteRepository::new(db_path.to_str().unwrap()).unwrap()
    ) as Arc<dyn ResourceRepository>;

    let crypto = Arc::new(Mutex::new(Crypto::new("your-secure-password-here"))); // TODO: ユーザー設定から取得

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            repo,
            crypto,
            llm_provider: Arc::new(Mutex::new(None)),
        })
        .invoke_handler(tauri::generate_handler![
            upload_pdf,
            get_resource,
            get_content_bytes,
            list_resources,
            search_resources,
            delete_resource,
            update_tags,
            regenerate_markdown,
            get_all_tags,
            get_providers,
            set_provider,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
