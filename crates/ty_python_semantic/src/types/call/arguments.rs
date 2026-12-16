use crate::Db;
use std::borrow::Cow;
use std::cell::OnceCell;
use std::fmt::Display;
use std::hash::BuildHasherDefault;

use itertools::{Either, Itertools};
use ruff_python_ast as ast;
use ruff_python_ast::name::Name;
use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;

use crate::ProgramEnvironment;
use crate::subscript::PyIndex;
use crate::types::tuple::{TupleLength, TupleSpec};
use crate::types::type_expansion::expand_elements;
use crate::types::typed_dict::{
    TypedDictOpenness, UnpackedTypedDictKey, extract_unpacked_typed_dict_from_value_type,
};
use crate::types::{IntersectionType, Type, TypeContext, UnionType, expand_type};
use crate::{FxIndexMap, FxIndexSet};

/// Maximum total number of expanded argument type combinations across all arguments
/// in [`CallArgumentExpansions::iter`].
///
/// See: [pyright's `maxTotalOverloadArgTypeExpansionCount`][pyright]
///
/// [pyright]: https://github.com/microsoft/pyright/blob/5a325e4874e775436671eed65ad696787a1ef74b/packages/pyright-internal/src/analyzer/typeEvaluator.ts#L566
const MAX_TOTAL_EXPANSION: usize = 256;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Argument<'a> {
    /// The synthetic `self` or `cls` argument, which doesn't appear explicitly at the call site.
    Synthetic,
    /// A positional argument.
    Positional,
    /// A starred positional argument (e.g. `*args`) containing the specified number of elements.
    Variadic,
    /// A keyword argument (e.g. `a=1`).
    Keyword(&'a str),
    /// The double-starred keywords argument (e.g. `**kwargs`).
    Keywords,
}

/// Arguments for a single call, in source order, along with inferred types for each argument.
#[derive(Clone, Debug, Default)]
pub(crate) struct CallArguments<'a, 'db> {
    items: Vec<CallArgument<'a, 'db>>,
}

/// An argument to a call and its inferred types, when available.
///
/// Each variant represents one argument, even when `*args` or `**kwargs` supplies values for
/// multiple parameters. For unpacked arguments, the stored types describe the expression before
/// unpacking; the types of its values are derived when matching the call.
///
/// For example:
///
/// ```py
/// def pair(x: int, y: str) -> None: ...
///
/// pair(*(1, "two"))
/// ```
///
/// This call has one [`CallArgument::Variadic`] with source type
/// `tuple[Literal[1], Literal["two"]]`. Matching supplies `Literal[1]` to `x` and
/// `Literal["two"]` to `y`. Both parameter matches refer to the same source argument index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CallArgument<'a, 'db> {
    /// A receiver passed as `self` or `cls` without an explicit argument at the call site.
    Synthetic(CallArgumentTypes<'db>),
    /// A positional argument, such as `value` in `f(value)`.
    Positional(CallArgumentTypes<'db>),
    /// A named keyword argument, such as `name=value` in `f(name=value)`.
    Keyword {
        name: &'a str,
        types: CallArgumentTypes<'db>,
    },
    /// A starred positional argument, such as `*args` in `f(*args)`.
    Variadic(VariadicArgument<'db>),
    /// A double-starred keyword argument, such as `**kwargs` in `f(**kwargs)`.
    Keywords(KeywordArgument<'db>),
}

impl<'a, 'db> CallArgument<'a, 'db> {
    fn new(argument: Argument<'a>, ty: Option<Type<'db>>) -> Self {
        let types = CallArgumentTypes::new(ty);
        match argument {
            Argument::Synthetic => Self::Synthetic(types),
            Argument::Positional => Self::Positional(types),
            Argument::Keyword(name) => Self::Keyword { name, types },
            Argument::Variadic => Self::Variadic(VariadicArgument::Type(types)),
            Argument::Keywords => Self::Keywords(KeywordArgument::Type {
                types,
                excluded: Vec::new(),
            }),
        }
    }

    pub(crate) fn kind(&self) -> Argument<'a> {
        match self {
            Self::Synthetic(_) => Argument::Synthetic,
            Self::Positional(_) => Argument::Positional,
            Self::Keyword { name, .. } => Argument::Keyword(name),
            Self::Variadic(_) => Argument::Variadic,
            Self::Keywords(_) => Argument::Keywords,
        }
    }

    /// The inferred type of the source expression, before unpacking its elements.
    pub(crate) fn source_types(&self) -> &CallArgumentTypes<'db> {
        match self {
            Self::Synthetic(types) | Self::Positional(types) | Self::Keyword { types, .. } => types,
            Self::Variadic(argument) => argument.source_types(),
            Self::Keywords(argument) => argument.source_types(),
        }
    }

    fn source_types_mut(&mut self) -> &mut CallArgumentTypes<'db> {
        match self {
            Self::Synthetic(types) | Self::Positional(types) | Self::Keyword { types, .. } => types,
            Self::Variadic(
                VariadicArgument::Type(types) | VariadicArgument::Sequence { types, .. },
            )
            | Self::Keywords(
                KeywordArgument::Type { types, .. } | KeywordArgument::Known { types, .. },
            ) => types,
        }
    }

    pub(crate) fn source_type(&self) -> Option<Type<'db>> {
        self.source_types().get_default()
    }

    /// The type supplied to a matched parameter. Splats supply their matched element type,
    /// while ordinary arguments may be inferred using the parameter's type as context.
    pub(crate) fn matched_type(
        &self,
        declared: impl Into<Option<Type<'db>>>,
        matched: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        matched.or_else(|| {
            self.ordinary_types()?
                .try_get_for_declared_type(declared.into())
        })
    }

    /// A splatted argument supplies the type of its matched element. For an ordinary argument,
    /// if inference with one or more expected types gave the same result each time, use that
    /// result. Otherwise, use the type inferred without an expected type, if available.
    pub(super) fn default_matched_type(&self, matched: Option<Type<'db>>) -> Option<Type<'db>> {
        matched.or_else(|| self.ordinary_types()?.get_default())
    }

    /// Returns the inferred types of a positional argument, a named keyword argument, or a
    /// synthetic receiver. Returns `None` for `*args` and `**kwargs` because their stored types
    /// describe the whole iterable or mapping. Matching supplies the type of each unpacked value.
    fn ordinary_types(&self) -> Option<&CallArgumentTypes<'db>> {
        match self {
            Self::Synthetic(types) | Self::Positional(types) | Self::Keyword { types, .. } => {
                Some(types)
            }
            Self::Variadic(_) | Self::Keywords(_) => None,
        }
    }

    fn expand(&self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Option<Vec<Self>> {
        Some(match self {
            Self::Variadic(argument) => argument
                .expand(db, env)?
                .into_iter()
                .map(Self::Variadic)
                .collect(),
            Self::Keywords(argument) => argument
                .expand(db, env)?
                .into_iter()
                .map(Self::Keywords)
                .collect(),
            Self::Synthetic(_) | Self::Positional(_) | Self::Keyword { .. } => {
                expand_type(db, env, self.source_type()?)?
                    .into_iter()
                    .map(|ty| Self::new(self.kind(), Some(ty)))
                    .collect()
            }
        })
    }
}

