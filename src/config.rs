use anyhow::Result;
use colored::Colorize;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub network: String,
    pub rpc_url: String,
    pub factory_address: Option<String>,
    pub private_key: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            network: "base-sepolia".to_string(),
            rpc_url: "https://sepolia.base.org".to_string(),
            factory_address: std::env::var("PIPE402_FACTORY")
                .ok()
                .or_else(|| Some("0x0Da237b3aDb95214a3a95f934990959AE710bbb7".to_string())),
            private_key: std::env::var("PIPE402_PRIVATE_KEY").ok(),
        }
    }
}

impl Config {
    /// Load config from disk or create default
    pub async fn load() -> Result<Self> {
        let path = Self::get_config_path()?;

        if path.exists() {
            let content = tokio::fs::read_to_string(&path).await?;
            Ok(toml::from_str(&content)?)
        } else {
            Ok(Self::default())
        }
    }

    /// Save config to disk
    pub async fn save(&self) -> Result<()> {
        let path = Self::get_config_path()?;

        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        let content = toml::to_string_pretty(self)?;
        tokio::fs::write(&path, content).await?;

        Ok(())
    }

    fn get_config_path() -> Result<PathBuf> {
        let proj_dirs = ProjectDirs::from("org", "pipe402", "pipe402")
            .ok_or_else(|| anyhow::anyhow!("Failed to determine project directories"))?;
        Ok(proj_dirs.config_dir().join("config.toml"))
    }
}

pub async fn manage_config(show: bool) -> Result<()> {
    let config = Config::load().await?;

    if show {
        println!("{}", "pipe402 Configuration".bold());
        println!();
        println!("  {} {}", "Network:".bold(), config.network);
        println!("  {} {}", "RPC URL:".bold(), config.rpc_url);
        
        if let Some(factory) = &config.factory_address {
            println!("  {} {}", "Factory:".bold(), factory.dimmed());
        } else {
            println!("  {} {}", "Factory:".bold(), "Not configured".dimmed());
        }
        
        println!();
        println!("  {} {}", "Config path:".dimmed(), 
            Config::get_config_path()?.display().to_string().dimmed());
        println!();
        
        if config.factory_address.is_none() {
            println!("{}", "⚠️  Factory not configured. Run deployment:".yellow());
            println!("   {}", "./scripts/deploy.sh".dimmed());
        }
    } else {
        println!("{}", "Configuration Management".bold());
        println!();
        println!("Usage:");
        println!("  pipe402 config --show         Show current configuration");
        println!();
        println!("Environment Variables:");
        println!("  PIPE402_NETWORK               Network (base-sepolia, base)");
        println!("  PIPE402_RPC_URL               Custom RPC endpoint");
        println!("  PIPE402_PRIVATE_KEY           Private key for transactions");
        println!("  PIPE402_FACTORY               Factory contract address");
    }

    Ok(())
}
