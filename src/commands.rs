use crate::config::{save_config, Config, AVAILABLE_MODELS};
use dialoguer::{theme::ColorfulTheme, Select};
use colored::*;

pub enum CommandResult {
    Continue,
    ClearHistory,
    Exit,
    ModelChanged(String),
    NotACommand,
}

pub fn handle_command(input: &str, config: &mut Config) -> CommandResult {
    let input = input.trim();
    
    if !input.starts_with('/') {
        return CommandResult::NotACommand;
    }

    match input {
        "/help" | "/h" => {
            print_help();
            CommandResult::Continue
        }
        "/clear" | "/c" => {
            println!();
            println!("  {} {}", "✓".green().bold(), "Conversation cleared".green());
            CommandResult::ClearHistory
        }
        "/exit" | "/quit" | "/q" => {
            println!();
            println!("  {} {}", "👋", "Goodbye!".dimmed());
            println!();
            CommandResult::Exit
        }
        "/model" | "/m" => {
            handle_model_selection(config)
        }
        _ => {
            println!();
            println!("  {} Unknown command: {}", "⚠".yellow(), input.red());
            print_help();
            CommandResult::Continue
        }
    }
}

fn print_help() {
    println!();
    println!("  {}", "Commands".bold().white());
    println!();
    println!("    {}   {}", "/help".cyan(), "Show this help menu".dimmed());
    println!("   {}  {}", "/model".cyan(), "Select AI model".dimmed());
    println!("   {}  {}", "/clear".cyan(), "Clear conversation".dimmed());
    println!("    {}   {}", "/exit".cyan(), "Exit Arc CLI".dimmed());
    println!();
}

fn handle_model_selection(config: &mut Config) -> CommandResult {
    let model_names: Vec<&str> = AVAILABLE_MODELS.iter().map(|(_, name)| *name).collect();
    
    let current_idx = AVAILABLE_MODELS
        .iter()
        .position(|(id, _)| *id == config.model)
        .unwrap_or(0);

    println!();
    println!("  {} {}", "🤖", "Select AI Model".bold());
    println!();
    
    let selection = Select::with_theme(&ColorfulTheme::default())
        .items(&model_names)
        .default(current_idx)
        .interact_opt();

    match selection {
        Ok(Some(idx)) => {
            let (model_id, model_name) = AVAILABLE_MODELS[idx];
            config.model = model_id.to_string();
            save_config(config);
            println!();
            println!("  {} Switched to {}", "✓".green().bold(), model_name.cyan().bold());
            CommandResult::ModelChanged(model_id.to_string())
        }
        _ => {
            println!("  {}", "Cancelled".dimmed());
            CommandResult::Continue
        }
    }
}
