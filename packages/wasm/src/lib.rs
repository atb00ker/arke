//! `arke` for web pages. Everything runs inside the page: no function here can reach the network.
//!
//! Working with a password takes up to a few seconds and 128 MiB to 1 GiB of memory, during which
//! the page would freeze. Call this module from a Web Worker.
//!
//! Every failure is a JavaScript `Error` with a message for the person and a stable `code`, the
//! one of `arke::Error::code`.

use std::io::Cursor;

use arke::{
    Effort, ExposeSecret, KeyFile, Lock, Needed, Password, Protection, Secret, SigningKey,
    VerifyingKey,
};
use js_sys::{Error, Reflect};
use wasm_bindgen::prelude::*;

/// Room for what protecting adds, so that the memory of a large file is taken once and not doubled
/// while it grows: 16 bytes for each 64 KiB, and the beginning with its locks.
const ROOM_SHARE: usize = 4096;
const ROOM: usize = 64 * 1024;

type Result<T> = std::result::Result<T, Error>;

#[wasm_bindgen(js_name = generatePassword)]
pub fn generate_password() -> String {
    Password::generate().expose().to_owned()
}

/// Whether a password is hard enough to guess. Protecting refuses one that is not.
#[wasm_bindgen(js_name = isStrongPassword)]
pub fn is_strong_password(password: &str) -> bool {
    Password::new(password).is_strong()
}

#[wasm_bindgen(js_name = Effort)]
#[derive(Clone, Copy, Debug)]
pub enum EffortChoice {
    Faster,
    Balanced,
    Stronger,
}

impl From<EffortChoice> for Effort {
    fn from(choice: EffortChoice) -> Self {
        match choice {
            EffortChoice::Faster => Self::Faster,
            EffortChoice::Balanced => Self::Balanced,
            EffortChoice::Stronger => Self::Stronger,
        }
    }
}

#[wasm_bindgen(js_name = protectWithPassword)]
pub fn protect_with_password(
    text: &str,
    password: &str,
    effort: Option<EffortChoice>,
) -> Result<String> {
    arke::protect_text(text, &password_protection(password, effort)).map_err(to_error)
}

#[wasm_bindgen(js_name = protectWithLocks)]
pub fn protect_with_locks(text: &str, locks: Vec<String>) -> Result<String> {
    lock_protection(&locks)
        .and_then(|protection| arke::protect_text(text, &protection))
        .map_err(to_error)
}

/// Protects a file. The page holds all of it in memory, so it has to limit the size.
#[wasm_bindgen(js_name = protectFileWithPassword)]
pub fn protect_file_with_password(
    content: &[u8],
    password: &str,
    effort: Option<EffortChoice>,
) -> Result<Vec<u8>> {
    protect_file(content, &password_protection(password, effort)).map_err(to_error)
}

#[wasm_bindgen(js_name = protectFileWithLocks)]
pub fn protect_file_with_locks(content: &[u8], locks: Vec<String>) -> Result<Vec<u8>> {
    lock_protection(&locks)
        .and_then(|protection| protect_file(content, &protection))
        .map_err(to_error)
}

/// Whether a protected text needs a key file to open. Otherwise it needs a password.
#[wasm_bindgen(js_name = needsKeyFile)]
pub fn needs_key_file(text: &str) -> Result<bool> {
    arke::needed_text(text)
        .map(|needed| needed == Needed::KeyFile)
        .map_err(to_error)
}

/// The same for a protected file, of which the beginning is enough.
#[wasm_bindgen(js_name = fileNeedsKeyFile)]
pub fn file_needs_key_file(start: &[u8]) -> Result<bool> {
    arke::needed(start)
        .map(|needed| needed == Needed::KeyFile)
        .map_err(to_error)
}

#[wasm_bindgen(js_name = openWithPassword)]
pub fn open_with_password(text: &str, password: &str) -> Result<String> {
    arke::open_text(text, &Secret::from(Password::new(password))).map_err(to_error)
}

/// The password is the one the key file was saved with, if any.
#[wasm_bindgen(js_name = openWithKeyFile)]
pub fn open_with_key_file(
    text: &str,
    key_file: &str,
    key_password: Option<String>,
) -> Result<String> {
    KeyFile::parse(key_file, to_password(key_password).as_ref())
        .and_then(|key_file| arke::open_text(text, &key_file.into()))
        .map_err(to_error)
}

#[wasm_bindgen(js_name = openFileWithPassword)]
pub fn open_file_with_password(content: &[u8], password: &str) -> Result<Vec<u8>> {
    open_file(content, &Secret::from(Password::new(password))).map_err(to_error)
}

