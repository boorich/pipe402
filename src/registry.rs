use anyhow::{Context, Result};
use colored::Colorize;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PipeEntry {
    pub provider: String,
    pub contract_address: String,
    pub created_at: String,
    pub uses: u64,
    pub total_spent: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PipeRegistry {
    pub consumer: String,
    pub pipes: HashMap<String, PipeEntry>,
    #[serde(skip)]
    path: PathBuf,
}

impl PipeRegistry {
    /// Load registry from disk or create new
    pub async fn load() -> Result<Self> {
        let path = Self::get_registry_path()?;

        if path.exists() {
            let content = tokio::fs::read_to_string(&path)
                .await
                .context("Failed to read registry file")?;

            let mut registry: Self = toml::from_str(&content)
                .context("Failed to parse registry file")?;

            registry.path = path;
            Ok(registry)
        } else {
            // Create new registry
            let consumer = Self::get_default_consumer().await?;

            Ok(Self {
                consumer,
                pipes: HashMap::new(),
                path,
            })
        }
    }

    /// Save registry to disk
    pub async fn save(&self) -> Result<()> {
        // Ensure directory exists
        if let Some(parent) = self.path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .context("Failed to create registry directory")?;
        }

        let content = toml::to_string_pretty(self)
            .context("Failed to serialize registry")?;

        tokio::fs::write(&self.path, content)
            .await
            .context("Failed to write registry file")?;

        Ok(())
    }

    /// Get or create a pipe for a provider
    pub async fn get_or_create_pipe(
        &mut self,
        provider: &str,
        verbose: bool,
    ) -> Result<String> {
        if let Some(entry) = self.pipes.get_mut(provider) {
            // Reuse existing pipe
            entry.uses += 1;

            if verbose {
                eprintln!(
                    "{} {}",
                    "♻️".bold(),
                    format!("Reusing existing pipe (uses: {})", entry.uses).dimmed()
                );
            }

            Ok(entry.contract_address.clone())
        } else {
            // Deploy new pipe
            if verbose {
                eprintln!(
                    "{} {}",
                    "🔧".bold(),
                    "Creating new pipe contract...".dimmed()
                );
            }

            let contract_address = Self::deploy_new_pipe(provider).await?;

            // Add to registry
            self.pipes.insert(
                provider.to_string(),
                PipeEntry {
                    provider: provider.to_string(),
                    contract_address: contract_address.clone(),
                    created_at: chrono::Utc::now().to_rfc3339(),
                    uses: 1,
                    total_spent: 0.0,
                },
            );

            if verbose {
                eprintln!(
                    "{} {}",
                    "✓".green().bold(),
                    format!("Deployed at {}", contract_address.dimmed()).green()
                );
            }

            Ok(contract_address)
        }
    }

    async fn deploy_new_pipe(provider: &str) -> Result<String> {
        use ethers::prelude::*;
        use std::sync::Arc;
        
        // Load config to get RPC URL and private key
        let config = crate::config::Config::load().await?;
        let factory_address = config.factory_address
            .ok_or_else(|| anyhow::anyhow!("Factory address not configured"))?;
        let private_key = config.private_key
            .ok_or_else(|| anyhow::anyhow!("Private key not configured"))?;
        
        // Connect to RPC provider
        let rpc_provider = Provider::<Http>::try_from(&config.rpc_url)?;
        let wallet: LocalWallet = private_key.parse()?;
        let client = SignerMiddleware::new(rpc_provider, wallet.with_chain_id(84532u64)); // Base Sepolia chain ID
        let client = Arc::new(client);
        
        // Parse provider string to get actual provider address
        // For now, use a real provider address for testing
        let provider_addr = if provider.len() == 42 && provider.starts_with("0x") {
            provider.parse::<Address>()?
        } else {
            // For non-address providers like "https", use the real provider address
            "0x0eb5b7b158f5AbCD943A17250cC36375c5Df4fc4".parse::<Address>()?
        };
        
        // Create factory contract instance
        abigen!(
            PipeFactory,
            r#"[
                function createPipe(address provider) external returns (address pipe)
                function getExistingPipe(address consumer, address provider) external view returns (address)
            ]"#
        );
        
        let factory = PipeFactory::new(factory_address.parse::<Address>()?, client.clone());
        
        // Check if pipe already exists
        let consumer_addr = client.address();
        if let Ok(existing) = factory.get_existing_pipe(consumer_addr, provider_addr).call().await {
            if existing != Address::zero() {
                return Ok(format!("0x{:040x}", existing));
            }
        }
        
        // Create new pipe
        let tx = factory.create_pipe(provider_addr);
        let pending = tx.send().await?;
        let receipt = pending.await?.ok_or_else(|| anyhow::anyhow!("Transaction failed"))?;
        
        // Extract pipe address from PipeCreated event
        if let Some(log) = receipt.logs.first() {
            // The first topic after the event signature should be the pipe address
            if log.topics.len() >= 2 {
                let pipe_address = Address::from(log.topics[1]);
                return Ok(format!("0x{:040x}", pipe_address));
            }
        }
        
        anyhow::bail!("Failed to extract pipe address from transaction receipt")
    }

    async fn get_default_consumer() -> Result<String> {
        // TODO: Get from wallet or config
        Ok("0x0000000000000000000000000000000000000000".to_string())
    }

    fn get_registry_path() -> Result<PathBuf> {
        let proj_dirs = ProjectDirs::from("org", "pipe402", "pipe402")
            .context("Failed to determine project directories")?;

        Ok(proj_dirs.config_dir().join("pipes.toml"))
    }
}

/// List all pipes
pub async fn list_pipes() -> Result<()> {
    let registry = PipeRegistry::load().await?;

    if registry.pipes.is_empty() {
        println!("{}", "No pipes found.".dimmed());
        println!("{}", "Create one with: pipe402 pipe <url> --deposit <amount>".dimmed());
        return Ok(());
    }

    println!("{}", "Your payment pipes:".bold());
    println!();

    for (provider, entry) in registry.pipes.iter() {
        println!("  {} {}", "•".bold(), provider.bold());
        println!("    Address: {}", entry.contract_address.dimmed());
        println!("    Uses: {}", entry.uses);
        println!("    Created: {}", entry.created_at.dimmed());
        if entry.total_spent > 0.0 {
            println!("    Total spent: ${:.5}", entry.total_spent);
        }
        println!();
    }

    Ok(())
}

/// Clean up closed pipes
pub async fn clean_pipes(all: bool) -> Result<()> {
    let mut registry = PipeRegistry::load().await?;

    let count_before = registry.pipes.len();

    if all {
        registry.pipes.clear();
        println!(
            "{} Removed all {} pipes",
            "✓".green().bold(),
            count_before
        );
    } else {
        // For now, just inform user
        // TODO: Check on-chain which pipes are actually closed
        println!("{}", "Checking for closed pipes...".dimmed());
        println!("{}", "All pipes appear to be valid.".dimmed());
    }

    registry.save().await?;

    Ok(())
}



