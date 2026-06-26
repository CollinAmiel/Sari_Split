# SariSplit
**One-liner:** Cooperative purchase pooling for sari-sari store owners on Stellar.
## Problem
Maria, a sari-sari store owner in Cebu, spends hours tracking shared inventory purchases with neighbors, leading to disputes and broken trust.
## Solution
SariSplit creates on-chain purchase pools where contributors deposit USDC; funds auto-release to the supplier when the target is met, with immutable contribution records.
## Timeline
- **Week 1:** Smart contract development & testing
- **Week 2:** Mobile wallet integration (Freighter/Albedo)
- **Week 3:** PWA frontend + offline queue
- **Week 4:** Testnet deployment & demo polish
## Stellar Features Used
- USDC transfers
- Soroban smart contracts
- Trustlines
## Vision & Purpose
Empower informal cooperative buying in emerging markets with trustless, low-fee coordination.
## Prerequisites
- Rust 1.74+
- Soroban CLI 21.x
- Node.js 18+ (for frontend)
## Build
```bash
soroban contract build

## Deployed Contract

| Field | Value |
|-------|-------|
| Contract ID | `CDPWSXQYEJZF62SBCZKYIINALPTGGY2JPPJWWXE3O7QOCZ6OQ4ZOUSGE` |
| Network | testnet |
| Explorer | [View on stellar.expert](https://stellar.expert/explorer/testnet/contract/CDPWSXQYEJZF62SBCZKYIINALPTGGY2JPPJWWXE3O7QOCZ6OQ4ZOUSGE) |
| Deploy Tx | [View transaction](https://stellar.expert/explorer/testnet/tx/a24b735f68ecec02e6dab66b0af11d0c3df07fb63b874030ce9f8bb4bbd26bf6) |
| Deployed | 2026-06-26 07:25:03 UTC |
| Wallet | freighter (`GBNN…KLKN`) |
