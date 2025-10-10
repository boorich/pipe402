#!/bin/bash
set -e

echo "================================"
echo "pipe402 - Payment Pipes Demo"
echo "================================"
echo ""

# Colors
GREEN='\033[0;32m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Build if needed
if [ ! -f "./target/release/pipe402" ]; then
    echo "Building pipe402..."
    cargo build --release
    echo ""
fi

PIPE402="./target/release/pipe402"

echo "${BLUE}Example 1: Basic pipe usage${NC}"
echo "Command: pipe402 pipe http://example.com/stream --deposit 0.50 --verbose"
echo ""
# $PIPE402 pipe http://example.com/stream --deposit 0.50 --verbose
echo "(Simulated - would stream data and show costs)"
echo ""

echo "${BLUE}Example 2: List pipes${NC}"
echo "Command: pipe402 list"
echo ""
$PIPE402 list || true
echo ""

echo "${BLUE}Example 3: Show config${NC}"
echo "Command: pipe402 config --show"
echo ""
$PIPE402 config --show
echo ""

echo "${GREEN}✓ Demo complete!${NC}"
echo ""
echo "Next steps:"
echo "  1. Deploy contracts: ./scripts/deploy.sh"
echo "  2. Configure wallet: export PIPE402_PRIVATE_KEY=..."
echo "  3. Create a real pipe: pipe402 pipe <url> --deposit <amount>"

