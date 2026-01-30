#!/bin/bash

# pipe402 Environment Configuration
# Source this file to set all required environment variables

echo "🔧 Setting up pipe402 environment..."

# Network Configuration
export PIPE402_NETWORK="base-sepolia"
export PIPE402_RPC_URL="https://sepolia.base.org"

# Contract Addresses (UPDATED with fixed factory)
export PIPE402_FACTORY="0x283FA239782a16226d604591d0aCe201490D9907"  # Fixed factory with proper consumer/provider setup

# Wallet Configuration
# Consumer wallet (the one paying for services)
export PIPE402_PRIVATE_KEY="0x960a1cd4ce2d325eb205d02ed3a310015cc2d..."  # Replace with your consumer private key

# Provider wallet (the one receiving payments) 
export PIPE402_PROVIDER_PRIVATE_KEY="0x960a1cd4ce2d325eb205d02ed3a310015cc2d..."  # Replace with your provider private key

echo "✅ Environment configured:"
echo "   Network: $PIPE402_NETWORK"
echo "   Factory: $PIPE402_FACTORY"
echo "   Consumer: $(cast wallet address --private-key $PIPE402_PRIVATE_KEY 2>/dev/null || echo 'PRIVATE_KEY_NOT_SET')"
echo "   Provider: $(cast wallet address --private-key $PIPE402_PROVIDER_PRIVATE_KEY 2>/dev/null || echo 'PROVIDER_PRIVATE_KEY_NOT_SET')"
echo ""
echo "🚀 Ready to use pipe402!"
echo "   Consumer: ./target/debug/pipe402 pipe \"localhost:8402/data\" --deposit 0.00005 --verbose"
echo "   Provider: ./target/debug/pipe402 daemon --port 8402 --rate 0.01 --verbose"