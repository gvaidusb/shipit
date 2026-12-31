mod validation;
use validation::{is_valid_github_url, is_valid_name};

mod clone_repo;
use clone_repo::clone_repository;

mod docker;
use docker::{build_image, run_container};

mod state;
use state::{App, load_state, lock_state, save_state};

use std::error::Error;
use std::time::{SystemTime, UNIX_EPOCH};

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

fn save_deployment(
    name: &str,
    repository_url: &str,
    image_tag: &str,
    container_id: &str,
) -> Result<(), Box<dyn Error>> {
    let lock = lock_state()?;

    let mut state = load_state()?;

    let created_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_secs()
        .to_string();

    let app = App {
        name: name.to_string(),
        repository_url: repository_url.to_string(),
        image_tag: image_tag.to_string(),
        container_id: container_id.to_string(),
        status: "running".to_string(),
        created_at,
    };

    state.apps.push(app);

    save_state(&state)?;

    lock.unlock()?;

    Ok(())
}

#[tokio::main]
async fn main() {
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

                    let repo_path = temp_dir.path().join("repo");
                    let image_tag = format!("shipit-{}:latest", name);

                    println!("Building Docker image: {}", image_tag);

                    match build_image(&repo_path, &image_tag).await {
                        Ok(()) => {
                            println!("Docker image is ready!");

                            println!("Starting application container...");

                            match run_container(name, &image_tag).await {
                                Ok(container_id) => {
                                    println!("Container started successfully!");
                                    println!("Container ID: {}", container_id);

                                    match save_deployment(&name, &url, &image_tag, &container_id) {
                                        Ok(()) => println!("Deployment saved successfully!"),
                                        Err(error) => {
                                            eprintln!("Failed to save deployment: {}", error)
                                        }
                                    }
                                }

                                Err(error) => {
                                    eprintln!("Container startup failed: {}", error);
                                }
                            }
                        }

                        Err(error) => {
                            eprintln!("Docker build failed: {}", error);
                        }
                    }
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
