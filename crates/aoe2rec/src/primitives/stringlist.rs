// binrw's expansion of `until` in `parse_with` passes `()` args to a function.
#![allow(clippy::unit_arg)]

use binrw::{binrw, helpers::until};
use serde::Serialize;

use super::DeString;

/// One entry of a [`StringList`]: a `u32`, then a string unless the `u32` ends the list.
#[binrw]
#[derive(Clone, Debug)]
pub struct StringListEntry {
    /// Unidentified; 0 before every string in observed recs. A value from 1 to 254
    /// ends the list.
    pub prefix: u32,
    #[br(if(!ends_list(prefix)))]
    pub string: Option<DeString>,
}

fn ends_list(prefix: u32) -> bool {
    (1..255).contains(&prefix)
}

/// A list of strings, each preceded by a `u32`, ended by an entry without a string.
#[binrw]
#[derive(Clone, Debug)]
pub struct StringList {
    #[br(parse_with = until(|entry: &StringListEntry| entry.string.is_none()))]
    pub entries: Vec<StringListEntry>,
}

impl StringList {
    pub fn strings(&self) -> impl Iterator<Item = &DeString> {
        self.entries
            .iter()
            .filter_map(|entry| entry.string.as_ref())
    }
}

impl Serialize for StringList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.collect_seq(self.strings())
    }
}
