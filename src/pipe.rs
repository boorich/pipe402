use anyhow::{Context, Result};
use colored::Colorize;
use futures::StreamExt;
use std::io::{self, Write};
use tokio::io::AsyncWriteExt;

use crate::escrow::PipeEscrow;
use crate::registry::PipeRegistry;
use crate::units::{ConsumptionTracker, X402Headers};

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
    let client = reqwest::Client::new();
    let response = client
        .get(&request_url)
        .send()
        .await
        .context("Failed to connect to provider")?;

    if !response.status().is_success() {
        anyhow::bail!("Provider returned error: {}", response.status());
    }

    // Check for x402 headers to determine pricing model
    let x402_headers = X402Headers::from_headers(response.headers());
    let mut consumption_tracker = ConsumptionTracker::from_x402_headers(&x402_headers, rate);

    if verbose && x402_headers.has_pricing_info() {
        eprintln!(
            "{} Provider pricing: {} at ${:.5} per {}",
            "💡".bold(),
            x402_headers.unit_type.as_ref().unwrap(),
            x402_headers.unit_price.unwrap(),
            x402_headers.unit_type.as_ref().unwrap()
        );
    }

    let mut stream = response.bytes_stream();
    let mut stdout = io::stdout();

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.context("Error reading from stream")?;

        // Update consumption using the tracker (handles both x402 and byte-based)
        let chunk_cost = consumption_tracker.update_consumption(&x402_headers, chunk.len());
        
        // Deduct from escrow (convert cost back to units for escrow)
        let units_for_escrow = (chunk_cost / rate) as u64;
        escrow
            .deduct(units_for_escrow)
            .await
            .context("Failed to deduct from escrow")?;

        // Write to stdout
        stdout
            .write_all(&chunk)
            .context("Failed to write to stdout")?;
        stdout.flush()?;

        // Progress update
        let total_units = consumption_tracker.unit.units_consumed();
        if verbose && total_units % 1000 == 0 {
            let spent = consumption_tracker.unit.total_cost();
            let remaining = deposit - spent;
            eprintln!(
                "{} {}",
                "💸".dimmed(),
                format!(
                    "Consumed {} (${:.5} spent, ${:.5} remaining)",
                    consumption_tracker.summary(), spent, remaining
                )
                .dimmed()
            );
        }

        // Check if we're running out of funds
        let spent = consumption_tracker.unit.total_cost();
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
    let final_spent = consumption_tracker.unit.total_cost();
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
        eprintln!(
            "{} Final consumption: {}",
            "📊".dimmed(),
            consumption_tracker.summary().dimmed()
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
        // For URLs without protocol, detect localhost and use http, otherwise https
        if url.starts_with("localhost") || url.starts_with("127.0.0.1") {
            format!("http://{}", url)
        } else {
            format!("https://{}", url)
        }
    };

    if let Some(prompt) = prompt {
        let separator = if request_url.contains('?') { "&" } else { "?" };
        request_url = format!("{}{}prompt={}", request_url, separator, urlencoding::encode(prompt));
    }

    Ok(request_url)
}



