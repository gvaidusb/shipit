mod validation;
use validation::{is_valid_github_url, is_valid_name};

mod clone_repo;
use clone_repo::clone_repository;

use std::io::{self, Write};

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "shipit")]
#[command(about = "A self-hosted deployment tool")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Deploy { url: String },

    Redeploy { name: String },

    Rollback { name: String },

    List,
    Logs { name: String },

    Stop { name: String },

    Webhook { name: String },

    Serve,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Deploy { url } => {
            if !is_valid_github_url(&url) {
                eprintln!("Invalid GitHub repository URL");
                return;
            }

            print!("Enter application name: ");

            io::stdout().flush().expect("Failed to flush output");

            let mut name = String::new();

            io::stdin()
                .read_line(&mut name)
                .expect("Failed to read application name");

            let name = name.trim();

            if !is_valid_name(name) {
                eprintln!("Invalid application name");
                return;
            }

            println!("Cloning repository...");

            match clone_repository(&url) {
                Ok(temp_dir) => {
                    println!("Repository cloned successfully!");
                    println!("Location: {}", temp_dir.path().join("repo").display());
                }

                Err(error) => {
                    eprintln!("Deployment failed: {}", error);
                }
            }
        }

        Commands::Redeploy { name } => {
            if !is_valid_name(&name) {
                eprintln!("Invalid application name");
                return;
            }

            println!("Redeploying app: {}", name);
        }

        Commands::Rollback { name } => {
            if !is_valid_name(&name) {
                eprintln!("Invalid application name");
                return;
            }

            println!("Rolling back app: {}", name);
        }

        Commands::List => {
            println!("Listing deployed applications");
        }

        Commands::Logs { name } => {
            if !is_valid_name(&name) {
                eprintln!("Invalid application name");
                return;
            }

            println!("Showing logs for: {}", name);
        }

        Commands::Stop { name } => {
            if !is_valid_name(&name) {
                eprintln!("Invalid application name");
                return;
            }

            println!("Stopping app: {}", name);
        }

        Commands::Webhook { name } => {
            if !is_valid_name(&name) {
                eprintln!("Invalid application name");
                return;
            }

            println!("Generating webhook for: {}", name);
        }

        Commands::Serve => {
            println!("Starting webhook server");
        }
    }
}
