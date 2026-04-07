# Solana Crowdfunding Program

A decentralized crowdfunding smart contract built with Anchor on Solana.

## Program Details

| Property | Value |
|----------|-------|
| **Program ID** | `3CEuGtMpNZ2jgNNed4bzGwsSw2HE92PoEonrckDzgemL` |
| **Network** | Solana Devnet |
| **IDL Metadata** | `6pQuutdzBDES5UsfXYFuEiUbj5GdMxhL4R9wqg7Nu2yT` |

## Links

- **Transaction**: [View on Solscan](https://solscan.io/tx/4XPk3CrfoKXZ5ZRw6d32nrDAA39y2cuo2417H7c2VHKEmJMYR6iQJzug9aSWs5CtNVDcwKXnW1JNmRNwvTDSmvH8?cluster=devnet)
- **Program Account**: [View on Solscan](https://solscan.io/account/3CEuGtMpNZ2jgNNed4bzGwsSw2HE92PoEonrckDzgemL?cluster=devnet)

## Instructions

The program supports the following instructions:

| Instruction | Description |
|-------------|-------------|
| `create_campaign` | Create a new crowdfunding campaign |
| `contribute` | Contribute SOL to a campaign |
| `withdraw` | Withdraw funds by campaign creator |
| `refund` | Refund contributors if goal not met |

## Development

### Prerequisites

- Rust
- Solana CLI
- Anchor CLI
- Node.js & Yarn

### Build

```bash
anchor build
```

### Deploy to Devnet

```bash
anchor deploy
```

### Run Tests

```bash
anchor test
```

## Configuration

The `Anchor.toml` is configured for Devnet:

```toml
[provider]
cluster = "devnet"
wallet = "~/.config/solana/id.json"
```

To deploy to a different network, update the `cluster` value to `testnet` or `mainnet-beta`.
