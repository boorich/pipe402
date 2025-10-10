use anyhow::{Context, Result};
use colored::Colorize;
use futures::StreamExt;
use std::io::{self, Write};
use tokio::io::AsyncWriteExt;

use crate::escrow::PipeEscrow;
use crate::registry::PipeRegistry;

pub async fn run_pipe(
    url: String,
    deposit: f64,
    rate: Option<f64>,
    verbose: bool,
    prompt: Option<String>,
) -> Result<()> {
    // Parse URL and extract provider
    let provider = parse_provider(&url)?;
    let rate = rate.unwrap_or(0.00001); // Default: $0.00001 per unit

    if verbose {
        eprintln!(
            "{} {}",
            "📡".bold(),
            format!("Connecting to {}...", provider).dimmed()
        );
    }

    // Load or create pipe registry
    let mut registry = PipeRegistry::load().await?;

    // Get or create escrow contract
    let escrow_address = registry
        .get_or_create_pipe(&provider, verbose)
        .await
        .context("Failed to get/create pipe")?;

    if verbose {
        eprintln!(
            "{} Pipe at {}",
            "✓".green().bold(),
            escrow_address.dimmed()
        );
    }

    // Open pipe with deposit
    let mut escrow = PipeEscrow::new(escrow_address);
    escrow
        .open(deposit, rate)
        .await
        .context("Failed to open pipe")?;

    if verbose {
        eprintln!(
            "{} {}",
            "💰".bold(),
            format!("Opened pipe (deposit: ${:.5})", deposit).green()
        );
    }

    // Build request URL
    let request_url = build_request_url(&url, prompt.as_deref())?;

    // Stream data
    let mut total_units = 0u64;
    let client = reqwest::Client::new();
    let response = client
        .get(&request_url)
        .send()
        .await
        .context("Failed to connect to provider")?;

    if !response.status().is_success() {
        anyhow::bail!("Provider returned error: {}", response.status());
    }

    let mut stream = response.bytes_stream();
    let mut stdout = io::stdout();

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.context("Error reading from stream")?;

        // Calculate units (bytes for now, could be tokens for LLMs)
        let units = chunk.len() as u64;
        total_units += units;

        // Deduct from escrow
        escrow
            .deduct(units)
            .await
            .context("Failed to deduct from escrow")?;

        // Write to stdout
        stdout
            .write_all(&chunk)
            .context("Failed to write to stdout")?;
        stdout.flush()?;

        // Progress update
        if verbose && total_units % 1000 == 0 {
            let spent = (total_units as f64) * rate;
            let remaining = deposit - spent;
            eprintln!(
                "{} {}",
                "💸".dimmed(),
                format!(
                    "Consumed {} units (${:.5} spent, ${:.5} remaining)",
                    total_units, spent, remaining
                )
                .dimmed()
            );
        }

        // Check if we're running out of funds
        let spent = (total_units as f64) * rate;
        if spent > deposit * 0.95 {
            if verbose {
                eprintln!(
                    "{} {}",
                    "⚠️".yellow().bold(),
                    "Approaching deposit limit".yellow()
                );
            }
            break;
        }
    }

    // Close pipe
    let final_spent = (total_units as f64) * rate;
    let refund = deposit - final_spent;

    escrow.close().await.context("Failed to close pipe")?;

    if verbose {
        eprintln!(
            "\n{} {}",
            "✅".green().bold(),
            format!(
                "Closed (spent: ${:.5}, refunded: ${:.5})",
                final_spent, refund
            )
            .green()
        );
    }

    // Save registry
    registry.save().await?;

    Ok(())
}

fn parse_provider(url: &str) -> Result<String> {
    // Parse URL like "anthropic://claude" or "https://api.example.com" or "www.google.de"
    if let Some(idx) = url.find("://") {
        let provider = &url[..idx];
        Ok(provider.to_string())
    } else {
        // For URLs without protocol, treat the whole URL as the provider
        // This handles cases like "www.google.de" or "api.example.com"
        Ok(url.to_string())
    }
}

fn build_request_url(url: &str, prompt: Option<&str>) -> Result<String> {
    // Handle different URL formats
    let mut request_url = if url.starts_with("http://") || url.starts_with("https://") {
        // Already has protocol
        url.to_string()
    } else if url.contains("://") {
        // For provider://resource format, this needs provider-specific mapping
        // TODO: Add provider-specific URL building
        url.replace("://", ".")
    } else {
        // For URLs without protocol (like "www.google.de"), add https://
        format!("https://{}", url)
    };

    if let Some(prompt) = prompt {
        let separator = if request_url.contains('?') { "&" } else { "?" };
        request_url = format!("{}{}prompt={}", request_url, separator, urlencoding::encode(prompt));
    }

    Ok(request_url)
}

