# Quick Start Guide

Get started with pipe402 in 5 minutes.

## Installation

### Option 1: From Source

```bash
# Clone repository
git clone https://github.com/yourusername/pipe402
cd pipe402

# Build Rust CLI
cargo build --release

# Binary at: ./target/release/pipe402
# Optionally add to PATH:
sudo cp ./target/release/pipe402 /usr/local/bin/
```

### Option 2: Using Cargo

```bash
cargo install pipe402
```

## Setup

### 1. Set Up Wallet

```bash
# Generate new wallet or use existing
export PIPE402_PRIVATE_KEY="0x..."
```

### 2. Deploy Contracts (One-time)

```bash
# Deploy to Base Sepolia (testnet)
./scripts/deploy.sh base-sepolia

# This creates deployment.json with contract addresses
```

### 3. Get Testnet Funds

```bash
# Get Base Sepolia ETH from faucet
# https://www.alchemy.com/faucets/base-sepolia

# Wrap to get testnet USDC if needed
```

## Usage

### Create Your First Pipe

```bash
# Simple pipe (mock provider for now)
pipe402 pipe http://example.com/stream \
  --deposit 0.50 \
  --verbose

# Output:
# 🔧 Creating new pipe contract...
# ✓ Deployed at 0x123...
# 💰 Opened pipe (deposit: $0.50000)
# 📡 Streaming...
# 💸 Consumed 1000 units ($0.01000 spent, $0.49000 remaining)
# ✅ Closed (spent: $0.02340, refunded: $0.47660)
```

### Reuse a Pipe

```bash
# Same provider - reuses existing contract
pipe402 pipe http://example.com/stream \
  --deposit 0.25 \
  --verbose

# Output:
# ♻️  Reusing existing pipe (uses: 2)
# 💰 Opened pipe (deposit: $0.25000)
# ...
```

**60% gas savings!**

### List Your Pipes

```bash
pipe402 list

# Output:
# Your payment pipes:
#
#   • http
#     Address: 0x123...
#     Uses: 2
#     Created: 2025-01-15T10:30:00Z
```

### Compose Pipes

```bash
# Chain multiple paid streams (when providers support it)
pipe402 pipe search://exa --deposit 0.10 | \
  jq -r '.results[]' | \
  xargs -I {} pipe402 pipe scrape://firecrawl --deposit 0.50 --url {}
```

## Configuration

### View Config

```bash
pipe402 config --show
```

### Environment Variables

```bash
export PIPE402_NETWORK=base-sepolia
export PIPE402_RPC_URL=https://sepolia.base.org
export PIPE402_PRIVATE_KEY=0x...
export PIPE402_FACTORY=0x...  # From deployment.json
```

## Development

### Run Tests

```bash
# Rust tests
cargo test

# Solidity tests
cd contracts
forge test -vv

# Specific test
forge test --match-test testDeduct -vvv
```

### Local Development

```bash
# Start local Anvil chain
anvil

# Deploy to local
./scripts/deploy.sh http://127.0.0.1:8545

# Test against local chain
pipe402 pipe test://local --deposit 1.0
```

## Troubleshooting

### "Factory not configured"

```bash
# Deploy contracts first
./scripts/deploy.sh base-sepolia

# Or set manually
export PIPE402_FACTORY=0x...
```

### "Insufficient funds"

```bash
# Check your wallet balance
cast balance $YOUR_ADDRESS --rpc-url base-sepolia

# Get testnet funds
# Visit: https://www.alchemy.com/faucets/base-sepolia
```

### "Pipe already exists"

```bash
# This is expected! Pipes are reused
# Same (consumer, provider) pair = same contract
```

## Next Steps

- Read [SPEC.md](./SPEC.md) for protocol details
- See [examples/](./examples/) for more usage patterns
- Check [CONTRIBUTING.md](./CONTRIBUTING.md) to contribute

## Support

- Issues: https://github.com/yourusername/pipe402/issues
- x402 Protocol: https://github.com/coinbase/x402

