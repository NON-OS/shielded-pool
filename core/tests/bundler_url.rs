// SPDX-License-Identifier: AGPL-3.0-or-later

//! A bundler URL with a user part or a backslash before its host is refused:
//! `http://localhost@remote/` looks like loopback but sends to remote, in
//! cleartext. The same refusal holds for https, where the user part would
//! leave the machine.

use shielded_pool_core::account::Bundler;
use shielded_pool_core::Error;

#[test]
fn a_user_part_or_a_backslash_is_refused() {
    for url in [
        "http://localhost:1@bundler.example/rpc",
        "http://[::1]@bundler.example/",
        "http://127.0.0.1@10.0.0.1:4337",
        "http://localhost\\@bundler.example/",
        "https://user@bundler.example/rpc",
    ] {
        assert_eq!(Bundler::new(url).err(), Some(Error::Bundler), "{url}");
    }
}

#[test]
fn loopback_and_https_hosts_are_kept() {
    for url in ["http://localhost:4337", "http://127.0.0.1:4337/rpc", "https://bundler.example/rpc"]
    {
        assert!(Bundler::new(url).is_ok(), "{url}");
    }
}
