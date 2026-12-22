use std::fmt;
use std::io::{Read, Seek};
use std::str::FromStr;

use age::secrecy::{ExposeSecret, SecretString};
use minisign::{
    ErrorKind, KeyAlgorithm, KeyPair, PublicKey, PublicKeyBox, SecretKey, SecretKeyBox,
    SignatureBox,
};

use crate::check_code::check_code;
use crate::error::{Error, Result};
use crate::key_file::{close_key, open_key};
use crate::password::Password;

const NOTE_LIMIT: usize = 1000;

/// Signs content. Keep it secret: whoever has it can sign in your name.
pub struct SigningKey(SecretKey);

impl SigningKey {
    /// # Panics
    ///
    /// When the system has no source of randomness.
    pub fn generate() -> Self {
        let pair = KeyPair::generate_unencrypted_keypair(KeyAlgorithm::Ed25519)
            .expect("the system provides randomness");
        Self(pair.sk)
    }

    /// Reads a saved signing key. The password is needed when it was saved with one.
    pub fn parse(text: &str, password: Option<&Password>) -> Result<Self> {
        let plain = open_key(text, password)?;
        SecretKeyBox::from_string(plain.expose_secret().trim_start())
            .and_then(SecretKeyBox::into_unencrypted_secret_key)
            .ok()
            .filter(|key| key.algorithm() == KeyAlgorithm::Ed25519)
            .map(Self)
            .ok_or(Error::NotSigningKey)
    }

    /// The text to save. With a password, someone who finds the file still cannot use it.
    pub fn export(&self, password: Option<&Password>) -> Result<SecretString> {
        let text = self
            .0
            .to_box(Some("Arke signing key. Keep it secret."))
            .map_err(|_| Error::NotSigningKey)?;
        close_key(String::from(text).into(), password)
    }

    /// The public half, for the people who check signatures.
    pub fn verifying_key(&self) -> Result<VerifyingKey> {
        PublicKey::from_secret_key(&self.0)
            .map(VerifyingKey)
            .map_err(|_| Error::NotSigningKey)
    }
}

impl fmt::Debug for SigningKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SigningKey(..)")
    }
}

/// The public signing key of a person: tells whether they signed something. Safe to share.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifyingKey(PublicKey);

impl VerifyingKey {
    /// Digits to compare with the signer, to know that this really is their key.
    pub fn check_code(&self) -> String {
        check_code(&self.to_string())
    }
}

impl fmt::Display for VerifyingKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0.to_base64())
    }
}

impl FromStr for VerifyingKey {
    type Err = Error;

    /// Reads the key alone, or a minisign public key file with its comment line.
    fn from_str(text: &str) -> Result<Self> {
        let text = text.trim();
        let key = if text.contains('\n') {
            PublicKeyBox::from_string(text).and_then(PublicKeyBox::into_public_key)
        } else {
            PublicKey::from_base64(text)
        };
        key.ok()
            .filter(|key| key.algorithm() == KeyAlgorithm::Ed25519)
            .map(Self)
            .ok_or(Error::NotVerifyingKey)
    }
}

/// Signs content and gives the signature, which is kept next to it. The content stays readable for
/// everyone. The note is part of the signature, such as a date or a file name, and can be empty.
pub fn sign(content: impl Read, key: &SigningKey, note: &str) -> Result<String> {
    if note.len() > NOTE_LIMIT || note.chars().any(char::is_control) {
        return Err(Error::InvalidNote);
    }
    minisign::sign(None, &key.0, content, Some(note), Some("Arke signature"))
        .map(SignatureBox::into_string)
        .map_err(|error| match error.kind() {
            ErrorKind::Misc => Error::InvalidNote,
            ErrorKind::Io => Error::Io(std::io::Error::other(error)),
            _ => Error::NotSigningKey,
        })
}

/// Checks that the owner of `key` signed exactly this content, and gives the note they signed
/// with it.
pub fn check(content: impl Read + Seek, signature: &str, key: &VerifyingKey) -> Result<String> {
    let signature =
        SignatureBox::from_string(signature.trim_start()).map_err(|_| Error::NotSignature)?;
    if signature.algorithm() != key.0.algorithm() || signature.keynum() != key.0.keynum() {
        return Err(Error::WrongSigner);
    }
    minisign::verify(&key.0, &signature, content, true, false, false).map_err(
        |error| match error.kind() {
            ErrorKind::Io => Error::Io(std::io::Error::other(error)),
            _ => Error::Changed,
        },
    )?;
    signature.trusted_comment().map_err(|_| Error::NotSignature)
}
