//! Cryptographic SHA-256 digesting, canonical Ed25519 manifest signing &
//! verification, and monotonic `pack_version` anti-rollback enforcement.

use ed25519_dalek::{Signature, Signer, SigningKey};
use sirkaf_safety::IsoDateUtc;

use crate::schema::{
    compute_sha256_bytes, KbError, PackManifest, VerifierKeyConfig, KB_SCHEMA_VERSION,
};

/// Encodes raw bytes to lowercase hexadecimal without external crate dependencies.
#[must_use]
pub fn encode_hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// Decodes an even-length ASCII hexadecimal string into raw bytes.
pub fn decode_hex(raw: &str) -> Result<Vec<u8>, KbError> {
    let bytes = raw.as_bytes();
    if !bytes.len().is_multiple_of(2) {
        return Err(KbError::InvalidHexEncoding);
    }
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0;
    while i < bytes.len() {
        let hi = hex_nibble(bytes[i])?;
        let lo = hex_nibble(bytes[i + 1])?;
        out.push((hi << 4) | lo);
        i += 2;
    }
    Ok(out)
}

fn hex_nibble(b: u8) -> Result<u8, KbError> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(KbError::InvalidHexEncoding),
    }
}

/// Constant-time equality check over fixed-size digests.
fn ct_eq_32(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff = 0_u8;
    for i in 0..32 {
        diff |= a[i] ^ b[i];
    }
    diff == 0
}

/// Domain-separated canonical byte sequence signed by Ed25519 for a pack manifest.
#[must_use]
pub fn canonical_manifest_payload(
    pack_version: u64,
    schema_version: u32,
    created_utc: IsoDateUtc,
    doc_count: u32,
    pack_sha256_hex: &str,
) -> Vec<u8> {
    format!(
        "sirkaf-pack-manifest-v1\npack_version={pack_version}\nschema_version={schema_version}\ncreated_utc={created_utc}\ndoc_count={doc_count}\npack_sha256={}\n",
        pack_sha256_hex.to_ascii_lowercase()
    )
    .into_bytes()
}

/// Produces a signed [`PackManifest`] for a compiled `.pack` byte payload.
#[must_use]
pub fn sign_pack_manifest(
    signing_key: &SigningKey,
    pack_bytes: &[u8],
    pack_version: u64,
    created_utc: IsoDateUtc,
    doc_count: u32,
) -> PackManifest {
    let sha = compute_sha256_bytes(pack_bytes);
    let sha_hex = encode_hex_lower(&sha);
    let payload = canonical_manifest_payload(
        pack_version,
        KB_SCHEMA_VERSION,
        created_utc,
        doc_count,
        &sha_hex,
    );
    let sig: Signature = signing_key.sign(&payload);
    PackManifest {
        pack_version,
        schema_version: KB_SCHEMA_VERSION,
        created_utc,
        doc_count,
        pack_sha256_hex: sha_hex,
        ed25519_signature_hex: encode_hex_lower(&sig.to_bytes()),
    }
}

/// Signs a `.pack` byte payload using a 64-hex-char (32-byte) Ed25519 signing seed.
pub fn sign_pack_manifest_from_seed_hex(
    signing_seed_hex: &str,
    pack_bytes: &[u8],
    pack_version: u64,
    created_utc: IsoDateUtc,
    doc_count: u32,
) -> Result<(PackManifest, String), KbError> {
    let seed_vec = decode_hex(signing_seed_hex.trim())?;
    let seed: [u8; 32] = seed_vec
        .try_into()
        .map_err(|_| KbError::InvalidVerifyingKey)?;
    let signing_key = SigningKey::from_bytes(&seed);
    let pubkey_hex = encode_hex_lower(&signing_key.verifying_key().to_bytes());
    let manifest = sign_pack_manifest(
        &signing_key,
        pack_bytes,
        pack_version,
        created_utc,
        doc_count,
    );
    Ok((manifest, pubkey_hex))
}

/// Parses a 64-hex-char Ed25519 verifying key into [`VerifierKeyConfig`].
pub fn verifier_key_from_hex(pubkey_hex: &str) -> Result<VerifierKeyConfig, KbError> {
    let bytes_vec = decode_hex(pubkey_hex.trim())?;
    let verifying_key_bytes: [u8; 32] = bytes_vec
        .try_into()
        .map_err(|_| KbError::InvalidVerifyingKey)?;
    let cfg = VerifierKeyConfig {
        verifying_key_bytes,
    };
    let _ = cfg.verifying_key()?;
    Ok(cfg)
}

/// Verifies schema compatibility, anti-rollback monotonicity, SHA-256 integrity,
/// and strict Ed25519 signature authenticity against `key_cfg`.
pub fn verify_pack_and_manifest(
    pack_bytes: &[u8],
    manifest: &PackManifest,
    key_cfg: VerifierKeyConfig,
    current_active_version: Option<u64>,
) -> Result<(), KbError> {
    if manifest.schema_version != KB_SCHEMA_VERSION {
        return Err(KbError::SchemaVersionMismatch {
            expected: KB_SCHEMA_VERSION,
            actual: manifest.schema_version,
        });
    }

    if manifest.pack_version == 0 {
        return Err(KbError::RollbackRejected {
            candidate: manifest.pack_version,
            active: current_active_version.unwrap_or(0),
        });
    }

    if let Some(active) = current_active_version {
        if manifest.pack_version <= active {
            return Err(KbError::RollbackRejected {
                candidate: manifest.pack_version,
                active,
            });
        }
    }

    // 1. Verify SHA-256 digest of `.pack` payload
    let expected_sha_vec = decode_hex(&manifest.pack_sha256_hex)?;
    let expected_sha: [u8; 32] = expected_sha_vec
        .try_into()
        .map_err(|_| KbError::DigestMismatch)?;
    let actual_sha = compute_sha256_bytes(pack_bytes);
    if !ct_eq_32(&actual_sha, &expected_sha) {
        return Err(KbError::DigestMismatch);
    }

    // 2. Verify strict Ed25519 signature over canonical manifest payload
    let sig_vec = decode_hex(&manifest.ed25519_signature_hex)?;
    let sig_bytes: [u8; 64] = sig_vec
        .try_into()
        .map_err(|_| KbError::SignatureVerificationFailed)?;
    let signature = Signature::from_bytes(&sig_bytes);
    let verifying_key = key_cfg.verifying_key()?;
    let payload = canonical_manifest_payload(
        manifest.pack_version,
        manifest.schema_version,
        manifest.created_utc,
        manifest.doc_count,
        &manifest.pack_sha256_hex,
    );

    verifying_key
        .verify_strict(&payload, &signature)
        .map_err(|_| KbError::SignatureVerificationFailed)?;

    Ok(())
}
