use pipe402::units::parse_payment_required_v2;

fn main() {
    let header = "eyJ4NDAyVmVyc2lvbiI6IDIsICJlcnJvciI6ICJQQVlNRU5ULVNJR05BVFVSRSBoZWFkZXIgaXMgcmVxdWlyZWQiLCAicmVzb3VyY2UiOiB7InVybCI6ICJodHRwOi8vbG9jYWxob3N0Ojg0MDMvZGF0YSIsICJkZXNjcmlwdGlvbiI6ICJUZXN0IGRhdGEgZW5kcG9pbnQiLCAibWltZVR5cGUiOiAiYXBwbGljYXRpb24vanNvbiJ9LCAiYWNjZXB0cyI6IFt7InNjaGVtZSI6ICJleGFjdCIsICJuZXR3b3JrIjogImVpcDE1NTo4NDUzMiIsICJhbW91bnQiOiAiMTAwMCIsICJhc3NldCI6ICIweDAzNkNiRDUzODQyYzU0MjY2MzRlNzkyOTU0MWVDMjMxOGYzZENGN2UiLCAicGF5VG8iOiAiMHgyMDk2OTNCYzZhZmMwQzUzMjhiQTM2RmFGMDNDNTE0RUYzMTIyODdDIiwgIm1heFRpbWVvdXRTZWNvbmRzIjogNjAsICJleHRyYSI6IHsibmFtZSI6ICJVU0RDIiwgInZlcnNpb24iOiAiMiJ9fV0sICJleHRlbnNpb25zIjoge319";
    
    match parse_payment_required_v2(header) {
        Ok(payment_required) => {
            println!("✅ Parsing successful!");
            println!("Version: {}", payment_required.x402_version);
            println!("Error: {:?}", payment_required.error);
            println!("Accepts: {} requirements", payment_required.accepts.len());
        }
        Err(e) => {
            println!("❌ Parsing failed: {}", e);
        }
    }
}
