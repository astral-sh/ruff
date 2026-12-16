use crate::Db;
use crate::ProgramEnvironment;
use crate::types::{
    AwaitError, Bindings, CallArguments, CallDunderError, IntersectionType, KnownClass,
    LintDiagnosticGuard, LintDiagnosticGuardBuilder, LiteralValueTypeKind, MemberLookupPolicy,
    Type, TypeContext, TypeVarBoundOrConstraints, UnionType,
    call::CallErrorKind,
    context::InferContext,
    diagnostic::NOT_ITERABLE,
    function::function_has_stub_body,
    infer::infer_expression_types,
    todo_type,
    tuple::{TupleSpec, TupleSpecBuilder},
};
use compact_str::ToCompactString;
use ruff_db::diagnostic::{Annotation, Span};
use ruff_db::parsed::parsed_module;
use ruff_db::source::source_text;
use ruff_python_ast as ast;
use ruff_python_ast::name::Name;
use ruff_python_trivia::first_non_trivia_token;
use ruff_text_size::{Ranged, TextRange};
use std::borrow::Cow;
use ty_module_resolver::{SearchPath, file_to_module};
use ty_python_core::definition::{Definition, DefinitionKind};
use ty_python_core::{EvaluationMode, semantic_index};

/// Points to a coroutine declaration that may have been intended to describe an async generator.
pub(super) fn add_async_generator_stub_help<'db>(
    db: &'db dyn Db,
    diagnostic: &mut LintDiagnosticGuard<'_, '_>,
    definition: Definition<'db>,
) {
    let Some((span, name)) = async_generator_stub_declaration(db, definition) else {
        return;
    };
    let is_first_party = diagnostic
        .primary_span()
        .is_some_and(|primary| primary.file() == span.file())
        || file_to_module(db, definition.program_file(db).resolver_file(db))
            .and_then(|module| module.search_path(db))
            .is_some_and(SearchPath::is_first_party);

    diagnostic.annotate(
        Annotation::secondary(span.clone())
            .message("Without `yield` in the function body this function returns a coroutine"),
    );
    if is_first_party {
        diagnostic.help(format_args!(
            "To declare `{name}` as an async generator, use `def` rather than `async def` or add `yield` to the body"
        ));
    } else {
        diagnostic.help(
            "If an async generator was intended, report this stub to the library maintainers",
        );
    }
}

/// Only stub-like bodies warrant advice about changing the declaration. A coroutine with an
/// implementation can intentionally return an async iterator, which its caller must await.
#[salsa::tracked]
fn async_generator_stub_declaration<'db>(
    db: &'db dyn Db,
    definition: Definition<'db>,
) -> Option<(Span, Name)> {
    let DefinitionKind::Function(function) = definition.kind(db) else {
        return None;
    };
    let module = parsed_module(db, definition.program_file(db).python_file(db)).load(db);
    let node = function.node(&module);
    if !node.is_async || !function_has_stub_body(node) {
        return None;
    }
    // The function starts at `async` unless it has decorators. Skip the trivia after
    // the last decorator without requesting the entire token stream of an imported stub.
    let start = if let Some(decorator) = node.decorator_list.last() {
        first_non_trivia_token(decorator.end(), &source_text(db, definition.file(db)))?.start()
    } else {
        node.start()
    };
    let end = node
        .returns
        .as_ref()
        .map_or(node.parameters.end(), |returns| returns.end());
    Some((
        Span::from(definition.file(db)).with_range(TextRange::new(start, end)),
        node.name.id.clone(),
    ))
}

/// Finds the declaration for a directly called, non-overloaded iterable factory.
///
/// The iterable has already been inferred as a standalone expression. Reuse that result rather
/// than inferring its enclosing scope while that scope's diagnostics are still being collected.
fn iterable_factory_definition<'db>(
    context: &InferContext<'db, '_>,
    iterable_node: ast::AnyNodeRef,
) -> Option<Definition<'db>> {
    let call = *iterable_node.as_expr_call()?;
    let db = context.db();
    let expression = semantic_index(db, context.program_file()).try_expression(call)?;
    let inference = infer_expression_types(db, expression, TypeContext::default());
    let bindings = inference
        .expression_type(call.func.as_ref())
        .bindings(db, context.program_environment());
    let [overload] = bindings.single_element()?.overloads() else {
        return None;
    };
    overload.signature.definition()
}

/// Extract precise element types for membership in an immediately consumed list or set display.
///
/// The ordinary inferred container type remains unchanged. Set construction can remove duplicates,
/// so these elements do not describe an iteration order or an exact length.
pub(super) fn extract_literal_container_element_types<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    expression: &ast::Expr,
    expression_type: impl FnMut(&ast::Expr) -> Type<'db>,
) -> Option<Box<[Type<'db>]>> {
    match expression {
        ast::Expr::List(_) => {
            extract_fixed_length_iterable_element_types(db, env, expression, expression_type)
        }
        ast::Expr::Set(set) if !set.elts.iter().any(ast::Expr::is_starred_expr) => {
            Some(set.elts.iter().map(expression_type).collect())
        }
        _ => None,
    }
}

