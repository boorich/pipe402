use anyhow::{Context, Result};
use colored::Colorize;
use futures::StreamExt;
use std::io::{self, Write};

use crate::escrow::PipeEscrow;
use crate::registry::PipeRegistry;
use crate::units::{
    encode_payment_payload_v2, parse_payment_required_v2, ConsumptionTracker, PaymentInfo,
    PaymentPayloadV2, X402Headers,
};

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

    // Get or create blockchain escrow contract
    let contract_address = registry
        .get_or_create_pipe(&provider, verbose)
        .await
        .context("Failed to get/create pipe")?;

    if verbose {
        eprintln!(
            "{} Pipe at {}",
            "✓".green().bold(),
            contract_address.dimmed()
        );
    }

    // Initialize escrow interface
    let mut escrow = PipeEscrow::new(contract_address.clone())
        .await
        .context("Failed to create escrow interface")?;

    // Check if pipe is already open before trying to open it
    let contract_state = escrow
        .get_contract_state()
        .await
        .context("Failed to get contract state")?;

    if contract_state.is_open {
        if verbose {
            eprintln!(
                "{} {}",
                "♻️".bold(),
                format!(
                    "Using existing open pipe (deposited: {:.5} ETH, consumed: {:.5} ETH, rate: {:.5} ETH/unit)",
                    contract_state.deposited, contract_state.consumed, contract_state.rate_per_unit
                ).dimmed()
            );
        }

        // Update local state to match contract state
        escrow
            .sync_with_contract()
            .await
            .context("Failed to sync with contract state")?;
    } else {
        // Open new pipe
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
    }

    // Build request URL
    let request_url = build_request_url(&url, prompt.as_deref())?;

    if verbose {
        eprintln!("{} Request URL: {}", "🔍".bold(), request_url);
    }

    // Stream data
    let client = reqwest::Client::new();
    let mut response = client
        .get(&request_url)
        .send()
        .await
        .context("Failed to connect to provider")?;

    if verbose {
        eprintln!("{} Response status: {}", "🔍".bold(), response.status());
    }

    // Check for payment required (402) response first
    if response.status() == 402 {
        if verbose {
            eprintln!("{} Received 402 Payment Required", "🔍".bold());
        }
        // Check for x402 v2 payment required header
        if let Some(payment_required_header) = response.headers().get("PAYMENT-REQUIRED") {
            if verbose {
                eprintln!("{} Found PAYMENT-REQUIRED header", "🔍".bold());
            }
            if let Ok(header_str) = payment_required_header.to_str() {
                if verbose {
                    eprintln!(
                        "{} Header content: {}",
                        "🔍".bold(),
                        &header_str[..50.min(header_str.len())]
                    );
                }
                match parse_payment_required_v2(header_str) {
                    Ok(payment_required) => {
                        if verbose {
                            eprintln!(
                                "{} Successfully parsed v2 payment requirements",
                                "✅".bold()
                            );
                            eprintln!(
                                "{} {}",
                                "💳".yellow().bold(),
                                format!(
                                    "Payment required (v2): {} {}",
                                    payment_required
                                        .accepts
                                        .first()
                                        .map(|req| format!("{} {}", req.amount, req.asset))
                                        .unwrap_or_else(|| "Unknown amount".to_string()),
                                    payment_required
                                        .error
                                        .as_deref()
                                        .unwrap_or("Payment required")
                                )
                                .yellow()
                            );
                        }

                        // Attempt v2 payment flow
                        response = handle_v2_payment_required(
                            &client,
                            &request_url,
                            &payment_required,
                            &contract_address,
                            verbose,
                        )
                        .await?;

                        // Continue with the response from the payment request
                    }
                    Err(e) => {
                        if verbose {
                            eprintln!(
                                "{} Failed to parse v2 payment requirements: {}",
                                "❌".bold(),
                                e
                            );
                        }
                        // Not valid v2 format, continue with normal processing
                        anyhow::bail!("Provider returned error: {}", response.status());
                    }
                }
            } else {
                if verbose {
                    eprintln!(
                        "{} Failed to convert PAYMENT-REQUIRED header to string",
                        "❌".bold()
                    );
                }
                anyhow::bail!("Provider returned error: {}", response.status());
            }
        } else {
            if verbose {
                eprintln!("{} No PAYMENT-REQUIRED header found", "❌".bold());
            }
            anyhow::bail!("Provider returned error: {}", response.status());
        }
    }

    if !response.status().is_success() {
        anyhow::bail!("Provider returned error: {}", response.status());
    }

    // Check for x402 headers to determine pricing model (v2 first, then v1)
    let payment_info =
        if let Some(payment_required_header) = response.headers().get("PAYMENT-REQUIRED") {
            // x402 v2 format
            if let Ok(header_str) = payment_required_header.to_str() {
                match parse_payment_required_v2(header_str) {
                    Ok(payment_required_v2) => PaymentInfo::V2(payment_required_v2),
                    Err(_) => {
                        // Fall back to v1 custom headers
                        let x402_headers = X402Headers::from_headers(response.headers());
                        PaymentInfo::V1(x402_headers)
                    }
                }
            } else {
                // Fall back to v1 custom headers
                let x402_headers = X402Headers::from_headers(response.headers());
                PaymentInfo::V1(x402_headers)
            }
        } else {
            // No v2 header, check for v1 custom headers
            let x402_headers = X402Headers::from_headers(response.headers());
            PaymentInfo::V1(x402_headers)
        };

    // Create consumption tracker based on payment info
    let mut consumption_tracker = match &payment_info {
        PaymentInfo::V2(req) => ConsumptionTracker::from_v2_requirements(req, rate),
        PaymentInfo::V1(headers) => ConsumptionTracker::from_x402_headers(headers, rate),
    };

    if verbose && payment_info.has_pricing_info() {
        eprintln!(
            "{} Provider pricing: {} at {}",
            "💡".bold(),
            payment_info.unit_type_display(),
            payment_info
                .price_display()
                .unwrap_or_else(|| format!("${:.5} per unit", rate))
        );
    }

    let mut stream = response.bytes_stream();
    let mut stdout = io::stdout();

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.context("Error reading from stream")?;

        // Update consumption using the tracker (handles both v2 and v1 x402)
        let chunk_cost = match &payment_info {
            PaymentInfo::V1(headers) => {
                consumption_tracker.update_consumption(headers, chunk.len())
            }
            PaymentInfo::V2(_) => {
                // For v2, we use generic unit consumption based on data size
                // The actual pricing is handled by the protocol
                consumption_tracker.unit.consume(chunk.len() as u64) * rate
            }
        };

        // Update local consumption tracking only
        // The provider will handle blockchain deductions when serving content
        let units_for_escrow = (chunk_cost / rate) as u64;
        consumption_tracker.add_consumption(units_for_escrow, chunk_cost);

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
                    consumption_tracker.summary(),
                    spent,
                    remaining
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
        request_url = format!(
            "{}{}prompt={}",
            request_url,
            separator,
            urlencoding::encode(prompt)
        );
    }

    Ok(request_url)
}

