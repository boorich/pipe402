use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Different types of consumable units
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UnitType {
    /// Raw bytes (default, current implementation)
    Bytes,
    /// AI/LLM tokens
    Tokens,
    /// Time-based consumption (seconds)
    Seconds,
    /// API requests/calls
    Requests,
    /// Video frames
    Frames,
    /// CPU cycles or compute units
    Cycles,
    /// Custom provider-defined unit
    Custom(String),
}

impl fmt::Display for UnitType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnitType::Bytes => write!(f, "bytes"),
            UnitType::Tokens => write!(f, "tokens"),
            UnitType::Seconds => write!(f, "seconds"),
            UnitType::Requests => write!(f, "requests"),
            UnitType::Frames => write!(f, "frames"),
            UnitType::Cycles => write!(f, "cycles"),
            UnitType::Custom(name) => write!(f, "{}", name),
        }
    }
}

impl UnitType {
    /// Parse unit type from string (case insensitive)
    pub fn parse_unit_type(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "bytes" | "byte" => UnitType::Bytes,
            "tokens" | "token" => UnitType::Tokens,
            "seconds" | "second" | "sec" | "s" => UnitType::Seconds,
            "requests" | "request" | "req" => UnitType::Requests,
            "frames" | "frame" => UnitType::Frames,
            "cycles" | "cycle" | "cpu" => UnitType::Cycles,
            custom => UnitType::Custom(custom.to_string()),
        }
    }
}

/// Represents a consumption unit with pricing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsumptionUnit {
    /// Type of unit being consumed
    pub unit_type: UnitType,
    /// Price per unit in USD
    pub price_per_unit: f64,
    /// Number of units consumed
    pub units_consumed: u64,
    /// Total cost for this consumption
    pub total_cost: f64,
}

impl ConsumptionUnit {
    /// Create a new consumption unit
    pub fn new(unit_type: UnitType, price_per_unit: f64) -> Self {
        Self {
            unit_type,
            price_per_unit,
            units_consumed: 0,
            total_cost: 0.0,
        }
    }

    /// Add consumed units and calculate cost
    pub fn consume(&mut self, units: u64) -> f64 {
        self.units_consumed += units;
        let cost = units as f64 * self.price_per_unit;
        self.total_cost += cost;
        cost
    }

    /// Get the current total cost
    pub fn total_cost(&self) -> f64 {
        self.total_cost
    }

    /// Get units consumed
    pub fn units_consumed(&self) -> u64 {
        self.units_consumed
    }

    /// Format consumption for display
    pub fn format_consumption(&self) -> String {
        format!(
            "{} {} (${:.5} per {}, total: ${:.5})",
            self.units_consumed,
            self.unit_type,
            self.price_per_unit,
            self.unit_type,
            self.total_cost
        )
    }
}

/// Parse x402 headers from HTTP response
#[derive(Debug, Default)]
pub struct X402Headers {
    pub unit_type: Option<UnitType>,
    pub unit_price: Option<f64>,
    pub units_consumed: Option<u64>,
    pub provider_info: Option<String>,
}

impl X402Headers {
    /// Parse x402 headers from HTTP headers
    pub fn from_headers(headers: &reqwest::header::HeaderMap) -> Self {
        let mut x402 = X402Headers::default();

        // Parse unit type
        if let Some(unit_type) = headers.get("x402-unit-type") {
            if let Ok(unit_str) = unit_type.to_str() {
                x402.unit_type = Some(UnitType::parse_unit_type(unit_str));
            }
        }

        // Parse unit price
        if let Some(price) = headers.get("x402-unit-price") {
            if let Ok(price_str) = price.to_str() {
                x402.unit_price = price_str.parse().ok();
            }
        }

        // Parse units consumed
        if let Some(units) = headers.get("x402-units-consumed") {
            if let Ok(units_str) = units.to_str() {
                x402.units_consumed = units_str.parse().ok();
            }
        }

        // Parse provider info
        if let Some(info) = headers.get("x402-provider-info") {
            if let Ok(info_str) = info.to_str() {
                x402.provider_info = Some(info_str.to_string());
            }
        }

        x402
    }