/// Extract the element types from an expression with a statically known fixed-length iteration.
///
/// List and tuple literals are expanded directly so we preserve precise element types, including
/// recursively unpacking starred elements whose iterables are also fixed-length.
pub(crate) fn extract_fixed_length_iterable_element_types<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    iterable: &ast::Expr,
    mut expression_type: impl FnMut(&ast::Expr) -> Type<'db>,
) -> Option<Box<[Type<'db>]>> {
    fn extend_fixed_length_iterable<'db>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        iterable: &ast::Expr,
        expression_type: &mut impl FnMut(&ast::Expr) -> Type<'db>,
        element_types: &mut Vec<Type<'db>>,
    ) -> Option<()> {
        let elements = match iterable {
            ast::Expr::List(list) => Some(&list.elts),
            ast::Expr::Tuple(tuple) => Some(&tuple.elts),
            _ => None,
        };

        if let Some(elements) = elements {
            for element in elements {
                if let ast::Expr::Starred(starred) = element {
                    extend_fixed_length_iterable(
                        db,
                        env,
                        starred.value.as_ref(),
                        expression_type,
                        element_types,
                    )?;
                } else {
                    element_types.push(expression_type(element));
                }
            }
            return Some(());
        }

        let iterable_type = expression_type(iterable);
        let spec = iterable_type.try_iterate(db, env).ok()?;
        let tuple = spec.as_fixed_length()?;
        element_types.extend(tuple.all_elements().iter().copied());
        Some(())
    }

    let mut element_types = Vec::new();
    extend_fixed_length_iterable(db, env, iterable, &mut expression_type, &mut element_types)?;
    Some(element_types.into_boxed_slice())
}

impl<'db> Type<'db> {
    /// Recognizes coroutines whose results can be iterated over asynchronously.
    ///
    /// These can arise from async generator stubs that omit `yield`, or from
    /// coroutine functions whose results need to be awaited before iteration.
    pub(super) fn coroutine_returning_async_iterable(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<Type<'db>> {
        let Type::NominalInstance(instance) = self else {
            return None;
        };
        if !instance.has_known_class(db, KnownClass::CoroutineType) {
            return None;
        }
        let result = self.try_await(db, env).ok()?;
        if result.is_dynamic() || result.is_never() {
            return None;
        }
        result
            .try_iterate_with_mode(db, env, EvaluationMode::Async)
            .ok()?;
        Some(result)
    }

    /// Returns a tuple spec describing the elements that are produced when iterating over `self`.
    ///
    /// This method should only be used outside of type checking because it omits any errors.
    /// For type checking, use [`try_iterate`](Self::try_iterate) instead.
    pub(super) fn iterate(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Cow<'db, TupleSpec<'db>> {
        self.try_iterate(db, env).unwrap_or_else(|err| {
            Cow::Owned(TupleSpec::homogeneous(err.fallback_element_type(db, env)))
        })
    }

    /// Given the type of an object that is iterated over in some way,
    /// return a tuple spec describing the type of objects that are yielded by that iteration.
    ///
    /// E.g., for the following call, given the type of `x`, infer the types of the values that are
    /// splatted into `y`'s positional arguments:
    /// ```python
    /// y(*x)
    /// ```
    pub(super) fn try_iterate(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Result<Cow<'db, TupleSpec<'db>>, IterationError<'db>> {
        self.try_iterate_with_mode(db, env, EvaluationMode::Sync)
    }

    pub(super) fn try_iterate_with_mode(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        mode: EvaluationMode,
    ) -> Result<Cow<'db, TupleSpec<'db>>, IterationError<'db>> {
        self.try_iterate_with_receiver(db, env, mode, None)
    }

