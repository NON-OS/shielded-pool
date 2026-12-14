// SPDX-License-Identifier: AGPL-3.0-or-later

//! The JSON-RPC requests a bundler takes, ERC-7769 for EntryPoint v0.7:
//! `eth_estimateUserOperationGas` and `eth_sendUserOperation`, each with the
//! operation in its unpacked form and the EntryPoint address. The bundler's URL
//! is the user's own choice; the core has no default and opens no connection.
//! The pool verifies the proof inside validation, so an estimate is asked for
//! the proved operation itself.

use super::{UserOperation, ENTRY_POINT};
use crate::Error;

/// A bundler the user chose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bundler {
    url: String,
}

/// One JSON-RPC request: where to POST it and its body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// The bundler's URL.
    pub url: String,
    /// The JSON body.
    pub body: String,
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::from("0x");
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

/// A JSON-RPC quantity: hex with no leading zeros, `0x0` for zero.
fn quantity(be: &[u8]) -> String {
    let digits: String = hex(be).chars().skip(2).skip_while(|&c| c == '0').collect();
    if digits.is_empty() {
        String::from("0x0")
    } else {
        format!("0x{digits}")
    }
}

fn operation(op: &UserOperation) -> String {
    let g = &op.gas;
    let fields = [
        ("sender", hex(&op.sender)),
        ("nonce", quantity(&op.nonce)),
        ("callData", hex(&op.call_data)),
        ("callGasLimit", quantity(&g.call.to_be_bytes())),
        ("verificationGasLimit", quantity(&g.verification.to_be_bytes())),
        ("preVerificationGas", quantity(&g.pre_verification.to_be_bytes())),
        ("maxFeePerGas", quantity(&g.max_fee.to_be_bytes())),
        ("maxPriorityFeePerGas", quantity(&g.max_priority_fee.to_be_bytes())),
        ("signature", hex(&op.signature)),
    ];
    let body: Vec<String> = fields.iter().map(|(k, v)| format!("\"{k}\":\"{v}\"")).collect();
    format!("{{{}}}", body.join(","))
}

/// Whether an authority (host and optional port) names this machine:
/// localhost, 127.0.0.0/8 or ::1. Cleartext goes only there; elsewhere the
/// address and timing of the user would cross the network unencrypted.
fn loopback(authority: &str) -> bool {
    let host = match authority.strip_prefix('[') {
        Some(v6) => v6.split(']').next().unwrap_or(""),
        None => authority.rsplit_once(':').map_or(authority, |(h, _)| h),
    };
    host.eq_ignore_ascii_case("localhost")
        || host.parse::<std::net::Ipv4Addr>().is_ok_and(|a| a.is_loopback())
        || host.parse::<std::net::Ipv6Addr>().is_ok_and(|a| a.is_loopback())
}

impl Bundler {
    /// A bundler at `url`, which must be an `https://` or `http://` URL.
    pub fn new(url: &str) -> Result<Bundler, Error> {
        let url = url.trim();
        let (rest, clear) = match (url.strip_prefix("https://"), url.strip_prefix("http://")) {
            (Some(r), _) => (r, false),
            (_, Some(r)) => (r, true),
            _ => return Err(Error::Bundler),
        };
        // No user part and no backslash: `http://localhost@remote/` sends to remote.
        let host = rest.split(['/', '?', '#']).next().unwrap_or("");
        let odd = host.contains(['@', '\\']) || url.contains(char::is_whitespace);
        if host.is_empty() || odd || (clear && !loopback(host)) {
            return Err(Error::Bundler);
        }
        Ok(Bundler { url: url.to_string() })
    }

    /// The URL of the bundler.
    pub fn url(&self) -> &str {
        &self.url
    }

    fn request(&self, method: &str, op: &UserOperation, id: u64) -> Request {
        let body = format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"method\":\"{method}\",\"params\":[{},\"{}\"]}}",
            operation(op),
            hex(&ENTRY_POINT)
        );
        Request { url: self.url.clone(), body }
    }

    /// The `eth_estimateUserOperationGas` request for `op`.
    pub fn estimate(&self, op: &UserOperation, id: u64) -> Request {
        self.request("eth_estimateUserOperationGas", op, id)
    }

    /// The `eth_sendUserOperation` request for `op`.
    pub fn send(&self, op: &UserOperation, id: u64) -> Request {
        self.request("eth_sendUserOperation", op, id)
    }
}
