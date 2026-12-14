// SPDX-License-Identifier: AGPL-3.0-or-later

//! The seed phrase: BIP-39 English words with their checksum, and the 64-byte
//! seed PBKDF2-HMAC-SHA512 makes of them. Words are held as wordlist indices,
//! and every buffer that holds a word, the entropy or the seed is wiped.

use nonos_hd::bip39::{entropy_to_words, seed_from_words, word_index, words_to_entropy, MAX_WORDS};
use nonos_hd::ENGLISH_WORDLIST;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::field::random_bytes;
use crate::Error;

/// A checked BIP-39 phrase of 12, 15, 18, 21 or 24 words.
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct Phrase {
    words: [u16; MAX_WORDS],
    len: usize,
}

/// The 64-byte BIP-39 seed every key of the wallet descends from.
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct Seed([u8; 64]);

impl Seed {
    pub(crate) fn bytes(&self) -> &[u8; 64] {
        &self.0
    }
}

impl Phrase {
    /// A new phrase of `words` words from fresh entropy: 24 words carry 256 bits.
    pub fn generate(words: usize) -> Result<Phrase, Error> {
        let mut entropy = Zeroizing::new(random_bytes::<32>()?);
        let bytes = match words {
            12 => 16,
            15 => 20,
            18 => 24,
            21 => 28,
            24 => 32,
            _ => return Err(Error::Phrase),
        };
        let mut out = Phrase { words: [0u16; MAX_WORDS], len: 0 };
        let used = entropy.get(..bytes).ok_or(Error::Phrase)?;
        out.len = entropy_to_words(used, &mut out.words).ok_or(Error::Phrase)?;
        entropy.zeroize();
        Ok(out)
    }

    /// The phrase in `text`, words separated by any whitespace, in any letter case.
    /// An unknown word, a wrong count or a bad checksum is refused.
    pub fn parse(text: &str) -> Result<Phrase, Error> {
        let mut out = Phrase { words: [0u16; MAX_WORDS], len: 0 };
        for word in text.split_whitespace() {
            let lower = Zeroizing::new(word.to_ascii_lowercase());
            let slot = out.words.get_mut(out.len).ok_or(Error::Phrase)?;
            *slot = word_index(lower.as_bytes()).ok_or(Error::Phrase)?;
            out.len = out.len.checked_add(1).ok_or(Error::Phrase)?;
        }
        let (mut entropy, _) = words_to_entropy(out.indices()).ok_or(Error::Phrase)?;
        entropy.zeroize();
        Ok(out)
    }

    fn indices(&self) -> &[u16] {
        self.words.get(..self.len).unwrap_or_default()
    }

    /// The phrase as text, single spaces between words. The buffer is sized
    /// once for the most words at their longest (eight letters and a space
    /// each), so it never grows and leaves no copy of the words in freed memory.
    pub fn text(&self) -> Zeroizing<String> {
        const ROOM: usize = 9 * MAX_WORDS;
        let mut out = Zeroizing::new(String::with_capacity(ROOM));
        for (i, &w) in self.indices().iter().enumerate() {
            if i > 0 {
                out.push(' ');
            }
            out.push_str(ENGLISH_WORDLIST.get(usize::from(w)).copied().unwrap_or_default());
        }
        out
    }

    /// The seed of this phrase under an optional passphrase (empty for none).
    pub fn seed(&self, passphrase: &str) -> Result<Seed, Error> {
        let mut seed = Seed([0u8; 64]);
        if !seed_from_words(self.indices(), passphrase.as_bytes(), &mut seed.0) {
            return Err(Error::Phrase);
        }
        Ok(seed)
    }
}
