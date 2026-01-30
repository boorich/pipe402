mod cli;
mod config;
mod daemon;
mod escrow;
mod pipe;
mod registry;
mod units;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use colored::Colorize;
use std::io::{self, Write};
use tracing_subscriber::EnvFilter;

#[cfg(feature = "ethers")]
use ethers::prelude::*;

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
        Commands::Setup => {
            setup_wizard().await?;
        }
        Commands::Fund => {
            fund_wallet().await?;
        }
        Commands::Stream { url, deposit } => {
            pipe::run_pipe(url, deposit, None, true, None).await?;
        }
        Commands::Balance => {
            check_balance().await?;
        }
        Commands::History => {
            show_history().await?;
        }
        Commands::Daemon {
            port,
            rate,
            provider_key,
            verbose,
        } => {
            run_daemon(port, rate, provider_key, verbose).await?;
        }
    }

    Ok(())
}

/// Run daemon mode
async fn run_daemon(
    port: u16,
    rate: f64,
    provider_key: Option<String>,
    verbose: bool,
) -> Result<()> {
    let config = config::Config::load().await?;

    // Get provider private key (CLI arg overrides config/env)
    let provider_private_key = config.get_provider_private_key(provider_key)?;

    let daemon_config = daemon::DaemonConfig {
        port,
        rate,
        provider_key: provider_private_key,
        verbose,
    };

    if verbose {
        println!("{}", "🚀 Starting pipe402 daemon...".bold().green());
        println!("   Port: {}", port);
        println!("   Rate: {} ETH per unit", rate);
        println!("   Network: {}", config.network);
    }

    daemon::run_daemon(daemon_config).await
}

/// Setup wizard for new users
#[cfg(feature = "ethers")]
async fn setup_wizard() -> Result<()> {
    println!("{}", "🚀 Welcome to pipe402 Setup!".bold().green());
    println!();
    println!("This wizard will help you get started with Web3 micropayments.");
    println!("We'll create a wallet, get testnet funds, and test your first pipe!");
    println!();

    print!("Ready to begin? (y/N): ");
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    if !input.trim().to_lowercase().starts_with('y') {
        println!(
            "Setup cancelled. Run {} when you're ready!",
            "pipe402 setup".bold()
        );
        return Ok(());
    }

    println!();
    println!("{}", "Step 1: Creating your wallet...".bold());

    // Generate new wallet
    use ethers::prelude::*;
    let wallet = LocalWallet::new(&mut rand::thread_rng());
    let address = wallet.address();
    let private_key = format!("0x{}", hex::encode(wallet.signer().to_bytes()));

    println!("✅ Wallet created!");
    println!("   Address: {}", format!("0x{:040x}", address).dimmed());
    println!(
        "   {} This is your wallet address - you can share this publicly",
        "ℹ️".blue()
    );
    println!();

    // Save to config
    let mut config = config::Config::load().await?;
    config.private_key = Some(private_key.clone());
    config.save().await?;

    println!("{}", "Step 2: Getting testnet funds...".bold());
    println!("We need Base Sepolia ETH to pay for transactions.");
    println!();
    println!(
        "🔗 Please visit: {}",
        "https://www.coinbase.com/faucets/base-sepolia-faucet"
            .blue()
            .underline()
    );
    println!(
        "📋 Your address: {}",
        format!("0x{:040x}", address).yellow()
    );
    println!();
    println!("Press Enter after you've requested funds from the faucet...");

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    // Check balance
    println!("Checking your balance...");
    let provider = Provider::<Http>::try_from("https://sepolia.base.org")?;
    let balance = provider.get_balance(address, None).await?;
    let balance_eth = ethers::utils::format_ether(balance);

    if balance.is_zero() {
        println!("⚠️  No funds detected. Please make sure you:");
        println!("   1. Visited the faucet link above");
        println!("   2. Entered your address correctly");
        println!("   3. Waited a few minutes for the transaction");
        println!();
        println!(
            "You can check your balance later with: {}",
            "pipe402 balance".bold()
        );
        return Ok(());
    }

    println!("✅ Balance: {} ETH", balance_eth.green().bold());
    println!();

    println!("{}", "Step 3: Testing your first pipe...".bold());
    println!("Let's stream some data with micropayments!");
    println!();

    // Test pipe
    pipe::run_pipe(
        "https://jsonplaceholder.typicode.com/posts/1".to_string(),
        0.01,
        None,
        true,
        None,
    )
    .await?;

    println!();
    println!("{}", "🎉 Setup complete!".bold().green());
    println!();
    println!("You're ready to use pipe402! Try these commands:");
    println!(
        "  {} - Stream data from any URL",
        "pipe402 stream <url>".bold()
    );
    println!("  {} - Check your wallet balance", "pipe402 balance".bold());
    println!(
        "  {} - See your transaction history",
        "pipe402 history".bold()
    );
    println!("  {} - Get more testnet funds", "pipe402 fund".bold());

    Ok(())
}

