# Changelog

All notable changes to `staffpurse-contracts` are documented here.
This project follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `LICENSE` (MIT), `CODE_OF_CONDUCT.md` and this changelog, matching the
  license already declared in the README badge.

## [0.1.0] - 2026-09-09

First testnet release of the StaffPurse anchoring contract.

### Added

- `initialize(admin)` guards against double initialisation with
  `ContractError::AlreadyInitialized`.
- `anchor_root(batch_date, root)` writes a 32-byte Merkle root for a batch date,
  requires the stored admin's authorization, and returns
  `ContractError::AlreadyAnchored` on a repeated date.
- `get_root(batch_date)` public read, returning `Option<BytesN<32>>`.
- `ContractError` custom error enum (`AlreadyAnchored`, `Unauthorized`,
  `AlreadyInitialized`, `NotInitialized`).
- `anchored` Soroban event published on every successful anchor.
- GitHub Actions CI (`cargo fmt --check`, `cargo clippy`, `cargo test`) and
  `deploy.sh` for local testnet deployment.
