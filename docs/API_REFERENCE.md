# API Reference

## Storage lifetime

Anchored roots live in persistent storage and are bumped on every write and on
every successful read. The bump target is 3,110,400 ledgers, roughly six months,
which is the network maximum. A batch that is never verified again will still
expire once that window passes, so the backend re-anchors or re-verifies recent
batches to keep them live. The admin entry lives in instance storage and is
bumped to 30 days on every state change.

## Public Functions

### `get_root`
* **Parameters:** `batch_date: Symbol`
* **Return Type:** `Option<BytesN<32>>`
* **Description:** Retrieves the anchored Merkle root for a given batch date.
  Returns `None` when that date was never anchored, or when its entry has passed
  the storage lifetime described above.
* **Auth Requirements:** None (public read). A found root has its lifetime
  extended, so the call is simulated as a state change.

### `anchor_root`
* **Parameters:** `batch_date: Symbol`, `root: BytesN<32>`
* **Return Type:** `Result<(), ContractError>`
* **Description:** Anchors a new Merkle root for the given batch date. Rejects a
  date that is already anchored with `ContractError::AlreadyAnchored`, so a root
  cannot be replaced once written.
* **Auth Requirements:** Must be authorized by the administrator.

### `set_admin`
* **Parameters:** `new_admin: Address`
* **Return Type:** `Result<(), ContractError>`
* **Description:** Hands the anchoring authority to a new address, which makes a
  lost or compromised deployment key recoverable without redeploying the
  contract.
* **Auth Requirements:** Must be authorized by the current administrator.

### `get_admin`
* **Parameters:** none
* **Return Type:** `Result<Address, ContractError>`
* **Description:** Returns the address currently allowed to anchor roots.
* **Auth Requirements:** None (public read).