/// Get testnet ETH for wallet
#[cfg(feature = "ethers")]
async fn fund_wallet() -> Result<()> {
    let config = config::Config::load().await?;

    if config.private_key.is_none() {
        println!("❌ No wallet found. Run {} first!", "pipe402 setup".bold());
        return Ok(());
    }

    let wallet: LocalWallet = config.private_key.unwrap().parse()?;
    let address = wallet.address();

    println!("{}", "💰 Getting testnet funds...".bold());
    println!();
    println!(
        "🔗 Visit: {}",
        "https://www.coinbase.com/faucets/base-sepolia-faucet"
            .blue()
            .underline()
    );
    println!(
        "📋 Your address: {}",
        format!("0x{:040x}", address).yellow()
    );
    println!();
    println!("💡 Tip: You can also try these other faucets:");
    println!("   • https://faucet.quicknode.com/base/sepolia");
    println!("   • https://sepoliafaucet.com/ (then bridge to Base)");

    Ok(())
}

/// Check wallet balance
#[cfg(feature = "ethers")]
async fn check_balance() -> Result<()> {
    let config = config::Config::load().await?;

    if config.private_key.is_none() {
        println!("❌ No wallet found. Run {} first!", "pipe402 setup".bold());
        return Ok(());
    }

    let wallet: LocalWallet = config.private_key.unwrap().parse()?;
    let address = wallet.address();

    println!("{}", "💰 Checking balance...".bold());

    let provider = Provider::<Http>::try_from(&config.rpc_url)?;
    let balance = provider.get_balance(address, None).await?;
    let balance_eth = ethers::utils::format_ether(balance);

    println!();
    println!("Address: {}", format!("0x{:040x}", address).dimmed());
    println!("Balance: {} ETH", balance_eth.green().bold());

    if balance.is_zero() {
        println!();
        println!("⚠️  You need testnet ETH to use pipe402.");
        println!("Run {} to get funds!", "pipe402 fund".bold());
    }

    Ok(())
}

/// Show transaction history
async fn show_history() -> Result<()> {
    println!("{}", "📊 Transaction History".bold());
    println!();

    // Load pipe registry to show past pipes
    let registry = registry::PipeRegistry::load().await?;

    if registry.pipes.is_empty() {
        println!("No pipes found yet.");
        println!(
            "Create your first pipe with: {}",
            "pipe402 stream <url>".bold()
        );
        return Ok(());
    }

    println!("Your pipes:");
    for (provider, entry) in registry.pipes.iter() {
        println!("  {} {}", "•".bold(), provider.bold());
        println!("    Contract: {}", entry.contract_address.dimmed());
        println!("    Uses: {} times", entry.uses);
        println!("    Created: {}", entry.created_at.dimmed());
        if entry.total_spent > 0.0 {
            println!("    Total spent: ${:.5}", entry.total_spent);
        }
        println!();
    }

    Ok(())
}

// Fallback implementations when ethers feature is not enabled
#[cfg(not(feature = "ethers"))]
async fn setup_wizard() -> Result<()> {
    println!("❌ Setup wizard requires ethers feature.");
    println!("Please build with: cargo build --features ethers");
    Ok(())
}

#[cfg(not(feature = "ethers"))]
async fn fund_wallet() -> Result<()> {
    println!("❌ Fund command requires ethers feature.");
    println!("Please build with: cargo build --features ethers");
    Ok(())
}

#[cfg(not(feature = "ethers"))]
async fn check_balance() -> Result<()> {
    println!("❌ Balance check requires ethers feature.");
    println!("Please build with: cargo build --features ethers");
    Ok(())
}