    /// Describe the values yielded by iterating `self` as a [`TupleSpec`].
    ///
    /// Look up the iterable's methods on `self`, binding them to `receiver` when supplied.
    fn try_iterate_with_receiver(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        mode: EvaluationMode,
        receiver: Option<Type<'db>>,
    ) -> Result<Cow<'db, TupleSpec<'db>>, IterationError<'db>> {
        fn non_async_special_case<'db>(
            db: &'db dyn Db,
            env: &ProgramEnvironment<'db>,
            ty: Type<'db>,
            receiver: Option<Type<'db>>,
        ) -> Option<Cow<'db, TupleSpec<'db>>> {
            // We will not infer precise heterogeneous tuple specs for literals with lengths above this threshold.
            // The threshold here is somewhat arbitrary and conservative; it could be increased if needed.
            // However, it's probably very rare to need heterogeneous unpacking inference for long string literals
            // or bytes literals, and creating long heterogeneous tuple specs has a performance cost.
            const MAX_TUPLE_LENGTH: usize = 128;

            let try_iterate = |ty: Type<'db>, receiver| {
                ty.try_iterate_with_receiver(db, env, EvaluationMode::Sync, receiver)
                    .ok()
            };

            match ty {
                Type::RecursiveVar(_) => {
                    unreachable!("semantic operation on an unbound recursive variable")
                }
                Type::NominalInstance(nominal) => nominal.tuple_spec(db, env),
                Type::NewTypeInstance(newtype) => {
                    non_async_special_case(db, env, newtype.concrete_base_type(db), receiver)
                }
                Type::GenericAlias(alias) if alias.origin(db).is_tuple(db) => Some(Cow::Owned(
                    TupleSpec::homogeneous(todo_type!("*tuple[] annotations")),
                )),
                Type::LiteralValue(literal) => match literal.kind() {
                    LiteralValueTypeKind::Bytes(bytes) => {
                        let bytes_literal = bytes.value(db);
                        let spec = if bytes_literal.len() < MAX_TUPLE_LENGTH {
                            TupleSpec::heterogeneous(
                                bytes_literal
                                    .iter()
                                    .map(|b| Type::int_literal(i64::from(*b))),
                            )
                        } else {
                            TupleSpec::homogeneous(KnownClass::Int.to_instance(db, env))
                        };
                        Some(Cow::Owned(spec))
                    }
                    LiteralValueTypeKind::String(string_literal_ty) => {
                        let string_literal = string_literal_ty.value(db);
                        let spec = if string_literal.len() < MAX_TUPLE_LENGTH {
                            TupleSpec::heterogeneous(
                                string_literal
                                    .chars()
                                    .map(|c| Type::string_literal(db, c.to_compact_string())),
                            )
                        } else {
                            TupleSpec::homogeneous(Type::literal_string())
                        };
                        Some(Cow::Owned(spec))
                    }
                    // N.B. This special case isn't strictly necessary, it's just an obvious optimization
                    LiteralValueTypeKind::LiteralString => {
                        Some(Cow::Owned(TupleSpec::homogeneous(ty)))
                    }
                    _ => None,
                },
                Type::Never => {
                    // Treat an unreachable iterable permissively. Inferring that it yields
                    // no elements would cause spurious indexing errors on `tuple(iterable)`.
                    // TODO: Consider removing this special case and suppressing the indexing
                    // diagnostic in unreachable code instead.
                    Some(Cow::Owned(TupleSpec::homogeneous(Type::unknown())))
                }
                Type::TypeAlias(alias) => {
                    non_async_special_case(db, env, alias.value_type(db), receiver)
                }
                Type::Recursive(recursive) => non_async_special_case(
                    db,
                    env,
                    recursive.unfold(db, env).into_unfolded()?,
                    receiver,
                ),
                Type::TypeVar(tvar) => match tvar.typevar(db).bound_or_constraints(db, env)? {
                    TypeVarBoundOrConstraints::UpperBound(bound) => {
                        non_async_special_case(db, env, bound, receiver)
                    }
                    TypeVarBoundOrConstraints::Constraints(constraints) => {
                        non_async_special_case(db, env, constraints.as_type(db, env), receiver)
                    }
                },
                Type::Union(union) => {
                    let elements = union.elements(db);
                    if elements.len() < MAX_TUPLE_LENGTH {
                        let mut specs = elements.iter().map(|&element| {
                            let receiver = receiver.map(|receiver| {
                                IntersectionType::from_two_elements(db, env, receiver, element)
                            });
                            try_iterate(element, receiver)
                        });
                        let first_spec = specs.next()??;
                        let mut builder = TupleSpecBuilder::from(&*first_spec);
                        for spec in specs {
                            builder = builder.union(db, env, &*spec?);
                        }
                        Some(Cow::Owned(builder.build()))
                    } else {
                        None
                    }
                }
                Type::Intersection(intersection) => {
                    let receiver = receiver.unwrap_or(ty);
                    if let Some(expansion) =
                        intersection.expand_iteration_typevars(db, env, receiver)
                    {
                        return try_iterate(expansion.lookup_type, Some(expansion.receiver));
                    }

                    let mut specs_iter = intersection
                        .positive_elements_or_object(db)
                        .filter_map(|element| try_iterate(element, Some(receiver)));
                    let first_spec = specs_iter.next()?;
                    let mut builder = TupleSpecBuilder::from(&*first_spec);
                    for spec in specs_iter {
                        // Two tuples cannot have incompatible specs unless the tuples themselves
                        // are disjoint. `IntersectionBuilder` eagerly simplifies such
                        // intersections to `Never`, so this should always return `Some`.
                        let Some(intersected) = builder.intersect(db, env, &spec) else {
                            return Some(Cow::Owned(TupleSpec::homogeneous(Type::unknown())));
                        };
                        builder = intersected;
                    }
                    Some(Cow::Owned(builder.build()))
                }
                Type::EnumComplement(complement) => non_async_special_case(
                    db,
                    env,
                    complement.remaining_literal_union(db, env),
                    receiver,
                ),
                // N.B. This special case isn't strictly necessary, it's just an obvious optimization
                Type::Dynamic(_) => Some(Cow::Owned(TupleSpec::homogeneous(ty))),
                Type::Divergent(_) => Some(Cow::Owned(TupleSpec::homogeneous(ty))),

                Type::FunctionLiteral(_)
                | Type::GenericAlias(_)
                | Type::BoundMethod(_)
                | Type::KnownBoundMethod(_)
                | Type::WrapperDescriptor(_)
                | Type::DataclassDecorator(_)
                | Type::DataclassTransformer(_)
                | Type::Callable(_)
                | Type::ModuleLiteral(_)
                | Type::SubclassOf(_)
                | Type::ProtocolInstance(_)
                | Type::SpecialForm(_)
                | Type::KnownInstance(_)
                | Type::PropertyInstance(_)
                | Type::SlotDescriptor(_)
                | Type::AlwaysTruthy
                | Type::AlwaysFalsy
                | Type::BoundSuper(_)
                | Type::TypeIs(_)
                | Type::TypeGuard(_)
                | Type::TypeForm(_)
                | Type::TypedDict(_) => None,

                // We could infer a precise tuple spec for enum classes with members,
                // but it's not clear whether that's worth the added complexity:
                // you'd have to check that `EnumMeta.__iter__` is not overridden for it to be sound
                // (enums can have `EnumMeta` subclasses as their metaclasses).
                Type::ClassLiteral(_) => None,
            }
        }

        let try_call_dunder = |name, mut arguments| {
            self.try_call_dunder_with_policy_and_receiver(
                db,
                env,
                name,
                &mut arguments,
                TypeContext::default(),
                MemberLookupPolicy::default(),
                receiver,
            )
        };

        if mode.is_async() {
            if let Type::Intersection(intersection) = self
                && let Some(expansion) =
                    intersection.expand_iteration_typevars(db, env, receiver.unwrap_or(self))
            {
                return expansion.lookup_type.try_iterate_with_receiver(
                    db,
                    env,
                    mode,
                    Some(expansion.receiver),
                );
            }

            let try_call_dunder_anext_on_iterator = |iterator: Type<'db>| -> Result<
                Result<Type<'db>, AwaitError<'db>>,
                CallDunderError<'db>,
            > {
                iterator
                    .try_call_dunder(
                        db,
                        env,
                        "__anext__",
                        CallArguments::none(),
                        TypeContext::default(),
                    )
                    .map(|dunder_anext_outcome| {
                        dunder_anext_outcome.return_type(db, env).try_await(db, env)
                    })
            };

            return match try_call_dunder("__aiter__", CallArguments::none()) {
                Ok(dunder_aiter_bindings) => {
                    let iterator = dunder_aiter_bindings.return_type(db, env);
                    match try_call_dunder_anext_on_iterator(iterator) {
                        Ok(Ok(result)) => Ok(Cow::Owned(TupleSpec::homogeneous(result))),
                        Ok(Err(AwaitError::InvalidReturnType(..))) => {
                            Err(IterationError::UnboundAiterError)
                        } // TODO: __anext__ is bound, but is not properly awaitable
                        Err(dunder_anext_error) | Ok(Err(AwaitError::Call(dunder_anext_error))) => {
                            Err(IterationError::IterReturnsInvalidIterator {
                                iterator,
                                dunder_error: dunder_anext_error,
                                mode,
                            })
                        }
                    }
                }
                Err(CallDunderError::PossiblyUnbound {
                    bindings: dunder_aiter_bindings,
                    ..
                }) => {
                    let iterator = dunder_aiter_bindings.return_type(db, env);
                    match try_call_dunder_anext_on_iterator(iterator) {
                        Ok(_) => Err(IterationError::IterCallError {
                            kind: CallErrorKind::PossiblyNotCallable,
                            bindings: dunder_aiter_bindings,
                            mode,
                        }),
                        Err(dunder_anext_error) => {
                            Err(IterationError::IterReturnsInvalidIterator {
                                iterator,
                                dunder_error: dunder_anext_error,
                                mode,
                            })
                        }
                    }
                }
                Err(CallDunderError::CallError(kind, bindings, _)) => {
                    Err(IterationError::IterCallError {
                        kind,
                        bindings,
                        mode,
                    })
                }
                Err(CallDunderError::MethodNotAvailable) => Err(IterationError::UnboundAiterError),
            };
        }

        if let Some(special_case) = non_async_special_case(db, env, self, receiver) {
            return Ok(special_case);
        }

        // Keep the element type for repeated iteration over the same type. Failures
        // need the full method bindings for diagnostics, which we don't want to retain.
        #[salsa::tracked(
            returns(copy),
            cycle_result=|_, _, _, _| None,
            heap_size=ruff_memory_usage::heap_size
        )]
        fn iteration_element_type<'db>(
            db: &'db dyn Db,
            program: ty_python_core::Program<'db>,
            iterable: Type<'db>,
        ) -> Option<Type<'db>> {
            iterable
                .try_iteration_element_type(db, &ProgramEnvironment::from_program(program))
                .ok()
        }

        let element = match iteration_element_type(db, env.program(db), self) {
            Some(element) => element,
            None => self.try_iteration_element_type(db, env)?,
        };
        // An iterator whose `__next__` returns `Never` cannot yield any elements. For example,
        // `tuple(xs)` is empty when `xs` is a `list[Never]`. Tuple inputs already supplied
        // their own shape above, including any variable-length segment of `Never`.
        Ok(Cow::Owned(if matches!(element, Type::Never) {
            TupleSpec::heterogeneous([])
        } else {
            TupleSpec::homogeneous(element)
        }))
    }

    /// Resolve synchronous iteration, including the fallback to `__getitem__`.
    fn try_iteration_element_type(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Result<Type<'db>, IterationError<'db>> {
        let mode = EvaluationMode::Sync;
        let try_call_dunder_getitem = || {
            try_call_dunder(
                "__getitem__",
                CallArguments::positional([KnownClass::Int.to_instance(db, env)]),
            )
            .map(|dunder_getitem_outcome| dunder_getitem_outcome.return_type(db, env))
        };

        let try_call_dunder_next_on_iterator = |iterator: Type<'db>| {
            iterator
                .try_call_dunder(
                    db,
                    env,
                    "__next__",
                    CallArguments::none(),
                    TypeContext::default(),
                )
                .map(|dunder_next_outcome| dunder_next_outcome.return_type(db, env))
        };

        let dunder_iter_result = try_call_dunder("__iter__", CallArguments::none())
            .map(|dunder_iter_outcome| dunder_iter_outcome.return_type(db, env));

        match dunder_iter_result {
            Ok(iterator) => {
                // `__iter__` is definitely bound and calling it succeeds.
                // See what calling `__next__` on the object returned by `__iter__` gives us...
                try_call_dunder_next_on_iterator(iterator).map_err(|dunder_next_error| {
                    IterationError::IterReturnsInvalidIterator {
                        iterator,
                        dunder_error: dunder_next_error,
                        mode,
                    }
                })
            }

            // `__iter__` is possibly unbound...
            Err(CallDunderError::PossiblyUnbound {
                bindings: dunder_iter_outcome,
                unbound_on: unbound_on_iter,
            }) => {
                let iterator = dunder_iter_outcome.return_type(db, env);

                match try_call_dunder_next_on_iterator(iterator) {
                    Ok(dunder_next_return) => {
                        try_call_dunder_getitem()
                            .map(|dunder_getitem_return_type| {
                                // If `__iter__` is possibly unbound,
                                // but it returns an object that has a bound and valid `__next__` method,
                                // *and* the object has a bound and valid `__getitem__` method,
                                // we infer a union of the type returned by the `__next__` method
                                // and the type returned by the `__getitem__` method.
                                //
                                // No diagnostic is emitted; iteration will always succeed!
                                UnionType::from_two_elements(
                                    db,
                                    env,
                                    dunder_next_return,
                                    dunder_getitem_return_type,
                                )
                            })
                            .map_err(|dunder_getitem_error| {
                                IterationError::PossiblyUnboundIterAndGetitemError {
                                    dunder_next_return,
                                    unbound_on_iter,
                                    dunder_getitem_error,
                                }
                            })
                    }

                    Err(dunder_next_error) => Err(IterationError::IterReturnsInvalidIterator {
                        iterator,
                        dunder_error: dunder_next_error,
                        mode,
                    }),
                }
            }

            // `__iter__` is definitely bound but it can't be called with the expected arguments
            Err(CallDunderError::CallError(kind, bindings, _)) => {
                Err(IterationError::IterCallError {
                    kind,
                    bindings,
                    mode,
                })
            }

            // There's no `__iter__` method. Try `__getitem__` instead...
            Err(CallDunderError::MethodNotAvailable) => {
                try_call_dunder_getitem().map_err(|dunder_getitem_error| {
                    IterationError::UnboundIterAndGetitemError {
                        dunder_getitem_error,
                    }
                })
            }
        }
    }
}

