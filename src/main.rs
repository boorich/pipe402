mod cli;
mod config;
mod escrow;
mod pipe;
mod registry;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use colored::Colorize;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("pipe402=info".parse()?))
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Pipe {
            url,
            deposit,
            rate,
            verbose,
            prompt,
        } => {
            pipe::run_pipe(url, deposit, rate, verbose, prompt).await?;
        }
        Commands::List => {
            registry::list_pipes().await?;
        }
        Commands::Clean { all } => {
            registry::clean_pipes(all).await?;
        }
        Commands::Config { show } => {
            config::manage_config(show).await?;
        }
    }

    Ok(())
}

