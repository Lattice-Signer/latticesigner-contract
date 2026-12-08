//! `mldsa-verifier` driven by a real OpenZeppelin smart account
//! (`stellar-accounts` 0.8.0), both as compiled Wasm.
//!
//! Needs `bash scripts/build-wasm.sh` first.

#[path = "../../../tests/support/mod.rs"]
mod support;

use mldsa_verifier::{MlDsaVerifierClient, SignerKind};
use soroban_sdk::{
    auth::{Context, ContractContext},
    contracttype, symbol_short,
    testutils::Address as _,
    vec,
    xdr::ToXdr,
    Address, Bytes, BytesN, Env, IntoVal, Map, Vec,
};
use support::Level;

const SEED: [u8; 32] = [3; 32];

// Same XDR shapes as the types of `stellar_accounts::smart_account`, which
// cannot be imported here because it is built on soroban-sdk 28.
#[contracttype]
#[derive(Clone)]
enum Signer {
    Delegated(Address),
    External(Address, Bytes),
}

#[contracttype]
struct AuthPayload {
    signers: Map<Signer, Bytes>,
    context_rule_ids: Vec<u32>,
}

#[contracttype]
struct AuthDigestPreimage {
    account: Address,
    signature_payload: BytesN<32>,
    context_rule_ids: Vec<u32>,
}

fn wasm(name: &str) -> std::vec::Vec<u8> {
    let path = format!(
        "{}/../../tests/wasm/{name}.wasm",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path)
        .unwrap_or_else(|e| panic!("{path}: {e}. Run `bash scripts/build-wasm.sh` first."))
}

struct Setup {
    env: Env,
    verifier: Address,
    key_id: BytesN<32>,
    account: Address,
}

fn setup() -> Setup {
    let env = Env::default();
    let verifier = env.register(wasm("mldsa_verifier").as_slice(), ());
    let public_key = Bytes::from_slice(&env, &support::public_key(Level::L65, SEED));
    let key_id =
        MlDsaVerifierClient::new(&env, &verifier).register_key(&SignerKind::MlDsa65, &public_key);
    let signers = vec![
        &env,
        Signer::External(verifier.clone(), key_id.clone().into()),
    ];
    let account = env.register(wasm("oz_account_fixture").as_slice(), (signers,));
    Setup {
        env,
        verifier,
        key_id,
        account,
    }
}

/// Runs the account's `__check_auth` for `payload` with a signature over the
/// auth digest of `signed_payload`.
fn authorize(s: &Setup, payload: &BytesN<32>, signed_payload: &BytesN<32>) -> bool {
    let env = &s.env;
    let context_rule_ids = vec![env, 0u32];
    let digest = env
        .crypto()
        .sha256(
            &AuthDigestPreimage {
                account: s.account.clone(),
                signature_payload: signed_payload.clone(),
                context_rule_ids: context_rule_ids.clone(),
            }
            .to_xdr(env),
        )
        .to_bytes();
    let signature = Bytes::from_slice(env, &support::sign(Level::L65, SEED, &digest.to_array()));
    let mut signers = Map::new(env);
    signers.set(
        Signer::External(s.verifier.clone(), s.key_id.clone().into()),
        signature,
    );
    let contexts = vec![
        env,
        Context::Contract(ContractContext {
            contract: Address::generate(env),
            fn_name: symbol_short!("transfer"),
            args: vec![env],
        }),
    ];
    env.try_invoke_contract_check_auth::<soroban_sdk::Error>(
        &s.account,
        payload,
        AuthPayload {
            signers,
            context_rule_ids,
        }
        .into_val(env),
        &contexts,
    )
    .is_ok()
}

#[test]
fn smart_account_accepts_an_ml_dsa_external_signer() {
    let s = setup();
    let payload = BytesN::from_array(&s.env, &[0x11; 32]);
    assert!(authorize(&s, &payload, &payload));
}

#[test]
fn smart_account_rejects_a_signature_for_another_payload() {
    let s = setup();
    let payload = BytesN::from_array(&s.env, &[0x11; 32]);
    let other = BytesN::from_array(&s.env, &[0x12; 32]);
    assert!(!authorize(&s, &payload, &other));
}

/// Asserts that creating the account with `key_data` fails. The Wasm files are
/// loaded and the verifier registered outside the guarded call, so a missing
/// build cannot pass for a rejection.
fn assert_account_rejects(env: &Env, key_data: Bytes) {
    let verifier = env.register(wasm("mldsa_verifier").as_slice(), ());
    let account_wasm = wasm("oz_account_fixture");
    let signers = vec![env, Signer::External(verifier, key_data)];
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        env.register(account_wasm.as_slice(), (signers,))
    }));
    assert!(result.is_err(), "account accepted the signer");
}

#[test]
fn smart_account_cannot_add_an_unregistered_key() {
    let env = Env::default();
    assert_account_rejects(&env, Bytes::from_array(&env, &[0xaa; 32]));
}

#[test]
fn smart_account_refuses_a_raw_ml_dsa_public_key_as_key_data() {
    // Why the verifier keeps keys itself: MAX_EXTERNAL_KEY_SIZE is 256 bytes.
    let env = Env::default();
    let public_key = Bytes::from_slice(&env, &support::public_key(Level::L65, SEED));
    assert_account_rejects(&env, public_key);
}
