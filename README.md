<div align="center">
  <!-- 🖼️ Banner/Logo Placeholder -->
  <img src="https://placehold.co/800x200/1e1e2e/a6accd.svg?text=staffpurse-contracts" alt="" width="100%" />

  <h1>StaffPurse Contracts</h1>
  <p><strong>Soroban smart contracts for StaffPurse daily Merkle-root batching.</strong></p>

  <p>
    <img src="https://img.shields.io/github/actions/workflow/status/StaffPurse/staffpurse-contracts/contracts-ci.yml?branch=main" alt="CI Status" />
    <a href="https://scorecard.dev/viewer/?uri=github.com/StaffPurse/staffpurse-contracts"><img src="https://api.scorecard.dev/projects/github.com/StaffPurse/staffpurse-contracts/badge" alt="OpenSSF Scorecard" /></a>
    <img src="https://img.shields.io/badge/License-MIT-blue.svg" alt="License" />
  </p>

  <p>
    <a href="https://staffpurse.github.io/staffpurse-web"><strong>Live Dashboard</strong></a> ·
    <a href="https://staffpurse.github.io/staffpurse-web/docs"><strong>Documentation</strong></a> ·
    <a href="https://t.me/+Gflo5jZStw1jMjE0"><strong>Community Telegram</strong></a>
  </p>
</div>

## 📖 Overview

The on-chain transparency layer for StaffPurse. By anchoring daily Merkle roots of off-chain spend records, we enable cryptographic, third-party auditing without exposing sensitive business or employee data to a public ledger.

## 🏗 Architecture

Written in **Rust** using the `soroban-sdk`. The contract acts as an immutable key-value store. It exposes an `anchor_root` function strictly authenticated for the admin backend, and a public `get_root` function for verification queries.

## 🚀 Quick Start

```bash
# Add WebAssembly target
rustup target add wasm32v1-none

# Build the Soroban contract
cargo build --target wasm32v1-none --release

# Run tests
cargo test
```

## 📡 Testnet deployment

| | |
|---|---|
| Contract | `CBBIYZV3L4K5RZAO7HD76A4WHT2JGGTN7ESAGPLZ3OMCJLSCSDLQTYBJ` |
| Network | Stellar testnet |
| Deployed | 2026-09-14 |
| Wasm hash | `fbe1b7caad3f352178821ae5cf4e688dde8d5623796d2c2a44c996dd0ddf512a` |
| State | 1 anchored root, 3 invocations, 0 failed calls |
| Anchored batch | `2026-09-08` |
| Root | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| Anchor tx | `350e6bfef8513cfe82ea803c16025730bd0817f63c70e8d422906eefc3527e56` |

That root is the empty Merkle tree's hash, so the deployment's single anchor
committed zero records: the spend-record cache was empty when it anchored.

This deployment predates the storage lifetime fix and `set_admin`, so it is the
old surface: roots there are not bumped and the admin cannot be rotated. A
deployment of the current contract replaces it. Every deployment writes
`deployments/<network>.env`, which carries the contract id and admin address.

Verify it against the explorer with
`https://stellar.expert/explorer/testnet/contract/CBBIYZV3L4K5RZAO7HD76A4WHT2JGGTN7ESAGPLZ3OMCJLSCSDLQTYBJ`,
or read it directly with
`stellar contract invoke --id CBBIYZV3L4K5RZAO7HD76A4WHT2JGGTN7ESAGPLZ3OMCJLSCSDLQTYBJ --network testnet -- get_root --batch_date <YYYYMMDD>`.

## 🤝 Contributing

Please read our [Contributing Guidelines](CONTRIBUTING.md) and [Security Policy](SECURITY.md) before submitting pull requests. All PRs must pass the CI gates and follow our code quality standards.

## ✨ Contributors

<a href="https://github.com/StaffPurse/staffpurse-contracts/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=StaffPurse/staffpurse-contracts&v=1" alt="Contributors" />
</a>
