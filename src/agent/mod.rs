use crate::config::{load_config, save_config};
use crate::ui::ArcUI;
use crate::llm::{LLMClient, Message};
use crate::llm::groq::GroqClient;
use crate::commands::{handle_command, CommandResult};
use std::io::Write;
use futures::StreamExt;

pub async fn run_agent() {
    let mut config = load_config();

    // Setup flow - API key
    if config.api_key.is_none() {
        println!();
        println!("{}", "Welcome to Arc CLI! Let's get you set up.".to_string());
        println!();
        print!("Enter your Groq API Key: ");
        std::io::stdout().flush().unwrap();
        let mut key = String::new();
        std::io::stdin().read_line(&mut key).unwrap();
        config.api_key = Some(key.trim().to_string());
        save_config(&config);
        println!();
        println!("✓ API Key saved to ~/.arc/config.toml");
    }

    let mut ui = ArcUI::new(config.model.clone());
    ui.welcome();
    ui.print_status_bar();

    let mut client = GroqClient::new(
        config.api_key.clone().unwrap(),
        config.model.clone(),
    );

    let system_prompt = r#"You are Arc, an advanced AI coding agent built by APRK (Advaith Praveen). You are helpful, concise, and smart. You write clean, efficient code. When showing code, use markdown code blocks with the language specified. Be direct and avoid unnecessary preamble."#;

    let mut messages: Vec<Message> = vec![Message {
        role: "system".to_string(),
        content: system_prompt.to_string(),
    }];

    loop {
        let input = ui.input_prompt();

        if input.is_empty() {
            continue;
        }

        // Handle slash commands
        match handle_command(&input, &mut config) {
            CommandResult::Exit => break,
            CommandResult::ClearHistory => {
                messages = vec![Message {
                    role: "system".to_string(),
                    content: system_prompt.to_string(),
                }];
                continue;
            }
            CommandResult::ModelChanged(new_model) => {
                ui.update_model(&new_model);
                client = GroqClient::new(
                    config.api_key.clone().unwrap(),
                    new_model,
                );
                ui.print_status_bar();
                continue;
            }
            CommandResult::Continue => continue,
            CommandResult::NotACommand => {
                // Fall through to LLM call
            }
        }

        // Display user message
        ArcUI::print_user_message(&input);

        messages.push(Message {
            role: "user".to_string(),
            content: input,
        });

        // Show spinner
        let spinner = ArcUI::thinking_spinner("Thinking...");

        let stream_result = client.stream_completion(messages.clone()).await;

        spinner.finish_and_clear();

        match stream_result {
            Ok(mut stream) => {
                ArcUI::print_assistant_header();
                let mut full_response = String::new();

                while let Some(chunk) = stream.next().await {
                    match chunk {
                        Ok(text) => {
                            ArcUI::print_stream(&text);
                            full_response.push_str(&text);
                        }
                        Err(_) => {}
                    }
                }

                ArcUI::print_stream_end();

                // Rough token estimate
                ui.add_tokens(full_response.split_whitespace().count());

                messages.push(Message {
                    role: "assistant".to_string(),
                    content: full_response,
                });
            }
            Err(e) => {
                ArcUI::print_error(&e.to_string());
            }
        }
    }
}
