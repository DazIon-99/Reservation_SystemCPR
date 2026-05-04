#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Env, Address, Symbol};

#[contract]
pub struct ResortEscrow;

// Storage keys
const DEPOSITOR: Symbol = symbol_short!("DEP");
const OWNER: Symbol = symbol_short!("OWN");
const AMOUNT: Symbol = symbol_short!("AMT");
const CONFIRMED: Symbol = symbol_short!("CNF");

#[contractimpl]
impl ResortEscrow {

    // Initialize booking escrow
    pub fn create_booking(env: Env, depositor: Address, owner: Address, amount: i128) {
        depositor.require_auth();

        env.storage().instance().set(&DEPOSITOR, &depositor);
        env.storage().instance().set(&OWNER, &owner);
        env.storage().instance().set(&AMOUNT, &amount);
        env.storage().instance().set(&CONFIRMED, &false);
    }

    // Owner confirms guest arrival → release funds
    pub fn confirm_checkin(env: Env, owner: Address) {
        owner.require_auth();

        let stored_owner: Address = env.storage().instance().get(&OWNER).unwrap();
        assert_eq!(owner, stored_owner);

        env.storage().instance().set(&CONFIRMED, &true);

        // In real case: transfer USDC here
    }

    // Refund if not confirmed
    pub fn refund(env: Env, depositor: Address) {
        depositor.require_auth();

        let confirmed: bool = env.storage().instance().get(&CONFIRMED).unwrap();
        assert_eq!(confirmed, false);

        // In real case: transfer back to depositor
    }

    // View booking status
    pub fn get_status(env: Env) -> bool {
        env.storage().instance().get(&CONFIRMED).unwrap()
    }
}