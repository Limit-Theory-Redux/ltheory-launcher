//! The post-quantum signature of a game release archive: ML-DSA-65 (FIPS 204), next to the archive's
//! minisign (Ed25519) signature. The game's release workflow writes it with its `release-signer`
//! tool as `<archive>.mldsa`; this reads it back the same way.
//!
//! The file is text: `ltr-release-signature-v1`, then one per line `algorithm: ML-DSA-65`,
//! `key: <key id>`, `asset: <archive name>`, `sha512: <archive hash>` and `signature: <base64>`.
//! The signature covers [`signed_message`] for the asset the launcher asked for and the hash of the
//! bytes it downloaded, so a signature for one platform's archive does not pass for another's.

use std::{io::Read, path::Path};

use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use ml_dsa::{EncodedSignature, EncodedVerifyingKey, MlDsa65, Signature, VerifyingKey};
use sha2::{Digest, Sha256, Sha512};

const SIGNATURE_FORMAT: &str = "ltr-release-signature-v1";
const SIGNATURE_CONTEXT: &[u8] = b"ltr-game-release";
const ALGORITHM: &str = "ML-DSA-65";
const PUBLIC_KEY_HEADER: &str = "ltr-mldsa65-public-v1";

pub type PublicKey = VerifyingKey<MlDsa65>;

/// Reads a public key in the release signer's text form.
pub fn decode_public_key(text: &str) -> Result<PublicKey, String> {
    let body = text
        .trim()
        .strip_prefix(PUBLIC_KEY_HEADER)
        .ok_or_else(|| "The post-quantum game signing key has an unknown format".to_string())?;
    BASE64
        .decode(body.trim())
        .ok()
        .and_then(|bytes| EncodedVerifyingKey::<MlDsa65>::try_from(bytes.as_slice()).ok())
        .map(|encoded| VerifyingKey::<MlDsa65>::decode(&encoded))
        .ok_or_else(|| "The post-quantum game signing key is malformed".to_string())
}

/// Checks that `signature_text` signs the archive at `archive_path` as `asset` with `key`.
pub fn verify(
    key: &PublicKey,
    archive_path: &Path,
    asset: &str,
    signature_text: &str,
) -> Result<(), String> {
    let mut lines = signature_text.lines();
    if lines.next() != Some(SIGNATURE_FORMAT) {
        return Err("The post-quantum game signature has an unknown format".to_string());
    }
    let mut field = |name: &str| {
        lines
            .next()
            .and_then(|line| line.strip_prefix(name)?.strip_prefix(": "))
            .ok_or_else(|| format!("The post-quantum game signature has no {name}"))
    };
    let (algorithm, key_id_text, signed_asset, digest, signature) = (
        field("algorithm")?,
        field("key")?,
        field("asset")?,
        field("sha512")?,
        field("signature")?,
    );
    if algorithm != ALGORITHM || key_id_text != key_id(key) {
        return Err(
            "The post-quantum game signature was made with a key this launcher does not trust"
                .to_string(),
        );
    }
    if signed_asset != asset {
        return Err(format!(
            "The post-quantum game signature is for {signed_asset}, not {asset}"
        ));
    }
    let actual = sha512_hex(archive_path)?;
    if digest != actual {
        return Err("The game archive does not match its post-quantum signature".to_string());
    }
    let signature = BASE64
        .decode(signature)
        .ok()
        .and_then(|bytes| EncodedSignature::<MlDsa65>::try_from(bytes.as_slice()).ok())
        .and_then(|encoded| Signature::<MlDsa65>::decode(&encoded))
        .ok_or_else(|| "The post-quantum game signature is malformed".to_string())?;
    if !key.verify_with_context(
        signed_message(asset, &actual).as_bytes(),
        SIGNATURE_CONTEXT,
        &signature,
    ) {
        return Err("Post-quantum game signature verification failed".to_string());
    }
    Ok(())
}

/// The message signed for an archive.
fn signed_message(asset: &str, sha512_hex: &str) -> String {
    format!("{SIGNATURE_FORMAT}\nasset: {asset}\nsha512: {sha512_hex}\n")
}

