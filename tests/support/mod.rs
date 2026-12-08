//! Test-only ML-DSA signing, using the pure-Rust `ml-dsa` crate (RustCrypto).
//! The contracts verify these signatures with the Soroban host implementation,
//! so every passing test is a cross-implementation check.
#![allow(dead_code)]

use ml_dsa::{Keypair, MlDsa44, MlDsa65, MlDsaParams, SigningKey};

pub const CONTEXT: &[u8] = b"latticesigner:v1";

#[derive(Clone, Copy)]
pub enum Level {
    L44,
    L65,
}

fn public_of<P: MlDsaParams>(seed: [u8; 32]) -> Vec<u8> {
    SigningKey::<P>::from_seed(&seed.into())
        .verifying_key()
        .encode()
        .to_vec()
}

fn sign_of<P: MlDsaParams>(seed: [u8; 32], message: &[u8], context: &[u8]) -> Vec<u8> {
    SigningKey::<P>::from_seed(&seed.into())
        .expanded_key()
        .sign_deterministic(message, context)
        .expect("context is shorter than 256 bytes")
        .encode()
        .to_vec()
}

pub fn public_key(level: Level, seed: [u8; 32]) -> Vec<u8> {
    match level {
        Level::L44 => public_of::<MlDsa44>(seed),
        Level::L65 => public_of::<MlDsa65>(seed),
    }
}

/// Deterministic FIPS 204 `ML-DSA.Sign` with an explicit context.
pub fn sign_with_context(level: Level, seed: [u8; 32], msg: &[u8], ctx: &[u8]) -> Vec<u8> {
    match level {
        Level::L44 => sign_of::<MlDsa44>(seed, msg, ctx),
        Level::L65 => sign_of::<MlDsa65>(seed, msg, ctx),
    }
}

pub fn sign(level: Level, seed: [u8; 32], message: &[u8]) -> Vec<u8> {
    sign_with_context(level, seed, message, CONTEXT)
}