/// A starred argument, whose source type and unpacked positional values serve different purposes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum VariadicArgument<'db> {
    Type(CallArgumentTypes<'db>),
    Sequence {
        types: CallArgumentTypes<'db>,
        sequence: TupleSpec<'db>,
    },
}

/// Positional information used when matching a starred argument to a signature.
pub(crate) struct VariadicArgumentMatch<'db> {
    pub(crate) types: Vec<Type<'db>>,
    pub(crate) length: TupleLength,
    pub(crate) variable_element: Option<Type<'db>>,
}

impl<'db> VariadicArgument<'db> {
    fn source_types(&self) -> &CallArgumentTypes<'db> {
        match self {
            Self::Type(types) | Self::Sequence { types, .. } => types,
        }
    }

    fn source_type(&self) -> Option<Type<'db>> {
        self.source_types().get_default()
    }

    pub(crate) fn sequence(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<Cow<'_, TupleSpec<'db>>> {
        Some(match self {
            Self::Type(_) => self.source_type()?.iterate(db, env),
            Self::Sequence { sequence, .. } => Cow::Borrowed(sequence),
        })
    }

    /// Return the suffix of this positional unpack that a wrapper function forwards to its callback.
    ///
    /// `consumed` counts the leading elements of this unpack that bind to the wrapper's
    /// prefix parameters. In `invoke(*(callback, x), y)`, `invoke` takes `callback`
    /// (`consumed` is 1), leaving `*(x,)` for the forwarded call.
    ///
    /// Slice union members independently so overload resolution can distinguish their suffixes.
    /// Returns `None` if any member has fewer than `consumed` fixed leading elements.
    pub(super) fn without_prefix(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        consumed: usize,
    ) -> Option<Self> {
        let start = i32::try_from(consumed).ok()?;
        let suffix = |sequence: &TupleSpec<'db>| match sequence.len() {
            // Slicing into a variable segment can lose the types and positions of trailing elements.
            TupleLength::Fixed(prefix) | TupleLength::Variable(prefix, _) if consumed <= prefix => {
                sequence
                    .py_slice_type(db, env, Some(start), None, None)
                    .ok()
            }
            _ => None,
        };
        let ty = match self {
            Self::Sequence { sequence, .. } => suffix(sequence)?,
            Self::Type(types) => {
                let suffix_for_type = |ty: &Type<'db>| suffix(&ty.iterate(db, env));
                match types.get_default()?.expand_top_level_aliases(db, env) {
                    Type::Union(union) => union.try_map(db, env, suffix_for_type)?,
                    ty => suffix_for_type(&ty)?,
                }
            }
        };
        Some(Self::Type(CallArgumentTypes::new(Some(ty))))
    }

    fn is_fixed_sequence(&self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> bool {
        match self {
            Self::Type(_) => self
                .source_type()
                .and_then(|ty| ty.tuple_instance_spec(db, env))
                .is_some_and(|spec| spec.as_fixed_length().is_some()),
            Self::Sequence { sequence, .. } => sequence.as_fixed_length().is_some(),
        }
    }

    fn expand(&self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Option<Vec<Self>> {
        Some(match self {
            Self::Type(_) => expand_type(db, env, self.source_type()?)?
                .into_iter()
                .map(|ty| Self::Type(CallArgumentTypes::new(Some(ty))))
                .collect(),
            Self::Sequence { types, sequence } => {
                expand_elements(db, env, sequence.as_fixed_length()?.iter_all_elements())?
                    .into_iter()
                    .map(|elements| Self::Sequence {
                        types: types.clone(),
                        sequence: TupleSpec::heterogeneous(elements),
                    })
                    .collect()
            }
        })
    }

    pub(crate) fn matching(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        preserve_union_alternatives: bool,
    ) -> VariadicArgumentMatch<'db> {
        if let Self::Sequence { sequence, .. } = self {
            return VariadicArgumentMatch {
                types: sequence.iter_element_types(db).collect(),
                length: sequence.len(),
                variable_element: sequence.variable_element_type(db),
            };
        }
        let Some(ty) = self.source_type() else {
            return VariadicArgumentMatch {
                types: Vec::new(),
                length: TupleLength::unknown(),
                variable_element: None,
            };
        };

        // Iterating `P.args` would discard its identity and yield its `object` upper bound.
        if let Some(paramspec) = ty.as_paramspec_typevar(db) {
            return VariadicArgumentMatch {
                types: Vec::new(),
                length: TupleLength::unknown(),
                variable_element: Some(paramspec),
            };
        }

        // Iterating a union as a whole can introduce arities absent from every member. Iterating
        // members separately allows matching to use their minimum length and per-position types,
        // but loses correlations between members.
        if preserve_union_alternatives && let Type::Union(union) = ty.resolve_type_alias(db) {
            let mut sequences = Vec::with_capacity(union.elements(db).len());
            if union.has_aliases(db) {
                union.for_each_expanded_element(db, |ty| sequences.push(ty.iterate(db, env)));
            } else {
                sequences.extend(union.elements(db).iter().map(|ty| ty.iterate(db, env)));
            }
            let minimum = sequences
                .iter()
                .map(|spec| spec.len().minimum())
                .min()
                .unwrap_or(0);
            let any_variable = sequences.iter().any(|spec| spec.len().is_variable());
            let max_elements = sequences
                .iter()
                .map(|spec| spec.iter_element_types(db).count())
                .max()
                .unwrap_or(0);
            let variable_types: Vec<_> = sequences
                .iter()
                .filter_map(|spec| spec.variable_element_type(db))
                .collect();
            let variable_element = (!variable_types.is_empty())
                .then(|| UnionType::from_elements_leave_aliases(db, env, variable_types));
            let mut types = Vec::new();
            for index in 0..i32::try_from(max_elements).unwrap_or(i32::MAX) {
                let positional_types: Vec<_> = sequences
                    .iter()
                    .filter_map(|spec| spec.py_index(db, env, index).ok())
                    .collect();
                if positional_types.is_empty() {
                    break;
                }
                types.push(UnionType::from_elements_leave_aliases(
                    db,
                    env,
                    positional_types,
                ));
            }
            let length = if any_variable || types.len() > minimum {
                TupleLength::Variable(minimum, 0)
            } else {
                TupleLength::Fixed(minimum)
            };
            return VariadicArgumentMatch {
                types,
                length,
                variable_element,
            };
        }

        let sequence = ty.iterate(db, env);
        VariadicArgumentMatch {
            types: sequence.iter_element_types(db).collect(),
            length: sequence.len(),
            variable_element: sequence.variable_element_type(db),
        }
    }
}

