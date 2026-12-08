//! The smallest OpenZeppelin smart account: one default context rule created at
//! deployment, authorized by `stellar_accounts::smart_account::do_check_auth`.
//! It exists only so `mldsa-verifier` can be tested against the real library.
#![no_std]

use soroban_sdk::{
    auth::{Context, CustomAccountInterface},
    contract, contractimpl,
    crypto::Hash,
    Address, Env, Map, String, Val, Vec,
};
use stellar_accounts::smart_account::{
    add_context_rule, do_check_auth, AuthPayload, ContextRuleType, Signer, SmartAccountError,
};

#[contract]
pub struct OzAccountFixture;

#[contractimpl]
impl OzAccountFixture {
    pub fn __constructor(env: Env, signers: Vec<Signer>) {
        let policies: Map<Address, Val> = Map::new(&env);
        add_context_rule(
            &env,
            &ContextRuleType::Default,
            &String::from_str(&env, "default"),
            None,
            &signers,
            &policies,
        );
    }
}

#[contractimpl]
impl CustomAccountInterface for OzAccountFixture {
    type Signature = AuthPayload;
    type Error = SmartAccountError;

    fn __check_auth(
        env: Env,
        signature_payload: Hash<32>,
        signatures: AuthPayload,
        auth_contexts: Vec<Context>,
    ) -> Result<(), SmartAccountError> {
        do_check_auth(&env, &signature_payload, &signatures, &auth_contexts)
    }
}
