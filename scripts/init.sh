#!/bin/bash
set -e

echo "================================"
echo "Initializing pipe402 Development Environment"
echo "================================"
echo ""

# Install Rust if needed
if ! command -v rustc &> /dev/null; then
    echo "Installing Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
else
    echo "✓ Rust installed: $(rustc --version)"
fi

# Install Foundry if needed
if ! command -v forge &> /dev/null; then
    echo "Installing Foundry..."
    curl -L https://foundry.paradigm.xyz | bash
    foundryup
else
    echo "✓ Foundry installed: $(forge --version | head -n1)"
fi

echo ""
echo "Installing dependencies..."

# Install Rust dependencies
cargo fetch

# Install Solidity dependencies
cd contracts
npm install || pnpm install || yarn install
cd ..

echo ""
echo "Building project..."

# Build Rust
cargo build --release

# Build Solidity
cd contracts
forge build PipeEscrow.sol PipeFactory.sol
cd ..

echo ""
echo "================================"
echo "✓ Initialization complete!"
echo "================================"
echo ""
echo "Next steps:"
echo "  1. Set up wallet: export PIPE402_PRIVATE_KEY=0x..."
echo "  2. Deploy contracts: ./scripts/deploy.sh"
echo "  3. Create a pipe: pipe402 pipe <url> --deposit 0.50"
echo ""
echo "Run ./examples/demo.sh for a quick demo"



