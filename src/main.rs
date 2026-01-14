mod config;
mod llm;
mod ui;
mod agent;
mod commands;

#[tokio::main]
async fn main() {
    agent::run_agent().await;
}