/// The expanded lookup type and the receiver that retains type variables for `Self` binding.
#[derive(Debug)]
struct IterationTypeExpansion<'db> {
    lookup_type: Type<'db>,
    receiver: Type<'db>,
}

impl<'db> IntersectionType<'db> {
    /// Expand the intersection's type variables for lookup while preserving them for `Self`
    /// binding. If `__aiter__` returns `Self`, each surviving alternative supplies `__anext__`.
    ///
    /// ```python
    /// from typing import Self, reveal_type
    ///
    /// class Cursor:
    ///     def __aiter__(self) -> Self:
    ///         return self
    ///
    ///     async def __anext__(self) -> Self:
    ///         raise StopAsyncIteration
    ///
    /// class A(Cursor): ...
    /// class B(Cursor): ...
    ///
    /// async def read[T: Cursor | None](cursor: T) -> None:
    ///     if cursor is not None:
    ///         async for item in cursor:
    ///             reveal_type(item)  # T@read & Cursor
    ///
    /// async def read_either[T: A | B | None](cursor: T) -> None:
    ///     if cursor is not None:
    ///         async for item in cursor:
    ///             reveal_type(item)  # (T@read_either & A) | (T@read_either & B)
    /// ```
    fn expand_iteration_typevars(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        receiver: Type<'db>,
    ) -> Option<IterationTypeExpansion<'db>> {
        let lookup_type = self.flatten_typevars(db, env);
        if lookup_type == Type::Intersection(self) {
            return None;
        }

