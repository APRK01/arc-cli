use super::{LLMClient, Message};
use async_trait::async_trait;
use reqwest::Client;
use serde_json::json;
use futures::StreamExt;
use std::error::Error;

pub struct GroqClient {
    pub api_key: String,
    pub model: String,
    pub client: Client,
}

impl GroqClient {
    pub fn new(api_key: String, model: String) -> Self {
        Self {
            api_key,
            model,
            client: Client::new(),
        }
    }
}

#[async_trait]
impl LLMClient for GroqClient {
    async fn stream_completion(
        &self,
        messages: Vec<Message>,
    ) -> Result<
        Box<dyn futures::Stream<Item = Result<String, Box<dyn Error + Send + Sync>>> + Unpin + Send>,
        Box<dyn Error + Send + Sync>,
    > {
        let url = "https://api.groq.com/openai/v1/chat/completions";

        let body = json!({
            "model": self.model,
            "messages": messages,
            "stream": true
        });

        let res = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await?;

        if !res.status().is_success() {
            let status = res.status();
            let text = res.text().await.unwrap_or_default();
            return Err(format!("Groq API Error: {} - {}", status, text).into());
        }

        let stream = res.bytes_stream().map(|chunk| {
            match chunk {
                Ok(bytes) => {
                    let s = String::from_utf8_lossy(&bytes);
                    let mut result = String::new();

                    // Handle multi-line SSE chunks
                    for line in s.lines() {
                        let line = line.trim();

                        if line.is_empty() || line == "data: [DONE]" {
                            continue;
                        }

                        if let Some(json_str) = line.strip_prefix("data: ") {
                            if let Ok(json) = serde_json::from_str::<serde_json::Value>(json_str) {
                                if let Some(content) = json["choices"][0]["delta"]["content"].as_str()
                                {
                                    result.push_str(content);
                                }
                            }
                        }
                    }

                    Ok(result)
                }
                Err(e) => Err(Box::new(e) as Box<dyn Error + Send + Sync>),
            }
        });

        Ok(Box::new(stream))
    }
}
