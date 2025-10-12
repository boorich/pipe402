#!/usr/bin/env python3
"""
Example x402 Provider - Demonstrates different consumption unit types

This simple HTTP server shows how providers can use x402 headers to define
custom pricing models beyond just bytes.
"""

import json
import time
from http.server import HTTPServer, BaseHTTPRequestHandler
from urllib.parse import urlparse, parse_qs

class X402Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        path = urlparse(self.path).path
        query = parse_qs(urlparse(self.path).query)
        
        if path == '/tokens':
            self.serve_tokens(query)
        elif path == '/seconds':
            self.serve_seconds(query)
        elif path == '/requests':
            self.serve_requests(query)
        elif path == '/frames':
            self.serve_frames(query)
        else:
            self.serve_help()
    
    def serve_tokens(self, query):
        """AI/LLM token-based pricing"""
        prompt = query.get('prompt', ['Hello, world!'])[0]
        
        # Simulate token counting (rough estimate: 1 token ≈ 4 chars)
        tokens = max(1, len(prompt) // 4)
        
        # Generate response (simulate AI response)
        response = f"AI Response to '{prompt}': This is a simulated AI response with token-based pricing."
        response_tokens = len(response) // 4
        total_tokens = tokens + response_tokens
        
        # x402 headers for token-based pricing
        self.send_response(200)
        self.send_header('Content-Type', 'application/json')
        self.send_header('x402-unit-type', 'tokens')
        self.send_header('x402-unit-price', '0.01')  # $0.01 per token
        self.send_header('x402-units-consumed', str(total_tokens))
        self.send_header('x402-provider-info', 'AI Token Provider - $0.01 per token')
        self.end_headers()
        
        result = {
            'prompt': prompt,
            'response': response,
            'tokens_consumed': total_tokens,
            'cost': total_tokens * 0.01
        }
        
        self.wfile.write(json.dumps(result, indent=2).encode())
    
    def serve_seconds(self, query):
        """Time-based pricing (audio/video streaming)"""
        duration = int(query.get('duration', ['5'])[0])
        
        # x402 headers for time-based pricing
        self.send_response(200)
        self.send_header('Content-Type', 'text/plain')
        self.send_header('x402-unit-type', 'seconds')
        self.send_header('x402-unit-price', '0.001')  # $0.001 per second
        self.send_header('x402-units-consumed', str(duration))
        self.send_header('x402-provider-info', 'Audio Stream - $0.001 per second')
        self.end_headers()
        
        # Simulate streaming by sending data over time
        for i in range(duration):
            self.wfile.write(f"🎵 Audio data second {i+1}/{duration}\n".encode())
            self.wfile.flush()
            time.sleep(1)
    
    def serve_requests(self, query):
        """Request-based pricing (API calls)"""
        # x402 headers for request-based pricing
        self.send_response(200)
        self.send_header('Content-Type', 'application/json')
        self.send_header('x402-unit-type', 'requests')
        self.send_header('x402-unit-price', '0.05')  # $0.05 per request
        self.send_header('x402-units-consumed', '1')
        self.send_header('x402-provider-info', 'API Service - $0.05 per request')
        self.end_headers()
        
        result = {
            'message': 'API request processed successfully',
            'timestamp': time.time(),
            'cost': 0.05,
            'pricing_model': 'per-request'
        }
        
        self.wfile.write(json.dumps(result, indent=2).encode())
    
    def serve_frames(self, query):
        """Frame-based pricing (video streaming)"""
        frames = int(query.get('frames', ['10'])[0])
        
        # x402 headers for frame-based pricing
        self.send_response(200)
        self.send_header('Content-Type', 'text/plain')
        self.send_header('x402-unit-type', 'frames')
        self.send_header('x402-unit-price', '0.001')  # $0.001 per frame
        self.send_header('x402-units-consumed', str(frames))
        self.send_header('x402-provider-info', 'Video Stream - $0.001 per frame')
        self.end_headers()
        
        # Simulate video frames
        for i in range(frames):
            self.wfile.write(f"🎬 Frame {i+1}/{frames}: [video data here]\n".encode())
            self.wfile.flush()
            time.sleep(0.1)  # 10 FPS
    
    def serve_help(self):
        """Show available endpoints"""
        self.send_response(200)
        self.send_header('Content-Type', 'text/html')
        self.end_headers()
        
        help_html = """
        <html>
        <head><title>x402 Provider Examples</title></head>
        <body>
        <h1>🚀 x402 Provider Examples</h1>
        <p>This server demonstrates different consumption unit types:</p>
        
        <h2>Available Endpoints:</h2>
        <ul>
            <li><a href="/tokens?prompt=Hello">/tokens</a> - AI tokens ($0.01/token)</li>
            <li><a href="/seconds?duration=3">/seconds</a> - Time-based ($0.001/second)</li>
            <li><a href="/requests">/requests</a> - API calls ($0.05/request)</li>
            <li><a href="/frames?frames=5">/frames</a> - Video frames ($0.001/frame)</li>
        </ul>
        
        <h2>Usage with pipe402:</h2>
        <pre>
        # Token-based AI
        pipe402 stream localhost:8402/tokens?prompt=Hello
        
        # Time-based audio
        pipe402 stream localhost:8402/seconds?duration=5
        
        # Request-based API
        pipe402 stream localhost:8402/requests
        
        # Frame-based video
        pipe402 stream localhost:8402/frames?frames=10
        </pre>
        
        <p>Each endpoint returns x402 headers defining the pricing model!</p>
        </body>
        </html>
        """
        
        self.wfile.write(help_html.encode())

def run_server(port=8402):
    server = HTTPServer(('localhost', port), X402Handler)
    print(f"🚀 x402 Provider running on http://localhost:{port}")
    print(f"📖 Visit http://localhost:{port} for examples")
    print(f"🛑 Press Ctrl+C to stop")
    
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\n👋 Server stopped")
        server.shutdown()

if __name__ == '__main__':
    run_server()
