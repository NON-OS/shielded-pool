// SPDX-License-Identifier: AGPL-3.0-or-later

//! The phrase as text is written into one buffer that never grows, so no copy
//! of the words is left in memory that was freed by a reallocation.

use shielded_pool_core::keys::Phrase;
use shielded_pool_core::Error;

#[test]
fn the_text_of_a_phrase_never_reallocates() -> Result<(), Error> {
    for words in [12, 24, 24, 24] {
        let t = Phrase::generate(words)?.text();
        assert_eq!(t.capacity(), 9 * 24);
        assert_eq!(t.split(' ').count(), words);
    }
    Ok(())
}
