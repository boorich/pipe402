use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "pipe402")]
#[command(about = "Payment pipes for the internet - Unix pipes meet web3")]
#[command(version)]
#[command(long_about = r#"
pipe402 - stdin/stdout for money

Stream data from paid resources using on-chain escrow.
Pay only for what you consume, compose streams freely.

Examples:
  # Stream LLM output
  pipe402 pipe anthropic://claude --deposit 0.50

  # Compose multiple pipes
  pipe402 pipe search://exa --deposit 0.10 | \
    pipe402 pipe summarize://claude --deposit 1.00

  # List your pipes
  pipe402 list

Resources:
  - Documentation: https://pipe402.org
  - x402 Protocol: https://github.com/coinbase/x402
"#)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Open a payment pipe to a resource
    #[command(visible_alias = "p")]
    Pipe {
        /// URL of the resource (e.g., anthropic://claude)
        url: String,

        /// Initial deposit in USDC
        #[arg(short, long)]
        deposit: f64,

        /// Cost per unit (optional, auto-detect from provider)
        #[arg(short, long)]
        rate: Option<f64>,

        /// Show payment events and progress
        #[arg(short, long)]
        verbose: bool,

        /// Optional prompt for LLM resources
        #[arg(short = 'P', long)]
        prompt: Option<String>,
    },

    /// List your payment pipes
    #[command(visible_alias = "ls")]
    List,

    /// Clean up closed pipes
    Clean {
        /// Remove all pipes (including active)
        #[arg(short, long)]
        all: bool,
    },

    /// Manage configuration
    Config {
        /// Show current configuration
        #[arg(short, long)]
        show: bool,
    },

    /// Setup wizard for new users
    #[command(visible_alias = "init")]
    Setup,

    /// Get testnet ETH for your wallet
    Fund,

    /// Stream data from URL (simplified interface)
    Stream {
        /// URL to stream from
        url: String,

        /// Amount to deposit (default: 0.01)
        #[arg(short, long, default_value = "0.01")]
        deposit: f64,
    },

    /// Check wallet balance
    Balance,

    /// Show transaction history
    History,

    /// Run as provider daemon
    Daemon {
        /// Port to listen on
        #[arg(short, long, default_value = "8402")]
        port: u16,

        /// Rate per unit (default: 0.01 ETH per unit)
        #[arg(short, long, default_value = "0.01")]
        rate: f64,

        /// Provider private key (overrides PIPE402_PROVIDER_PRIVATE_KEY)
        #[arg(long)]
        provider_key: Option<String>,

        /// Show verbose output
        #[arg(short, long)]
        verbose: bool,
    },
}



