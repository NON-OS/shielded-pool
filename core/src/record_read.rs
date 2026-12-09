// SPDX-License-Identifier: AGPL-3.0-or-later

//! The reader `Record::decode` takes the header with: each field refused
//! unless it is in range (an index below `INDEX_LIMIT`, a value below
//! `VALUE_LIMIT`, a canonical word).

use super::INDEX_LIMIT;
use crate::field::{canonical, Word};
use crate::pool::VALUE_LIMIT;
use crate::Error;

pub(super) struct Reader<'a>(pub(super) &'a [u8]);

impl Reader<'_> {
    pub(super) fn take<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        let (head, rest) = self.0.split_at_checked(N).ok_or(Error::Record)?;
        self.0 = rest;
        head.try_into().map_err(|_| Error::Record)
    }
    pub(super) fn index(&mut self) -> Result<u32, Error> {
        let v = u32::from_be_bytes(self.take()?);
        (v < INDEX_LIMIT).then_some(v).ok_or(Error::Record)
    }
    pub(super) fn value(&mut self) -> Result<u64, Error> {
        let v = u64::from_be_bytes(self.take()?);
        (v < VALUE_LIMIT).then_some(v).ok_or(Error::Record)
    }
    pub(super) fn word(&mut self) -> Result<Word, Error> {
        let w: Word = self.take()?;
        canonical(&w).then_some(w).ok_or(Error::Record)
    }
}
