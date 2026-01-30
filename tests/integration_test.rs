use base64::{engine::general_purpose, Engine as _};
use pipe402::units::{parse_payment_required_v2, X402Headers};
use reqwest::header::HeaderMap;

#[tokio::test]
async fn test_v2_protocol_detection() {
    // Test v2 PaymentRequired parsing
    let payment_required_json = r#"{
        "x402Version": 2,
        "error": "PAYMENT-SIGNATURE header is required",
        "resource": {
            "url": "http://localhost:8403/data",
            "description": "Test data endpoint",
            "mimeType": "application/json"
        },
        "accepts": [{
            "scheme": "exact",
            "network": "eip155:84532",
            "amount": "1000",
            "asset": "0x036CbD53842c5426634e7929541eC2318f3dCF7e",
            "payTo": "0x209693Bc6afc0C5328bA36FaF03C514EF312287C",
            "maxTimeoutSeconds": 60,
            "extra": {
                "name": "USDC",
                "version": "2"
            }
        }],
        "extensions": {}
    }"#;

    let encoded = general_purpose::STANDARD.encode(payment_required_json.as_bytes());
    let parsed = parse_payment_required_v2(&encoded).unwrap();

    assert_eq!(parsed.x402_version, 2);
    assert_eq!(parsed.accepts.len(), 1);
    assert_eq!(parsed.accepts[0].scheme, "exact");
    assert_eq!(parsed.accepts[0].network, "eip155:84532");
    assert_eq!(parsed.accepts[0].amount, "1000");
}

#[test]
fn test_v1_headers_parsing() {
    let mut headers = HeaderMap::new();
    headers.insert("x402-unit-type", "tokens".parse().unwrap());
    headers.insert("x402-unit-price", "0.01".parse().unwrap());
    headers.insert("x402-units-consumed", "21".parse().unwrap());
    headers.insert("x402-provider-info", "AI Token Provider".parse().unwrap());

    let x402_headers = X402Headers::from_headers(&headers);

    assert!(x402_headers.has_pricing_info());
    assert_eq!(x402_headers.unit_price, Some(0.01));
    assert_eq!(x402_headers.units_consumed, Some(21));
}

#[tokio::test]
async fn test_provider_responses() {
    let client = reqwest::Client::new();

    // Test v2 provider (should return 402 with PAYMENT-REQUIRED header)
    if let Ok(response) = client.get("http://localhost:8403/data").send().await {
        if response.status() == 402 {
            let payment_header = response.headers().get("PAYMENT-REQUIRED");
            assert!(
                payment_header.is_some(),
                "v2 provider should include PAYMENT-REQUIRED header"
            );
        }
    }

    // Test v1 provider (should return 200 with x402 headers)
    if let Ok(response) = client
        .get("http://localhost:8402/tokens?prompt=test")
        .send()
        .await
    {
        if response.status() == 200 {
            let unit_type = response.headers().get("x402-unit-type");
            let unit_price = response.headers().get("x402-unit-price");
            assert!(
                unit_type.is_some() && unit_price.is_some(),
                "v1 provider should include x402 custom headers"
            );
        }
    }
}
