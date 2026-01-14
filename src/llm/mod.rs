use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::error::Error;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

#[async_trait]
pub trait LLMClient {
    async fn stream_completion(&self, messages: Vec<Message>) -> Result<Box<dyn futures::Stream<Item = Result<String, Box<dyn Error + Send + Sync>>> + Unpin + Send>, Box<dyn Error + Send + Sync>>;
}

pub mod groq;
