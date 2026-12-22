//! Protect, open, sign and check text and files, with safe choices already made.
//!
//! - **Protect** makes content unreadable to everyone without the password or the key file.
//! - **Open** gives the content back.
//! - **Sign** proves who made something and that nobody changed it. It hides nothing.
//! - **Check** tells whether a signature fits the content and the signer.
//!
//! Everything runs in the calling process. This crate opens no files and no connections, needs no
//! account and stores nothing. Protected content is in the [age](https://age-encryption.org/v1)
//! format and signatures are in the [minisign](https://jedisct1.github.io/minisign/) format, so
//! both stay usable without Arke. `docs/adr/002-formats-and-defaults.md` has the reasons.
//!
//! ```
//! use arke::{Password, Protection, Secret, open_text, protect_text};
//!
//! let password = Password::generate();
//! let protection = Protection::from(password.clone());
//! let shared = protect_text("Meet me at noon", &protection)?;
//! assert_eq!(open_text(&shared, &Secret::from(password))?, "Meet me at noon");
//! # Ok::<(), arke::Error>(())
//! ```

mod check_code;
mod error;
mod key_file;
mod open;
mod password;
mod protect;
mod signature;

#[cfg(test)]
mod tests;

pub use age::secrecy::{ExposeSecret, SecretString};

pub use crate::error::{Error, Result};
pub use crate::key_file::{KeyFile, Lock};
pub use crate::open::{
    Needed, OpenedReader, Secret, needed, needed_text, open, open_reader, open_text,
};
pub use crate::password::{Effort, Password};
pub use crate::protect::{ProtectedWriter, Protection, protect, protect_text, protected_writer};
pub use crate::signature::{SigningKey, VerifyingKey, check, sign};