/// The first 8 bytes of the SHA-256 of the encoded public key, in hex.
fn key_id(key: &PublicKey) -> String {
    hex(&Sha256::digest(key.encode().as_slice())[..8])
}

fn sha512_hex(path: &Path) -> Result<String, String> {
    let mut file = std::fs::File::open(path)
        .map_err(|error| format!("Could not open the game archive for verification: {error}"))?;
    let mut hasher = Sha512::new();
    let mut buffer = vec![0_u8; 1 << 20];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|error| format!("Could not verify the game archive: {error}"))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex(&hasher.finalize()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ml_dsa::{Seed, SigningKey};

    /// Made by the game's `release-signer` with a throwaway key: `test-archive.bin` signed as
    /// `ltheory-linux.zip`. Checks that both sides agree on the format.
    const SIGNER_PUBLIC_KEY: &str = include_str!("../tests/fixtures/release-signer.mldsa.pub");
    const SIGNER_SIGNATURE: &str = include_str!("../tests/fixtures/ltheory-linux.zip.mldsa");
    const SIGNER_ARCHIVE: &[u8] = include_bytes!("../tests/fixtures/test-archive.bin");

    fn archive(contents: &[u8]) -> tempfile::NamedTempFile {
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), contents).unwrap();
        file
    }

    fn sign(seed: u8, asset: &str, contents: &[u8]) -> (PublicKey, String) {
        let key = SigningKey::<MlDsa65>::from_seed(&Seed::from([seed; 32]));
        let verifying_key = key.expanded_key().verifying_key();
        let digest = hex(&Sha512::digest(contents));
        let signature = key
            .expanded_key()
            .sign_deterministic(signed_message(asset, &digest).as_bytes(), SIGNATURE_CONTEXT)
            .unwrap();
        let text = format!(
            "{SIGNATURE_FORMAT}\nalgorithm: {ALGORITHM}\nkey: {}\nasset: {asset}\nsha512: {digest}\nsignature: {}\n",
            key_id(&verifying_key),
            BASE64.encode(signature.encode().as_slice())
        );
        (verifying_key, text)
    }

    #[test]
    fn accepts_a_signature_made_by_the_release_signer() {
        let key = decode_public_key(SIGNER_PUBLIC_KEY).unwrap();
        let file = archive(SIGNER_ARCHIVE);
        verify(&key, file.path(), "ltheory-linux.zip", SIGNER_SIGNATURE).unwrap();
    }

    #[test]
    fn rejects_tampering_other_assets_and_other_keys() {
        let (key, text) = sign(1, "ltheory-linux.zip", b"archive");
        verify(&key, archive(b"archive").path(), "ltheory-linux.zip", &text).unwrap();

        assert!(verify(
            &key,
            archive(b"tampered").path(),
            "ltheory-linux.zip",
            &text
        )
        .is_err());
        assert!(verify(&key, archive(b"archive").path(), "ltheory-macos.zip", &text).is_err());
        let (other_key, _) = sign(2, "ltheory-linux.zip", b"archive");
        assert!(verify(
            &other_key,
            archive(b"archive").path(),
            "ltheory-linux.zip",
            &text
        )
        .is_err());

        // A forged hash line, or a flipped signature byte, does not verify either.
        let forged = text.replace(
            &hex(&Sha512::digest(b"archive")),
            &hex(&Sha512::digest(b"tampered")),
        );
        assert!(verify(
            &key,
            archive(b"tampered").path(),
            "ltheory-linux.zip",
            &forged
        )
        .is_err());
        let signature_line = text.lines().last().unwrap();
        let mut bytes = BASE64
            .decode(signature_line.strip_prefix("signature: ").unwrap())
            .unwrap();
        bytes[10] ^= 1;
        let flipped = text.replace(
            signature_line,
            &format!("signature: {}", BASE64.encode(&bytes)),
        );
        assert!(verify(
            &key,
            archive(b"archive").path(),
            "ltheory-linux.zip",
            &flipped
        )
        .is_err());
        assert!(verify(&key, archive(b"archive").path(), "ltheory-linux.zip", "").is_err());
    }
}
