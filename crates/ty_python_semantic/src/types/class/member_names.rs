//! Rule out absent class and instance members before looking up their types.

use std::hash::BuildHasher;

use ruff_python_ast::name::Name;
use rustc_hash::FxBuildHasher;

use super::{ClassBase, ClassType, StaticClassLiteral};
use crate::Db;

#[salsa::tracked]
impl<'db> StaticClassLiteral<'db> {
    pub(super) fn may_have_instance_member(self, db: &'db dyn Db, name: &str) -> bool {
        self.instance_member_names(db).might_contain(name)
    }

    /// A static base can supply an instance attribute through a class-body declaration or receiver
    /// assignment. C3 merges bases by [class identity](ClassBase::mro_identity), so specializations
    /// share the same member names. A possible hit still uses the specialized MRO to infer its type.
    /// A dynamic base or an unresolved MRO leaves every name possible.
    #[salsa::tracked(returns(ref), cycle_initial=|_, _, _, _| MemberNameFilter::ALL, heap_size=ruff_memory_usage::heap_size)]
    fn instance_member_names(self, db: &'db dyn Db) -> MemberNameFilter {
        let mut names = MemberNameFilter::default();
        for base in self.iter_mro(db, None) {
            match base {
                ClassBase::Class(class) => {
                    let Some((literal, _)) = class.static_class_literal(db) else {
                        return MemberNameFilter::ALL;
                    };
                    names.union_with(&literal.member_sources(db).instance_names);
                }
                ClassBase::Generic | ClassBase::Protocol => {}
                ClassBase::Any
                | ClassBase::Dynamic(_)
                | ClassBase::Divergent(_)
                | ClassBase::TypedDict(_) => return MemberNameFilter::ALL,
            }
        }
        names
    }
}

impl<'db> ClassType<'db> {
    /// Whether this class can contribute an instance member or an augmented receiver assignment.
    pub(super) fn may_define_own_instance_member(self, db: &'db dyn Db, name: &str) -> bool {
        self.static_class_literal(db).is_none_or(|(literal, _)| {
            literal
                .member_sources(db)
                .instance_names
                .might_contain(name)
        })
    }
}

/// A fixed-size Bloom filter for member names. A miss rules out the name. A possible hit
/// runs ordinary lookup. Unioning two filters takes eight word operations.
#[derive(Clone, Debug, Default, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(super) struct MemberNameFilter([u64; 8]);

impl MemberNameFilter {
    pub(super) const ALL: Self = Self([u64::MAX; 8]);

    fn position(name: &str) -> (usize, u64) {
        let [low, high, ..] = FxBuildHasher.hash_one(name).to_le_bytes();
        let hash = u16::from_le_bytes([low, high]);
        // The three high bits select a word. Two groups of six low bits select positions in it.
        (
            usize::from(hash >> 13),
            (1 << (hash % 64)) | (1 << ((hash >> 6) % 64)),
        )
    }

    pub(super) fn might_contain(&self, name: &str) -> bool {
        let (word, mask) = Self::position(name);
        self.0[word] & mask == mask
    }

    fn union_with(&mut self, other: &Self) {
        for (word, other) in self.0.iter_mut().zip(&other.0) {
            *word |= other;
        }
    }
}

impl<'a> FromIterator<&'a Name> for MemberNameFilter {
    fn from_iter<T: IntoIterator<Item = &'a Name>>(names: T) -> Self {
        let mut filter = Self::default();
        for name in names {
            let (word, mask) = Self::position(name);
            filter.0[word] |= mask;
        }
        filter
    }
}
