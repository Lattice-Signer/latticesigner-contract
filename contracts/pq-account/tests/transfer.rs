//! End to end through the host's authorization framework: a SAC transfer from
//! the account, authorized by a real `SorobanAuthorizationEntry`, with the
//! compiled Wasm so that verification and VM costs are the real ones.
//!
//! Needs `bash scripts/build-wasm.sh` first.

#[path = "../../../tests/support/mod.rs"]
mod support;

use pq_account::{PqSignature, SignerKind, SignerRef};
use soroban_sdk::{
    testutils::{Address as _, Ledger as _},
    token,
    xdr::{
        self, Limits, ScAddress, ScVal, SorobanAddressCredentials, SorobanAuthorizationEntry,
        SorobanAuthorizedFunction, SorobanAuthorizedInvocation, SorobanCredentials, WriteXdr,
    },
    Address, Bytes, Env, IntoVal, TryFromVal, Val,
};
use support::Level;

const SEED: [u8; 32] = [7; 32];

fn wasm(name: &str) -> Vec<u8> {
    let path = format!(
        "{}/../../tests/wasm/{name}.wasm",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path)
        .unwrap_or_else(|e| panic!("{path}: {e}. Run `bash scripts/build-wasm.sh` first."))
}

fn sc_val<T: IntoVal<Env, Val>>(env: &Env, value: T) -> ScVal {
    ScVal::try_from_val(env, &value.into_val(env)).unwrap()
}

/// Builds the entry a wallet would build: hash the authorization preimage and
/// sign the 32-byte result.
fn signed_entry(
    env: &Env,
    account: &Address,
    token: &Address,
    to: &Address,
    amount: i128,
    nonce: i64,
) -> SorobanAuthorizationEntry {
    let expiration = env.ledger().sequence() + 100;
    let invocation = SorobanAuthorizedInvocation {
        function: SorobanAuthorizedFunction::ContractFn(xdr::InvokeContractArgs {
            contract_address: ScAddress::from(token),
            function_name: "transfer".try_into().unwrap(),
            args: [
                sc_val(env, account.clone()),
                sc_val(env, to.clone()),
                sc_val(env, amount),
            ]
            .try_into()
            .unwrap(),
        }),
        sub_invocations: Default::default(),
    };
    let preimage =
        xdr::HashIdPreimage::SorobanAuthorization(xdr::HashIdPreimageSorobanAuthorization {
            network_id: xdr::Hash(env.ledger().network_id().to_array()),
            nonce,
            signature_expiration_ledger: expiration,
            invocation: invocation.clone(),
        });
    let preimage = Bytes::from_slice(env, &preimage.to_xdr(Limits::none()).unwrap());
    let payload = env.crypto().sha256(&preimage).to_bytes().to_array();

    let signatures = soroban_sdk::vec![
        env,
        PqSignature {
            signer: SignerRef {
                id: 0,
                kind: SignerKind::MlDsa65,
            },
            sig: Bytes::from_slice(env, &support::sign(Level::L65, SEED, &payload)),
        }
    ];
    SorobanAuthorizationEntry {
        credentials: SorobanCredentials::Address(SorobanAddressCredentials {
            address: ScAddress::from(account),
            nonce,
            signature_expiration_ledger: expiration,
            signature: sc_val(env, signatures),
        }),
        root_invocation: invocation,
    }
}

#[test]
fn pays_from_the_account_with_only_an_ml_dsa_signature() {
    let env = Env::default();
    env.ledger().set_sequence_number(1_000);
    let key = Bytes::from_slice(&env, &support::public_key(Level::L65, SEED));
    let account = env.register(wasm("pq_account").as_slice(), (SignerKind::MlDsa65, key));

    let asset = env.register_stellar_asset_contract_v2(Address::generate(&env));
    env.mock_all_auths();
    token::StellarAssetClient::new(&env, &asset.address()).mint(&account, &1_000);

    let to = Address::generate(&env);
    let token = token::Client::new(&env, &asset.address());
    let entry = signed_entry(&env, &account, &asset.address(), &to, 250, 1);

    // `set_auths` replaces the blanket mock: only the entry below authorizes.
    env.set_auths(std::slice::from_ref(&entry));
    token.transfer(&account, &to, &250);

    let resources = env.cost_estimate().resources();
    println!("transfer with ML-DSA-65 auth: {resources:?}");
    assert_eq!(token.balance(&to), 250);
    assert_eq!(token.balance(&account), 750);

    // Replaying the same entry fails: the host has consumed its nonce.
    env.set_auths(&[entry]);
    assert!(token.try_transfer(&account, &to, &250).is_err());

    // An entry signed for one amount does not authorize another.
    env.set_auths(&[signed_entry(&env, &account, &asset.address(), &to, 1, 2)]);
    assert!(token.try_transfer(&account, &to, &500).is_err());
    assert_eq!(token.balance(&to), 250);
}
