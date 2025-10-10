#!/bin/bash
set -e

# Deploy pipe402 contracts to Base Sepolia

NETWORK=${1:-anvil}

echo "================================"
echo "Deploying pipe402 to $NETWORK"
echo "================================"
echo ""

# Check for private key
if [ -z "$PIPE402_PRIVATE_KEY" ]; then
    echo "Error: PIPE402_PRIVATE_KEY not set"
    echo "Export your private key: export PIPE402_PRIVATE_KEY=0x..."
    exit 1
fi

cd contracts

# First, build contracts to check for errors
echo "Building contracts..."
forge build PipeEscrow.sol PipeFactory.sol || {
    echo "Error: Contract compilation failed"
    exit 1
}
echo "✓ Contracts compiled successfully"
echo ""

# Deploy implementation contract
echo "1. Deploying PipeEscrow implementation..."
echo "   Network: $NETWORK"
echo "   Private key: ${PIPE402_PRIVATE_KEY:0:10}..."
echo ""

# Set RPC URL based on network
if [ "$NETWORK" = "base-sepolia" ]; then
    RPC_URL="https://sepolia.base.org"
elif [ "$NETWORK" = "base" ]; then
    RPC_URL="https://mainnet.base.org"
elif [ "$NETWORK" = "anvil" ]; then
    RPC_URL="http://localhost:8545"
else
    RPC_URL="$NETWORK"  # Assume it's already a URL
fi

DEPLOY_OUTPUT=$(forge create PipeEscrow \
    --rpc-url $RPC_URL \
    --private-key $PIPE402_PRIVATE_KEY \
    --gas-limit 2000000 \
    --gas-price 1000000000 \
    --broadcast \
    --json 2>&1)

DEPLOY_EXIT_CODE=$?
echo "Deploy command output:"
echo "$DEPLOY_OUTPUT"
echo ""

if [ $DEPLOY_EXIT_CODE -ne 0 ]; then
    echo "Error: Deployment failed with exit code $DEPLOY_EXIT_CODE"
    exit 1
fi

IMPLEMENTATION=$(echo "$DEPLOY_OUTPUT" | jq -r '.deployedTo' 2>/dev/null)
if [ -z "$IMPLEMENTATION" ] || [ "$IMPLEMENTATION" = "null" ]; then
    echo "Error: Failed to parse deployment address"
    echo "$DEPLOY_OUTPUT"
    exit 1
fi

echo "   ✓ Implementation deployed at: $IMPLEMENTATION"
echo ""

# Deploy factory
echo "2. Deploying PipeFactory..."
DEPLOY_OUTPUT=$(forge create PipeFactory \
    --rpc-url $RPC_URL \
    --private-key $PIPE402_PRIVATE_KEY \
    --constructor-args $IMPLEMENTATION \
    --gas-limit 2000000 \
    --gas-price 1000000000 \
    --broadcast \
    --json 2>&1)

if [ $? -ne 0 ]; then
    echo "Error deploying PipeFactory:"
    echo "$DEPLOY_OUTPUT"
    exit 1
fi

FACTORY=$(echo "$DEPLOY_OUTPUT" | jq -r '.deployedTo' 2>/dev/null)
if [ -z "$FACTORY" ] || [ "$FACTORY" = "null" ]; then
    echo "Error: Failed to parse factory address"
    echo "$DEPLOY_OUTPUT"
    exit 1
fi

echo "   ✓ Factory deployed at: $FACTORY"
echo ""

# Save deployment addresses
cat > ../deployment.json << EOF
{
  "network": "$NETWORK",
  "timestamp": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
  "contracts": {
    "PipeEscrow_implementation": "$IMPLEMENTATION",
    "PipeFactory": "$FACTORY"
  }
}
EOF

echo "================================"
echo "✓ Deployment complete!"
echo "================================"
echo ""
echo "Addresses saved to deployment.json"
echo ""
echo "Next steps:"
echo "  1. Verify on Basescan: forge verify-contract --chain $NETWORK ..."
echo "  2. Update pipe402 config: pipe402 config --set-factory $FACTORY"
echo "  3. Create your first pipe: pipe402 pipe <url> --deposit 0.50"

