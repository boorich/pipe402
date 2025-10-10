# Contributing to pipe402

pipe402 is a proof-of-concept for extending the x402 protocol with metered payments. Our goal is to demonstrate the concept, then contribute it upstream to x402.

## Development Setup

### Prerequisites
- Rust 1.70+ (`rustup install stable`)
- Foundry (for Solidity): `curl -L https://foundry.paradigm.xyz | bash && foundryup`
- Node.js 18+ (optional, for TypeScript examples)

### Build

```bash
# Clone
git clone https://github.com/yourusername/pipe402
cd pipe402

# Build Rust CLI
cargo build --release

# Build Solidity contracts
cd contracts
forge build
```

### Run Tests

```bash
# Rust tests
cargo test

# Solidity tests
cd contracts
forge test
```

## Project Structure

```
pipe402/
├── src/              # Rust CLI
│   ├── main.rs       # Entry point
│   ├── pipe.rs       # Core streaming logic
│   ├── escrow.rs     # Smart contract interaction
│   └── registry.rs   # Pipe management
├── contracts/        # Solidity contracts
│   ├── PipeEscrow.sol
│   └── PipeFactory.sol
├── examples/         # Demo scripts
└── SPEC.md          # Protocol specification
```

## Making Changes

### Code Style

**Rust:**
- Follow standard Rust conventions
- Run `cargo fmt` before committing
- Run `cargo clippy` and fix warnings

**Solidity:**
- Follow OpenZeppelin style
- Run `forge fmt` before committing
- Add NatSpec comments

### Testing

- Add tests for all new features
- Ensure existing tests pass
- Update documentation

### Pull Requests

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing`)
3. Make your changes
4. Write/update tests
5. Commit (`git commit -m 'Add amazing feature'`)
6. Push (`git push origin feature/amazing`)
7. Open a Pull Request

## Roadmap to x402 Contribution

Our plan:
1. **Phase 1** (Current): Build proof-of-concept
   - Rust CLI ✅
   - Solidity contracts ✅
   - Demo on Base Sepolia

2. **Phase 2**: Propose to x402
   - Open GitHub issue in x402 repo
   - Present working demo
   - Discuss spec with CDP team

3. **Phase 3**: Integrate upstream
   - Refactor per x402 standards
   - Add TypeScript/Python packages
   - Merge into x402 monorepo

## Questions?

- Open an issue for questions
- Join discussions in issues
- Check SPEC.md for technical details

## License

MIT - see LICENSE file