        // Union lookup intersects the receiver with each alternative. Intersecting with the
        // whole union here would repeat that work.
        let receiver = if lookup_type.is_union() {
            receiver
        } else {
            Self::from_two_elements(db, env, receiver, lookup_type)
        };
        Some(IterationTypeExpansion {
            lookup_type,
            receiver,
        })
    }
}

/// Error returned if a type is not (or may not be) iterable.
#[derive(Debug)]
pub(super) enum IterationError<'db> {
    /// The object being iterated over has a bound `__(a)iter__` method,
    /// but calling it with the expected arguments results in an error.
    IterCallError {
        kind: CallErrorKind,
        bindings: Box<Bindings<'db>>,
        mode: EvaluationMode,
    },

    /// The object being iterated over has a bound `__(a)iter__` method that can be called
    /// with the expected types, but it returns an object that is not a valid iterator.
    IterReturnsInvalidIterator {
        /// The type of the object returned by the `__(a)iter__` method.
        iterator: Type<'db>,
        /// The error we encountered when we tried to call `__(a)next__` on the type
        /// returned by `__(a)iter__`
        dunder_error: CallDunderError<'db>,
        /// Whether this is a synchronous or an asynchronous iterator.
        mode: EvaluationMode,
    },

    /// The object being iterated over has a bound `__iter__` method that returns a
    /// valid iterator. However, the `__iter__` method is possibly unbound, and there
    /// either isn't a `__getitem__` method to fall back to, or calling the `__getitem__`
    /// method returns some kind of error.
    PossiblyUnboundIterAndGetitemError {
        /// The type of the object returned by the `__next__` method on the iterator.
        /// (The iterator being the type returned by the `__iter__` method on the iterable.)
        dunder_next_return: Type<'db>,
        /// For union types, the elements where `__iter__` was completely undefined.
        /// Used to emit per-element info sub-diagnostics identifying the problematic members.
        /// When this is omitted, it is because we don't care to track where exactly the methods were unbound.
        unbound_on_iter: Option<Box<[Type<'db>]>>,
        /// The error we encountered when we tried to call `__getitem__` on the iterable.
        dunder_getitem_error: CallDunderError<'db>,
    },

    /// The object being iterated over doesn't have an `__iter__` method.
    /// It also either doesn't have a `__getitem__` method to fall back to,
    /// or calling the `__getitem__` method returns some kind of error.
    UnboundIterAndGetitemError {
        dunder_getitem_error: CallDunderError<'db>,
    },

    /// The asynchronous iterable has no `__aiter__` method.
    UnboundAiterError,
}

impl<'db> IterationError<'db> {
    pub(super) fn fallback_element_type(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Type<'db> {
        self.element_type(db, env).unwrap_or(Type::unknown())
    }

