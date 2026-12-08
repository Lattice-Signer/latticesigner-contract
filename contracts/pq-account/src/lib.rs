//! `pq-account`: a minimal Soroban smart account that authorizes with ML-DSA.
//!
//! The account implements [`CustomAccountInterface`]. A transaction that needs
//! this account's authorization carries a `Vec<PqSignature>`; each entry names a
//! registered signer by id and carries an ML-DSA signature over the 32-byte
//! Soroban authorization payload hash. Verification uses the Protocol 30 host
//! functions behind `env.crypto().ml_dsa_44_verify` / `ml_dsa_65_verify`
//! (CAP-0087). No cryptography is implemented in this crate.
//!
//! Security properties:
//! * The signed message is exactly the 32-byte `signature_payload` (it commits
//!   to the network, the contract invocation tree, the nonce and the signature
//!   expiration ledger), so Soroban's nonce and expiration give replay protection.
//! * Every signature is made under the fixed context [`CONTEXT`], so the same
//!   key cannot be tricked into signing for another protocol.
//! * Public keys live in persistent storage keyed by a small id; only the id
//!   travels in the transaction.
//!
//! Policy: any ONE registered signer authorizes any operation, including adding
//! and removing signers. There is no threshold or per-context restriction.
#![no_std]

pub use lattice_mldsa::{
    Signer, SignerKind, CONTEXT, MLDSA44_PK_LEN, MLDSA44_SIG_LEN, MLDSA65_PK_LEN, MLDSA65_SIG_LEN,
};
use lattice_mldsa::{TTL_EXTEND_TO, TTL_THRESHOLD};
use soroban_sdk::{
    auth::{Context, CustomAccountInterface},
    contract, contracterror, contractevent, contractimpl, contracttype,
    crypto::Hash,
    Bytes, Env, Map, Vec,
};

/// Maximum signers per account; keeps `__check_auth` bounded.
pub const MAX_SIGNERS: u32 = 8;

/// Reference to a registered signer, as carried in a signature.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SignerRef {
    pub id: u32,
    pub kind: SignerKind,
}

/// One signature in the `__check_auth` signature list.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PqSignature {
    pub signer: SignerRef,
    pub sig: Bytes,
}

#[contracttype]
enum DataKey {
    /// Next signer id to hand out (instance).
    NextId,
    /// Ids of live signers (instance).
    Ids,
    /// Signer by id (persistent).
    Signer(u32),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// No signatures were supplied.
    NoSignatures = 1,
    /// A signature references a signer id that is not registered.
    UnknownSigner = 2,
    /// The signature's kind does not match the registered signer's kind.
    KindMismatch = 3,
    /// The same signer id appears twice in one signature list.
    DuplicateSigner = 4,
    /// Public key or signature has the wrong length for its kind.
    BadLength = 5,
    /// The signer limit has been reached.
    TooManySigners = 6,
    /// Removing the signer would leave the account with none.
    LastSigner = 7,
}

#[contractevent]
pub struct SignerAdded {
    #[topic]
    pub id: u32,
    pub kind: SignerKind,
}

#[contractevent]
pub struct SignerRemoved {
    #[topic]
    pub id: u32,
}

/// Keeps the contract instance and code alive alongside the signer entries.
fn extend_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
}

fn load_ids(env: &Env) -> Vec<u32> {
    env.storage()
        .instance()
        .get(&DataKey::Ids)
        .unwrap_or_else(|| Vec::new(env))
}

fn register(env: &Env, kind: SignerKind, public_key: Bytes) -> Result<u32, Error> {
    if public_key.len() != kind.public_key_len() {
        return Err(Error::BadLength);
    }
    let mut ids = load_ids(env);
    if ids.len() >= MAX_SIGNERS {
        return Err(Error::TooManySigners);
    }
    let id: u32 = env.storage().instance().get(&DataKey::NextId).unwrap_or(0);
    ids.push_back(id);
    env.storage().instance().set(&DataKey::NextId, &(id + 1));
    env.storage().instance().set(&DataKey::Ids, &ids);
    let key = DataKey::Signer(id);
    env.storage()
        .persistent()
        .set(&key, &Signer { kind, public_key });
    env.storage()
        .persistent()
        .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
    extend_instance(env);
    SignerAdded { id, kind }.publish(env);
    Ok(id)
}

#[contract]
pub struct PqAccount;

#[contractimpl]
impl PqAccount {
    /// Creates the account with its first signer (id 0).
    pub fn __constructor(env: Env, kind: SignerKind, public_key: Bytes) -> Result<(), Error> {
        register(&env, kind, public_key)?;
        Ok(())
    }

    /// Registers another signer and returns its id. Requires the account's own
    /// authorization, i.e. a valid signature from an existing signer.
    pub fn add_signer(env: Env, kind: SignerKind, public_key: Bytes) -> Result<u32, Error> {
        env.current_contract_address().require_auth();
        register(&env, kind, public_key)
    }

    /// Removes a signer. Requires the account's own authorization. The last
    /// remaining signer cannot be removed.
    pub fn remove_signer(env: Env, id: u32) -> Result<(), Error> {
        env.current_contract_address().require_auth();
        let ids = load_ids(&env);
        let pos = ids.first_index_of(id).ok_or(Error::UnknownSigner)?;
        if ids.len() <= 1 {
            return Err(Error::LastSigner);
        }
        let mut ids = ids;
        ids.remove(pos);
        env.storage().instance().set(&DataKey::Ids, &ids);
        env.storage().persistent().remove(&DataKey::Signer(id));
        extend_instance(&env);
        SignerRemoved { id }.publish(&env);
        Ok(())
    }

    /// Returns a registered signer, if any.
    pub fn get_signer(env: Env, id: u32) -> Option<Signer> {
        env.storage().persistent().get(&DataKey::Signer(id))
    }

    /// Ids of all registered signers.
    pub fn signer_ids(env: Env) -> Vec<u32> {
        load_ids(&env)
    }
}

#[contractimpl]
impl CustomAccountInterface for PqAccount {
    type Signature = Vec<PqSignature>;
    type Error = Error;

    fn __check_auth(
        env: Env,
        signature_payload: Hash<32>,
        signatures: Vec<PqSignature>,
        _auth_contexts: Vec<Context>,
    ) -> Result<(), Error> {
        if signatures.is_empty() {
            return Err(Error::NoSignatures);
        }
        let payload = signature_payload.to_bytes();
        let mut seen: Map<u32, ()> = Map::new(&env);

        for entry in signatures.iter() {
            let id = entry.signer.id;
            if seen.contains_key(id) {
                return Err(Error::DuplicateSigner);
            }
            seen.set(id, ());

            let key = DataKey::Signer(id);
            let signer: Signer = env
                .storage()
                .persistent()
                .get(&key)
                .ok_or(Error::UnknownSigner)?;
            if signer.kind != entry.signer.kind {
                return Err(Error::KindMismatch);
            }
            if entry.sig.len() != signer.kind.signature_len() {
                return Err(Error::BadLength);
            }
            // The host traps, failing the authorization, on an invalid signature.
            lattice_mldsa::verify(&env, &signer, &payload, &entry.sig);
            env.storage()
                .persistent()
                .extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
        }
        extend_instance(&env);
        Ok(())
    }
}
