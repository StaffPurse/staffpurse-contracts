# Architecture & Tech Stack

## 1. System Architecture
This repository contains the on-chain Soroban smart contracts for StaffPurse's transparency layer. The architecture relies on an off-chain/on-chain split to achieve verifiable immutability without sacrificing privacy.

- **Off-Chain (Backend)**: Daily cron jobs compile all new spend records, compute a Merkle tree, and submit the resulting root hash to this contract.
- **On-Chain (This Contract)**: Acts as an append-only, authenticated mapping from batch dates to Merkle roots.

## 2. Tech Stack
- **Language**: Rust
- **Blockchain/Framework**: Stellar network using the `soroban-sdk`.
- **Testing**: Native Rust unit tests and Soroban test utilities.

## 3. Data Models
### Contract Storage
- **Data Type**: Persistent Storage for roots, instance storage for the admin.
- **Key**: `batch_date` (a `Symbol` in `YYYYMMDD` form, for example `20260909`).
- **Value**: `root` (represented as `BytesN<32>`).

### Storage Lifetime
Soroban entries expire unless their time to live is extended, and an audit trail
that evicts itself is worthless. Every root is bumped to 3,110,400 ledgers
(roughly six months, the network maximum) and the threshold is 30 days, so a root
is only bumped when it has less than a month left. `get_root` also bumps a root it
finds, which keeps actively verified batches alive. An admin address is bumped to
30 days on every state change.

## 4. Contract Interfaces
### `anchor_root`
- **Inputs**:
  - `batch_date: Symbol`
  - `root: BytesN<32>`
- **Modifiers**: Requires authentication from the admin/service address.
- **Behavior**: Stores the root in persistent storage under the `batch_date` key, bumps the root and the instance entry, and publishes an `anchored` event.

### `get_root`
- **Inputs**:
  - `batch_date: Symbol`
- **Outputs**:
  - `Option<BytesN<32>>`
- **Behavior**: Returns the anchored root if it exists, otherwise returns `None`, and extends the lifetime of a root that is found.

### `set_admin`
- **Inputs**:
  - `new_admin: Address`
- **Modifiers**: Requires authentication from the current admin.
- **Behavior**: Replaces the stored admin address so a lost key does not brick the deployment.

### `get_admin`
- **Outputs**:
  - `Address`
- **Behavior**: Returns the address currently allowed to anchor roots.
