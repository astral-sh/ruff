use crate::Db;
use crate::place::{
    ConsideredDefinitions, DefinedPlace, Place, PlaceAndQualifiers, RequiresExplicitReExport,
    TypeOrigin, place_by_id, place_from_bindings, place_from_declarations,
};
use crate::types::{
    ProgramEnvironment, StaticClassLiteral, Type, class::MroLookup, infer::nearest_enclosing_class,
};
use ty_python_core::{
    place_table, scope::ScopeId, semantic_index, symbol::ScopedSymbolId, use_def_map,
};

/// The return type of certain member-lookup operations. Contains information
/// about the type, type qualifiers, boundness/declaredness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, get_size2::GetSize, Default, salsa::SalsaValue)]
pub(super) struct Member<'db> {
    /// Type, qualifiers, and boundness information of this member
    pub(super) inner: PlaceAndQualifiers<'db>,
}

impl<'db> Member<'db> {
    pub(super) fn unbound() -> Self {
        Self {
            inner: PlaceAndQualifiers::unbound(),
        }
    }

    pub(super) fn definitely_declared(ty: Type<'db>) -> Self {
        Self {
            inner: Place::declared(ty).into(),
        }
    }

    /// Returns the type qualifiers of this member.
    pub(super) fn qualifiers(&self) -> crate::types::TypeQualifiers {
        self.inner.qualifiers
    }

    /// Returns `true` if the inner place is undefined (i.e. there is no such member).
    pub(super) fn is_undefined(&self) -> bool {
        self.inner.place.is_undefined()
    }

    /// Returns the inner type, unless it is definitely undefined.
    pub(super) fn ignore_possibly_undefined(&self) -> Option<Type<'db>> {
        self.inner.place.ignore_possibly_undefined()
    }

    /// Map a type transformation function over the type of this member.
    #[must_use]
    pub(super) fn map_type(self, f: impl FnOnce(Type<'db>) -> Type<'db>) -> Self {
        Self {
            inner: self.inner.map_type(f),
        }
    }
}

/// The declaration governing an unannotated default in a class body.
/// A missing declaration is represented by `None`.
///
/// The declaring class is retained even when several declarations contribute to the member's
/// type, or an unannotated default inherits the annotation through an intermediate base.
#[derive(Debug, Clone, Copy, PartialEq, Eq, get_size2::GetSize, salsa::SalsaValue)]
pub(super) enum ClassBodyDeclaration<'db> {
    Declared {
        member: PlaceAndQualifiers<'db>,
        class: StaticClassLiteral<'db>,
    },
    /// An unknown base may supply an annotation when no concrete declaration was found.
    Unknown,
}

/// Infer the public type of a class member/symbol (its type as seen from outside its scope) in the given
/// `scope`.
pub(super) fn class_member<'db>(db: &'db dyn Db, scope: ScopeId<'db>, name: &str) -> Member<'db> {
    class_member_with_symbol(db, scope, place_table(db, scope).symbol_id(name))
}

pub(super) fn class_member_with_symbol<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    symbol: Option<ScopedSymbolId>,
) -> Member<'db> {
    symbol.map_or_default(|symbol_id| {
        let mut place_and_quals = place_by_id(
            db,
            scope,
            symbol_id.into(),
            RequiresExplicitReExport::No,
            ConsideredDefinitions::EndOfScope,
        );

        if let Place::Defined(ref mut place) = place_and_quals.place
            && place.origin == TypeOrigin::Inferred
            && let Some(ClassBodyDeclaration::Declared {
                member: inherited, ..
            }) = inherited_class_body_declaration(db, scope, symbol_id)
        {
            if let Place::Defined(declared) = inherited.place {
                // The annotation determines the public type, but the value is still supplied
                // by this class. Consumers such as Pydantic inspect that value's definition.
                *place = DefinedPlace {
                    ty: declared.ty,
                    origin: declared.origin,
                    public_type_policy: declared.public_type_policy,
                    ..*place
                };
            }
            place_and_quals.qualifiers = inherited.qualifiers;
        }

        if !place_and_quals.is_undefined() && !place_and_quals.is_init_var() {
            // Trust the declared type if we see a class-level declaration
            return Member {
                inner: place_and_quals,
            };
        }

        if let PlaceAndQualifiers {
            place:
                Place::Defined(DefinedPlace {
                    ty,
                    provenance: declared_provenance,
                    ..
                }),
            qualifiers,
        } = place_and_quals
        {
            // Otherwise, we need to check if the symbol has bindings
            let use_def = use_def_map(db, scope);
            let bindings = use_def.end_of_scope_symbol_bindings(symbol_id);
            let env = ProgramEnvironment::from_scope(scope);
            let inferred = place_from_bindings(db, &env, bindings).place;

            // TODO: we should not need to calculate inferred type second time. This is a temporary
            // solution until the notion of Boundness and Declaredness is split. See #16036, #16264
            Member {
                inner: match inferred {
                    Place::Undefined => Place::Undefined.with_qualifiers(qualifiers),
                    Place::Defined(place) => Place::Defined(DefinedPlace {
                        ty,
                        provenance: place.provenance.or(declared_provenance),
                        ..place
                    })
                    .with_qualifiers(qualifiers),
                },
            }
        } else {
            Member::unbound()
        }
    })
}

/// Returns the inherited class-body annotation governing an unannotated class attribute.
///
/// A subclass assignment such as `items = []` retains an inherited `items: list[int]`
/// declaration. Both initializer inference and public member lookup use that declaration,
/// while an explicit annotation or a new method definition supplies its own public type.
///
/// Resolving the bases can recurse through another assignment to the same name.
/// Keep that work in one query per class and symbol. Boxing the result keeps
/// the common case of a new attribute with no inherited declaration small.
#[salsa::tracked(returns(as_deref), cycle_initial=|_, _, _, _, _| None, heap_size=ruff_memory_usage::heap_size)]
pub(super) fn inherited_class_body_declaration<'db>(
    db: &'db dyn Db,
    scope: ScopeId<'db>,
    symbol: ScopedSymbolId,
) -> Option<Box<ClassBodyDeclaration<'db>>> {
    let index = semantic_index(db, scope.program_file(db));
    let scope_id = scope.file_scope_id(db);
    index.scope(scope_id).node().as_class()?;
    let table = index.place_table(scope_id);
    let env = ProgramEnvironment::from_scope(scope);

    // If the class has no declaration for this name, the bases are the only
    // possible source of an annotation.
    if table.symbol(symbol).is_declared()
        && !place_from_declarations(
            db,
            &env,
            index
                .use_def_map(db, scope_id)
                .end_of_scope_symbol_declarations(symbol),
        )
        .ignore_conflicting_declarations()
        .is_undefined()
    {
        return None;
    }

    let class = nearest_enclosing_class(db, index, scope)?;
    class_body_declaration_from_bases(db, &env, class, table.symbol(symbol).name()).map(Box::new)
}

pub(super) fn class_body_declaration_from_bases<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    class: StaticClassLiteral<'db>,
    name: &str,
) -> Option<ClassBodyDeclaration<'db>> {
    let mut inherited = MroLookup::new(
        db,
        env,
        class.identity_specialization(db).iter_mro(db).skip(1),
    )
    .class_body_declaration(name)?;
    // Hash definitions are checked against the hash protocol, not inherited annotations.
    // Retain qualifiers such as `ClassVar`, which still constrain instance assignments.
    if name == "__hash__"
        && let ClassBodyDeclaration::Declared { member, .. } = &mut inherited
    {
        member.place = Place::Undefined;
    }
    Some(inherited)
}