    /// Check if headers contain x402 pricing information
    pub fn has_pricing_info(&self) -> bool {
        self.unit_type.is_some() && self.unit_price.is_some()
    }
}

/// Consumption tracker for a streaming session
#[derive(Debug)]
pub struct ConsumptionTracker {
    /// Current consumption unit being tracked
    pub unit: ConsumptionUnit,
    /// Whether pricing was set by provider headers
    pub provider_pricing: bool,
}

impl ConsumptionTracker {
    /// Create new tracker with default byte-based pricing
    pub fn new_bytes(price_per_byte: f64) -> Self {
        Self {
            unit: ConsumptionUnit::new(UnitType::Bytes, price_per_byte),
            provider_pricing: false,
        }
    }

    /// Create new tracker from x402 headers
    pub fn from_x402_headers(headers: &X402Headers, fallback_price: f64) -> Self {
        if let (Some(unit_type), Some(price)) = (&headers.unit_type, headers.unit_price) {
            Self {
                unit: ConsumptionUnit::new(unit_type.clone(), price),
                provider_pricing: true,
            }
        } else {
            // Fallback to byte-based pricing
            Self::new_bytes(fallback_price)
        }
    }

    /// Update consumption based on x402 headers or data size
    pub fn update_consumption(&mut self, headers: &X402Headers, data_size: usize) -> f64 {
        if self.provider_pricing {
            if let Some(units) = headers.units_consumed {
                // Use provider-specified consumption
                self.unit.consume(units)
            } else {
                // Fallback to byte-based consumption
                self.unit.consume(data_size as u64)
            }
        } else {
            // Fallback to byte-based consumption
            self.unit.consume(data_size as u64)
        }
    }

    /// Get formatted consumption summary
    pub fn summary(&self) -> String {
        let pricing_source = if self.provider_pricing {
            "provider-defined"
        } else {
            "byte-based fallback"
        };

        format!("{} ({})", self.unit.format_consumption(), pricing_source)
    }
}

// ============================================================================
// x402 v2 Protocol Types
// ============================================================================

/// x402 v2 Resource Information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceInfoV2 {
    pub url: String,
    pub description: Option<String>,
    #[serde(rename = "mimeType")]
    pub mime_type: Option<String>,
}

/// x402 v2 Payment Requirements
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentRequirementsV2 {
    pub scheme: String,
    pub network: String,
    pub amount: String,
    pub asset: String,
    #[serde(rename = "payTo")]
    pub pay_to: String,
    #[serde(rename = "maxTimeoutSeconds")]
    pub max_timeout_seconds: u64,
    pub extra: Option<serde_json::Value>,
}

/// x402 v2 Payment Required Response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentRequiredV2 {
    #[serde(rename = "x402Version")]
    pub x402_version: u8,
    pub error: Option<String>,
    pub resource: ResourceInfoV2,
    pub accepts: Vec<PaymentRequirementsV2>,
    pub extensions: Option<serde_json::Value>,
}

/// x402 v2 Payment Payload
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentPayloadV2 {
    #[serde(rename = "x402Version")]
    pub x402_version: u8,
    pub resource: Option<ResourceInfoV2>,
    pub accepted: PaymentRequirementsV2,
    pub payload: serde_json::Value,
    pub extensions: Option<serde_json::Value>,
}

/// x402 v2 Settlement Response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettlementResponseV2 {
    pub success: bool,
    #[serde(rename = "errorReason")]
    pub error_reason: Option<String>,
    pub payer: Option<String>,
    pub transaction: String,
    pub network: String,
    pub extensions: Option<serde_json::Value>,
}

/// Parse x402 v2 PaymentRequired from base64 header
pub fn parse_payment_required_v2(header: &str) -> Result<PaymentRequiredV2> {
    use base64::{engine::general_purpose, Engine as _};
    let decoded = general_purpose::STANDARD
        .decode(header)
        .map_err(|e| anyhow!("Failed to decode base64 header: {}", e))?;
    let payment_required: PaymentRequiredV2 = serde_json::from_slice(&decoded)
        .map_err(|e| anyhow!("Failed to parse PaymentRequired JSON: {}", e))?;

    // Validate version
    if payment_required.x402_version != 2 {
        return Err(anyhow!(
            "Unsupported x402 version: {}, expected 2",
            payment_required.x402_version
        ));
    }

    Ok(payment_required)
}

