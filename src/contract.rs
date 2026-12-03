use crate::errors::ContractError;
use crate::events::publish_anchored_event;
use crate::storage::{
    DataKey, INSTANCE_BUMP_AMOUNT, INSTANCE_BUMP_THRESHOLD, PERSISTENT_BUMP_AMOUNT,
    PERSISTENT_BUMP_THRESHOLD,
};
use soroban_sdk::{contract, contractimpl, Address, BytesN, Env, Symbol};

#[contract]
pub struct StaffPurseAnchor;

#[contractimpl]
impl StaffPurseAnchor {
    pub fn initialize(env: Env, admin: Address) -> Result<(), ContractError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(ContractError::AlreadyInitialized);
        }

        env.storage().instance().set(&DataKey::Admin, &admin);
        Self::bump_instance(&env);

        Ok(())
    }

    pub fn anchor_root(
        env: Env,
        batch_date: Symbol,
        root: BytesN<32>,
    ) -> Result<(), ContractError> {
        let admin = Self::admin(&env)?;
        admin.require_auth();

        let key = DataKey::BatchDate(batch_date.clone());
        if env.storage().persistent().has(&key) {
            return Err(ContractError::AlreadyAnchored);
        }

        env.storage().persistent().set(&key, &root);
        env.storage().persistent().extend_ttl(
            &key,
            PERSISTENT_BUMP_THRESHOLD,
            PERSISTENT_BUMP_AMOUNT,
        );
        Self::bump_instance(&env);

        publish_anchored_event(&env, batch_date, root);

        Ok(())
    }

    pub fn get_root(env: Env, batch_date: Symbol) -> Option<BytesN<32>> {
        let key = DataKey::BatchDate(batch_date);
        let root: Option<BytesN<32>> = env.storage().persistent().get(&key);

        if root.is_some() {
            env.storage().persistent().extend_ttl(
                &key,
                PERSISTENT_BUMP_THRESHOLD,
                PERSISTENT_BUMP_AMOUNT,
            );
        }

        root
    }

    pub fn set_admin(env: Env, new_admin: Address) -> Result<(), ContractError> {
        let admin = Self::admin(&env)?;
        admin.require_auth();

        env.storage().instance().set(&DataKey::Admin, &new_admin);
        Self::bump_instance(&env);

        Ok(())
    }

    pub fn get_admin(env: Env) -> Result<Address, ContractError> {
        Self::admin(&env)
    }

    fn admin(env: &Env) -> Result<Address, ContractError> {
        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(ContractError::NotInitialized)
    }

    fn bump_instance(env: &Env) {
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_BUMP_THRESHOLD, INSTANCE_BUMP_AMOUNT);
    }
}
