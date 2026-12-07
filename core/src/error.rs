// SPDX-License-Identifier: AGPL-3.0-or-later

//! The one error type of the core. Each variant names the step that refused,
//! never the secret it was handling.

use core::fmt;

/// Why an operation of the core refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The platform's random source failed.
    Entropy,
    /// A seed phrase has an unknown word, a wrong length or a bad checksum.
    Phrase,
    /// A key derivation step failed.
    Derive,
    /// An address text is malformed, has a bad checksum or holds an invalid key.
    Address,
    /// A value, index or amount is outside the range the pool accepts.
    Range,
    /// A record's bytes are not a record the pool accepts.
    Record,
    /// A ciphertext could not be sealed.
    Seal,
    /// The wallet holds no notes that pay for the transfer.
    Funds,
    /// A transfer's values do not balance in each asset.
    Unbalanced,
    /// The transfer moves value both in and out, or is otherwise not one the pool settles.
    Shape,
    /// A leaf the transfer spends has no known path in the tree.
    Path,
    /// The record's public words differ from the witness's.
    Words,
    /// The prover refused the witness.
    Prove,
    /// The proof failed its own verification.
    Verify,
    /// A withdrawal's relay does not cover the operation's maximum cost.
    Relay,
    /// A bundler URL is not an http or https URL.
    Bundler,
    /// Chain data is out of order or contradicts the tree the wallet holds.
    History,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Error::Entropy => "the random source failed",
            Error::Phrase => "the seed phrase is not valid",
            Error::Derive => "a key could not be derived",
            Error::Address => "the address is not valid",
            Error::Range => "a value is out of range",
            Error::Record => "the record is not one the pool accepts",
            Error::Seal => "a ciphertext could not be sealed",
            Error::Funds => "the wallet holds no notes that cover this transfer",
            Error::Unbalanced => "the transfer does not balance",
            Error::Shape => "the transfer is not one the pool settles",
            Error::Path => "a spent note has no path in the tree",
            Error::Words => "the record's public words differ from the witness's",
            Error::Prove => "the prover refused the witness",
            Error::Verify => "the proof failed its own verification",
            Error::Relay => "the relay does not cover the operation's maximum cost",
            Error::Bundler => "the bundler URL is not an http or https URL",
            Error::History => "chain data is out of order or contradicts the tree",
        };
        f.write_str(text)
    }
}

impl std::error::Error for Error {}
