use anyhow::{anyhow, Result};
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
    pub provider_private_key: Option<String>,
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
            provider_private_key: std::env::var("PIPE402_PROVIDER_PRIVATE_KEY").ok(),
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

    /// Convert legacy network format to CAIP-2 format
    pub fn network_to_caip2(&self) -> String {
        match self.network.as_str() {
            "base-sepolia" => "eip155:84532".to_string(),
            "base" => "eip155:8453".to_string(),
            other => {
                // Check if it's already CAIP-2 format (contains colon)
                if other.contains(':') {
                    other.to_string()
                } else {
                    // Unknown legacy format, pass through
                    other.to_string()
                }
            }
        }
    }

    /// Convert CAIP-2 format to RPC URL
    pub fn caip2_to_rpc_url(network: &str) -> Result<String> {
        match network {
            "eip155:84532" => Ok("https://sepolia.base.org".to_string()),
            "eip155:8453" => Ok("https://mainnet.base.org".to_string()),
            // Backward compatibility with legacy formats
            "base-sepolia" => Ok("https://sepolia.base.org".to_string()),
            "base" => Ok("https://mainnet.base.org".to_string()),
            _ => Err(anyhow!("Unsupported network: {}", network)),
        }
    }

    /// Get RPC URL for current network (supports both legacy and CAIP-2)
    pub fn get_rpc_url(&self) -> Result<String> {
        // First try to use the configured RPC URL if it's not the default
        if self.rpc_url != "https://sepolia.base.org" && !self.rpc_url.is_empty() {
            return Ok(self.rpc_url.clone());
        }

        // Otherwise, derive from network name
        Self::caip2_to_rpc_url(&self.network)
    }

    /// Check if network is CAIP-2 format
    pub fn is_caip2_format(network: &str) -> bool {
        network.contains(':') && network.split(':').count() == 2
    }

    /// Normalize network format (convert legacy to CAIP-2 if needed)
    pub fn normalize_network(network: &str) -> String {
        if Self::is_caip2_format(network) {
            network.to_string()
        } else {
            // Convert legacy format
            match network {
                "base-sepolia" => "eip155:84532".to_string(),
                "base" => "eip155:8453".to_string(),
                other => other.to_string(),
            }
        }
    }

    /// Get provider private key (CLI arg overrides config/env)
    pub fn get_provider_private_key(&self, cli_override: Option<String>) -> Result<String> {
        cli_override
            .or_else(|| self.provider_private_key.clone())
            .or_else(|| std::env::var("PIPE402_PROVIDER_PRIVATE_KEY").ok())
            .ok_or_else(|| anyhow!("Provider private key not configured. Set PIPE402_PROVIDER_PRIVATE_KEY or use --provider-key"))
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
        println!(
            "  {} {}",
            "Config path:".dimmed(),
            Config::get_config_path()?.display().to_string().dimmed()
        );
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
        println!("  PIPE402_NETWORK               Network (base-sepolia, base, eip155:84532, eip155:8453)");
        println!("  PIPE402_RPC_URL               Custom RPC endpoint");
        println!("  PIPE402_PRIVATE_KEY           Consumer private key for transactions");
        println!("  PIPE402_PROVIDER_PRIVATE_KEY  Provider private key for daemon mode");
        println!("  PIPE402_FACTORY               Factory contract address");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_network_to_caip2() {
        let config = Config {
            network: "base-sepolia".to_string(),
            rpc_url: "https://sepolia.base.org".to_string(),
            factory_address: None,
            private_key: None,
            provider_private_key: None,
        };
        assert_eq!(config.network_to_caip2(), "eip155:84532");

        let config = Config {
            network: "base".to_string(),
            rpc_url: "https://mainnet.base.org".to_string(),
            factory_address: None,
            private_key: None,
            provider_private_key: None,
        };
        assert_eq!(config.network_to_caip2(), "eip155:8453");

        // Already CAIP-2 format should pass through
        let config = Config {
            network: "eip155:84532".to_string(),
            rpc_url: "https://sepolia.base.org".to_string(),
            factory_address: None,
            private_key: None,
            provider_private_key: None,
        };
        assert_eq!(config.network_to_caip2(), "eip155:84532");
    }

    #[test]
    fn test_caip2_to_rpc_url() {
        assert_eq!(
            Config::caip2_to_rpc_url("eip155:84532").unwrap(),
            "https://sepolia.base.org"
        );
        assert_eq!(
            Config::caip2_to_rpc_url("eip155:8453").unwrap(),
            "https://mainnet.base.org"
        );

        // Backward compatibility
        assert_eq!(
            Config::caip2_to_rpc_url("base-sepolia").unwrap(),
            "https://sepolia.base.org"
        );
        assert_eq!(
            Config::caip2_to_rpc_url("base").unwrap(),
            "https://mainnet.base.org"
        );

        // Unsupported network should error
        assert!(Config::caip2_to_rpc_url("unsupported:123").is_err());
    }

    #[test]
    fn test_is_caip2_format() {
        assert!(Config::is_caip2_format("eip155:84532"));
        assert!(Config::is_caip2_format(
            "solana:5eykt4UsFv8P8NJdTREpY1vzqKqZKvdp"
        ));
        assert!(!Config::is_caip2_format("base-sepolia"));
        assert!(!Config::is_caip2_format("base"));
        assert!(!Config::is_caip2_format("invalid:format:too:many:colons"));
    }

    #[test]
    fn test_normalize_network() {
        assert_eq!(Config::normalize_network("base-sepolia"), "eip155:84532");
        assert_eq!(Config::normalize_network("base"), "eip155:8453");
        assert_eq!(Config::normalize_network("eip155:84532"), "eip155:84532");
        assert_eq!(Config::normalize_network("unknown"), "unknown");
    }
}
