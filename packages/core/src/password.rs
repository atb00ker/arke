use std::fmt;

use age::secrecy::{ExposeSecret, SecretString};
use unicode_normalization::UnicodeNormalization;
use zxcvbn::zxcvbn;

use crate::error::{Error, Result};

/// The English list of BIP 39 (MIT): 2048 common words, none of which look alike.
const WORDS: &str = include_str!("words.txt");

/// Seven words of a 2048-word list are 77 bits, out of reach even without the slow password step.
const GENERATED_WORDS: usize = 7;

/// Guesses, as a power of ten, that a chosen password has to withstand. At about half a second of
/// one processor per guess, 10^12 guesses take more than ten thousand years of processor time.
const STRONG_LOG10: f64 = 12.0;

/// A password or passphrase. Never printed, and wiped from memory when dropped.
#[derive(Clone)]
pub struct Password(SecretString);

impl Password {
    /// Takes a password as typed. Keyboards write letters such as "é" in different ways, so they
    /// are brought to one form (Unicode NFC).
    pub fn new(text: &str) -> Self {
        Self(text.nfc().collect::<String>().into())
    }

    /// Makes a passphrase of seven common English words, joined by dashes.
    ///
    /// # Panics
    ///
    /// When the system has no source of randomness, because nothing can be protected without one.
    pub fn generate() -> Self {
        let mut random = [0; GENERATED_WORDS * 2];
        getrandom::fill(&mut random).expect("the system provides randomness");
        let list: Vec<&str> = WORDS.lines().collect();
        let words: Vec<&str> = random
            .as_chunks()
            .0
            .iter()
            // The list length divides 65536, so every word is equally likely.
            .map(|pair| list[usize::from(u16::from_le_bytes(*pair)) % list.len()])
            .collect();
        Self(words.join("-").into())
    }

    /// Whether the password is hard enough to guess to protect something with it.
    pub fn is_strong(&self) -> bool {
        zxcvbn(self.0.expose_secret(), &[]).guesses_log10() >= STRONG_LOG10
    }

    /// The password as text, to show it to its owner.
    pub fn expose(&self) -> &str {
        self.0.expose_secret()
    }

    pub(crate) fn require_strong(&self) -> Result<()> {
        if self.is_strong() {
            Ok(())
        } else {
            Err(Error::WeakPassword)
        }
    }

    pub(crate) fn secret(&self) -> SecretString {
        self.0.clone()
    }
}

impl fmt::Debug for Password {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Password(..)")
    }
}

/// How much work each guess at the password costs. More work slows an attacker down as much as it
/// slows opening down. A better password helps far more, so [`Effort::Balanced`] suits almost
/// everything. It has no effect on content protected with a lock.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub enum Effort {
    /// Opens quickest and needs 128 MiB of memory, for older phones.
    Faster,
    /// Needs 256 MiB of memory.
    #[default]
    Balanced,
    /// Four times the work of balanced. Needs 1 GiB of memory, which many phones do not have.
    Stronger,
}

impl Effort {
    /// The exponent of the scrypt cost. Memory use is 1 KiB times two to this power.
    pub(crate) fn work_factor(self) -> u8 {
        match self {
            Self::Faster => 17,
            Self::Balanced => 18,
            Self::Stronger => 20,
        }
    }
}
