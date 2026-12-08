//! Shared test vectors (`tests/vectors/mldsa.json`), consumed byte for byte by
//! `latticesigner-sdk`. This test fails if the committed file drifts from what
//! the Soroban types produce. Regenerate with
//! `UPDATE_VECTORS=1 cargo test -p pq-account --test vectors`.

#[path = "../../../tests/support/mod.rs"]
mod support;

use pq_account::{PqAccount, PqSignature, SignerKind, SignerRef};
use serde_json::{json, Value};
use soroban_sdk::{
    auth::Context,
    xdr::{self, Limits, ScAddress, ScVal, WriteXdr},
    Bytes, BytesN, Env, IntoVal, TryFromVal, Val, Vec,
};
use support::Level;

const PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/vectors/mldsa.json"
);

const NETWORK: &str = "Test SDF Network ; September 2015";
const NONCE: i64 = 123_456_789;
const EXPIRATION: u32 = 1_000_000;

fn sc_val<T: IntoVal<Env, Val>>(env: &Env, value: T) -> ScVal {
    ScVal::try_from_val(env, &value.into_val(env)).unwrap()
}

/// A fixed `transfer` invocation and the 32-byte payload a signer must sign.
fn auth_payload(env: &Env) -> (xdr::SorobanAuthorizedInvocation, [u8; 32]) {
    let from = ScAddress::Contract(xdr::ContractId(xdr::Hash([1; 32])));
    let token = ScAddress::Contract(xdr::ContractId(xdr::Hash([2; 32])));
    let to = ScAddress::Contract(xdr::ContractId(xdr::Hash([3; 32])));
    let invocation = xdr::SorobanAuthorizedInvocation {
        function: xdr::SorobanAuthorizedFunction::ContractFn(xdr::InvokeContractArgs {
            contract_address: token,
            function_name: "transfer".try_into().unwrap(),
            args: [
                ScVal::Address(from),
                ScVal::Address(to),
                sc_val(env, 250_i128),
            ]
            .try_into()
            .unwrap(),
        }),
        sub_invocations: Default::default(),
    };
    let network_id = env
        .crypto()
        .sha256(&Bytes::from_slice(env, NETWORK.as_bytes()))
        .to_bytes()
        .to_array();
    let preimage =
        xdr::HashIdPreimage::SorobanAuthorization(xdr::HashIdPreimageSorobanAuthorization {
            network_id: xdr::Hash(network_id),
            nonce: NONCE,
            signature_expiration_ledger: EXPIRATION,
            invocation: invocation.clone(),
        });
    let preimage = Bytes::from_slice(env, &preimage.to_xdr(Limits::none()).unwrap());
    (
        invocation,
        env.crypto().sha256(&preimage).to_bytes().to_array(),
    )
}

struct Case {
    name: &'static str,
    kind: SignerKind,
    level: Level,
    seed: [u8; 32],
    signer_id: u32,
}

fn cases() -> [Case; 2] {
    [
        Case {
            name: "ml-dsa-44",
            kind: SignerKind::MlDsa44,
            level: Level::L44,
            seed: [0x44; 32],
            signer_id: 0,
        },
        Case {
            name: "ml-dsa-65",
            kind: SignerKind::MlDsa65,
            level: Level::L65,
            seed: [0x65; 32],
            signer_id: 3,
        },
    ]
}

fn generate() -> Value {
    let env = Env::default();
    let (invocation, payload) = auth_payload(&env);
    let vectors: std::vec::Vec<Value> = cases()
        .iter()
        .map(|case| {
            let public_key = support::public_key(case.level, case.seed);
            let signature = support::sign(case.level, case.seed, &payload);
            let list = soroban_sdk::vec![
                &env,
                PqSignature {
                    signer: SignerRef {
                        id: case.signer_id,
                        kind: case.kind,
                    },
                    sig: Bytes::from_slice(&env, &signature),
                }
            ];
            json!({
                "name": case.name,
                "kind": case.kind as u32,
                "signerId": case.signer_id,
                "seed": hex::encode(case.seed),
                "publicKey": hex::encode(&public_key),
                "signature": hex::encode(&signature),
                "signatureScValXdr": hex::encode(sc_val(&env, list).to_xdr(Limits::none()).unwrap()),
            })
        })
        .collect();
    json!({
        "context": std::str::from_utf8(support::CONTEXT).unwrap(),
        "auth": {
            "networkPassphrase": NETWORK,
            "nonce": NONCE.to_string(),
            "signatureExpirationLedger": EXPIRATION,
            "invocationXdr": hex::encode(invocation.to_xdr(Limits::none()).unwrap()),
            "payload": hex::encode(payload),
        },
        "vectors": vectors,
    })
}

#[test]
fn committed_vectors_are_current() {
    let expected = format!("{}\n", serde_json::to_string_pretty(&generate()).unwrap());
    if std::env::var_os("UPDATE_VECTORS").is_some() {
        std::fs::write(PATH, &expected).unwrap();
    }
    let actual = std::fs::read_to_string(PATH).expect("run with UPDATE_VECTORS=1 to create");
    assert_eq!(actual.replace("\r\n", "\n"), expected);
}

#[test]
fn committed_vectors_pass_check_auth() {
    // Verify the committed bytes, which `latticesigner-sdk` also consumes. While
    // regenerating, the sibling test is rewriting the file, so use fresh values.
    let file: Value = if std::env::var_os("UPDATE_VECTORS").is_some() {
        generate()
    } else {
        serde_json::from_str(&std::fs::read_to_string(PATH).unwrap()).unwrap()
    };
    let bytes = |v: &Value| hex::decode(v.as_str().unwrap()).unwrap();
    let payload: [u8; 32] = bytes(&file["auth"]["payload"]).try_into().unwrap();

    for (case, vector) in cases().iter().zip(file["vectors"].as_array().unwrap()) {
        let env = Env::default();
        let public_key = Bytes::from_slice(&env, &bytes(&vector["publicKey"]));
        let account = env.register(PqAccount, (case.kind, public_key));
        let signatures: Vec<PqSignature> = soroban_sdk::vec![
            &env,
            PqSignature {
                // A fresh account registers its first signer under id 0.
                signer: SignerRef {
                    id: 0,
                    kind: case.kind,
                },
                sig: Bytes::from_slice(&env, &bytes(&vector["signature"])),
            }
        ];
        env.try_invoke_contract_check_auth::<pq_account::Error>(
            &account,
            &BytesN::from_array(&env, &payload),
            signatures.into_val(&env),
            &Vec::<Context>::new(&env),
        )
        .expect("vector must verify");
    }
}
