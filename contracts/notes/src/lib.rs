
#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env, Map, Symbol};

/// Storage keys for the contract.
#[contracttype]
pub enum DataKey {
    Pool(u64),       // Pool ID -> PoolData
    PoolCount,       // u64 counter
}

/// Represents a single purchase pool.
#[contracttype]
#[derive(Clone)]
pub struct PoolData {
    pub creator: Address,
    pub supplier: Address,
    pub target: i128,
    pub collected: i128,
    pub contributions: Map<Address, i128>,
    pub released: bool,
}

#[contract]
pub struct SariSplitContract;

#[contractimpl]
impl SariSplitContract {
    /// Creates a new pool targeting `target` amount payable to `supplier`.
    pub fn create_pool(env: Env, creator: Address, supplier: Address, target: i128) -> u64 {
        creator.require_auth();

        let count: u64 = env.storage().instance().get(&DataKey::PoolCount).unwrap_or(0);
        let pool_id = count + 1;

        let pool = PoolData {
            creator: creator.clone(),
            supplier,
            target,
            collected: 0,
            contributions: Map::new(&env),
            released: false,
        };

        env.storage().instance().set(&DataKey::Pool(pool_id), &pool);
        env.storage().instance().set(&DataKey::PoolCount, &pool_id);

        env.events().publish((Symbol::new(&env, "pool_created"),), pool_id);
        pool_id
    }

    /// Contributor deposits USDC into the pool.
    pub fn contribute(env: Env, pool_id: u64, contributor: Address, token_addr: Address, amount: i128) {
        contributor.require_auth();

        let mut pool: PoolData = env.storage().instance().get(&DataKey::Pool(pool_id)).expect("pool not found");
        assert!(!pool.released, "pool already released");

        // Transfer USDC from contributor to contract
        let client = token::Client::new(&env, &token_addr);
        client.transfer(&contributor, &env.current_contract_address(), &amount);

        // Record contribution
        let prev: i128 = pool.contributions.get(contributor.clone()).unwrap_or(0);
        pool.contributions.set(contributor.clone(), prev + amount);
        pool.collected += amount;

        env.storage().instance().set(&DataKey::Pool(pool_id), &pool);

        // Auto-release if target met
        if pool.collected >= pool.target {
            Self::release(env, pool_id, token_addr);
        }
    }

    /// Releases funds to supplier once target is met.
    pub fn release(env: Env, pool_id: u64, token_addr: Address) {
        let mut pool: PoolData = env.storage().instance().get(&DataKey::Pool(pool_id)).expect("pool not found");
        assert!(!pool.released, "already released");
        assert!(pool.collected >= pool.target, "target not met");

        let client = token::Client::new(&env, &token_addr);
        client.transfer(&env.current_contract_address(), &pool.supplier, &pool.collected);

        pool.released = true;
        env.storage().instance().set(&DataKey::Pool(pool_id), &pool);

        env.events().publish((Symbol::new(&env, "pool_released"),), pool_id);
    }

    /// View pool details.
    pub fn get_pool(env: Env, pool_id: u64) -> PoolData {
        env.storage().instance().get(&DataKey::Pool(pool_id)).expect("pool not found")
    }
}
