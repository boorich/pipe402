# pipe402 - Payment Pipes for the Internet

> Unix pipes meet web3 payments. Stream data, pay per unit, compose freely.

```bash
# Open a payment pipe, pay per token
pipe402 anthropic://claude --deposit 0.50 | grep "quantum"

# Compose multiple paid streams
pipe402 search://exa --deposit 0.10 | \
  pipe402 scrape://firecrawl --deposit 0.50 | \
  pipe402 summarize://claude --deposit 1.00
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

- ✅ **Real-time metering**: Pay per unit as data flows
- ✅ **Smart contract escrow**: Deployed per pipe, reusable
- ✅ **Sub-cent precision**: Stream $0.00001 payments
- ✅ **Unix composability**: `pipe402 a | pipe402 b | pipe402 c`
- ✅ **Automatic refunds**: Unused deposit returned on-chain
- ✅ **Cross-platform**: Single Rust binary for Mac/Linux/Windows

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

```bash
# Deploy a new pipe (first time with provider)
pipe402 anthropic://claude --deposit 0.50

# Subsequent uses reuse the same contract
pipe402 anthropic://claude --deposit 0.25

# Compose multiple pipes
pipe402 llm://gpt4 --deposit 1.00 | \
  pipe402 analysis://sentiment --deposit 0.10
```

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

- [x] Rust CLI with basic streaming
- [x] Reusable escrow contracts
- [ ] Deploy to Base Sepolia
- [ ] x402 facilitator integration
- [ ] Contribute `metered` scheme to x402 spec
- [ ] Multi-chain support (Optimism, Arbitrum)
- [ ] Pipe pools (connection pooling for contracts)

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

