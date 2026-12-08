//! Shared pieces of the Lattice Signer contracts: the signer kinds, their FIPS
//! 204 sizes, the signing context, and the dispatch to the Protocol 30 ML-DSA
//! host functions (CAP-0087). No cryptography is implemented here.
#![no_std]

use soroban_sdk::{contracttype, Bytes, BytesN, Env};

/// Domain separation string passed to ML-DSA verification (FIPS 204 context).
pub const CONTEXT: &[u8] = b"latticesigner:v1";

/// ML-DSA-44 public key length in bytes (FIPS 204).
pub const MLDSA44_PK_LEN: u32 = 1312;
/// ML-DSA-44 signature length in bytes (FIPS 204).
pub const MLDSA44_SIG_LEN: u32 = 2420;
/// ML-DSA-65 public key length in bytes (FIPS 204).
pub const MLDSA65_PK_LEN: u32 = 1952;
/// ML-DSA-65 signature length in bytes (FIPS 204).
pub const MLDSA65_SIG_LEN: u32 = 3309;

/// Ledgers in a day at 5-second closes.
pub const DAY_LEDGERS: u32 = 17_280;
/// Extend storage entries to about 30 days of life ...
pub const TTL_EXTEND_TO: u32 = 30 * DAY_LEDGERS;
/// ... whenever less than about 29 days remain.
pub const TTL_THRESHOLD: u32 = 29 * DAY_LEDGERS;

/// ML-DSA parameter set of a key. Encoded on chain as a `u32`.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SignerKind {
    MlDsa44 = 0,
    MlDsa65 = 1,
}

/// A public key together with its parameter set.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Signer {
    pub kind: SignerKind,
    pub public_key: Bytes,
}

impl SignerKind {
    /// Encoded public key length for this parameter set.
    pub fn public_key_len(self) -> u32 {
        match self {
            SignerKind::MlDsa44 => MLDSA44_PK_LEN,
            SignerKind::MlDsa65 => MLDSA65_PK_LEN,
        }
    }

    /// Encoded signature length for this parameter set.
    pub fn signature_len(self) -> u32 {
        match self {
            SignerKind::MlDsa44 => MLDSA44_SIG_LEN,
            SignerKind::MlDsa65 => MLDSA65_SIG_LEN,
        }
    }
}

/// Verifies `signature` over the 32-byte `payload` under [`CONTEXT`].
///
/// The caller must have checked the key and signature lengths. The host traps,
/// failing the transaction, if the signature is invalid.
pub fn verify(env: &Env, signer: &Signer, payload: &BytesN<32>, signature: &Bytes) {
    let message: Bytes = payload.clone().into();
    let context = Bytes::from_slice(env, CONTEXT);
    match signer.kind {
        SignerKind::MlDsa44 => env.crypto().ml_dsa_44_verify(
            &to_fixed(&signer.public_key),
            &message,
            &to_fixed(signature),
            &context,
        ),
        SignerKind::MlDsa65 => env.crypto().ml_dsa_65_verify(
            &to_fixed(&signer.public_key),
            &message,
            &to_fixed(signature),
            &context,
        ),
    }
}

fn to_fixed<const N: usize>(bytes: &Bytes) -> BytesN<N> {
    bytes
        .clone()
        .try_into()
        .unwrap_or_else(|_| panic!("length checked by caller"))
}
