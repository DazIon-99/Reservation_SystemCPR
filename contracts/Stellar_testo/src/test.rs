#![cfg(test)]

use soroban_sdk::{Env, Address};
use crate::ResortEscrow;

#[test]
fn test_happy_path() {
    let env = Env::default();
    let contract_id = env.register_contract(None, ResortEscrow);
    let client = ResortEscrowClient::new(&env, &contract_id);

    let depositor = Address::random(&env);
    let owner = Address::random(&env);

    client.create_booking(&depositor, &owner, &5000);
    client.confirm_checkin(&owner);

    assert_eq!(client.get_status(), true);
}

#[test]
#[should_panic]
fn test_unauthorized_confirm() {
    let env = Env::default();
    let contract_id = env.register_contract(None, ResortEscrow);
    let client = ResortEscrowClient::new(&env, &contract_id);

    let depositor = Address::random(&env);
    let owner = Address::random(&env);
    let attacker = Address::random(&env);

    client.create_booking(&depositor, &owner, &5000);
    client.confirm_checkin(&attacker);
}

#[test]
fn test_state_after_booking() {
    let env = Env::default();
    let contract_id = env.register_contract(None, ResortEscrow);
    let client = ResortEscrowClient::new(&env, &contract_id);

    let depositor = Address::random(&env);
    let owner = Address::random(&env);

    client.create_booking(&depositor, &owner, &5000);

    assert_eq!(client.get_status(), false);
}

#[test]
#[should_panic]
fn test_refund_after_confirm() {
    let env = Env::default();
    let contract_id = env.register_contract(None, ResortEscrow);
    let client = ResortEscrowClient::new(&env, &contract_id);

    let depositor = Address::random(&env);
    let owner = Address::random(&env);

    client.create_booking(&depositor, &owner, &5000);
    client.confirm_checkin(&owner);
    client.refund(&depositor);
}

#[test]
fn test_refund_success() {
    let env = Env::default();
    let contract_id = env.register_contract(None, ResortEscrow);
    let client = ResortEscrowClient::new(&env, &contract_id);

    let depositor = Address::random(&env);
    let owner = Address::random(&env);

    client.create_booking(&depositor, &owner, &5000);
    client.refund(&depositor);

    assert_eq!(client.get_status(), false);
}