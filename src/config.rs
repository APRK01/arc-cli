use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Available models on Groq
pub const AVAILABLE_MODELS: &[(&str, &str)] = &[
    // OpenAI Open Models
    ("openai/gpt-oss-120b", "GPT-OSS 120B (OpenAI)"),
    ("openai/gpt-oss-20b", "GPT-OSS 20B (OpenAI Fast)"),
    // Meta Llama
    ("llama-3.3-70b-versatile", "Llama 3.3 70B"),
    ("llama-3.1-8b-instant", "Llama 3.1 8B (Fast)"),
    ("meta-llama/llama-guard-4-12b", "Llama Guard 4 12B"),
    // DeepSeek
    ("deepseek-r1-distill-llama-70b", "DeepSeek R1 70B"),
    ("deepseek-r1-distill-qwen-32b", "DeepSeek R1 Qwen 32B"),
    // Mixtral & Others
    ("mixtral-8x7b-32768", "Mixtral 8x7B"),
    ("gemma2-9b-it", "Gemma 2 9B"),
    ("qwen-qwq-32b", "Qwen QwQ 32B"),
    // Groq Compound
    ("groq/compound", "Groq Compound (Multi-model)"),
];

#[derive(Serialize, Deserialize, Clone)]
pub struct Config {
    pub provider: String,
    pub model: String,
    pub api_key: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            provider: "groq".to_string(),
            model: "llama-3.3-70b-versatile".to_string(),
            api_key: None,
        }
    }
}

pub fn get_config_dir() -> PathBuf {
    let mut path = dirs::home_dir().expect("Could not find home directory");
    path.push(".arc");
    path
}

pub fn load_config() -> Config {
    let dir = get_config_dir();
    let config_path = dir.join("config.toml");

    if config_path.exists() {
        let content = fs::read_to_string(config_path).unwrap_or_default();
        toml::from_str(&content).unwrap_or_default()
    } else {
        Config::default()
    }
}

pub fn save_config(config: &Config) {
    let dir = get_config_dir();
    if !dir.exists() {
        fs::create_dir_all(&dir).unwrap();
    }
    let content = toml::to_string_pretty(config).unwrap();
    fs::write(dir.join("config.toml"), content).unwrap();
}
