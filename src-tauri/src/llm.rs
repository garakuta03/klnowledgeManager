use crate::models::{AnalysisResult, LLMProvider};
use reqwest::Client;
use serde_json::json;

pub struct LLMClient {
    provider: LLMProvider,
    client: Client,
}

impl LLMClient {
    pub fn new(provider: LLMProvider) -> Self {
        LLMClient {
            provider,
            client: Client::new(),
        }
    }

    pub async fn analyze_document(&self, text: &str) -> Result<AnalysisResult, String> {
        let url = format!("{}/chat/completions", self.provider.base_url);

        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert("Content-Type", "application/json".parse().unwrap());

        if let Some(api_key) = &self.provider.api_key {
            headers.insert(
                "Authorization",
                format!("Bearer {}", api_key).parse().unwrap(),
            );
        }

        let system_prompt = r#"あなたはPDF書類を分析するアシスタントです。
以下の情報を抽出してJSON形式で返してください：

{
  "tags": ["タグ1", "タグ2", ...],
  "metadata": {
    "document_type": "書類の種類",
    "date": "YYYY-MM-DD",
    "amount": "金額",
    "company": "会社名"
  },
  "confidence": 0.0-1.0
}

JSON形式のみで返してください。"#;

        let body = json!({
            "model": self.provider.model,
            "messages": [
                {
                    "role": "system",
                    "content": system_prompt
                },
                {
                    "role": "user",
                    "content": format!("以下の文書を分析してください：\n\n{}", text)
                }
            ],
            "temperature": 0.3,
            "max_tokens": 1000
        });

        let response = self.client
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

        let content = json["choices"][0]["message"]["content"]
            .as_str()
            .ok_or("No content in response")?;

        let result: AnalysisResult = serde_json::from_str(content)
            .map_err(|e| format!("Failed to parse result: {}", e))?;

        Ok(result)
    }
}

pub fn get_default_providers() -> Vec<LLMProvider> {
    vec![
        LLMProvider {
            name: "LM Studio".to_string(),
            base_url: "http://localhost:1234/v1".to_string(),
            api_key: None,
            model: "local-model".to_string(),
        },
        LLMProvider {
            name: "Ollama".to_string(),
            base_url: "http://localhost:11434/v1".to_string(),
            api_key: None,
            model: "llama3.2".to_string(),
        },
        LLMProvider {
            name: "Claude API".to_string(),
            base_url: "https://api.anthropic.com/v1".to_string(),
            api_key: None,
            model: "claude-3-5-sonnet-20241022".to_string(),
        },
        LLMProvider {
            name: "OpenAI".to_string(),
            base_url: "https://api.openai.com/v1".to_string(),
            api_key: None,
            model: "gpt-4o-mini".to_string(),
        },
    ]
}
