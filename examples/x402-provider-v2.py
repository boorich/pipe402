#!/usr/bin/env python3
"""
Example x402 v2 Provider - Official x402 Protocol Implementation

This HTTP server demonstrates the official x402 v2 protocol with:
- PAYMENT-REQUIRED header (base64 encoded PaymentRequired JSON)
- PAYMENT-SIGNATURE header handling (base64 encoded PaymentPayload JSON)
- CAIP-2 network format (eip155:84532)
- Proper ResourceInfo separation
"""

import base64
import json
import time
from http.server import HTTPServer, BaseHTTPRequestHandler
from urllib.parse import urlparse, parse_qs

class X402V2Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        path = urlparse(self.path).path
        query = parse_qs(urlparse(self.path).query)
        
        # Check for payment signature first
        payment_sig = self.headers.get('PAYMENT-SIGNATURE')
        
        if path == '/data':
            self.serve_data(query, payment_sig)
        elif path == '/tokens':
            self.serve_tokens(query, payment_sig)
        elif path == '/stream':
            self.serve_stream(query, payment_sig)
        else:
            self.serve_help()
    
    def serve_data(self, query, payment_sig):
        """Basic data endpoint with v2 payment required"""
        if not payment_sig:
            self.send_payment_required(
                url=f"http://localhost:8403{self.path}",
                description="Test data endpoint",
                amount="1000",  # 1000 units (could be wei, smallest unit, etc.)
                asset="0x036CbD53842c5426634e7929541eC2318f3dCF7e",  # USDC on Base Sepolia
                pay_to="0x209693Bc6afc0C5328bA36FaF03C514EF312287C"
            )
            return
        
        # Validate payment (in real implementation, verify signature)
        if not self.validate_payment(payment_sig):
            self.send_payment_required(
                url=f"http://localhost:8403{self.path}",
                description="Test data endpoint", 
                amount="1000",
                asset="0x036CbD53842c5426634e7929541eC2318f3dCF7e",
                pay_to="0x209693Bc6afc0C5328bA36FaF03C514EF312287C",
                error="Invalid payment signature"
            )
            return
        
        # Payment validated, serve content
        self.send_response(200)
        self.send_header('Content-Type', 'application/json')
        # Optional: Include settlement response
        settlement_response = {
            "success": True,
            "payer": "0x857b06519E91e3A54538791bDbb0E22373e36b66",
            "transaction": "0x" + "1234567890abcdef" * 4,  # Mock transaction hash
            "network": "eip155:84532"
        }
        settlement_b64 = base64.b64encode(json.dumps(settlement_response).encode()).decode()
        self.send_header('PAYMENT-RESPONSE', settlement_b64)
        self.end_headers()
        
        result = {
            "message": "Here's your paid data!",
            "timestamp": time.time(),
            "payment_protocol": "x402 v2",
            "network": "eip155:84532"
        }
        
        self.wfile.write(json.dumps(result, indent=2).encode())
    
    def serve_tokens(self, query, payment_sig):
        """AI token endpoint with dynamic pricing"""
        prompt = query.get('prompt', ['Hello, world!'])[0]
        estimated_tokens = max(10, len(prompt) // 4 + 50)  # Estimate response tokens
        
        if not payment_sig:
            # Dynamic pricing based on estimated tokens
            amount = str(estimated_tokens * 100)  # 100 units per token
            self.send_payment_required(
                url=f"http://localhost:8403{self.path}",
                description=f"AI response for: {prompt[:50]}...",
                amount=amount,
                asset="0x036CbD53842c5426634e7929541eC2318f3dCF7e",
                pay_to="0x209693Bc6afc0C5328bA36FaF03C514EF312287C"
            )
            return
        
        if not self.validate_payment(payment_sig):
            self.send_payment_required(
                url=f"http://localhost:8403{self.path}",
                description=f"AI response for: {prompt[:50]}...",
                amount=str(estimated_tokens * 100),
                asset="0x036CbD53842c5426634e7929541eC2318f3dCF7e",
                pay_to="0x209693Bc6afc0C5328bA36FaF03C514EF312287C",
                error="Payment verification failed"
            )
            return
        
        # Generate AI response
        response = f"AI Response to '{prompt}': This is a simulated AI response using x402 v2 protocol with CAIP-2 networks and proper payment signatures."
        actual_tokens = len(response) // 4
        
        self.send_response(200)
        self.send_header('Content-Type', 'application/json')
        self.end_headers()
        
        result = {
            "prompt": prompt,
            "response": response,
            "tokens_used": actual_tokens,
            "estimated_tokens": estimated_tokens,
            "protocol": "x402 v2",
            "network": "eip155:84532"
        }
        
        self.wfile.write(json.dumps(result, indent=2).encode())
    
    def serve_stream(self, query, payment_sig):
        """Streaming endpoint with time-based pricing"""
        duration = int(query.get('duration', ['5'])[0])
        
        if not payment_sig:
            # Price per second
            amount = str(duration * 500)  # 500 units per second
            self.send_payment_required(
                url=f"http://localhost:8403{self.path}",
                description=f"Stream data for {duration} seconds",
                amount=amount,
                asset="0x036CbD53842c5426634e7929541eC2318f3dCF7e",
                pay_to="0x209693Bc6afc0C5328bA36FaF03C514EF312287C"
            )
            return
        
        if not self.validate_payment(payment_sig):
            self.send_payment_required(
                url=f"http://localhost:8403{self.path}",
                description=f"Stream data for {duration} seconds",
                amount=str(duration * 500),
                asset="0x036CbD53842c5426634e7929541eC2318f3dCF7e",
                pay_to="0x209693Bc6afc0C5328bA36FaF03C514EF312287C",
                error="Invalid payment authorization"
            )
            return
        
        # Stream data
        self.send_response(200)
        self.send_header('Content-Type', 'text/plain')
        self.end_headers()
        
        for i in range(duration):
            data = f"📡 Streaming data chunk {i+1}/{duration} - x402 v2 protocol\n"
            self.wfile.write(data.encode())
            self.wfile.flush()
            time.sleep(1)
    
    def send_payment_required(self, url, description, amount, asset, pay_to, error=None):
        """Send x402 v2 payment required response"""
        payment_required = {
            "x402Version": 2,
            "error": error or "PAYMENT-SIGNATURE header is required",
            "resource": {
                "url": url,
                "description": description,
                "mimeType": "application/json"
            },
            "accepts": [{
                "scheme": "exact",
                "network": "eip155:84532",  # Base Sepolia (CAIP-2 format)
                "amount": amount,
                "asset": asset,
                "payTo": pay_to,
                "maxTimeoutSeconds": 60,
                "extra": {
                    "name": "USDC",
                    "version": "2"
                }
            }],
            "extensions": {}
        }
        
        # Encode as base64
        encoded = base64.b64encode(json.dumps(payment_required).encode()).decode()
        
        self.send_response(402)
        self.send_header('Content-Type', 'application/json')
        self.send_header('PAYMENT-REQUIRED', encoded)
        self.end_headers()
        
        error_response = {
            "error": "Payment required",
            "protocol": "x402 v2",
            "network": "eip155:84532"
        }
        
        self.wfile.write(json.dumps(error_response, indent=2).encode())
    
    def validate_payment(self, payment_sig):
        """Validate payment signature (mock implementation)"""
        if not payment_sig:
            return False
        
        try:
            # Decode and parse payment payload
            decoded = base64.b64decode(payment_sig).decode()
            payload = json.loads(decoded)
            
            # Basic validation
            if payload.get('x402Version') != 2:
                return False
            
            # In a real implementation, you would:
            # 1. Verify the EIP-712 signature
            # 2. Check the authorization parameters
            # 3. Validate against blockchain state
            # 4. Ensure payment amount matches requirements
            
            # For demo purposes, just check if it has required fields
            required_fields = ['accepted', 'payload']
            return all(field in payload for field in required_fields)
            
        except Exception as e:
            print(f"Payment validation error: {e}")
            return False
    
    def serve_help(self):
        """Show available endpoints and x402 v2 info"""
        self.send_response(200)
        self.send_header('Content-Type', 'text/html')
        self.end_headers()
        
        help_html = """
        <html>
        <head><title>x402 v2 Provider</title></head>
        <body>
        <h1>🚀 x402 v2 Protocol Provider</h1>
        <p>This server demonstrates the official x402 v2 protocol with CAIP-2 networks.</p>
        
        <h2>Protocol Features:</h2>
        <ul>
            <li>✅ PAYMENT-REQUIRED header (base64 encoded)</li>
            <li>✅ PAYMENT-SIGNATURE header handling</li>
            <li>✅ CAIP-2 network format (eip155:84532)</li>
            <li>✅ ResourceInfo separation</li>
            <li>✅ Extensions support</li>
            <li>✅ Settlement response</li>
        </ul>
        
        <h2>Available Endpoints:</h2>
        <ul>
            <li><a href="/data">/data</a> - Basic data (1000 units)</li>
            <li><a href="/tokens?prompt=Hello">/tokens</a> - AI tokens (dynamic pricing)</li>
            <li><a href="/stream?duration=3">/stream</a> - Streaming (500 units/second)</li>
        </ul>
        
        <h2>Usage with pipe402:</h2>
        <pre>
        # Basic data endpoint
        pipe402 stream localhost:8403/data --deposit 0.01
        
        # AI tokens with prompt
        pipe402 stream localhost:8403/tokens?prompt=Hello --deposit 0.05
        
        # Streaming data
        pipe402 stream localhost:8403/stream?duration=5 --deposit 0.01
        </pre>
        
        <h2>Network Information:</h2>
        <ul>
            <li><strong>Network:</strong> eip155:84532 (Base Sepolia)</li>
            <li><strong>Asset:</strong> 0x036CbD53842c5426634e7929541eC2318f3dCF7e (USDC)</li>
            <li><strong>Protocol:</strong> x402 v2</li>
        </ul>
        
        <p><em>Note: This is a demo server with mock payment validation.</em></p>
        </body>
        </html>
        """
        
        self.wfile.write(help_html.encode())

def run_server(port=8403):
    server = HTTPServer(('localhost', port), X402V2Handler)
    print(f"🚀 x402 v2 Provider running on http://localhost:{port}")
    print(f"📖 Visit http://localhost:{port} for documentation")
    print(f"🔗 Protocol: x402 v2 with CAIP-2 networks")
    print(f"🌐 Network: eip155:84532 (Base Sepolia)")
    print(f"🛑 Press Ctrl+C to stop")
    
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\n👋 Server stopped")
        server.shutdown()

if __name__ == '__main__':
    run_server()