/// A double-starred argument, with operations shared by all consumers of its keyword values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum KeywordArgument<'db> {
    Type {
        types: CallArgumentTypes<'db>,
        /// Names consumed by wrappers before forwarding this mapping to a `ParamSpec`.
        excluded: Vec<Name>,
    },
    Known {
        types: CallArgumentTypes<'db>,
        keywords: UnpackedKeywords<'db>,
    },
}

/// Known keyword values and possible undeclared keys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct UnpackedKeywords<'db> {
    pub(crate) keys: Box<[(Name, UnpackedTypedDictKey<'db>)]>,
    pub(crate) openness: TypedDictOpenness<'db>,
}

/// One possible mapping in a `**` argument, with the keys that can still reach `**kwargs`.
pub(super) struct UnpackedMapping<'db> {
    source: Type<'db>,
    /// `None` means the key type isn't a finite set of string literals.
    remaining: Option<FxHashSet<&'db str>>,
}

impl<'db> UnpackedMapping<'db> {
    /// Returns the mapping type if it can supply this parameter. Removes named parameters
    /// from the remaining keys so that only unused names can reach `**kwargs`.
    pub(super) fn take_keyword(&mut self, name: Option<&Name>) -> Option<Type<'db>> {
        let possible = match (&mut self.remaining, name) {
            (Some(keys), Some(name)) => keys.remove(name.as_str()),
            (Some(keys), None) => !keys.is_empty(),
            (None, _) => true,
        };
        possible.then_some(self.source)
    }
}