/// Encode x402 v2 PaymentPayload to base64 string
pub fn encode_payment_payload_v2(payload: &PaymentPayloadV2) -> Result<String> {
    use base64::{engine::general_purpose, Engine as _};
    let json = serde_json::to_string(payload)
        .map_err(|e| anyhow!("Failed to serialize PaymentPayload: {}", e))?;
    Ok(general_purpose::STANDARD.encode(json.as_bytes()))
}

/// Parse x402 v2 PaymentPayload from base64 string
pub fn parse_payment_payload_v2(header: &str) -> Result<PaymentPayloadV2> {
    use base64::{engine::general_purpose, Engine as _};
    let decoded = general_purpose::STANDARD
        .decode(header)
        .map_err(|e| anyhow!("Failed to decode base64 payment payload: {}", e))?;
    let json_str = String::from_utf8(decoded)
        .map_err(|e| anyhow!("Invalid UTF-8 in payment payload: {}", e))?;
    let payload: PaymentPayloadV2 = serde_json::from_str(&json_str)
        .map_err(|e| anyhow!("Failed to parse PaymentPayload JSON: {}", e))?;
    Ok(payload)
}

/// Encode x402 v2 PaymentRequired to base64 string
pub fn encode_payment_required_v2(payment_required: &PaymentRequiredV2) -> Result<String> {
    use base64::{engine::general_purpose, Engine as _};
    let json = serde_json::to_string(payment_required)
        .map_err(|e| anyhow!("Failed to serialize PaymentRequired: {}", e))?;
    Ok(general_purpose::STANDARD.encode(json.as_bytes()))
}

/// Parse x402 v2 SettlementResponse from base64 header
pub fn parse_settlement_response_v2(header: &str) -> Result<SettlementResponseV2> {
    use base64::{engine::general_purpose, Engine as _};
    let decoded = general_purpose::STANDARD
        .decode(header)
        .map_err(|e| anyhow!("Failed to decode base64 header: {}", e))?;
    let settlement_response: SettlementResponseV2 = serde_json::from_slice(&decoded)
        .map_err(|e| anyhow!("Failed to parse SettlementResponse JSON: {}", e))?;
    Ok(settlement_response)
}

/// Enum to handle both v1 and v2 payment information
#[derive(Debug)]
pub enum PaymentInfo {
    V1(X402Headers),
    V2(PaymentRequiredV2),
}

impl PaymentInfo {
    /// Check if this payment info has pricing information
    pub fn has_pricing_info(&self) -> bool {
        match self {
            PaymentInfo::V1(headers) => headers.has_pricing_info(),
            PaymentInfo::V2(req) => !req.accepts.is_empty(),
        }
    }

    /// Get the unit type for display purposes
    pub fn unit_type_display(&self) -> String {
        match self {
            PaymentInfo::V1(headers) => headers
                .unit_type
                .as_ref()
                .map(|t| t.to_string())
                .unwrap_or_else(|| "bytes".to_string()),
            PaymentInfo::V2(_) => "units".to_string(), // v2 uses generic units
        }
    }

    /// Get the price for display purposes
    pub fn price_display(&self) -> Option<String> {
        match self {
            PaymentInfo::V1(headers) => headers.unit_price.map(|p| format!("${:.5}", p)),
            PaymentInfo::V2(req) => req
                .accepts
                .first()
                .map(|r| format!("{} {}", r.amount, r.asset)),
        }
    }
}

impl ConsumptionTracker {
    /// Create new tracker from x402 v2 payment requirements
    pub fn from_v2_requirements(req: &PaymentRequiredV2, fallback_price: f64) -> Self {
        if let Some(_first_req) = req.accepts.first() {
            // For v2, we use a generic "units" type since the pricing is handled by the protocol
            // The actual unit semantics are defined by the provider
            Self {
                unit: ConsumptionUnit::new(UnitType::Custom("units".to_string()), fallback_price),
                provider_pricing: true,
            }
        } else {
            // Fallback to byte-based pricing
            Self::new_bytes(fallback_price)
        }
    }