    /// Returns the element type if it is known, or `None` if the type is never iterable.
    pub(super) fn element_type(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Option<Type<'db>> {
        let return_type = |result: Result<Bindings<'db>, CallDunderError<'db>>| {
            result
                .map(|outcome| Some(outcome.return_type(db, env)))
                .unwrap_or_else(|call_error| call_error.return_type(db, env))
        };

        match self {
            Self::IterReturnsInvalidIterator {
                dunder_error, mode, ..
            } => dunder_error.return_type(db, env).and_then(|ty| {
                if mode.is_async() {
                    ty.try_await(db, env).ok()
                } else {
                    Some(ty)
                }
            }),

            Self::IterCallError {
                kind: _,
                bindings: dunder_iter_bindings,
                mode,
            } => {
                if mode.is_async() {
                    return_type(dunder_iter_bindings.return_type(db, env).try_call_dunder(
                        db,
                        env,
                        "__anext__",
                        CallArguments::none(),
                        TypeContext::default(),
                    ))
                    .and_then(|ty| ty.try_await(db, env).ok())
                } else {
                    return_type(dunder_iter_bindings.return_type(db, env).try_call_dunder(
                        db,
                        env,
                        "__next__",
                        CallArguments::none(),
                        TypeContext::default(),
                    ))
                }
            }

            Self::PossiblyUnboundIterAndGetitemError {
                dunder_next_return,
                unbound_on_iter: _,
                dunder_getitem_error,
            } => match dunder_getitem_error {
                CallDunderError::MethodNotAvailable => Some(*dunder_next_return),
                CallDunderError::PossiblyUnbound {
                    bindings: dunder_getitem_outcome,
                    ..
                } => Some(UnionType::from_two_elements(
                    db,
                    env,
                    *dunder_next_return,
                    dunder_getitem_outcome.return_type(db, env),
                )),
                CallDunderError::CallError(CallErrorKind::NotCallable, _, _) => {
                    Some(*dunder_next_return)
                }
                CallDunderError::CallError(_, dunder_getitem_bindings, _) => {
                    let dunder_getitem_return = dunder_getitem_bindings.return_type(db, env);
                    Some(UnionType::from_two_elements(
                        db,
                        env,
                        *dunder_next_return,
                        dunder_getitem_return,
                    ))
                }
            },

            Self::UnboundIterAndGetitemError {
                dunder_getitem_error,
            } => dunder_getitem_error.return_type(db, env),

            Self::UnboundAiterError => None,
        }
    }

    /// Does this error concern a synchronous or asynchronous iterable?
    fn mode(&self) -> EvaluationMode {
        match self {
            Self::IterCallError { mode, .. } => *mode,
            Self::IterReturnsInvalidIterator { mode, .. } => *mode,
            Self::PossiblyUnboundIterAndGetitemError { .. }
            | Self::UnboundIterAndGetitemError { .. } => EvaluationMode::Sync,
            Self::UnboundAiterError => EvaluationMode::Async,
        }
    }

    /// Reports the diagnostic for this error.
    pub(super) fn report_diagnostic(
        &self,
        context: &InferContext<'db, '_>,
        iterable_type: Type<'db>,
        iterable_node: ast::AnyNodeRef,
    ) {
        #[derive(Copy, Clone)]
        enum ErrorContext {
            Enabled,
            Disabled,
        }

        /// A little helper type for emitting a diagnostic
        /// based on the variant of iteration error.
        struct Reporter<'env, 'a> {
            db: &'a dyn Db,
            env: &'env ProgramEnvironment<'a>,
            builder: LintDiagnosticGuardBuilder<'a, 'a>,
            iterable_type: Type<'a>,
            mode: EvaluationMode,
        }

        impl<'a> Reporter<'_, 'a> {
            /// Emit a diagnostic that is certain that `iterable_type` is not iterable.
            ///
            /// `because` should explain why `iterable_type` is not iterable.
            #[expect(clippy::wrong_self_convention)]
            fn is_not(
                self,
                because: impl std::fmt::Display,
                error_context: ErrorContext,
            ) -> LintDiagnosticGuard<'a, 'a> {
                let db = self.db;
                let mut diag = self.builder.into_diagnostic(format_args!(
                    "Object of type `{iterable_type}` is not {maybe_async}iterable",
                    iterable_type = self.iterable_type.display(db, self.env),
                    maybe_async = if self.mode.is_async() { "async-" } else { "" }
                ));
                diag.info(because);

                if let ErrorContext::Enabled = error_context {
                    let target = if self.mode.is_async() {
                        KnownClass::TyExtensionsAsyncIterable.to_instance_unknown(db, self.env)
                    } else {
                        KnownClass::TyExtensionsIterable.to_instance_unknown(db, self.env)
                    };
                    self.iterable_type
                        .assignability_error_context(db, self.env, target)
                        .attach_to(db, self.env, &mut diag);
                }

                diag
            }

            /// Emit a diagnostic that is uncertain that `iterable_type` is not iterable.
            ///
            /// `because` should explain why `iterable_type` is likely not iterable.
            fn may_not(
                self,
                because: impl std::fmt::Display,
                error_context: ErrorContext,
            ) -> LintDiagnosticGuard<'a, 'a> {
                let db = self.db;
                let mut diag = self.builder.into_diagnostic(format_args!(
                    "Object of type `{iterable_type}` may not be {maybe_async}iterable",
                    iterable_type = self.iterable_type.display(db, self.env),
                    maybe_async = if self.mode.is_async() { "async-" } else { "" }
                ));
                diag.info(because);

                if let ErrorContext::Enabled = error_context {
                    let target = if self.mode.is_async() {
                        KnownClass::TyExtensionsAsyncIterable.to_instance_unknown(db, self.env)
                    } else {
                        KnownClass::TyExtensionsIterable.to_instance_unknown(db, self.env)
                    };
                    self.iterable_type
                        .assignability_error_context(db, self.env, target)
                        .attach_to(db, self.env, &mut diag);
                }

                diag
            }
        }
        let db = context.db();

        let Some(builder) = context.report_lint(&NOT_ITERABLE, iterable_node) else {
            return;
        };
        let env = context.program_environment();
        let mode = self.mode();
        let reporter = Reporter {
            db,
            env,
            builder,
            iterable_type,
            mode,
        };

