use std::hash::BuildHasher;

use super::StaticClassLiteral;
use crate::Db;
use ruff_python_ast::name::Name;
use ty_python_core::place::PlaceTable;

/// Negative lookup filter for class-body symbols and receiver writes. A
/// collision retains a candidate for the ordinary member lookup.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, salsa::SalsaValue)]
pub(super) struct NameFilter([u64; 8]);

impl get_size2::GetSize for NameFilter {}

impl NameFilter {
    pub(super) const ALL: Self = Self([u64::MAX; 8]);

    pub(super) fn from_sources(table: &PlaceTable, implicit_names: &[Name]) -> Self {
        let mut names = NameFilter::default();
        for symbol in table.symbols() {
            names.add(symbol.name());
        }
        for name in implicit_names {
            names.add(name);
        }
        names
    }

    pub(super) fn add_generated<'db>(
        &mut self,
        db: &'db dyn Db,
        owner: StaticClassLiteral<'db>,
        has_generator: bool,
        table: &PlaceTable,
    ) {
        // Code generators and the built-in tuple can supply members
        // independently of the symbols and receiver writes.
        if has_generator || owner.is_tuple(db) {
            *self = Self::ALL;
        }
        if owner.total_ordering(db) {
            for name in ["__le__", "__lt__", "__ge__", "__gt__"] {
                self.add(name);
            }
        }
        if table.symbol_id("__eq__").is_some() {
            self.add("__hash__");
        }
    }

    fn word_and_mask(name: &str) -> (usize, u64) {
        let [low, high, ..] = rustc_hash::FxBuildHasher.hash_one(name).to_le_bytes();
        let hash = u16::from_le_bytes([low, high]);
        // The top three bits select a word. Two groups of six low bits select
        // positions within it so each lookup only needs to read one word.
        (
            usize::from(hash >> 13),
            (1u64 << (hash % 64)) | (1u64 << ((hash >> 6) % 64)),
        )
    }

    fn add(&mut self, name: &str) {
        let (word, mask) = Self::word_and_mask(name);
        self.0[word] |= mask;
    }

    pub(super) fn may_contain(&self, name: &str) -> bool {
        let (word, mask) = Self::word_and_mask(name);
        self.0[word] & mask == mask
    }
}
