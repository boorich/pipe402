#!/bin/bash
set -e

# Deploy pipe402 contracts to Base Sepolia

NETWORK=${1:-base-sepolia}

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

# Deploy implementation contract
echo "1. Deploying PipeEscrow implementation..."
IMPLEMENTATION=$(forge create PipeEscrow \
    --rpc-url $NETWORK \
    --private-key $PIPE402_PRIVATE_KEY \
    --json | jq -r '.deployedTo')

echo "   ✓ Implementation deployed at: $IMPLEMENTATION"
echo ""

# Deploy factory
echo "2. Deploying PipeFactory..."
FACTORY=$(forge create PipeFactory \
    --rpc-url $NETWORK \
    --private-key $PIPE402_PRIVATE_KEY \
    --constructor-args $IMPLEMENTATION \
    --json | jq -r '.deployedTo')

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

