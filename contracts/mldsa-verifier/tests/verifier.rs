//! Direct tests of the verifier's functions on the Soroban host.

#[path = "../../../tests/support/mod.rs"]
mod support;

use mldsa_verifier::{Error, MlDsaVerifier, MlDsaVerifierClient, SignerKind};
use soroban_sdk::{vec, Bytes, BytesN, Env};
use support::Level;

const SEED: [u8; 32] = [5; 32];
const HASH: [u8; 32] = [0x5a; 32];

fn setup(env: &Env) -> MlDsaVerifierClient<'_> {
    MlDsaVerifierClient::new(env, &env.register(MlDsaVerifier, ()))
}

#[test]
fn registers_once_and_verifies_both_parameter_sets() {
    let env = Env::default();
    let client = setup(&env);
    for (kind, level) in [
        (SignerKind::MlDsa44, Level::L44),
        (SignerKind::MlDsa65, Level::L65),
    ] {
        let public_key = Bytes::from_slice(&env, &support::public_key(level, SEED));
        let key_id = client.register_key(&kind, &public_key);
        assert_eq!(client.register_key(&kind, &public_key), key_id);

        let mut preimage = Bytes::from_array(&env, &[kind as u8]);
        preimage.append(&public_key);
        assert_eq!(key_id, env.crypto().sha256(&preimage).to_bytes());
        assert_eq!(client.get_key(&key_id).unwrap().public_key, public_key);

        let hash = Bytes::from_array(&env, &HASH);
        let signature = Bytes::from_slice(&env, &support::sign(level, SEED, &HASH));
        assert!(client.verify(&hash, &key_id, &signature));

        let forged = Bytes::from_slice(&env, &support::sign(level, [6; 32], &HASH));
        assert!(client.try_verify(&hash, &key_id, &forged).is_err());

        let canonical = Bytes::from(key_id.clone());
        assert_eq!(client.canonicalize_key(&key_id), canonical);
        assert_eq!(
            client.batch_canonicalize_key(&vec![&env, key_id]),
            vec![&env, canonical]
        );
    }
}

#[test]
fn rejects_unknown_keys_and_bad_lengths() {
    let env = Env::default();
    let client = setup(&env);
    let short = Bytes::from_array(&env, &[1; 100]);
    assert_eq!(
        client.try_register_key(&SignerKind::MlDsa44, &short),
        Err(Ok(Error::BadLength.into()))
    );
    let unknown = BytesN::from_array(&env, &[0xcc; 32]);
    assert_eq!(client.get_key(&unknown), None);
    assert_eq!(
        client.try_canonicalize_key(&unknown),
        Err(Ok(Error::UnknownKey.into()))
    );

    let public_key = Bytes::from_slice(&env, &support::public_key(Level::L44, SEED));
    let key_id = client.register_key(&SignerKind::MlDsa44, &public_key);
    let signature = Bytes::from_slice(&env, &support::sign(Level::L44, SEED, &HASH));
    assert_eq!(
        client.try_verify(&Bytes::from_array(&env, &[0; 31]), &key_id, &signature),
        Err(Ok(Error::BadLength.into()))
    );
    assert_eq!(
        client.try_verify(
            &Bytes::from_array(&env, &HASH),
            &key_id,
            &signature.slice(1..)
        ),
        Err(Ok(Error::BadLength.into()))
    );
}
