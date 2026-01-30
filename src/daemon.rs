use anyhow::{anyhow, Context, Result};
use axum::{
    extract::{Query, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use colored::Colorize;
use serde_json::json;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::Mutex;
use tower::ServiceBuilder;
use tower_http::cors::CorsLayer;

use crate::escrow::PipeEscrow;
use crate::units::{
    encode_payment_required_v2, parse_payment_payload_v2, PaymentRequiredV2, PaymentRequirementsV2,
    ResourceInfoV2,
};

/// Daemon configuration
#[derive(Debug, Clone)]
pub struct DaemonConfig {
    pub port: u16,
    pub rate: f64,
    pub provider_key: String,
    pub verbose: bool,
}

/// Shared daemon state
#[derive(Debug)]
pub struct DaemonState {
    pub config: DaemonConfig,
    pub active_pipes: Arc<Mutex<HashMap<String, PipeEscrow>>>,
}

/// Start the daemon HTTP server
pub async fn run_daemon(config: DaemonConfig) -> Result<()> {
    if config.verbose {
        eprintln!(
            "{} Starting pipe402 daemon on port {}",
            "🚀".bold(),
            config.port
        );
        eprintln!("{} Rate: {} ETH per unit", "💰".bold(), config.rate);
    }

    let state = Arc::new(DaemonState {
        config: config.clone(),
        active_pipes: Arc::new(Mutex::new(HashMap::new())),
    });

    let app = Router::new()
        .route("/", get(serve_help))
        .route("/data", get(serve_data))
        .route("/tokens", get(serve_tokens))
        .route("/stream", get(serve_stream))
        .route("/health", get(serve_health))
        .layer(
            ServiceBuilder::new()
                .layer(CorsLayer::permissive())
                .into_inner(),
        )
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", config.port))
        .await
        .context("Failed to bind to port")?;

    if config.verbose {
        eprintln!(
            "{} Daemon ready at http://localhost:{}",
            "✅".green().bold(),
            config.port
        );
        eprintln!("{} Available endpoints:", "📡".bold());
        eprintln!("  {} - Basic data endpoint", "/data".dimmed());
        eprintln!("  {} - Token-based pricing", "/tokens".dimmed());
        eprintln!("  {} - Streaming data", "/stream".dimmed());
        eprintln!("  {} - Health check", "/health".dimmed());
    }

    axum::serve(listener, app).await.context("Server error")?;

    Ok(())
}

/// Serve help information
async fn serve_help() -> impl IntoResponse {
    let help = json!({
        "service": "pipe402 daemon",
        "protocol": "x402 v1/v2",
        "endpoints": {
            "/data": "Basic data with payment required",
            "/tokens": "Token-based pricing model",
            "/stream": "Streaming data with real-time payment",
            "/health": "Health check endpoint"
        },
        "usage": "Send requests with PAYMENT-SIGNATURE header for x402 v2 or custom x402-* headers for v1"
    });

    Json(help)
}

/// Serve basic data endpoint
async fn serve_data(
    State(state): State<Arc<DaemonState>>,
    headers: HeaderMap,
    Query(_params): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    let payment_sig = headers.get("PAYMENT-SIGNATURE");

    if payment_sig.is_none() {
        // Return 402 Payment Required with x402 v2 format
        return payment_required_response(&state.config, "/data", "Basic data endpoint").await;
    }

    // Validate payment and deduct from escrow (use minimal amount)
    if let Err(e) = process_payment(&state, &headers, 10).await {
        if state.config.verbose {
            eprintln!("{} Payment processing failed: {}", "❌".red().bold(), e);
        }
        return payment_required_response(&state.config, "/data", "Payment validation failed")
            .await;
    }

    let response_data = json!({
        "message": "Here's your data!",
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "protocol": "x402 v2",
        "units_consumed": 1000
    });

    let mut response = Json(response_data).into_response();

    // Add x402 v1 headers for backward compatibility
    let headers = response.headers_mut();
    headers.insert("x402-unit-type", HeaderValue::from_static("units"));
    headers.insert(
        "x402-unit-price",
        HeaderValue::from_str(&state.config.rate.to_string()).unwrap(),
    );
    headers.insert("x402-units-consumed", HeaderValue::from_static("1000"));

    response
}

/// Serve token-based endpoint
async fn serve_tokens(
    State(state): State<Arc<DaemonState>>,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    let payment_sig = headers.get("PAYMENT-SIGNATURE");
    let prompt = params
        .get("prompt")
        .unwrap_or(&"Hello, world!".to_string())
        .clone();

    if payment_sig.is_none() {
        return payment_required_response(&state.config, "/tokens", "AI token endpoint").await;
    }

    // Simulate token counting (rough estimate: 1 token ≈ 4 chars)
    let input_tokens = prompt.len() / 4;
    let response_text = format!(
        "AI Response to '{}': This is a simulated AI response with token-based pricing.",
        prompt
    );
    let output_tokens = response_text.len() / 4;
    let total_tokens = input_tokens + output_tokens;

    // Process payment for tokens consumed (use minimal amount)
    if let Err(e) = process_payment(&state, &headers, 5).await {
        if state.config.verbose {
            eprintln!("{} Payment processing failed: {}", "❌".red().bold(), e);
        }
        return payment_required_response(&state.config, "/tokens", "Payment validation failed")
            .await;
    }

    let response_data = json!({
        "response": response_text,
        "tokens": {
            "input": input_tokens,
            "output": output_tokens,
            "total": total_tokens
        },
        "cost": total_tokens as f64 * state.config.rate,
        "protocol": "x402 v2"
    });

    let mut response = Json(response_data).into_response();

    // Add x402 v1 headers
    let headers = response.headers_mut();
    headers.insert("x402-unit-type", HeaderValue::from_static("tokens"));
    headers.insert(
        "x402-unit-price",
        HeaderValue::from_str(&state.config.rate.to_string()).unwrap(),
    );
    headers.insert(
        "x402-units-consumed",
        HeaderValue::from_str(&total_tokens.to_string()).unwrap(),
    );

    response
}

/// Serve streaming endpoint
async fn serve_stream(
    State(state): State<Arc<DaemonState>>,
    headers: HeaderMap,
    Query(_params): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    let payment_sig = headers.get("PAYMENT-SIGNATURE");

    if payment_sig.is_none() {
        return payment_required_response(&state.config, "/stream", "Streaming data endpoint")
            .await;
    }

    // For streaming, we'll simulate sending data in chunks
    // In a real implementation, this would stream actual data
    let chunks = vec![
        "Chunk 1: Starting data stream...\n",
        "Chunk 2: Processing your request...\n",
        "Chunk 3: Generating response...\n",
        "Chunk 4: Finalizing output...\n",
        "Chunk 5: Stream complete!\n",
    ];

    let total_bytes: u64 = chunks.iter().map(|c| c.len() as u64).sum();

    // Process payment for total bytes (use minimal amount)
    if let Err(e) = process_payment(&state, &headers, 3).await {
        if state.config.verbose {
            eprintln!("{} Payment processing failed: {}", "❌".red().bold(), e);
        }
        return payment_required_response(&state.config, "/stream", "Payment validation failed")
            .await;
    }

    let response_data = chunks.join("");

    let mut response = response_data.into_response();

    // Add x402 v1 headers
    let headers = response.headers_mut();
    headers.insert("x402-unit-type", HeaderValue::from_static("bytes"));
    headers.insert(
        "x402-unit-price",
        HeaderValue::from_str(&state.config.rate.to_string()).unwrap(),
    );
    headers.insert(
        "x402-units-consumed",
        HeaderValue::from_str(&total_bytes.to_string()).unwrap(),
    );
    headers.insert("Content-Type", HeaderValue::from_static("text/plain"));

    response
}

/// Health check endpoint
async fn serve_health() -> impl IntoResponse {
    Json(json!({
        "status": "healthy",
        "service": "pipe402-daemon",
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}

/// Process payment by validating signature and deducting from escrow
async fn process_payment(state: &Arc<DaemonState>, headers: &HeaderMap, units: u64) -> Result<()> {
    if state.config.verbose {
        eprintln!("{} Processing payment for {} units", "💰".bold(), units);
    }

    // 1. Extract and validate PAYMENT-SIGNATURE header
    let payment_sig_header = headers
        .get("PAYMENT-SIGNATURE")
        .ok_or_else(|| anyhow!("Missing PAYMENT-SIGNATURE header"))?
        .to_str()
        .map_err(|e| anyhow!("Invalid PAYMENT-SIGNATURE header format: {}", e))?;

    if state.config.verbose {
        eprintln!("{} Parsing PAYMENT-SIGNATURE header", "🔍".bold());
    }

    // 2. Parse the payment payload to extract contract address
    let payment_payload = parse_payment_payload_v2(payment_sig_header)
        .map_err(|e| anyhow!("Failed to parse PAYMENT-SIGNATURE payload: {}", e))?;

    let contract_address = payment_payload
        .payload
        .get("authorization")
        .and_then(|auth| auth.get("contract_address"))
        .and_then(|addr| addr.as_str())
        .ok_or_else(|| anyhow!("No contract address in payment authorization"))?;

    if state.config.verbose {
        eprintln!("{} Contract address: {}", "📍".bold(), contract_address);
    }

    // 3. Initialize escrow interface for provider
    let escrow = PipeEscrow::new_for_provider(
        contract_address.to_string(),
        state.config.provider_key.clone(),
    )
    .await
    .map_err(|e| {
        anyhow!(
            "Failed to connect to escrow contract {}: {}",
            contract_address,
            e
        )
    })?;

    if state.config.verbose {
        eprintln!("{} Connected to escrow contract", "🔗".bold());
    }

    // 4. Check if we can deduct the requested units
    let can_deduct = escrow.can_deduct(units).await.map_err(|e| {
        anyhow!(
            "Failed to check escrow balance for contract {}: {}",
            contract_address,
            e
        )
    })?;

    if !can_deduct {
        let contract_state = escrow.get_contract_state().await.map_err(|e| {
            anyhow!(
                "Failed to get contract state for {}: {}",
                contract_address,
                e
            )
        })?;

        let required_eth = units as f64 * contract_state.rate_per_unit;
        let available_eth = contract_state.deposited - contract_state.consumed;

        return Err(anyhow!(
            "Insufficient funds in escrow contract {}: need {:.6} ETH for {} units, but only {:.6} ETH available (deposited: {:.6}, consumed: {:.6}, rate: {:.6} ETH/unit)",
            contract_address, required_eth, units, available_eth, contract_state.deposited, contract_state.consumed, contract_state.rate_per_unit
        ));
    }

    // 5. Perform the blockchain deduction
    if state.config.verbose {
        eprintln!("{} Calling deduct({}) on blockchain...", "⛓️".bold(), units);
    }

    escrow.deduct_as_provider(units).await.map_err(|e| {
        anyhow!(
            "Blockchain deduct() call failed for contract {}: {}",
            contract_address,
            e
        )
    })?;

    if state.config.verbose {
        eprintln!(
            "{} Payment processed successfully - {} units deducted on-chain",
            "✅".green().bold(),
            units
        );
    }

    Ok(())
}

/// Generate 402 Payment Required response with x402 v2 format
async fn payment_required_response(
    config: &DaemonConfig,
    endpoint: &str,
    description: &str,
) -> Response {
    let payment_required = PaymentRequiredV2 {
        x402_version: 2,
        error: Some("PAYMENT-SIGNATURE header is required".to_string()),
        resource: ResourceInfoV2 {
            url: format!("http://localhost:{}{}", config.port, endpoint),
            description: Some(description.to_string()),
            mime_type: Some("application/json".to_string()),
        },
        accepts: vec![PaymentRequirementsV2 {
            scheme: "exact".to_string(),
            network: "eip155:84532".to_string(), // Base Sepolia
            amount: "3".to_string(),             // Ultra-minimal for precious testnet ETH
            asset: "0x036CbD53842c5426634e7929541eC2318f3dCF7e".to_string(), // USDC on Base Sepolia
            pay_to: "0x209693Bc6afc0C5328bA36FaF03C514EF312287C".to_string(), // Provider address
            max_timeout_seconds: 60,
            extra: Some(json!({"name": "USDC"})),
        }],
        extensions: None,
    };

    let encoded = match encode_payment_required_v2(&payment_required) {
        Ok(encoded) => encoded,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": "Failed to encode payment requirements"})),
            )
                .into_response();
        }
    };

    let error_body = json!({
        "error": "Payment required",
        "protocol": "x402 v2",
        "network": "eip155:84532"
    });

    let mut response = (StatusCode::PAYMENT_REQUIRED, Json(error_body)).into_response();

    // Add the PAYMENT-REQUIRED header
    response.headers_mut().insert(
        "PAYMENT-REQUIRED",
        HeaderValue::from_str(&encoded)
            .unwrap_or_else(|_| HeaderValue::from_static("encoding_error")),
    );

    response
}