/// Create a v2 payment payload for the given payment requirements
/// Note: This is a placeholder implementation that creates a mock payment payload
/// In a real implementation, this would involve creating proper cryptographic signatures
fn create_payment_payload_v2(
    payment_required: &crate::units::PaymentRequiredV2,
    escrow_address: &str,
) -> Result<PaymentPayloadV2> {
    // For now, we'll create a mock payment payload
    // In a real implementation, this would involve:
    // 1. Creating an EIP-3009 authorization
    // 2. Signing it with the user's private key
    // 3. Including the signature and authorization in the payload

    let first_requirement = payment_required
        .accepts
        .first()
        .ok_or_else(|| anyhow::anyhow!("No payment requirements found"))?;

    // Mock authorization data (in reality, this would be properly signed)
    let mock_authorization = serde_json::json!({
        "from": "0x857b06519E91e3A54538791bDbb0E22373e36b66", // Mock payer address
        "to": first_requirement.pay_to,
        "value": first_requirement.amount,
        "validAfter": (chrono::Utc::now().timestamp() - 60).to_string(),
        "validBefore": (chrono::Utc::now().timestamp() + 3600).to_string(),
        "nonce": format!("0x{:064x}", rand::random::<u64>()),
        "contract_address": escrow_address // Include the contract address for the provider
    });

    let mock_signature = "0x2d6a7588d6acca505cbf0d9a4a227e0c52c6c34008c8e8986a1283259764173608a2ce6496642e377d6da8dbbf5836e9bd15092f9ecab05ded3d6293af148b571c";

    let payload = PaymentPayloadV2 {
        x402_version: 2,
        resource: Some(payment_required.resource.clone()),
        accepted: first_requirement.clone(),
        payload: serde_json::json!({
            "signature": mock_signature,
            "authorization": mock_authorization
        }),
        extensions: None,
    };

    Ok(payload)
}

/// Handle v2 payment flow when a 402 response is received
async fn handle_v2_payment_required(
    client: &reqwest::Client,
    url: &str,
    payment_required: &crate::units::PaymentRequiredV2,
    contract_address: &str,
    verbose: bool,
) -> Result<reqwest::Response> {
    if verbose {
        eprintln!(
            "{} {}",
            "💳".bold(),
            "Creating v2 payment authorization...".dimmed()
        );
    }

    // Create payment payload
    let payment_payload = create_payment_payload_v2(payment_required, contract_address)?;

    // Encode payload
    let encoded_payload = encode_payment_payload_v2(&payment_payload)?;

    if verbose {
        eprintln!("{} {}", "📤".bold(), "Sending payment request...".dimmed());
    }

    // Send request with payment signature
    let response = client
        .get(url)
        .header("PAYMENT-SIGNATURE", encoded_payload)
        .send()
        .await
        .context("Failed to send payment request")?;

    Ok(response)
}
