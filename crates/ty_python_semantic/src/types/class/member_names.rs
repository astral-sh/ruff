//! Rule out absent class and instance members before looking up their types.

use std::hash::BuildHasher;

use ruff_python_ast::name::Name;
use rustc_hash::FxBuildHasher;

use super::{ClassBase, ClassType, StaticClassLiteral};
use crate::Db;

impl<'db> StaticClassLiteral<'db> {
    /// Specializations share member names, so a miss can skip the specialized MRO.
    /// Stop at the first possible match. Reading the remaining bases would make a
    /// lookup that ends here depend on unrelated changes to their members.
    pub(super) fn may_have_instance_member(self, db: &'db dyn Db, name: &str) -> bool {
        if self.member_sources(db).instance_names.might_contain(name) {
            return true;
        }
        let Ok(ancestors) = self.try_mro_ancestors(db, None) else {
            return true;
        };
        ancestors.iter().any(|base| match base {
            ClassBase::Class(class) => class.may_define_own_instance_member(db, name),
            ClassBase::Generic | ClassBase::Protocol => false,
            ClassBase::Any
            | ClassBase::Dynamic(_)
            | ClassBase::Divergent(_)
            | ClassBase::TypedDict(_) => true,
        })
    }
}

impl<'db> ClassType<'db> {
    /// Whether this class can contribute an instance member or an augmented receiver assignment.
    pub(super) fn may_define_own_instance_member(self, db: &'db dyn Db, name: &str) -> bool {
        self.class_literal(db).as_static().is_none_or(|literal| {
            literal
                .member_sources(db)
                .instance_names
                .might_contain(name)
        })
    }
}

/// A fixed-size Bloom filter for member names. A miss rules out the name. A possible hit
/// runs ordinary lookup.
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
