// SPDX-License-Identifier: AGPL-3.0-or-later

//! The fields of a request and hex, for the devnet driver.

use serde_json::Value;

/// Any error as the text a reply carries.
pub fn e<T, E: std::fmt::Debug>(r: Result<T, E>) -> Result<T, String> {
    r.map_err(|x| format!("{x:?}"))
}

/// The field `key` of a request.
pub fn field<'a>(v: &'a Value, key: &str) -> Result<&'a Value, String> {
    v.get(key).ok_or_else(|| format!("no field {key}"))
}

/// A text field.
pub fn text<'a>(v: &'a Value, key: &str) -> Result<&'a str, String> {
    field(v, key)?.as_str().ok_or_else(|| format!("{key} is not text"))
}

/// A JSON number or a decimal string as a u64.
fn as_num(v: &Value) -> Result<u64, String> {
    match v.as_str() {
        Some(s) => e(s.parse()),
        None => v.as_u64().ok_or_else(|| format!("{v} is not a u64")),
    }
}

/// A numeric field.
pub fn num(v: &Value, key: &str) -> Result<u64, String> {
    as_num(field(v, key)?)
}

/// A field that is a list of numbers.
pub fn nums(v: &Value, key: &str) -> Result<Vec<u64>, String> {
    let list = field(v, key)?.as_array().ok_or_else(|| format!("{key} is not a list"))?;
    list.iter().map(as_num).collect()
}

/// Hex, with or without 0x, as bytes.
pub fn unhex(s: &str) -> Result<Vec<u8>, String> {
    let digits = s.strip_prefix("0x").unwrap_or(s).as_bytes();
    let pair = |c: &[u8]| {
        let t = e(std::str::from_utf8(c))?;
        if t.len() != 2 {
            return Err(String::from("hex of odd length"));
        }
        e(u8::from_str_radix(t, 16))
    };
    digits.chunks(2).map(pair).collect()
}

/// Bytes as 0x hex.
pub fn hex(b: &[u8]) -> String {
    b.iter().fold(String::from("0x"), |mut out, x| {
        out.push_str(&format!("{x:02x}"));
        out
    })
}

/// A hex field.
pub fn bytes(v: &Value, key: &str) -> Result<Vec<u8>, String> {
    unhex(text(v, key)?)
}

/// A hex field of exactly `N` bytes: an address, a word.
pub fn fixed<const N: usize>(v: &Value, key: &str) -> Result<[u8; N], String> {
    bytes(v, key)?.try_into().map_err(|_| format!("{key} is not {N} bytes"))
}