impl<'db> KeywordArgument<'db> {
    fn source_types(&self) -> &CallArgumentTypes<'db> {
        match self {
            Self::Type { types, .. } | Self::Known { types, .. } => types,
        }
    }

    pub(crate) fn source_type(&self) -> Option<Type<'db>> {
        self.source_types().get_default()
    }

    /// Whether all keyword values were captured at the call site, rather than described by a type.
    pub(crate) fn is_complete(&self) -> bool {
        matches!(self, Self::Known { keywords, .. }
            if matches!(keywords.openness, TypedDictOpenness::Closed)
                && keywords.keys.iter().all(|(_, key)| key.is_required))
    }

    pub(crate) fn explicit_keyword_names(&self) -> impl Iterator<Item = &Name> {
        let keys = match self {
            Self::Type { .. } => [].as_slice(),
            Self::Known { keywords, .. } => keywords.keys.as_ref(),
        };
        keys.iter()
            .filter_map(|(name, key)| key.is_required.then_some(name))
    }

    /// Removes the names that bind to the wrapper before forwarding the remaining keywords.
    pub(super) fn remove_prefix(&mut self, prefix: &[Parameter<'db>]) {
        match self {
            Self::Type { excluded, .. } => {
                excluded.extend(prefix.iter().filter_map(Parameter::keyword_name).cloned());
            }
            Self::Known { keywords, .. } => {
                let mut keys = std::mem::take(&mut keywords.keys).into_vec();
                keys.retain(|(name, _)| !prefix.iter().any(|p| p.keyword_name() == Some(name)));
                keywords.keys = keys.into_boxed_slice();
            }
        }
    }

    pub(super) fn excluded_names(&self) -> &[Name] {
        match self {
            Self::Type { excluded, .. } => excluded,
            Self::Known { .. } => &[],
        }
    }

    /// Keeps each mapping in a union paired with the names its `keys()` can yield.
    /// Looking up a name on the whole union can introduce `Unknown` from members that
    /// cannot supply it, even when every possible value of that name is known.
    pub(super) fn unpack_mappings(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> SmallVec<[UnpackedMapping<'db>; 1]> {
        let source = self
            .source_type()
            .unwrap_or(Type::unknown())
            .expand_top_level_aliases(db, env);
        let members = source
            .as_union()
            .map_or(std::slice::from_ref(&source), |union| union.elements(db));
        members
            .iter()
            .map(|&source| UnpackedMapping {
                source,
                remaining: self.literal_mapping_keys(db, env, source),
            })
            .collect()
    }

    fn literal_mapping_keys(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        source: Type<'db>,
    ) -> Option<FxHashSet<&'db str>> {
        if source.is_unknown() || source.as_paramspec_typevar(db).is_some() {
            return None;
        }
        let mut names: FxHashSet<_> = source
            .unpacked_key_type(db, env)?
            .expand_top_level_aliases(db, env)
            .string_literal_values(db)?
            .collect();
        for excluded in self.excluded_names() {
            names.remove(excluded.as_str());
        }
        Some(names)
    }

    fn expand(&self, db: &'db dyn Db, env: &ProgramEnvironment<'db>) -> Option<Vec<Self>> {
        Some(match self {
            Self::Type { excluded, .. } => expand_type(db, env, self.source_type()?)?
                .into_iter()
                .map(|ty| Self::Type {
                    types: CallArgumentTypes::new(Some(ty)),
                    excluded: excluded.clone(),
                })
                .collect(),
            Self::Known { types, keywords } => {
                expand_elements(db, env, keywords.keys.iter().map(|(_, key)| key.value_ty))?
                    .into_iter()
                    .map(|elements| Self::Known {
                        types: types.clone(),
                        keywords: UnpackedKeywords {
                            keys: keywords
                                .keys
                                .iter()
                                .zip(elements)
                                .map(|((name, key), value_ty)| {
                                    (name.clone(), UnpackedTypedDictKey { value_ty, ..*key })
                                })
                                .collect(),
                            openness: keywords.openness,
                        },
                    })
                    .collect()
            }
        })
    }

    pub(crate) fn unpack(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<UnpackedKeywords<'db>> {
        if let Self::Known { keywords, .. } = self {
            return Some(keywords.clone());
        }
        let mut unpacked =
            extract_unpacked_typed_dict_from_value_type(db, env, self.source_type()?)?;
        for name in self.excluded_names() {
            unpacked.keys.remove(name);
        }
        Some(UnpackedKeywords {
            keys: unpacked.keys.into_iter().collect(),
            openness: unpacked.openness,
        })
    }

    /// Returns the value supplied when every member of the mapping can provide this key.
    pub(super) fn value_type(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        name: Option<&str>,
    ) -> Type<'db> {
        let Some(ty) = self.source_type() else {
            return Type::unknown();
        };
        ty.as_paramspec_typevar(db)
            .unwrap_or_else(|| ty.unpacked_value_type(db, env, name))
    }
}

/// Inferred types for a given argument.
///
/// Note that a single argument may produce multiple distinct inferred types when inferred
/// with type context across multiple bindings.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct CallArgumentTypes<'db> {
    fallback_type: Option<Type<'db>>,
    types: ContextualTypes<'db>,
}

/// Maps each declared parameter type to the argument type inferred against it.
/// For an unpacked tuple parameter, the key is the type of the matched element.
///
/// Keep the first pair inline. Only a second distinct declared type requires a hash map.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum ContextualTypes<'db> {
    #[default]
    Empty,
    One(Type<'db>, Type<'db>),
    Many(FxHashMap<Type<'db>, Type<'db>>),
}

impl<'db> CallArgumentTypes<'db> {
    fn new(fallback_ty: Option<Type<'db>>) -> Self {
        Self {
            fallback_type: fallback_ty,
            types: ContextualTypes::Empty,
        }
    }

