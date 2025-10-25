use crate::llm::LLMClient;
use crate::models::LLMProvider;

pub async fn convert_to_markdown(
    text: &str,
    provider: &LLMProvider,
) -> Result<String, String> {
    let _client = LLMClient::new(provider.clone());

    let system_prompt = r#"あなたはPDF書類をMarkdownに変換するアシスタントです。

以下のルールに従ってMarkdown形式に変換してください：

1. **構造化**: 見出し、段落、リストを適切に構造化
2. **フォーマット**: 太字、イタリック、コードブロックを適切に使用
3. **表**: 表形式のデータはMarkdownテーブルに変換
4. **リンク**: URLがあればMarkdownリンク形式に
5. **簡潔性**: 不要な情報は省略し、読みやすく整形

元のテキストの意味を保ちながら、構造化されたMarkdownを生成してください。"#;

    let url = format!("{}/chat/completions", provider.base_url);

    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert("Content-Type", "application/json".parse().unwrap());

    if let Some(api_key) = &provider.api_key {
        headers.insert(
            "Authorization",
            format!("Bearer {}", api_key).parse().unwrap(),
        );
    }

    let body = serde_json::json!({
        "model": provider.model,
        "messages": [
            {
                "role": "system",
                "content": system_prompt
            },
            {
                "role": "user",
                "content": format!("以下のテキストをMarkdownに変換してください：\n\n{}", text)
            }
        ],
        "temperature": 0.3,
        "max_tokens": 4000
    });

    let client_http = reqwest::Client::new();
    let response = client_http
        .post(&url)
        .headers(headers)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("API error: {}", response.status()));
    }

    let json: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("Parse failed: {}", e))?;

    let markdown = json["choices"][0]["message"]["content"]
        .as_str()
        .ok_or("No content in response")?
        .to_string();

    Ok(markdown)
}
