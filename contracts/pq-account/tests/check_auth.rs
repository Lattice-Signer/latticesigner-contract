//! `__check_auth` and signer management, driven through the Soroban host.

#[path = "../../../tests/support/mod.rs"]
mod support;

use pq_account::{Error, PqAccount, PqAccountClient, PqSignature, SignerKind, SignerRef};
use soroban_sdk::{auth::Context, vec, Address, Bytes, BytesN, Env, IntoVal, InvokeError, Vec};
use support::Level;

const SEED: [u8; 32] = [7; 32];
const SEED_B: [u8; 32] = [9; 32];

fn level(kind: SignerKind) -> Level {
    match kind {
        SignerKind::MlDsa44 => Level::L44,
        SignerKind::MlDsa65 => Level::L65,
    }
}

fn public_key(env: &Env, kind: SignerKind, seed: [u8; 32]) -> Bytes {
    Bytes::from_slice(env, &support::public_key(level(kind), seed))
}

fn deploy(env: &Env, kind: SignerKind) -> Address {
    env.register(PqAccount, (kind, public_key(env, kind, SEED)))
}

fn signature(
    env: &Env,
    id: u32,
    kind: SignerKind,
    seed: [u8; 32],
    payload: &BytesN<32>,
) -> PqSignature {
    PqSignature {
        signer: SignerRef { id, kind },
        sig: Bytes::from_slice(env, &support::sign(level(kind), seed, &payload.to_array())),
    }
}

fn check(
    env: &Env,
    account: &Address,
    payload: &BytesN<32>,
    signatures: Vec<PqSignature>,
) -> Result<(), Result<Error, InvokeError>> {
    env.try_invoke_contract_check_auth::<Error>(
        account,
        payload,
        signatures.into_val(env),
        &Vec::<Context>::new(env),
    )
}

fn payload(env: &Env) -> BytesN<32> {
    BytesN::from_array(env, &[0x42; 32])
}

#[test]
fn accepts_a_valid_signature_for_each_kind() {
    for kind in [SignerKind::MlDsa44, SignerKind::MlDsa65] {
        let env = Env::default();
        let account = deploy(&env, kind);
        let p = payload(&env);
        let sig = signature(&env, 0, kind, SEED, &p);
        assert_eq!(check(&env, &account, &p, vec![&env, sig]), Ok(()));
    }
}

#[test]
fn rejects_a_signature_over_another_payload() {
    let env = Env::default();
    let account = deploy(&env, SignerKind::MlDsa65);
    let other = BytesN::from_array(&env, &[0x43; 32]);
    let sig = signature(&env, 0, SignerKind::MlDsa65, SEED, &other);
    assert!(check(&env, &account, &payload(&env), vec![&env, sig]).is_err());
}

#[test]
fn rejects_a_signature_from_another_key() {
    let env = Env::default();
    let account = deploy(&env, SignerKind::MlDsa65);
    let p = payload(&env);
    let sig = signature(&env, 0, SignerKind::MlDsa65, SEED_B, &p);
    assert!(check(&env, &account, &p, vec![&env, sig]).is_err());
}

#[test]
fn rejects_a_signature_made_without_the_context() {
    let env = Env::default();
    let account = deploy(&env, SignerKind::MlDsa65);
    let p = payload(&env);
    let raw = support::sign_with_context(Level::L65, SEED, &p.to_array(), b"");
    let sig = PqSignature {
        signer: SignerRef {
            id: 0,
            kind: SignerKind::MlDsa65,
        },
        sig: Bytes::from_slice(&env, &raw),
    };
    assert!(check(&env, &account, &p, vec![&env, sig]).is_err());
}

#[test]
fn reports_structural_errors() {
    let env = Env::default();
    let account = deploy(&env, SignerKind::MlDsa65);
    let p = payload(&env);
    let good = signature(&env, 0, SignerKind::MlDsa65, SEED, &p);

    assert_eq!(
        check(&env, &account, &p, Vec::new(&env)),
        Err(Ok(Error::NoSignatures))
    );

    let mut unknown = good.clone();
    unknown.signer.id = 5;
    assert_eq!(
        check(&env, &account, &p, vec![&env, unknown]),
        Err(Ok(Error::UnknownSigner))
    );

    let mut mismatch = good.clone();
    mismatch.signer.kind = SignerKind::MlDsa44;
    assert_eq!(
        check(&env, &account, &p, vec![&env, mismatch]),
        Err(Ok(Error::KindMismatch))
    );

    let mut short = good.clone();
    short.sig = short.sig.slice(1..);
    assert_eq!(
        check(&env, &account, &p, vec![&env, short]),
        Err(Ok(Error::BadLength))
    );

    assert_eq!(
        check(&env, &account, &p, vec![&env, good.clone(), good]),
        Err(Ok(Error::DuplicateSigner))
    );
}

#[test]
fn manages_signers() {
    let env = Env::default();
    env.mock_all_auths();
    let account = deploy(&env, SignerKind::MlDsa65);
    let client = PqAccountClient::new(&env, &account);

    let key = public_key(&env, SignerKind::MlDsa44, SEED_B);
    assert_eq!(client.add_signer(&SignerKind::MlDsa44, &key), 1);
    assert_eq!(client.signer_ids(), vec![&env, 0, 1]);
    assert_eq!(client.get_signer(&1).unwrap().public_key, key);

    client.remove_signer(&0);
    assert_eq!(client.signer_ids(), vec![&env, 1]);
    assert_eq!(client.get_signer(&0), None);
    assert_eq!(client.try_remove_signer(&1), Err(Ok(Error::LastSigner)));
    assert_eq!(client.try_remove_signer(&0), Err(Ok(Error::UnknownSigner)));

    // The new key now authorizes and the removed one does not.
    let p = payload(&env);
    let new = signature(&env, 1, SignerKind::MlDsa44, SEED_B, &p);
    assert_eq!(check(&env, &account, &p, vec![&env, new]), Ok(()));
    let old = signature(&env, 0, SignerKind::MlDsa65, SEED, &p);
    assert_eq!(
        check(&env, &account, &p, vec![&env, old]),
        Err(Ok(Error::UnknownSigner))
    );

    // Ids are never reused.
    assert_eq!(client.add_signer(&SignerKind::MlDsa44, &key), 2);
}

#[test]
fn enforces_the_signer_limit_and_key_length() {
    let env = Env::default();
    env.mock_all_auths();
    let account = deploy(&env, SignerKind::MlDsa44);
    let client = PqAccountClient::new(&env, &account);
    let key = public_key(&env, SignerKind::MlDsa44, SEED_B);

    assert_eq!(
        client.try_add_signer(&SignerKind::MlDsa65, &key),
        Err(Ok(Error::BadLength))
    );
    for _ in 1..pq_account::MAX_SIGNERS {
        client.add_signer(&SignerKind::MlDsa44, &key);
    }
    assert_eq!(
        client.try_add_signer(&SignerKind::MlDsa44, &key),
        Err(Ok(Error::TooManySigners))
    );
}

#[test]
fn signer_management_requires_the_account_signature() {
    let env = Env::default();
    let account = deploy(&env, SignerKind::MlDsa65);
    let client = PqAccountClient::new(&env, &account);
    let key = public_key(&env, SignerKind::MlDsa65, SEED_B);
    // No authorization entries at all.
    assert!(client.try_add_signer(&SignerKind::MlDsa65, &key).is_err());
    assert!(client.try_remove_signer(&0).is_err());
    assert_eq!(client.signer_ids(), vec![&env, 0]);
}
