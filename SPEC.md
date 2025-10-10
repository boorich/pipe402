# Scheme: `metered` - Payment Pipes Specification

## Summary

The `metered` scheme enables real-time, usage-based payments where costs are calculated based on actual consumption rather than fixed amounts. It introduces **payment pipes** - composable streams where micropayments flow alongside data.

Unlike `exact` (fixed payment) or time-based streaming (Sablier), `metered` payments are triggered by arbitrary events: tokens consumed, bytes transferred, API calls made, or any developer-defined metric.

## Motivation

Modern APIs, especially AI services, have unpredictable costs:
- LLM responses vary from 10 to 10,000 tokens
- Agent workflows make variable tool calls
- Compute jobs use variable resources
- Data streams have variable lengths

The existing `exact` scheme requires knowing the cost upfront, forcing providers to either:
1. Overcharge users (bad UX)
2. Eat losses on expensive calls (unsustainable)
3. Batch billing (high friction)

The `metered` scheme solves this by enabling **pay-as-you-go** with:
- Real-time cost tracking
- Automatic refunds
- Composable pipes
- Trustless escrow

## Architecture

### Payment Pipe Lifecycle

```
1. OPEN   → Consumer deposits funds to escrow
2. STREAM → Provider deducts costs in real-time per unit consumed
3. CLOSE  → Settle consumed amount, refund remaining
4. REOPEN → Reuse same escrow for next session (same parties)
```

### Smart Contract

```solidity
contract PipeEscrow {
    address public consumer;     // Who pays
    address public provider;     // Who gets paid
    
    uint256 public deposited;    // Initial deposit
    uint256 public consumed;     // Amount used
    uint256 public ratePerUnit;  // Cost per unit (e.g., per token)
    bool public isOpen;          // Session state
    
    function open(uint256 _rate) external payable;  // Start session
    function deduct(uint256 units) external;        // Deduct per unit
    function close() external;                      // Settle & refund
}
```

### Cost Calculation

```
cost = units_consumed × rate_per_unit

Example:
  rate = $0.00001 per token
  units = 1,234 tokens
  cost = 1,234 × $0.00001 = $0.01234
```

## Use Cases

### LLM Token Streaming
```bash
pipe402 pipe anthropic://claude --deposit 0.50
# Streams tokens, pays $0.00001 per token
# Auto-refund if only uses $0.23
```

### Agent Tool Execution
```bash
pipe402 pipe agent://worker --deposit 5.00
# Each tool call deducts actual cost
# Variable: $0.01 to $1.00 per call
```

### Real-time Data Feeds
```bash
pipe402 pipe data://crypto-prices --deposit 10.00 | jq .BTC
# Pay per event/update received
```

### Composable Pipelines
```bash
pipe402 pipe search://exa --deposit 0.10 | \
  pipe402 pipe scrape://firecrawl --deposit 0.50 | \
  pipe402 pipe summarize://claude --deposit 1.00
# Three independent escrows, all metered
```

## Protocol Extension

### PaymentRequirements (x402)

```json5
{
  "scheme": "metered",
  "network": "base",
  "ratePerUnit": "10000000000000",  // Wei per unit
  "unitType": "token",               // or "byte", "call", etc.
  "maxAmountRequired": "500000000000000000",  // 0.5 ETH max
  "streamEndpoint": "https://api.example.com/stream",
  "escrowFactory": "0x123...",       // Factory contract address
  "payTo": "0x456...",               // Provider address
  "asset": "0x833...",               // USDC contract
  "extra": {
    "eip712Domain": { ... }
  }
}
```

### Payment Flow

```
1. Client discovers resource requirements (402 response)
2. Client checks if pipe exists for (consumer, provider)
   - If yes: reuse existing escrow (~$0.0002 gas)
   - If no: deploy new escrow (~$0.001 gas)
3. Client calls pipe.open(rate) with deposit
4. Server starts streaming data
5. Server calls pipe.deduct(units) after each chunk
6. Stream ends
7. Either party calls pipe.close()
   - Consumed amount → provider
   - Remaining amount → consumer (refund)
```

### Headers

```http
POST /stream HTTP/1.1
X-Payment: <base64-encoded-payment-payload>
X-Pipe-Address: 0x789...
X-Pipe-Session: abc123
```

Response:
```http
HTTP/1.1 200 OK
X-Payment-Response: <settlement-data>
X-Units-Consumed: 1234
X-Cost-Total: 0.01234
X-Balance-Remaining: 0.48766
```

## Comparison with Other Schemes

| Scheme | When to Use | Cost Known | Refunds |
|--------|-------------|------------|---------|
| `exact` | Fixed APIs | Upfront | No |
| `metered` | Variable usage | Real-time | Auto |
| Time-based (Sablier) | Subscriptions | Continuous | Manual |

## Implementation

### Minimal Proxy Pattern (EIP-1167)

To minimize gas costs, escrows are deployed as minimal proxies:

```solidity
contract PipeFactory {
    address public implementation;
    
    function createPipe(address provider) external returns (address) {
        address pipe = Clones.clone(implementation);
        IPipeEscrow(pipe).initialize(provider);
        return pipe;
    }
}
```

**Gas costs:**
- First pipe: ~21k gas (~$0.001 on Base)
- Subsequent opens: ~5k gas (~$0.0002)
- Deductions: ~5k gas (~$0.0002)
- Close: ~10k gas (~$0.0005)

### Pipe Reuse

Pipes persist after close() and can be reopened:

```solidity
function close() external {
    // Settle payments
    provider.transfer(consumed);
    consumer.transfer(deposited - consumed);
    
    // Reset for reuse (DON'T self-destruct)
    isOpen = false;
    deposited = 0;
    consumed = 0;
}
```

This enables **60% gas savings** on subsequent sessions.

## Security Considerations

### Griefing Protection

Provider cannot deduct more than deposited:
```solidity
require(deposited >= consumed + cost, "Insufficient funds");
```

### Frontrunning Protection

Deposits are atomic with session start:
```solidity
function open(uint256 rate) external payable {
    deposited = msg.value;  // Atomic
    isOpen = true;
}
```

### Reentrancy Protection

Use checks-effects-interactions:
```solidity
function close() external {
    uint256 refund = deposited - consumed;  // Check
    isOpen = false;                         // Effect
    consumer.transfer(refund);              // Interaction
}
```

## Unix Philosophy Alignment

Payment pipes follow Unix design principles:

1. **Do one thing well**: Stream data, meter payments
2. **Composable**: `pipe402 a | pipe402 b | pipe402 c`
3. **Text streams**: Work with stdin/stdout
4. **Simple interface**: open, read, close
5. **Reusable**: Like file descriptors

## Roadmap

- [x] Protocol specification
- [x] Solidity contracts
- [x] Rust CLI implementation
- [ ] Deploy to Base Sepolia
- [ ] x402 facilitator integration
- [ ] Contribute to x402 spec
- [ ] Multi-chain support
- [ ] Reference implementations (TypeScript, Python, Go)

## References

- x402 Protocol: https://github.com/coinbase/x402
- EIP-1167 (Minimal Proxies): https://eips.ethereum.org/EIPS/eip-1167
- EIP-3009 (USDC transferWithAuthorization): https://eips.ethereum.org/EIPS/eip-3009

## License

MIT

