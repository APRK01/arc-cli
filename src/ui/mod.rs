use colored::*;
use std::io::{self, Write};
use indicatif::{ProgressBar, ProgressStyle};

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub struct ArcUI {
    pub current_model: String,
    pub total_tokens: usize,
}

impl ArcUI {
    pub fn new(model: String) -> Self {
        Self {
            current_model: model,
            total_tokens: 0,
        }
    }

    pub fn welcome(&self) {
        println!();
        println!("  {} Welcome to {} v{}", 
            "✻".yellow(),
            "Arc CLI".cyan().bold(),
            VERSION
        );
        println!();
        
        let logo = r#"
     █████╗ ██████╗  ██████╗     ██████╗██╗     ██╗
    ██╔══██╗██╔══██╗██╔════╝    ██╔════╝██║     ██║
    ███████║██████╔╝██║         ██║     ██║     ██║
    ██╔══██║██╔══██╗██║         ██║     ██║     ██║
    ██║  ██║██║  ██║╚██████╗    ╚██████╗███████╗██║
    ╚═╝  ╚═╝╚═╝  ╚═╝ ╚═════╝     ╚═════╝╚══════╝╚═╝
        "#;
        
        for line in logo.lines() {
            println!("{}", line.bright_cyan());
        }
        
        println!();
        println!("  {} {}", "by".dimmed(), "APRK".white().bold());
        println!();
    }

    pub fn print_status_bar(&self) {
        let model_short = self.current_model
            .split('/')
            .last()
            .unwrap_or(&self.current_model);
        
        println!("  {} {} {} {} tokens",
            "Model:".dimmed(),
            model_short.cyan(),
            "│".bright_black(),
            self.total_tokens.to_string().yellow()
        );
        println!();
        println!("  {} Type {} for help", 
            "?".bright_black(),
            "/help".cyan()
        );
        println!();
    }

    pub fn input_prompt(&self) -> String {
        print!("{} ", ">".bright_green().bold());
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        input.trim().to_string()
    }

    pub fn thinking_spinner(msg: &str) -> ProgressBar {
        let pb = ProgressBar::new_spinner();
        pb.set_style(
            ProgressStyle::default_spinner()
                .tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏")
                .template("{spinner:.cyan} {msg}")
                .unwrap(),
        );
        pb.set_message(msg.to_string());
        pb.enable_steady_tick(std::time::Duration::from_millis(80));
        pb
    }

    pub fn print_user_message(_content: &str) {}

    pub fn print_assistant_header() {
        println!();
    }

    pub fn print_stream(token: &str) {
        print!("{}", token);
        io::stdout().flush().unwrap();
    }

    pub fn print_stream_end() {
        println!();
        println!();
    }

    pub fn print_error(msg: &str) {
        println!();
        println!("{} {}", "Error:".red().bold(), msg.red());
        println!();
    }

    pub fn update_model(&mut self, model: &str) {
        self.current_model = model.to_string();
    }

    pub fn add_tokens(&mut self, count: usize) {
        self.total_tokens += count;
    }
}