        // TODO: for all of these error variants, the "explanation" for the diagnostic
        // (everything after the "because") should really be presented as a "help:", "note",
        // or similar, rather than as part of the same sentence as the error message.
        match self {
            Self::IterCallError {
                kind,
                bindings,
                mode,
            } => {
                let method = if mode.is_async() {
                    "__aiter__"
                } else {
                    "__iter__"
                };

                match kind {
                    CallErrorKind::NotCallable => {
                        reporter.is_not(
                            format_args!(
                                "Its `{method}` attribute has type `{dunder_iter_type}`, \
                                which is not callable",
                                dunder_iter_type = bindings.callable_type().display(db, env),
                            ),
                            ErrorContext::Disabled,
                        );
                    }
                    CallErrorKind::PossiblyNotCallable => {
                        reporter.may_not(
                            format_args!(
                                "Its `{method}` attribute (with type `{dunder_iter_type}`) \
                                 may not be callable",
                                dunder_iter_type = bindings.callable_type().display(db, env),
                            ),
                            ErrorContext::Disabled,
                        );
                    }
                    CallErrorKind::BindingError => {
                        if bindings.is_single() {
                            reporter
                                .is_not(
                                    format_args!("Its `{method}` method has an invalid signature"),
                                    ErrorContext::Enabled,
                                )
                                .info(format_args!("Expected signature `def {method}(self): ...`"));
                        } else {
                            let mut diag = reporter.may_not(
                                format_args!("Its `{method}` method may have an invalid signature"),
                                ErrorContext::Enabled,
                            );
                            diag.info(format_args!(
                                "Type of `{method}` is `{dunder_iter_type}`",
                                dunder_iter_type = bindings.callable_type().display(db, env),
                            ));
                            diag.info(format_args!(
                                "Expected signature for `{method}` is `def {method}(self): ...`",
                            ));
                        }
                    }
                }
            }

            Self::IterReturnsInvalidIterator {
                iterator,
                dunder_error: dunder_next_error,
                mode,
            } => {
                let dunder_iter_name = if mode.is_async() {
                    "__aiter__"
                } else {
                    "__iter__"
                };
                let dunder_next_name = if mode.is_async() {
                    "__anext__"
                } else {
                    "__next__"
                };
                match dunder_next_error {
                    CallDunderError::MethodNotAvailable => {
                        reporter.is_not(
                            format_args!(
                                "Its `{dunder_iter_name}` method returns an object of type \
                                 `{iterator_type}`, which has no `{dunder_next_name}` method",
                                iterator_type = iterator.display(db, env),
                            ),
                            ErrorContext::Disabled,
                        );
                    }
                    CallDunderError::PossiblyUnbound { .. } => {
                        reporter.may_not(
                            format_args!(
                                "Its `{dunder_iter_name}` method returns \
                                an object of type `{iterator_type}`, \
                                which may not have a `{dunder_next_name}` method",
                                iterator_type = iterator.display(db, env),
                            ),
                            ErrorContext::Enabled,
                        );
                    }
                    CallDunderError::CallError(CallErrorKind::NotCallable, _, _) => {
                        reporter.is_not(
                            format_args!(
                                "Its `{dunder_iter_name}` method returns \
                                an object of type `{iterator_type}`, \
                                which has a `{dunder_next_name}` attribute \
                                that is not callable",
                                iterator_type = iterator.display(db, env),
                            ),
                            ErrorContext::Disabled,
                        );
                    }
                    CallDunderError::CallError(CallErrorKind::PossiblyNotCallable, _, _) => {
                        reporter.may_not(
                            format_args!(
                                "Its `{dunder_iter_name}` method returns \
                                an object of type `{iterator_type}`, \
                                which has a `{dunder_next_name}` attribute \
                                that may not be callable",
                                iterator_type = iterator.display(db, env),
                            ),
                            ErrorContext::Enabled,
                        );
                    }
                    CallDunderError::CallError(CallErrorKind::BindingError, bindings, _)
                        if bindings.is_single() =>
                    {
                        reporter
                            .is_not(
                                format_args!(
                                    "Its `{dunder_iter_name}` method returns \
                                    an object of type `{iterator_type}`, \
                                    which has an invalid `{dunder_next_name}` method",
                                    iterator_type = iterator.display(db, env),
                                ),
                                ErrorContext::Enabled,
                            )
                            .info(format_args!(
                                "Expected signature for `{dunder_next_name}` is \
                                `def {dunder_next_name}(self): ...`"
                            ));
                    }
                    CallDunderError::CallError(CallErrorKind::BindingError, _, _) => {
                        reporter
                            .may_not(
                                format_args!(
                                    "Its `{dunder_iter_name}` method returns an object \
                                    of type `{iterator_type}`, which may have \
                                    an invalid `{dunder_next_name}` method",
                                    iterator_type = iterator.display(db, env),
                                ),
                                ErrorContext::Enabled,
                            )
                            .info(format_args!(
                                "Expected signature for `{dunder_next_name}` is \
                                `def {dunder_next_name}(self): ...`"
                            ));
                    }
                }
            }

            Self::PossiblyUnboundIterAndGetitemError {
                unbound_on_iter,
                dunder_getitem_error,
                ..
            } => {
                let mut diag = match dunder_getitem_error {
                    CallDunderError::MethodNotAvailable => reporter.may_not(
                        "It may not have an `__iter__` method \
                         and it doesn't have a `__getitem__` method",
                        ErrorContext::Disabled,
                    ),
                    CallDunderError::PossiblyUnbound { .. } => reporter.may_not(
                        "It may not have an `__iter__` method or a `__getitem__` method",
                        ErrorContext::Disabled,
                    ),
                    CallDunderError::CallError(CallErrorKind::NotCallable, bindings, _) => reporter
                        .may_not(
                            format_args!(
                                "It may not have an `__iter__` method \
                                and its `__getitem__` attribute has type `{dunder_getitem_type}`, \
                                which is not callable",
                                dunder_getitem_type = bindings.callable_type().display(db, env),
                            ),
                            ErrorContext::Disabled,
                        ),
                    CallDunderError::CallError(CallErrorKind::PossiblyNotCallable, bindings, _)
                        if bindings.is_single() =>
                    {
                        reporter.may_not(
                            "It may not have an `__iter__` method \
                             and its `__getitem__` attribute may not be callable",
                            ErrorContext::Disabled,
                        )
                    }
                    CallDunderError::CallError(CallErrorKind::PossiblyNotCallable, bindings, _) => {
                        reporter.may_not(
                            format_args!(
                                "It may not have an `__iter__` method \
                                and its `__getitem__` attribute \
                                (with type `{dunder_getitem_type}`) \
                                may not be callable",
                                dunder_getitem_type = bindings.callable_type().display(db, env),
                            ),
                            ErrorContext::Disabled,
                        )
                    }
                    CallDunderError::CallError(CallErrorKind::BindingError, bindings, _)
                        if bindings.is_single() =>
                    {
                        let mut diag = reporter.may_not(
                            "It may not have an `__iter__` method \
                             and its `__getitem__` method has an incorrect signature \
                             for the old-style iteration protocol",
                            ErrorContext::Disabled,
                        );
                        diag.info(
                            "`__getitem__` must be at least as permissive as \
                             `def __getitem__(self, key: int): ...` \
                             to satisfy the old-style iteration protocol",
                        );
                        diag
                    }
                    CallDunderError::CallError(CallErrorKind::BindingError, bindings, _) => {
                        let mut diag = reporter.may_not(
                            format_args!(
                                "It may not have an `__iter__` method \
                                and its `__getitem__` method \
                                (with type `{dunder_getitem_type}`) \
                                may have an incorrect signature \
                                for the old-style iteration protocol",
                                dunder_getitem_type = bindings.callable_type().display(db, env),
                            ),
                            ErrorContext::Disabled,
                        );
                        diag.info(
                            "`__getitem__` must be at least as permissive as \
                             `def __getitem__(self, key: int): ...` \
                             to satisfy the old-style iteration protocol",
                        );
                        diag
                    }
                };
                if let Some(unbound_on) = unbound_on_iter.as_deref() {
                    for ty in unbound_on.iter().copied() {
                        diag.info(format_args!(
                            "`{}` does not implement `__iter__`",
                            ty.display(db, env)
                        ));
                    }
                }
            }

            Self::UnboundIterAndGetitemError {
                dunder_getitem_error,
            } => match dunder_getitem_error {
                CallDunderError::MethodNotAvailable => {
                    reporter.is_not(
                        "It doesn't have an `__iter__` method or a `__getitem__` method",
                        ErrorContext::Disabled,
                    );
                }
                CallDunderError::PossiblyUnbound { .. } => {
                    reporter.is_not(
                        "It has no `__iter__` method and it may not have a `__getitem__` method",
                        ErrorContext::Disabled,
                    );
                }
                CallDunderError::CallError(CallErrorKind::NotCallable, bindings, _) => {
                    reporter.is_not(
                        format_args!(
                            "It has no `__iter__` method and \
                            its `__getitem__` attribute has type `{dunder_getitem_type}`, \
                            which is not callable",
                            dunder_getitem_type = bindings.callable_type().display(db, env),
                        ),
                        ErrorContext::Disabled,
                    );
                }
                CallDunderError::CallError(CallErrorKind::PossiblyNotCallable, bindings, _)
                    if bindings.is_single() =>
                {
                    reporter.may_not(
                        "It has no `__iter__` method and its `__getitem__` attribute \
                         may not be callable",
                        ErrorContext::Disabled,
                    );
                }
                CallDunderError::CallError(CallErrorKind::PossiblyNotCallable, bindings, _) => {
                    reporter
                        .may_not(
                            "It has no `__iter__` method \
                            and its `__getitem__` attribute is invalid",
                            ErrorContext::Disabled,
                        )
                        .info(format_args!(
                            "`__getitem__` has type `{dunder_getitem_type}`, which is not callable",
                            dunder_getitem_type = bindings.callable_type().display(db, env),
                        ));
                }
                CallDunderError::CallError(CallErrorKind::BindingError, bindings, _)
                    if bindings.is_single() =>
                {
                    reporter
                        .is_not(
                            "It has no `__iter__` method and \
                             its `__getitem__` method has an incorrect signature \
                             for the old-style iteration protocol",
                            ErrorContext::Disabled,
                        )
                        .info(
                            "`__getitem__` must be at least as permissive as \
                             `def __getitem__(self, key: int): ...` \
                             to satisfy the old-style iteration protocol",
                        );
                }
                CallDunderError::CallError(CallErrorKind::BindingError, bindings, _) => {
                    reporter
                        .may_not(
                            format_args!(
                                "It has no `__iter__` method and \
                                its `__getitem__` method \
                                (with type `{dunder_getitem_type}`) \
                                may have an incorrect signature \
                                for the old-style iteration protocol",
                                dunder_getitem_type = bindings.callable_type().display(db, env),
                            ),
                            ErrorContext::Disabled,
                        )
                        .info(
                            "`__getitem__` must be at least as permissive as \
                             `def __getitem__(self, key: int): ...` \
                             to satisfy the old-style iteration protocol",
                        );
                }
            },

            IterationError::UnboundAiterError => {
                let mut diagnostic =
                    reporter.is_not("It has no `__aiter__` method", ErrorContext::Disabled);
                if iterable_type
                    .coroutine_returning_async_iterable(db, env)
                    .is_some()
                {
                    diagnostic.help("`await` the coroutine before iterating over its result");
                    if let Some(definition) = iterable_factory_definition(context, iterable_node) {
                        add_async_generator_stub_help(db, &mut diagnostic, definition);
                    }
                }
            }
        }
    }
}
