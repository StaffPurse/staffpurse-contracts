use soroban_sdk::{contracttype, Symbol};

/// Ledgers close roughly every 5 seconds, so this is about one day.
pub const DAY_IN_LEDGERS: u32 = 17_280;

/// The admin address is only read when anchoring, so one day of runway is
/// enough to notice that the instance entry needs bumping.
pub const INSTANCE_BUMP_THRESHOLD: u32 = DAY_IN_LEDGERS;

/// Bump the instance entry to 30 days on every state change.
pub const INSTANCE_BUMP_AMOUNT: u32 = DAY_IN_LEDGERS * 30;

/// Anchored roots are the audit trail, so they are bumped long before they
/// are close to expiry.
pub const PERSISTENT_BUMP_THRESHOLD: u32 = DAY_IN_LEDGERS * 30;

/// Bump an anchored root to the network maximum of about 6 months.
pub const PERSISTENT_BUMP_AMOUNT: u32 = DAY_IN_LEDGERS * 180;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Admin,
    BatchDate(Symbol),
}
