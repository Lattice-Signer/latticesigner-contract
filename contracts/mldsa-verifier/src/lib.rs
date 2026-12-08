//! `mldsa-verifier`: an ML-DSA verifier for OpenZeppelin Stellar smart accounts.
//!
//! It exposes the three functions of the `Verifier` trait of `stellar-accounts`
//! 0.8.0 (`verify`, `canonicalize_key`, `batch_canonicalize_key`), so a smart
//! account can register `Signer::External(verifier, key_data)`.
//!
//! `stellar-accounts` limits `key_data` to 256 bytes (`MAX_EXTERNAL_KEY_SIZE`),
//! which is far below an ML-DSA public key (1312 or 1952 bytes). The verifier
//! therefore keeps public keys itself and `key_data` is the 32-byte key id
//! `sha256(kind || public_key)`. Because the id is a hash of the content,
//! registration can be open to anyone: an entry can never be replaced by a
//! different key.
//!
//! The contract has no administrator and no upgrade function.
#![no_std]

pub use lattice_mldsa::{Signer, SignerKind, CONTEXT};
use lattice_mldsa::{TTL_EXTEND_TO, TTL_THRESHOLD};
use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, panic_with_error, Bytes,
    BytesN, Env, Vec,
};

#[contracttype]
enum DataKey {
    /// Registered public key by key id (persistent).
    Key(BytesN<32>),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// No public key is registered under this key id.
    UnknownKey = 1,
    /// Public key, message hash or signature has the wrong length.
    BadLength = 2,
}

#[contractevent]
pub struct KeyRegistered {
    #[topic]
    pub key_id: BytesN<32>,
    pub kind: SignerKind,
}

fn compute_key_id(env: &Env, kind: SignerKind, public_key: &Bytes) -> BytesN<32> {
    let mut preimage = Bytes::from_array(env, &[kind as u8]);
    preimage.append(public_key);
    env.crypto().sha256(&preimage).to_bytes()
}

/// Loads a key and extends its TTL and the contract's.
fn load(env: &Env, key_id: &BytesN<32>) -> Signer {
    let key = DataKey::Key(key_id.clone());
    let signer: Signer = env
        .storage()
        .persistent()
        .get(&key)
        .unwrap_or_else(|| panic_with_error!(env, Error::UnknownKey));
    env.storage()
        .persistent()
        .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
    env.storage()
        .instance()
        .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
    signer
}

#[contract]
pub struct MlDsaVerifier;

#[contractimpl]
impl MlDsaVerifier {
    /// Stores a public key and returns its key id. Anyone may call this, and
    /// registering the same key again only extends its lifetime.
    pub fn register_key(env: Env, kind: SignerKind, public_key: Bytes) -> BytesN<32> {
        if public_key.len() != kind.public_key_len() {
            panic_with_error!(&env, Error::BadLength);
        }
        let key_id = compute_key_id(&env, kind, &public_key);
        let key = DataKey::Key(key_id.clone());
        if !env.storage().persistent().has(&key) {
            env.storage()
                .persistent()
                .set(&key, &Signer { kind, public_key });
            KeyRegistered {
                key_id: key_id.clone(),
                kind,
            }
            .publish(&env);
        }
        load(&env, &key_id);
        key_id
    }

    /// Returns the public key registered under `key_id`, if any.
    pub fn get_key(env: Env, key_id: BytesN<32>) -> Option<Signer> {
        env.storage().persistent().get(&DataKey::Key(key_id))
    }

    /// `Verifier::verify`. `hash` is the 32-byte digest the smart account asks
    /// its signers to sign, `key_data` is a key id and `sig_data` the raw
    /// ML-DSA signature made under [`CONTEXT`]. Returns `true`, or traps.
    pub fn verify(env: Env, hash: Bytes, key_data: BytesN<32>, sig_data: Bytes) -> bool {
        let signer = load(&env, &key_data);
        let digest: BytesN<32> = hash
            .try_into()
            .unwrap_or_else(|_| panic_with_error!(&env, Error::BadLength));
        if sig_data.len() != signer.kind.signature_len() {
            panic_with_error!(&env, Error::BadLength);
        }
        lattice_mldsa::verify(&env, &signer, &digest, &sig_data);
        true
    }

    /// `Verifier::canonicalize_key`. A key id is already canonical. Traps for an
    /// unregistered id, so a smart account cannot add a signer that could never
    /// sign.
    pub fn canonicalize_key(env: Env, key_data: BytesN<32>) -> Bytes {
        load(&env, &key_data);
        key_data.into()
    }

    /// `Verifier::batch_canonicalize_key`.
    pub fn batch_canonicalize_key(env: Env, key_data: Vec<BytesN<32>>) -> Vec<Bytes> {
        let mut out = Vec::new(&env);
        for key_id in key_data.iter() {
            out.push_back(Self::canonicalize_key(env.clone(), key_id));
        }
        out
    }
}
