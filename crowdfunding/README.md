# Solana Crowdfunding Program

A decentralized crowdfunding smart contract built with Anchor on Solana.

## Program Details

| Property | Value |
|----------|-------|
| **Program ID** | `97pJxC2XGEU4ixNf23jcrH1GNiA4stnPGxvi6p22moNV` |
| **Network** | Solana Devnet |
| **IDL Metadata** | `8Dg3GoUjgrjRDCFw5RqpisZ2YKRM6odQjCBkzKFAkvRG` |

## Links

- **Program Account**: [View on Solscan](https://solscan.io/account/97pJxC2XGEU4ixNf23jcrH1GNiA4stnPGxvi6p22moNV?cluster=devnet)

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
