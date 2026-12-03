//! Rule out absent class and instance members before looking up their types.

use std::hash::BuildHasher;

use ruff_python_ast::name::Name;
use rustc_hash::FxBuildHasher;

use super::{ClassBase, ClassType, StaticClassLiteral};
use crate::Db;

#[salsa::tracked]
impl<'db> StaticClassLiteral<'db> {
    /// Specializations share member names. Stop at the first possible match so that a
    /// lookup ending there stays cached when a later base gains an unrelated member.
    pub(super) fn may_have_instance_member(self, db: &'db dyn Db, name: &str) -> bool {
        self.member_sources(db).may_define_instance_member(db, name)
            || self.instance_member_bases(db).is_none_or(|bases| {
                bases
                    .iter()
                    .any(|base| base.member_sources(db).may_define_instance_member(db, name))
            })
    }

    /// Keep only the class identities needed to rule out a name. Changing a base's
    /// type arguments can leave the MRO for a particular specialization unchanged.
    /// If any base needs ordinary lookup, fall back to the specialized MRO.
    #[salsa::tracked(returns(as_ref), cycle_initial=|_, _, _, _| None, heap_size=ruff_memory_usage::heap_size)]
    fn instance_member_bases(self, db: &'db dyn Db) -> Option<Box<[StaticClassLiteral<'db>]>> {
        let mut bases = Vec::new();
        for base in self.try_mro_ancestors(db, None).ok()? {
            match base {
                ClassBase::Class(class) => bases.push(class.class_literal(db).as_static()?),
                ClassBase::Generic | ClassBase::Protocol => {}
                ClassBase::Any
                | ClassBase::Dynamic(_)
                | ClassBase::Divergent(_)
                | ClassBase::TypedDict(_) => return None,
            }
        }
        Some(bases.into_boxed_slice())
    }
}

impl<'db> ClassType<'db> {
    /// Whether this class can contribute an instance member or an augmented receiver assignment.
    pub(super) fn may_define_own_instance_member(self, db: &'db dyn Db, name: &str) -> bool {
        self.class_literal(db).as_static().is_none_or(|literal| {
            literal
                .member_sources(db)
                .may_define_instance_member(db, name)
        })
    }
}

/// A fixed-size Bloom filter for member names. A miss rules out the name. A possible hit
/// runs ordinary lookup.
#[derive(Clone, Debug, Default, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(super) struct MemberNameFilter([u64; 8]);

impl MemberNameFilter {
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
