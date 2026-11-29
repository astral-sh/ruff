//! Delay computing a stub class's reaching definitions until a consumer needs them.
//!
//! We still assign definition, place and use IDs in source order. In particular, popping
//! the scope must still capture the enclosing bindings visible at the class definition.
//! Only the scope-local state is deferred. Replay needs no database access.

use std::cell::OnceCell;
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, OnceLock};

use ruff_text_size::TextRange;

use crate::ast_ids::ScopedUseId;
use crate::definition::{Definition, DefinitionCategory};
use crate::place::ScopedPlaceId;
use crate::scope::ScopeKind;
use crate::use_def::{ScopedDefinitionId, UseDefMap, UseDefMapBuilder, UseDefMapInterner};

#[derive(Debug, Copy, Clone, get_size2::GetSize, salsa::SalsaValue)]
enum Entry<'db> {
    Place(ScopedPlaceId),
    Use(ScopedPlaceId),
    Definition(ScopedPlaceId, Definition<'db>, DefinitionCategory),
    Range(TextRange, bool),
}

fn replay<'db>(entries: &[Entry<'db>]) -> Box<UseDefMapBuilder<'db>> {
    let mut builder = Box::new(UseDefMapBuilder::new(ScopeKind::Class));
    for &entry in entries {
        match entry {
            Entry::Place(id) => builder.add_place(id),
            Entry::Use(id) => {
                builder.record_use(id);
            }
            Entry::Definition(id, definition, part) => {
                builder.record_combined_definition(id, definition, part);
            }
            Entry::Range(range, type_checking) => {
                builder.record_range_reachability(range, type_checking);
            }
        }
    }
    builder
}

#[derive(Default)]
pub(super) struct Recording<'db> {
    entries: Vec<Entry<'db>>,
    uses: usize,
    definitions: usize,
    eager: OnceCell<Box<UseDefMapBuilder<'db>>>,
}

/// A straight-line sequence of class declarations and uses suffices for most stubs.
/// Any operation that needs the live flow state falls through to the ordinary builder.
pub(super) enum ScopeMapBuilder<'db> {
    Eager(Box<UseDefMapBuilder<'db>>),
    Class(Box<Recording<'db>>),
}

impl<'db> ScopeMapBuilder<'db> {
    pub(super) fn new(kind: ScopeKind, unchecked_stub: bool) -> Self {
        if unchecked_stub && kind.is_class() {
            Self::Class(Box::default())
        } else {
            Self::Eager(Box::new(UseDefMapBuilder::new(kind)))
        }
    }

    fn recording(&mut self) -> Option<&mut Recording<'db>> {
        match self {
            Self::Class(recording) if recording.eager.get().is_none() => Some(recording),
            _ => None,
        }
    }

    pub(super) fn add_place(&mut self, id: ScopedPlaceId) {
        if let Some(recording) = self.recording() {
            recording.entries.push(Entry::Place(id));
        } else {
            self.deref_mut().add_place(id);
        }
    }

    pub(super) fn record_use(&mut self, place: ScopedPlaceId) -> ScopedUseId {
        if let Some(recording) = self.recording() {
            let id = ScopedUseId::from_usize(recording.uses);
            recording.uses += 1;
            recording.entries.push(Entry::Use(place));
            id
        } else {
            self.deref_mut().record_use(place)
        }
    }

    pub(super) fn record_range_reachability(&mut self, range: TextRange, type_checking: bool) {
        if let Some(recording) = self.recording() {
            recording.entries.push(Entry::Range(range, type_checking));
        } else {
            self.deref_mut()
                .record_range_reachability(range, type_checking);
        }
    }

    pub(super) fn next_definition_id(&self) -> ScopedDefinitionId {
        if let Self::Class(recording) = self
            && recording.eager.get().is_none()
        {
            // ID zero is the implicit unbound definition.
            ScopedDefinitionId::from_usize(recording.definitions + 1)
        } else {
            self.deref().next_definition_id()
        }
    }

    pub(super) fn record_combined_definition(
        &mut self,
        place: ScopedPlaceId,
        definition: Definition<'db>,
        part: DefinitionCategory,
    ) {
        if let Some(recording) = self.recording() {
            recording.definitions += 1;
            recording
                .entries
                .push(Entry::Definition(place, definition, part));
        } else {
            self.deref_mut()
                .record_combined_definition(place, definition, part);
        }
    }

    pub(super) fn finish(self, interner: &mut UseDefMapInterner) -> ScopeMap<'db> {
        match self {
            Self::Eager(builder) => ScopeMap::Ready(interner.finish(builder)),
            Self::Class(recording) => {
                if let Some(builder) = recording.eager.into_inner() {
                    ScopeMap::Ready(interner.finish(builder))
                } else {
                    ScopeMap::Deferred(Box::new(DeferredMap {
                        entries: recording.entries.into_boxed_slice(),
                        cached: Cached(OnceLock::new()),
                    }))
                }
            }
        }
    }
}

impl<'db> Deref for ScopeMapBuilder<'db> {
    type Target = UseDefMapBuilder<'db>;

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Eager(builder) => builder,
            Self::Class(recording) => recording.eager.get_or_init(|| replay(&recording.entries)),
        }
    }
}

impl DerefMut for ScopeMapBuilder<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        if let Self::Class(recording) = self {
            let builder = recording
                .eager
                .take()
                .unwrap_or_else(|| replay(&recording.entries));
            *self = Self::Eager(builder);
        }
        let Self::Eager(builder) = self else {
            unreachable!()
        };
        builder
    }
}

#[derive(Debug, get_size2::GetSize)]
struct Cached<T>(OnceLock<T>);

// SAFETY: A OnceLock owns its value and retains no other data with a database lifetime.
#[expect(unsafe_code)]
unsafe impl<T: salsa::SalsaValue> salsa::SalsaValue for Cached<T> {}

#[derive(Debug, get_size2::GetSize, salsa::SalsaValue)]
pub(super) struct DeferredMap<'db> {
    entries: Box<[Entry<'db>]>,
    cached: Cached<Arc<UseDefMap<'db>>>,
}

#[derive(Debug, get_size2::GetSize, salsa::SalsaValue)]
pub(super) enum ScopeMap<'db> {
    Ready(Arc<UseDefMap<'db>>),
    Deferred(Box<DeferredMap<'db>>),
}

impl<'db> ScopeMap<'db> {
    /// All index lookups, including enclosing snapshots, share the same materialized map.
    pub(super) fn get(&self) -> &Arc<UseDefMap<'db>> {
        match self {
            Self::Ready(map) => map,
            Self::Deferred(map) => map
                .cached
                .0
                .get_or_init(|| UseDefMapInterner::default().finish(replay(&map.entries))),
        }
    }
}