    /// Add consumption for local tracking (consumer-side only)
    /// This does NOT interact with blockchain - only for UI feedback
    pub fn add_consumption(&mut self, _units: u64, _cost: f64) {
        // Local tracking only - the provider handles blockchain deductions
        // This is just for user feedback and consumption display
        // In a full implementation, this would update local consumption counters
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unit_type_parsing() {
        assert_eq!(UnitType::parse_unit_type("bytes"), UnitType::Bytes);
        assert_eq!(UnitType::parse_unit_type("TOKENS"), UnitType::Tokens);
        assert_eq!(
            UnitType::parse_unit_type("custom-unit"),
            UnitType::Custom("custom-unit".to_string())
        );
    }

    #[test]
    fn test_consumption_unit() {
        let mut unit = ConsumptionUnit::new(UnitType::Tokens, 0.01);

        let cost1 = unit.consume(100);
        assert_eq!(cost1, 1.0);
        assert_eq!(unit.units_consumed(), 100);
        assert_eq!(unit.total_cost(), 1.0);

        let cost2 = unit.consume(50);
        assert_eq!(cost2, 0.5);
        assert_eq!(unit.units_consumed(), 150);
        assert_eq!(unit.total_cost(), 1.5);
    }

    #[test]
    fn test_consumption_tracker() {
        let mut tracker = ConsumptionTracker::new_bytes(0.00001);

        let headers = X402Headers::default();
        let cost = tracker.update_consumption(&headers, 1000);

        assert_eq!(cost, 0.01);
        assert_eq!(tracker.unit.units_consumed(), 1000);
    }

    #[test]
    fn test_v2_payment_required_parsing() {
        let payment_required = PaymentRequiredV2 {
            x402_version: 2,
            error: Some("PAYMENT-SIGNATURE header is required".to_string()),
            resource: ResourceInfoV2 {
                url: "https://api.example.com/data".to_string(),
                description: Some("Test data".to_string()),
                mime_type: Some("application/json".to_string()),
            },
            accepts: vec![PaymentRequirementsV2 {
                scheme: "exact".to_string(),
                network: "eip155:84532".to_string(),
                amount: "1000".to_string(),
                asset: "0x036CbD53842c5426634e7929541eC2318f3dCF7e".to_string(),
                pay_to: "0x209693Bc6afc0C5328bA36FaF03C514EF312287C".to_string(),
                max_timeout_seconds: 60,
                extra: None,
            }],
            extensions: None,
        };

        // Test encoding and decoding
        let json = serde_json::to_string(&payment_required).unwrap();
        use base64::{engine::general_purpose, Engine as _};
        let encoded = general_purpose::STANDARD.encode(json.as_bytes());
        let decoded = parse_payment_required_v2(&encoded).unwrap();

        assert_eq!(decoded.x402_version, 2);
        assert_eq!(decoded.accepts.len(), 1);
        assert_eq!(decoded.accepts[0].scheme, "exact");
        assert_eq!(decoded.accepts[0].network, "eip155:84532");
    }

    #[test]
    fn test_payment_info_enum() {
        // Test v1 info
        let headers = X402Headers {
            unit_type: Some(UnitType::Tokens),
            unit_price: Some(0.01),
            units_consumed: None,
            provider_info: None,
        };
        let info_v1 = PaymentInfo::V1(headers);
        assert!(info_v1.has_pricing_info());
        assert_eq!(info_v1.unit_type_display(), "tokens");

        // Test v2 info
        let payment_required = PaymentRequiredV2 {
            x402_version: 2,
            error: None,
            resource: ResourceInfoV2 {
                url: "https://test.com".to_string(),
                description: None,
                mime_type: None,
            },
            accepts: vec![PaymentRequirementsV2 {
                scheme: "exact".to_string(),
                network: "eip155:84532".to_string(),
                amount: "1000".to_string(),
                asset: "USDC".to_string(),
                pay_to: "0x123".to_string(),
                max_timeout_seconds: 60,
                extra: None,
            }],
            extensions: None,
        };
        let info_v2 = PaymentInfo::V2(payment_required);
        assert!(info_v2.has_pricing_info());
        assert_eq!(info_v2.unit_type_display(), "units");
    }
}
