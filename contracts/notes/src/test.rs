#![cfg(test)]
use soroban_sdk::{testutils::Address as _, Address, Env};
use crate::{SariSplitContract, SariSplitContractClient, DataKey};

mod token {
    soroban_sdk::contractimport!(file = "../soroban_token_contract.wasm");
}

fn setup_token(env: &Env, admin: &Address) -> Address {
    let token_id = env.register_stellar_asset_contract(admin.clone());
    token_id
}

#[test]
fn test_happy_path_pool_creation_and_release() {
    let env = Env::default();
    env.mock_all_auths();

    let creator = Address::generate(&env);
    let supplier = Address::generate(&env);
    let contributor1 = Address::generate(&env);
    let contributor2 = Address::generate(&env);

    let token_addr = setup_token(&env, &creator);
    let token_client = soroban_sdk::token::Client::new(&env, &token_addr);
    let token_admin = soroban_sdk::token::StellarAssetClient::new(&env, &token_addr);

    // Mint tokens to contributors
    token_admin.mint(&contributor1, &500);
    token_admin.mint(&contributor2, &500);

    let contract_id = env.register_contract(None, SariSplitContract);
    let client = SariSplitContractClient::new(&env, &contract_id);

    // Create pool with target 800
    let pool_id = client.create_pool(&creator, &supplier, &800);
    assert_eq!(pool_id, 1);

    // Contributions
    client.contribute(&pool_id, &contributor1, &token_addr, &500);
    client.contribute(&pool_id, &contributor2, &token_addr, &300);

    // Verify supplier received funds
    assert_eq!(token_client.balance(&supplier), 800);
}

#[test]
#[should_panic(expected = "pool not found")]
fn test_contribute_to_nonexistent_pool() {
    let env = Env::default();
    env.mock_all_auths();

    let contributor = Address::generate(&env);
    let token_addr = Address::generate(&env);

    let contract_id = env.register_contract(None, SariSplitContract);
    let client = SariSplitContractClient::new(&env, &contract_id);

    // Pool 999 does not exist
    client.contribute(&999, &contributor, &token_addr, &100);
}

#[test]
fn test_state_reflects_contributions() {
    let env = Env::default();
    env.mock_all_auths();

    let creator = Address::generate(&env);
    let supplier = Address::generate(&env);
    let contributor = Address::generate(&env);

    let token_addr = setup_token(&env, &creator);
    let token_admin = soroban_sdk::token::StellarAssetClient::new(&env, &token_addr);
    token_admin.mint(&contributor, &200);

    let contract_id = env.register_contract(None, SariSplitContract);
    let client = SariSplitContractClient::new(&env, &contract_id);

    let pool_id = client.create_pool(&creator, &supplier, &1000);
    client.contribute(&pool_id, &contributor, &token_addr, &200);

    let pool = client.get_pool(&pool_id);
    assert_eq!(pool.collected, 200);
    assert_eq!(pool.released, false);
}

#[test]
#[should_panic(expected = "target not met")]
fn test_manual_release_fails_if_target_not_met() {
    let env = Env::default();
    env.mock_all_auths();

    let creator = Address::generate(&env);
    let supplier = Address::generate(&env);
    let token_addr = Address::generate(&env);

    let contract_id = env.register_contract(None, SariSplitContract);
    let client = SariSplitContractClient::new(&env, &contract_id);

    let pool_id = client.create_pool(&creator, &supplier, &1000);
    // Attempt release without contributions
    client.release(&pool_id, &token_addr);
}

#[test]
#[should_panic(expected = "already released")]
fn test_double_release_fails() {
    let env = Env::default();
    env.mock_all_auths();

    let creator = Address::generate(&env);
    let supplier = Address::generate(&env);
    let contributor = Address::generate(&env);

    let token_addr = setup_token(&env, &creator);
    let token_admin = soroban_sdk::token::StellarAssetClient::new(&env, &token_addr);
    token_admin.mint(&contributor, &1000);

    let contract_id = env.register_contract(None, SariSplitContract);
    let client = SariSplitContractClient::new(&env, &contract_id);

    let pool_id = client.create_pool(&creator, &supplier, &500);
    client.contribute(&pool_id, &contributor, &token_addr, &500);

    // Pool already released via auto-release; manual release should fail
    client.release(&pool_id, &token_addr);
}
