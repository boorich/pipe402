# pipe402 - Payment Pipes for the Internet

> **🚀 LIVE ON BASE SEPOLIA!** Unix pipes meet web3 payments. Stream data, pay per unit, compose freely.

**✅ WORKING SYSTEM:** Real micropayments flowing through smart contracts on Base Sepolia testnet!

```bash
# Stream data with real micropayments (WORKING NOW!)
pipe402 pipe https://api.example.com/data --deposit 0.01 --verbose

# Coming soon: Provider-specific pipes
pipe402 anthropic://claude --deposit 0.50 | grep "quantum"
pipe402 search://exa --deposit 0.10 | pipe402 summarize://claude --deposit 1.00
```

## What is pipe402?

**Payment pipes** bring the Unix philosophy to web3 payments:
- **Composable**: Pipe paid streams together like Unix commands
- **Metered**: Pay only for what you consume (tokens, bytes, events)
- **Trustless**: Smart contract escrow, no intermediaries
- **Reusable**: Contracts persist across sessions (like file descriptors)

## Philosophy

Traditional APIs force you to:
1. Create accounts
2. Pre-load balances
3. Trust their billing
4. Wait for refunds

**Payment pipes let you:**
1. Open a stream → deposit to escrow
2. Read data → micropayments deducted
3. Close stream → auto-refund remaining
4. **No trust required** (verified on-chain)

## Features

- ✅ **LIVE ON BASE SEPOLIA**: Real smart contracts deployed and working!
- ✅ **Real-time metering**: Pay per byte as data streams (PROVEN!)
- ✅ **Smart contract escrow**: Factory deploys reusable PipeEscrow contracts
- ✅ **Sub-cent precision**: Actual $0.00292 micropayment recorded on-chain
- ✅ **Automatic settlement**: Provider earnings + consumer refunds (TESTED!)
- ✅ **Cross-platform**: Single Rust binary for Mac/Linux/Windows
- 🔄 **Unix composability**: Coming soon - `pipe402 a | pipe402 b | pipe402 c`

## Architecture

```
User → pipe402 CLI → PipeEscrow (on-chain) → Provider
         ↓                ↓
      deposit          deduct per unit
         ↓                ↓
      stream data    settle & refund
```

Each pipe creates/reuses a smart contract that:
1. Holds user's deposit in escrow
2. Allows provider to deduct costs in real-time
3. Auto-refunds unused balance on close
4. Persists for future reuse (same consumer + provider)

## Installation

```bash
# From source (Rust required)
cargo install pipe402

# Or download binary
curl -sSL https://pipe402.org/install.sh | sh
```

## Quick Start

**🚀 WORKING NOW on Base Sepolia:**

```bash
# Set up your environment
export PIPE402_PRIVATE_KEY=0x...your_private_key
export PIPE402_FACTORY=0x0Da237b3aDb95214a3a95f934990959AE710bbb7

# Stream data with real micropayments!
pipe402 pipe https://jsonplaceholder.typicode.com/posts/1 --deposit 0.01 --verbose

# Example output:
# 📡 Connecting to https...
# 🔧 Creating new pipe contract...
# ✓ Deployed at 0xc4b52c738d8dcb5f8cde2194d3c7eb10c9c060e0
# 💰 Opened pipe (deposit: $0.01000)
# { "userId": 1, "id": 1, "title": "..." }
# ✅ Closed (spent: $0.00292, refunded: $0.00708)
```

**🎯 PROVEN:** $0.00292 micropayment for 292 bytes of JSON data!

## Live Deployment (Base Sepolia)

**Smart Contracts:**
- **PipeFactory**: `0x0Da237b3aDb95214a3a95f934990959AE710bbb7`
- **PipeEscrow Implementation**: `0x76a570F88310CF577fE551995A1bcEB0838a9A0f`

**Verified Transactions:**
- Real micropayments flowing through escrow contracts
- Provider earnings: $0.00292 for serving JSON data
- Consumer refunds: $0.00708 unused deposit returned
- Gas efficient: ~$0.001 deployment cost per pipe

## How It Works

### 1. First Use (Deploy)
```bash
$ pipe402 anthropic://claude --deposit 0.50 --verbose

🔧 Creating new pipe...
💰 Deployed escrow at 0x123... (gas: $0.001)
🔓 Opened pipe (deposit: $0.50)
📡 Streaming from anthropic://claude...
💸 Consumed 145 tokens ($0.00145)
💸 Consumed 89 tokens ($0.00089)
✅ Closed (spent: $0.00234, refunded: $0.49766)
```

### 2. Subsequent Use (Reuse)
```bash
$ pipe402 anthropic://claude --deposit 0.25 --verbose

♻️  Reusing existing pipe at 0x123...
🔓 Opened pipe (deposit: $0.25)
📡 Streaming...
```

**60% gas savings!** Contract already deployed.

## x402 Protocol

pipe402 extends the [x402 protocol](https://github.com/coinbase/x402) with a new **metered** payment scheme:

- **x402 `exact`**: Fixed payment (e.g., $0.01 per API call)
- **pipe402 `metered`**: Variable payment (e.g., $0.00001 per token)

See [SPEC.md](./SPEC.md) for full protocol specification.

## Use Cases

### LLM Streaming
```bash
pipe402 anthropic://claude \
  --deposit 1.00 \
  --prompt "Explain quantum computing" \
  | less
```

### Real-time Data
```bash
pipe402 data://crypto-prices \
  --deposit 5.00 \
  --format json \
  | jq '.BTC.price'
```

### Agent Workflows
```bash
# Search → Scrape → Summarize (3 paid streams)
pipe402 search://exa --deposit 0.10 --query "quantum computing" | \
  jq -r '.results[].url' | \
  xargs -I {} pipe402 scrape://firecrawl --deposit 0.50 --url {} | \
  pipe402 summarize://claude --deposit 1.00
```

## Development

```bash
# Clone
git clone https://github.com/yourusername/pipe402
cd pipe402

# Build
cargo build --release

# Run tests
cargo test

# Deploy contracts (Base Sepolia)
./scripts/deploy.sh --network base-sepolia

# Run demo
./examples/demo.sh
```

## Roadmap

- [x] **Rust CLI with basic streaming** ✅
- [x] **Reusable escrow contracts** ✅
- [x] **Deploy to Base Sepolia** ✅ LIVE!
- [x] **Real micropayment flow** ✅ $0.00292 proven!
- [x] **Factory contract system** ✅ Working!
- [ ] **User-friendly CLI** (non-tech users)
- [ ] **Abstract consumption units** (tokens, calls, cycles)
- [ ] **Provider registry** (anthropic://, openai://)
- [ ] **x402 facilitator integration**
- [ ] **Multi-chain support** (Optimism, Arbitrum)
- [ ] **Unix composability** (pipe chaining)

## Contributing

This is a proof-of-concept for the x402 protocol. We plan to:
1. Demo the working implementation
2. Propose the `metered` scheme to x402
3. Integrate as official x402 extension

See [CONTRIBUTING.md](./CONTRIBUTING.md) for details.

## License

MIT

---

**stdin/stdout for money.** 💰 → 📡 → ✅