/// The password is the one the key file was saved with, if any.
#[wasm_bindgen(js_name = openFileWithKeyFile)]
pub fn open_file_with_key_file(
    content: &[u8],
    key_file: &str,
    key_password: Option<String>,
) -> Result<Vec<u8>> {
    KeyFile::parse(key_file, to_password(key_password).as_ref())
        .and_then(|key_file| open_file(content, &key_file.into()))
        .map_err(to_error)
}

/// A new pair of a secret text to save and a public text to share.
#[wasm_bindgen(getter_with_clone)]
pub struct KeyPair {
    #[wasm_bindgen(readonly)]
    pub secret: String,
    #[wasm_bindgen(readonly)]
    pub public: String,
    /// Digits that two people compare to know that the public text was not swapped on the way.
    #[wasm_bindgen(readonly, js_name = checkCode)]
    pub check_code: String,
}

/// A key file and its lock.
#[wasm_bindgen(js_name = generateKeyFile)]
pub fn generate_key_file(password: Option<String>) -> Result<KeyPair> {
    let key_file = KeyFile::generate();
    let secret = key_file
        .export(to_password(password).as_ref())
        .map_err(to_error)?;
    let lock = key_file.lock();
    Ok(KeyPair {
        secret: secret.expose_secret().to_owned(),
        public: lock.to_string(),
        check_code: lock.check_code(),
    })
}

/// A signing key and its public half.
#[wasm_bindgen(js_name = generateSigningKey)]
pub fn generate_signing_key(password: Option<String>) -> Result<KeyPair> {
    let key = SigningKey::generate();
    let secret = key
        .export(to_password(password).as_ref())
        .map_err(to_error)?;
    let public = key.verifying_key().map_err(to_error)?;
    Ok(KeyPair {
        secret: secret.expose_secret().to_owned(),
        public: public.to_string(),
        check_code: public.check_code(),
    })
}

/// The digits to compare for a lock somebody sent.
#[wasm_bindgen(js_name = lockCheckCode)]
pub fn lock_check_code(lock: &str) -> Result<String> {
    lock.parse::<Lock>()
        .map(|lock| lock.check_code())
        .map_err(to_error)
}

/// The digits to compare for a public signing key somebody sent.
#[wasm_bindgen(js_name = signerCheckCode)]
pub fn signer_check_code(signer: &str) -> Result<String> {
    signer
        .parse::<VerifyingKey>()
        .map(|signer| signer.check_code())
        .map_err(to_error)
}

/// Gives the signature of a text, as the bytes of its UTF-8 form, or of a file. Send it along with
/// the content, which itself stays readable.
#[wasm_bindgen]
pub fn sign(
    content: &[u8],
    signing_key: &str,
    key_password: Option<String>,
    note: &str,
) -> Result<String> {
    SigningKey::parse(signing_key, to_password(key_password).as_ref())
        .and_then(|key| arke::sign(content, &key, note))
        .map_err(to_error)
}

/// Gives the signer's note when the signature is right, and fails when it is not.
#[wasm_bindgen]
pub fn check(content: &[u8], signature: &str, signer: &str) -> Result<String> {
    signer
        .parse()
        .and_then(|signer| arke::check(Cursor::new(content), signature, &signer))
        .map_err(to_error)
}

fn password_protection(password: &str, effort: Option<EffortChoice>) -> Protection {
    Protection::Password {
        password: Password::new(password),
        effort: effort.map(Effort::from).unwrap_or_default(),
    }
}

fn lock_protection(locks: &[String]) -> arke::Result<Protection> {
    locks
        .iter()
        .map(|lock| lock.parse())
        .collect::<arke::Result<Vec<Lock>>>()
        .map(Protection::Locks)
}

fn protect_file(content: &[u8], protection: &Protection) -> arke::Result<Vec<u8>> {
    let mut output = Vec::with_capacity(content.len() + content.len() / ROOM_SHARE + ROOM);
    arke::protect(content, &mut output, protection)?;
    Ok(output)
}

fn open_file(content: &[u8], secret: &Secret) -> arke::Result<Vec<u8>> {
    // The content is never longer than what protects it.
    let mut output = Vec::with_capacity(content.len());
    arke::open(content, &mut output, secret)?;
    Ok(output)
}

fn to_password(text: Option<String>) -> Option<Password> {
    text.map(|text| Password::new(&text))
}

fn to_error(error: arke::Error) -> Error {
    let result = Error::new(&error.to_string());
    // Setting a property of a new object cannot fail.
    let _ = Reflect::set(&result, &"code".into(), &error.code().into());
    result
}