    /// Returns the most appropriate type of this argument when there is no specific declared type.
    pub(crate) fn get_default(&self) -> Option<Type<'db>> {
        // If this type was inferred against exactly one declared type, or was inferred against
        // multiple, but resulted in a single inferred type, we have an exact type to return.
        match &self.types {
            ContextualTypes::Empty => self.fallback_type,
            ContextualTypes::One(_, ty) => Some(*ty),
            ContextualTypes::Many(types) => types
                .values()
                .all_equal_value()
                .ok()
                .copied()
                .or(self.fallback_type),
        }
    }

    /// Returns the type of this argument when inferred against the provided declared type.
    ///
    /// An unannotated parameter supplies no expected type. Use the result inferred without
    /// context for that overload, even if another overload provided an expected type.
    fn try_get_for_declared_type(&self, declared: Option<Type<'db>>) -> Option<Type<'db>> {
        match declared {
            Some(ty) => match &self.types {
                ContextualTypes::Empty => None,
                ContextualTypes::One(key, value) => (*key == ty).then_some(*value),
                ContextualTypes::Many(types) => types.get(&ty).copied(),
            },
            None => self.fallback_type,
        }
        .or_else(|| self.get_default())
    }

    /// Returns the argument type inferred for this declared type, falling back to
    /// [`Self::get_default`] or `Unknown` if that inference is unavailable.
    pub(super) fn get_for_declared_type(&self, declared: Option<Type<'db>>) -> Type<'db> {
        self.try_get_for_declared_type(declared)
            .unwrap_or(Type::unknown())
    }

    /// Insert the type of this argument when inferred with the provided type context.
    fn insert(&mut self, tcx: impl Into<TypeContext<'db>>, ty: Type<'db>) {
        match tcx.into().expected_type() {
            None => self.fallback_type = Some(ty),
            Some(tcx) => match &mut self.types {
                ContextualTypes::Empty => self.types = ContextualTypes::One(tcx, ty),
                ContextualTypes::One(key, value) if *key == tcx => *value = ty,
                ContextualTypes::One(key, value) => {
                    self.types =
                        ContextualTypes::Many([(*key, *value), (tcx, ty)].into_iter().collect());
                }
                ContextualTypes::Many(types) => {
                    types.insert(tcx, ty);
                }
            },
        }
    }

    fn iter(&self) -> impl Iterator<Item = (TypeContext<'db>, Type<'db>)> {
        let entries = match &self.types {
            ContextualTypes::Empty => Either::Left(None.into_iter()),
            ContextualTypes::One(key, value) => Either::Left(Some((key, value)).into_iter()),
            ContextualTypes::Many(types) => Either::Right(types.iter()),
        };
        entries
            .map(|(tcx, ty)| (TypeContext::preference(Some(*tcx)), *ty))
            .chain(self.fallback_type.map(|ty| (TypeContext::default(), ty)))
    }
}

impl<'a, 'db> CallArguments<'a, 'db> {
    /// Create `CallArguments` from AST arguments. We will use the provided callback to obtain the
    /// type of each splatted argument, so that we can determine its length. All other arguments
    /// will remain uninitialized.
    pub(crate) fn from_arguments(
        arguments: &'a ast::Arguments,
        mut infer_argument_type: impl FnMut(&ast::ArgOrKeyword, &ast::Expr) -> Type<'db>,
    ) -> Self {
        let mut call_arguments = Self {
            items: Vec::with_capacity(arguments.len()),
        };

        for arg_or_keyword in arguments.iter_source_order() {
            let (argument, ty) = match arg_or_keyword {
                ast::ArgOrKeyword::Arg(arg) => match arg {
                    ast::Expr::Starred(ast::ExprStarred { value, .. }) => {
                        let ty = infer_argument_type(&arg_or_keyword, value);
                        (Argument::Variadic, Some(ty))
                    }
                    _ => (Argument::Positional, None),
                },
                ast::ArgOrKeyword::Keyword(ast::Keyword { arg, value, .. }) => {
                    if let Some(arg) = arg {
                        (Argument::Keyword(&arg.id), None)
                    } else {
                        let ty = infer_argument_type(&arg_or_keyword, value);
                        (Argument::Keywords, Some(ty))
                    }
                }
            };
            call_arguments.items.push(CallArgument::new(argument, ty));
        }

        call_arguments
    }

    /// Like [`Self::from_arguments`] but fills as much typing info in as possible.
    ///
    /// This currently only exists for the LSP usecase, and shouldn't be used in normal
    /// typechecking.
    pub(crate) fn from_arguments_typed(
        arguments: &'a ast::Arguments,
        mut infer_argument_type: impl FnMut(&ast::Expr) -> Option<Type<'db>>,
    ) -> Self {
        let call_arguments: Self = arguments
            .iter_source_order()
            .map(|arg_or_keyword| match arg_or_keyword {
                ast::ArgOrKeyword::Arg(arg) => match arg {
                    ast::Expr::Starred(ast::ExprStarred { value, .. }) => {
                        let ty = infer_argument_type(value).unwrap_or(Type::unknown());
                        (Argument::Variadic, Some(ty))
                    }
                    _ => {
                        let ty = infer_argument_type(arg).unwrap_or(Type::unknown());
                        (Argument::Positional, Some(ty))
                    }
                },
                ast::ArgOrKeyword::Keyword(ast::Keyword { arg, value, .. }) => {
                    let ty = infer_argument_type(value).unwrap_or(Type::unknown());
                    if let Some(arg) = arg {
                        (Argument::Keyword(&arg.id), Some(ty))
                    } else {
                        (Argument::Keywords, Some(ty))
                    }
                }
            })
            .collect();
        call_arguments.with_known_unpacking(arguments, infer_argument_type)
    }

    /// Retain the elements of collections constructed directly at an unpacking site.
    ///
    /// ```py
    /// def pair(x: int, y: str) -> None: ...
    ///
    /// pair(*[1, "two"])  # VariadicArgument::Sequence
    /// pair(**{"x": 1, "y": "two"})  # KeywordArgument::Known
    /// ```
    ///
    /// The sequence records each element's type in order. The keyword collection associates each
    /// name with its value's type, so `1` binds to `x` and `"two"` binds to `y` in both calls.
    /// Aliases retain ordinary type-based unpacking, since their contents may have changed.
    ///
    /// Ordinary tuple types already describe their elements. List and dictionary types do not
    /// retain the contents needed for call binding, even when those contents are known here.
    /// The callback reads types inferred while checking the enclosing collection expression.
    pub(crate) fn with_known_unpacking(
        mut self,
        arguments: &ast::Arguments,
        mut expression_type: impl FnMut(&ast::Expr) -> Option<Type<'db>>,
    ) -> Self {
        for (argument, source) in self.items.iter_mut().zip(arguments.iter_source_order()) {
            match (argument, source) {
                (
                    CallArgument::Variadic(argument),
                    ast::ArgOrKeyword::Arg(ast::Expr::Starred(ast::ExprStarred { value, .. })),
                ) => {
                    // Set literals keep ordinary type-based unpacking. Handling duplicate elements
                    // and unspecified iteration order is not worth the extra complexity for now.
                    let ast::Expr::List(ast::ExprList { elts, .. }) = value.as_ref() else {
                        continue;
                    };
                    let Some(elements) = elts
                        .iter()
                        .map(|element| {
                            if element.is_starred_expr() {
                                None
                            } else {
                                expression_type(element)
                            }
                        })
                        .collect::<Option<Vec<_>>>()
                    else {
                        continue;
                    };
                    *argument = VariadicArgument::Sequence {
                        types: argument.source_types().clone(),
                        sequence: TupleSpec::heterogeneous(elements),
                    };
                }
                (
                    CallArgument::Keywords(argument),
                    ast::ArgOrKeyword::Keyword(ast::Keyword {
                        arg: None, value, ..
                    }),
                ) => {
                    let ast::Expr::Dict(ast::ExprDict { items, .. }) = value else {
                        continue;
                    };
                    let mut keywords = FxIndexMap::with_capacity_and_hasher(
                        items.len(),
                        BuildHasherDefault::default(),
                    );
                    let all_entries_known = items.iter().all(|ast::DictItem { key, value }| {
                        let Some(ast::Expr::StringLiteral(key)) = key else {
                            return false;
                        };
                        let Some(value_ty) = expression_type(value) else {
                            return false;
                        };
                        // Replacing a duplicate key preserves its first position in the dictionary.
                        keywords.insert(
                            Name::new(key.value.to_str()),
                            UnpackedTypedDictKey {
                                value_ty,
                                is_required: true,
                                definition: None,
                            },
                        );
                        true
                    });
                    if all_entries_known {
                        *argument = KeywordArgument::Known {
                            types: argument.source_types().clone(),
                            keywords: UnpackedKeywords {
                                keys: keywords.into_iter().collect(),
                                openness: TypedDictOpenness::Closed,
                            },
                        };
                    }
                }
                _ => {}
            }
        }
        self
    }

    /// Create a [`CallArguments`] with no arguments.
    pub(crate) fn none() -> Self {
        Self::default()
    }

    /// Create a [`CallArguments`] from an iterator over non-variadic positional argument types.
    pub(crate) fn positional(positional_tys: impl IntoIterator<Item = Type<'db>>) -> Self {
        positional_tys
            .into_iter()
            .map(|ty| (Argument::Positional, Some(ty)))
            .collect()
    }

    pub(super) fn push(&mut self, argument: CallArgument<'a, 'db>) {
        self.items.push(argument);
    }

    pub(crate) fn len(&self) -> usize {
        self.items.len()
    }

    pub(super) fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub(crate) fn is_variadic(&self, index: usize) -> bool {
        self.items.get(index).is_some_and(|argument| {
            matches!(
                argument,
                CallArgument::Variadic(_) | CallArgument::Keywords(_)
            )
        })
    }

    pub(crate) fn get(&self, index: usize) -> Option<&CallArgument<'a, 'db>> {
        self.items.get(index)
    }

    /// The inferred source expression types, before any argument unpacking.
    pub(crate) fn source_types(&self, index: usize) -> Option<&CallArgumentTypes<'db>> {
        self.items.get(index).map(CallArgument::source_types)
    }

    pub(crate) fn insert_type(
        &mut self,
        index: usize,
        tcx: impl Into<TypeContext<'db>>,
        ty: Type<'db>,
    ) {
        self.items
            .get_mut(index)
            .expect("argument index should be valid")
            .source_types_mut()
            .insert(tcx, ty);
    }

    pub(crate) fn clear_types(&mut self, index: usize) {
        *self
            .items
            .get_mut(index)
            .expect("argument index should be valid")
            .source_types_mut() = CallArgumentTypes::default();
    }

    /// Returns `true` if the inferred types are equal for the given set of argument indices.
    pub(crate) fn inferred_types_equal_at(&self, other: &Self, argument_indices: &[usize]) -> bool {
        argument_indices
            .iter()
            .all(|&index| self.items.get(index) == other.items.get(index))
    }

    /// Prepend an optional extra synthetic argument (for a `self` or `cls` parameter) to the front
    /// of this argument list. (If `bound_self` is none, we return the argument list
    /// unmodified.)
    pub(crate) fn with_self(&self, bound_self: Option<Type<'db>>) -> Cow<'_, Self> {
        if bound_self.is_some() {
            let mut items = Vec::with_capacity(self.items.len() + 1);
            items.push(CallArgument::new(Argument::Synthetic, bound_self));
            items.extend(self.items.iter().cloned());
            Cow::Owned(CallArguments { items })
        } else {
            Cow::Borrowed(self)
        }
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &CallArgument<'a, 'db>> + '_ {
        self.items.iter()
    }

    /// Create a new [`CallArguments`] starting from the specified index.
    fn start_from(&self, index: usize) -> Self {
        Self {
            items: self.items[index..].to_vec(),
        }
    }

    /// Returns the `functools.partial(...)` bound-argument slice and whether it is concrete enough
    /// to synthesize a precise partial signature.
    pub(crate) fn functools_partial_bound_arguments(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<(Self, bool)> {
        let bound_call_arguments = self.start_from(1);
        let mut can_synthesize_signature = true;

        for argument in bound_call_arguments.iter() {
            match argument {
                CallArgument::Variadic(argument) => {
                    if !argument.is_fixed_sequence(db, env) {
                        return None;
                    }
                }
                CallArgument::Keywords(argument) => {
                    // Known `TypedDict` items can still be checked against their target
                    // parameters, even though possible hidden items prevent us from synthesizing
                    // a precise partial signature.
                    argument.unpack(db, env)?;
                    can_synthesize_signature &= argument.is_complete();
                }
                CallArgument::Positional(_)
                | CallArgument::Synthetic(_)
                | CallArgument::Keyword { .. } => {}
            }
        }

        Some((bound_call_arguments, can_synthesize_signature))
    }

    /// Prepares lazy argument type expansions for overload resolution.
    pub(super) fn expansions<'s>(
        &'s self,
        db: &'db dyn Db,
        env: &'s ProgramEnvironment<'db>,
    ) -> CallArgumentExpansions<'s, 'a, 'db> {
        CallArgumentExpansions {
            arguments: self,
            db,
            env,
            types: OnceCell::new(),
        }
    }

    pub(super) fn display<'env>(
        &'env self,
        db: &'db dyn Db,
        env: &'env ProgramEnvironment<'db>,
    ) -> impl Display + 'env {
        struct DisplayCallArgumentTypes<'env, 'a, 'db> {
            types: &'a CallArgumentTypes<'db>,
            db: &'db dyn Db,
            env: &'env ProgramEnvironment<'db>,
        }

        impl std::fmt::Display for DisplayCallArgumentTypes<'_, '_, '_> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                let db = self.db;
                f.debug_map()
                    .entries(self.types.iter().map(|(tcx, ty)| {
                        (
                            tcx.expected_type()
                                .as_ref()
                                .map(|ty| ty.display(db, self.env)),
                            ty.display(db, self.env),
                        )
                    }))
                    .finish()
            }
        }

        std::fmt::from_fn(move |f| {
            f.write_str("(")?;
            for (index, argument) in self.iter().enumerate() {
                if index > 0 {
                    write!(f, ", ")?;
                }
                let types = argument.source_types();
                match argument.kind() {
                    Argument::Synthetic => {
                        write!(f, "self: {}", DisplayCallArgumentTypes { types, db, env })?;
                    }
                    Argument::Positional => {
                        write!(f, "{}", DisplayCallArgumentTypes { types, db, env })?;
                    }
                    Argument::Variadic => {
                        write!(f, "*{}", DisplayCallArgumentTypes { types, db, env })?;
                    }
                    Argument::Keyword(name) => write!(
                        f,
                        "{}={}",
                        name,
                        DisplayCallArgumentTypes { types, db, env }
                    )?,
                    Argument::Keywords => {
                        write!(f, "**{}", DisplayCallArgumentTypes { types, db, env })?;
                    }
                }
            }
            f.write_str(")")
        })
    }
}

