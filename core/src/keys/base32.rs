// SPDX-License-Identifier: AGPL-3.0-or-later

//! Lower case RFC 4648 base32 without padding, one spelling per byte string:
//! the decoder refuses any foreign character and any set bit past the last byte.

const ALPHABET: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz234567";

/// The base32 text of `bytes`.
pub fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().saturating_mul(2));
    let (mut acc, mut bits) = (0u16, 0u32);
    for &b in bytes {
        acc = (acc << 8) | u16::from(b);
        bits = bits.saturating_add(8);
        while bits >= 5 {
            bits = bits.saturating_sub(5);
            out.push(glyph(acc >> bits));
        }
        acc &= (1u16 << bits).saturating_sub(1);
    }
    if bits > 0 {
        out.push(glyph(acc << 5u32.saturating_sub(bits)));
    }
    out
}

fn glyph(v: u16) -> char {
    ALPHABET.get(usize::from(v & 31)).map_or('a', |&c| char::from(c))
}

fn value(c: u8) -> Option<u16> {
    ALPHABET.iter().position(|&a| a == c).and_then(|v| u16::try_from(v).ok())
}

/// The bytes of a text `encode` produced; None for anything else.
pub fn decode(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len());
    let (mut acc, mut bits) = (0u16, 0u32);
    for &c in text.as_bytes() {
        acc = (acc << 5) | value(c)?;
        bits = bits.saturating_add(5);
        if bits >= 8 {
            bits = bits.saturating_sub(8);
            out.push(u8::try_from(acc >> bits).ok()?);
            acc &= (1u16 << bits).saturating_sub(1);
        }
    }
    // Padding bits are zero and fewer than five, so the text is the only spelling.
    (bits < 5 && acc == 0).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_round_trips_and_matches_rfc_4648() {
        assert_eq!(encode(b"foobar"), "mzxw6ytboi");
        for n in 0..12usize {
            let bytes: Vec<u8> = (0..n).map(|i| (i * 37 + 11) as u8).collect();
            assert_eq!(decode(&encode(&bytes)), Some(bytes));
        }
    }

    #[test]
    fn it_refuses_other_spellings() {
        assert_eq!(decode("mzxw6ytboj"), None);
        assert_eq!(decode("MZXW6YTBOI"), None);
        assert_eq!(decode("mzxw6ytbo1"), None);
        assert_eq!(decode("m"), None);
    }
}
