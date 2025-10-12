use anyhow::Result;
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
    pub fn from_str(s: &str) -> Self {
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
                x402.unit_type = Some(UnitType::from_str(unit_str));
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
        if self.provider_pricing && headers.units_consumed.is_some() {
            // Use provider-specified consumption
            let units = headers.units_consumed.unwrap();
            self.unit.consume(units)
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
        
        format!(
            "{} ({})",
            self.unit.format_consumption(),
            pricing_source
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unit_type_parsing() {
        assert_eq!(UnitType::from_str("bytes"), UnitType::Bytes);
        assert_eq!(UnitType::from_str("TOKENS"), UnitType::Tokens);
        assert_eq!(UnitType::from_str("custom-unit"), UnitType::Custom("custom-unit".to_string()));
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
}