/// Union bounds that can narrow this argument further after ordinary expansion.
/// A narrowed argument such as `T & ~int` still carries the bound of `T`.
fn union_bounds<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
) -> impl Iterator<Item = UnionType<'db>> {
    let positive = match ty.resolve_type_alias(db) {
        Type::Intersection(intersection) => Either::Left(intersection.iter_positive(db)),
        ty => Either::Right(std::iter::once(ty)),
    };
    positive.filter_map(move |ty| {
        ty.as_typevar()?
            .typevar(db)
            .upper_bound(db, env)?
            .expand_top_level_aliases(db, env)
            .as_union()
    })
}

struct ArgumentExpansion<'a, 'db> {
    ordinary: Option<Vec<CallArgument<'a, 'db>>>,
    has_bounds: bool,
}

/// Shares each argument's type expansion between overload checks and argument list expansion.
pub(super) struct CallArgumentExpansions<'s, 'a, 'db> {
    arguments: &'s CallArguments<'a, 'db>,
    db: &'db dyn Db,
    env: &'s ProgramEnvironment<'db>,
    types: OnceCell<Box<[OnceCell<ArgumentExpansion<'a, 'db>>]>>,
}

impl<'a, 'db> CallArgumentExpansions<'_, 'a, 'db> {
    /// Determines how to expand an argument, computing this at most once.
    fn argument_expansion(&self, index: usize) -> &ArgumentExpansion<'a, 'db> {
        // TODO: For types inferred multiple times with distinct type context, we currently only
        // expand the default inference. Note that direct expansion of a type inferred against a
        // given declared type would not likely be assignable to other declared types without
        // re-inference, and so a more complete implementation would likely have to re-infer the
        // argument type against the union a given subset of type contexts before expansion. However,
        // this only shows up in very convoluted instances of generic call inference across multiple
        // overloads, and is unlikely to happen in practice.
        let argument = &self.arguments.items[index];
        // Most calls need no expansion; allocate the cache only when a check asks for it.
        let types = self.types.get_or_init(|| {
            std::iter::repeat_with(OnceCell::new)
                .take(self.arguments.len())
                .collect()
        });
        types[index].get_or_init(|| {
            let ordinary = argument.expand(self.db, self.env);
            let alternatives = ordinary
                .as_deref()
                .unwrap_or_else(|| std::slice::from_ref(argument));
            let has_bounds = argument.ordinary_types().is_some()
                && alternatives.iter().any(|alternative| {
                    alternative
                        .source_type()
                        .is_some_and(|ty| union_bounds(self.db, self.env, ty).next().is_some())
                });
            ArgumentExpansion {
                ordinary,
                has_bounds,
            }
        })
    }

    /// Ordinary alternatives that can be refined further by splitting type variable bounds.
    fn bound_inputs(&self, index: usize) -> Option<&[CallArgument<'a, 'db>]> {
        let expansion = self.argument_expansion(index);
        expansion.has_bounds.then(|| {
            expansion
                .ordinary
                .as_deref()
                .unwrap_or_else(|| std::slice::from_ref(&self.arguments.items[index]))
        })
    }

    /// If each ordinary alternative already fits an overload, try to keep its type variables
    /// intact. For example, one overload might accept `T` and another might accept `None`.
    pub(super) fn can_defer_bounds(
        &self,
        index: usize,
        matches: impl Fn(&CallArgument<'a, 'db>) -> bool,
    ) -> bool {
        self.bound_inputs(index).is_some_and(|alternatives| {
            alternatives.len() <= MAX_TOTAL_EXPANSION && alternatives.iter().all(matches)
        })
    }

    pub(super) fn is_expandable(&self, index: usize) -> bool {
        let expansion = self.argument_expansion(index);
        expansion.ordinary.is_some() || expansion.has_bounds
    }

    /// Whether a starred positional argument can expand into alternative types.
    pub(super) fn has_expandable_variadic(&self) -> bool {
        self.arguments.iter().enumerate().any(|(index, argument)| {
            matches!(argument, CallArgument::Variadic(_)) && self.is_expandable(index)
        })
    }

    /// Refine each ordinary alternative by intersecting it with each possible choice
    /// of bound members. Check the remaining call budget before building intersections.
    fn expand_bounds(&self, index: usize, mut limit: usize) -> Option<Vec<CallArgument<'a, 'db>>> {
        let alternatives = self.bound_inputs(index)?;
        let mut expanded = Vec::new();
        for alternative in alternatives {
            let ty = alternative.source_type()?;
            let bounds = union_bounds(self.db, self.env, ty)
                .filter_map(|bound| expand_type(self.db, self.env, Type::Union(bound)))
                .collect_vec();
            let count = bounds
                .iter()
                .try_fold(1usize, |count, members| count.checked_mul(members.len()))?;
            limit = limit.checked_sub(count)?;
            if bounds.is_empty() {
                expanded.push(alternative.clone());
                continue;
            }
            for members in bounds.into_iter().multi_cartesian_product() {
                let narrowed = IntersectionType::from_elements(
                    self.db,
                    self.env,
                    std::iter::once(ty).chain(members),
                );
                if !narrowed.is_never() {
                    expanded.push(CallArgument::new(alternative.kind(), Some(narrowed)));
                }
            }
        }
        Some(expanded)
    }

    /// Try ordinary argument expansion first so a successful match can preserve a type
    /// variable. On failure, restart with the original arguments. Splitting an early bound
    /// may resolve the call without splitting a later, unrelated union.
    pub(super) fn iter<'s>(
        &'s self,
        deferred: &'s FxIndexSet<usize>,
    ) -> impl Iterator<Item = Expansion<'a, 'db>> + 's {
        let has_bounds =
            (0..self.arguments.len()).any(|index| self.argument_expansion(index).has_bounds);
        // Hitting the limit on ordinary expansion still leaves a chance to resolve the
        // call by splitting an earlier bound. Report the limit if the second pass hits it.
        self.iter_pass(None)
            .take_while(move |step| !has_bounds || !matches!(step, Expansion::LimitReached(_)))
            .chain(
                has_bounds
                    .then_some(deferred)
                    .into_iter()
                    .flat_map(|deferred| self.iter_pass(Some(deferred))),
            )
    }

    fn iter_pass<'s>(
        &'s self,
        deferred: Option<&'s FxIndexSet<usize>>,
    ) -> impl Iterator<Item = Expansion<'a, 'db>> + 's {
        // In the second pass, split bounds in source order unless ordinary expansion
        // already covers that argument. Among deferred bounds, try bare variables before
        // refining an ordinary alternative such as the `T` in `T | None` again.
        let later = deferred
            .into_iter()
            .flatten()
            .copied()
            .sorted_by_key(|&index| self.argument_expansion(index).ordinary.is_some());
        let steps = (0..self.arguments.len())
            .map(move |index| (index, deferred.is_some_and(|later| !later.contains(&index))))
            .chain(later.map(|index| (index, true)));

        // Keep one set of choices per argument. Refining `T | None` replaces its ordinary
        // alternatives, so we never multiply the alternatives of the same argument twice.
        let mut choices: Vec<Cow<'_, [CallArgument<'a, 'db>]>> = self
            .arguments
            .iter()
            .map(|arg| Cow::Borrowed(std::slice::from_ref(arg)))
            .collect();
        let mut split_bound = false;
        steps.filter_map(move |(index, try_bounds)| {
            let expansion = self.argument_expansion(index);
            let split = try_bounds && expansion.has_bounds;
            if !split && expansion.ordinary.is_none() {
                return None;
            }
            let other_count = choices
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != index)
                .map(|(_, choices)| choices.len())
                .product::<usize>();
            let limit = MAX_TOTAL_EXPANSION.checked_div(other_count)?;
            choices[index] = if split {
                let Some(expanded) = self.expand_bounds(index, limit) else {
                    return Some(Expansion::LimitReached(index));
                };
                split_bound = true;
                Cow::Owned(expanded)
            } else {
                let ordinary = expansion.ordinary.as_deref()?;
                if ordinary.len() > limit {
                    return Some(Expansion::LimitReached(index));
                }
                Cow::Borrowed(ordinary)
            };
            // The first pass already tried this prefix.
            if deferred.is_some() && !split_bound {
                return None;
            }
            let expanded = choices
                .iter()
                .map(|args| args.iter().cloned())
                .multi_cartesian_product()
                .map(|items| CallArguments { items })
                .collect();
            Some(Expansion::Expanded(expanded))
        })
    }
}

/// Represents a single element of the expansion process for argument types for [`CallArgumentExpansions::iter`].
pub(super) enum Expansion<'a, 'db> {
    /// Indicates that the expansion process has reached the maximum number of argument lists
    /// that can be generated in a single step.
    ///
    /// The contained `usize` is the index of the argument type which would have been expanded
    /// next, if not for the limit.
    LimitReached(usize),

    /// Contains the expanded argument lists, where each list contains the same arguments, but with
    /// one or more of the argument types expanded.
    Expanded(Vec<CallArguments<'a, 'db>>),
}

impl<'a, 'db> FromIterator<(Argument<'a>, Option<Type<'db>>)> for CallArguments<'a, 'db> {
    fn from_iter<T>(iter: T) -> Self
    where
        T: IntoIterator<Item = (Argument<'a>, Option<Type<'db>>)>,
    {
        let iter = iter.into_iter();
        let (lower, upper) = iter.size_hint();
        let mut items = Vec::with_capacity(upper.unwrap_or(lower));

        for (argument, ty) in iter {
            items.push(CallArgument::new(argument, ty));
        }

        Self { items }
    }
}
