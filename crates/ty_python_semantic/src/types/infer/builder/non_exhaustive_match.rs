//! Diagnostics and fixes for non-exhaustive `match` statements.

use std::borrow::Cow;

use itertools::{Either, Itertools};
use ruff_db::diagnostic::{Annotation, Span};
use ruff_db::parsed::parsed_module;
use ruff_db::source::source_text;
use ruff_diagnostics::{Edit, Fix};
use ruff_python_ast as ast;
use ruff_python_stdlib::identifiers::is_identifier;
use ruff_python_trivia::indentation_at_offset;
use ruff_source_file::{LineRanges, UniversalNewlineIterator, find_newline};
use ruff_text_size::{Ranged, TextSize};
use smallvec::{SmallVec, smallvec};
use ty_module_resolver::file_to_module;
use ty_python_core::expression::ExpressionContext;
use ty_python_core::place::PlaceExprRef;
use ty_python_core::predicate::PatternPredicate;

use crate::diagnostic::format_enumeration;
use crate::importer::ImportRequest;
use crate::types::class::{ClassLiteral, DynamicEnumLiteral};
use crate::types::cyclic::{ActiveRecursionDetector, TypeIdentity};
use crate::types::display::DisplaySettings;
use crate::types::enums::enum_member_literals;
use crate::types::equality::is_same_enum_domain;
use crate::types::literal::LiteralValueTypeKind;
use crate::types::{
    EnumLiteralType, KnownClass, Type, diagnostic::NON_EXHAUSTIVE_MATCH,
    infer_predicate_truthiness, pattern_binding_fallthrough_type,
};
use crate::{Db, FxIndexMap, ProgramEnvironment, SemanticModel};

use super::TypeInferenceBuilder;

impl<'db> TypeInferenceBuilder<'db, '_> {
    /// Report values left uncovered by a `match` statement.
    ///
    /// `subject_type` is the original type of the subject. `remaining` is the type left
    /// after the final case, whose pattern is `last_pattern`.
    pub(super) fn report_non_exhaustive_match(
        &self,
        match_statement: &ast::StmtMatch,
        subject_type: Type<'db>,
        last_pattern: PatternPredicate<'db>,
        remaining: Type<'db>,
    ) {
        let db = self.db();
        let env = self.program_environment();

        let Some(builder) = self
            .context
            .report_lint(&NON_EXHAUSTIVE_MATCH, &*match_statement.subject)
        else {
            return;
        };

        let missing = finite_values(db, env, remaining);
        let missing = missing.as_deref().filter(|values| !values.is_empty());

        // A fully covered enum can share its name with one that still has missing members.
        // To qualify ambiguous names, include both the subject type as displayed and the
        // enums behind its aliases, type variables and `NewType` wrappers.
        let alternatives = |ty: Type<'db>| match ty.expand_top_level_aliases(db, env) {
            Type::Union(union) => Either::Left(union.elements(db).iter().copied()),
            ty => Either::Right(std::iter::once(ty)),
        };

        // Flatten type variables separately in each alternative. Flattening `Color | T`
        // with an unbounded `T` would simplify `Color | object` to `object` and lose the
        // enum name. Split any union in a type variable's bound too, so we can see the
        // individual `NewType` wrappers and look up their bases.
        let expanded_types = alternatives(subject_type)
            .flat_map(|ty| alternatives(ty.flatten_typevars(db, env)))
            .map(|ty| match ty {
                Type::NewTypeInstance(newtype) => newtype.concrete_base_type(db),
                ty => ty,
            });
        let displayed_types = missing.unwrap_or(std::slice::from_ref(&remaining));
        let display_settings = DisplaySettings::from_possibly_ambiguous_types(
            db,
            env,
            displayed_types
                .iter()
                .copied()
                .chain([subject_type])
                .chain(expanded_types),
        );
        let display_value =
            |value: &Type<'db>| value.display_literal_value_with(db, env, display_settings.clone());
        let limit = if db.verbose() { usize::MAX } else { 3 };

        let message = if let Some(missing_values) = missing {
            let names = match missing_values {
                [one] => format!("`{}`", display_value(one)),
                values if values.len() > limit => {
                    let names = values
                        .iter()
                        .take(limit)
                        .map(display_value)
                        .format_with(", ", |value, f| f(&format_args!("`{value}`")));
                    format!("{names} and {} more", values.len() - limit)
                }
                values => format_enumeration(values.iter().map(display_value)),
            };

            let (noun, verb) = match missing_values {
                [value] if value.is_none(db) => ("", "is"),
                [value] if value.is_enum_literal() => ("enum variant ", "is"),
                [_] => ("value ", "is"),
                _ if missing_values.iter().all(Type::is_enum_literal) => ("enum variants ", "are"),
                _ => ("values ", "are"),
            };

            format!("Match is not exhaustive: {noun}{names} {verb} not covered")
        } else {
            format!(
                "Match is not exhaustive: objects of type `{}` are not covered",
                remaining.display_with(db, env, display_settings.clone())
            )
        };

        let mut diagnostic = builder.into_diagnostic(&message);

        let subject_type_display = subject_type.display_with(db, env, display_settings.clone());

        diagnostic.set_primary_annotation_message(format_args!(
            "Subject has type `{subject_type_display}`",
        ));

        if subject_type.is_dynamic() || subject_type.is_equivalent_to(db, env, remaining) {
            diagnostic.set_concise_message(format_args!(
                "Match is not exhaustive: subject has type `{subject_type_display}`",
            ));
        } else {
            diagnostic.set_concise_message(message);
        }

        if let Some(missing_values) = missing {
            // When the subject is a single enum, labels on its definition can use bare member
            // names like `RED`. Keep the full lookup for names like `Color["not-green"]`.
            let is_single_enum_subject = missing_values
                .iter()
                .find_map(|value| value.as_enum_literal())
                .is_some_and(|member| is_same_enum_domain(db, env, subject_type, member));

            // Functional enum members share a definition instead of having individual ones.
            // Group their missing names by enum so the second loop can annotate each shared
            // definition once with all of its displayed missing members. Preserve the order in
            // which enums are encountered so their related locations in editor diagnostics remain
            // stable.
            let mut dynamic_enums: FxIndexMap<DynamicEnumLiteral<'_>, SmallVec<[_; 1]>> =
                FxIndexMap::default();

            for value in missing_values.iter().take(limit) {
                let Some(member) = value.as_enum_literal() else {
                    continue;
                };

                let member_name = member.name(db);
                let name = if is_single_enum_subject && is_identifier(member_name) {
                    Either::Left(member_name)
                } else {
                    Either::Right(display_value(value))
                };

                if let Some(definition) = member.definition(db) {
                    let module = parsed_module(db, definition.python_file(db)).load(db);
                    diagnostic.annotate(
                        Annotation::secondary(Span::from(definition.focus_range(db, &module)))
                            .message(format_args!("enum variant `{name}` is not covered")),
                    );
                } else if let ClassLiteral::DynamicEnum(class) = member.enum_class(db) {
                    dynamic_enums.entry(class).or_default().push(name);
                }
            }

            for (class, names) in dynamic_enums {
                let names_range = class.definition(db).and_then(|definition| {
                    let module = parsed_module(db, definition.python_file(db)).load(db);
                    definition
                        .kind(db)
                        .value(&module)
                        .and_then(ast::Expr::as_call_expr)
                        .and_then(|call| call.arguments.find_argument_value("names", 1))
                        .map(Ranged::range)
                });

                let span = Span::from(class.scope(db).file(db))
                    .with_range(names_range.unwrap_or_else(|| class.header_range(db)));

                let (label, names, verb) = if let [name] = names.as_slice() {
                    ("Enum variant", format!("`{name}`"), "is")
                } else {
                    ("Enum variants", format_enumeration(&names), "are")
                };

                diagnostic.annotate(
                    Annotation::secondary(span)
                        .message(format_args!("{label} {names} {verb} not covered")),
                );
            }

            if missing_values.len() > limit {
                diagnostic.info(format_args!(
                    "Use `--verbose` to see all {} uncovered values",
                    missing_values.len()
                ));
            }
        } else if contains_flag_instance(db, env, remaining) {
            diagnostic.info("An `enum.Flag` can have unnamed combinations of members");
            diagnostic
                .info("See https://docs.python.org/3/howto/enum.html#combining-members-of-flag");
        }

        let mut guards = match_statement
            .cases
            .iter()
            .filter_map(|case| case.guard.as_deref())
            .peekable();
        let has_guard = guards.peek().is_some();

        // We want to highlight the first ambiguous guard in source order. The coverage check
        // walks cases backwards and can stop before reaching it, so look for it separately.
        if has_guard
            && guarded_patterns_cover_remaining(db, env, last_pattern, remaining)
            && let Some(guard) = guards.find(|guard| {
                self.expression_truthiness(guard, ExpressionContext::Condition)
                    .is_ambiguous()
            })
        {
            diagnostic.annotate(self.context.secondary(guard).message(
                "note: ty does not count a `case` toward exhaustiveness if its guard may be false",
            ));
            diagnostic.info("This `match` would be exhaustive without guards");
        }

        if let Some((fix, help)) =
            self.non_exhaustive_match_fix(match_statement, missing, &display_settings, has_guard)
        {
            diagnostic.help(help);
            diagnostic.set_fix(fix);
        }
    }

    /// Return a suggested fix and its help text for the missing cases.
    ///
    /// Each new branch raises `NotImplementedError` as a placeholder. If the builtin might
    /// be shadowed, the suggestion is display-only. Otherwise, it is an unsafe fix.
    ///
    /// Use a wildcard unless there are at most five missing values and each can be written as a
    /// pattern. Enum members require a dotted name, an unshadowed runtime reference to the enum,
    /// and a match without guards.
    fn non_exhaustive_match_fix(
        &self,
        match_statement: &ast::StmtMatch,
        missing: Option<&[Type<'db>]>,
        display_settings: &DisplaySettings<'db>,
        has_guard: bool,
    ) -> Option<(Fix, &'static str)> {
        let db = self.db();
        let env = self.program_environment();
        let source = source_text(db, self.file());
        let last_case = match_statement.cases.last()?;
        let case_indent = indentation_at_offset(last_case.start(), &source)?;

        let body_indent = last_case
            .body
            .first()
            .and_then(|statement| indentation_at_offset(statement.start(), &source))
            .map(Cow::Borrowed)
            .unwrap_or_else(|| {
                Cow::Owned(format!(
                    "{case_indent}{}",
                    self.context.importer().indentation()
                ))
            });

        let line_ending = find_newline(&source)
            .map(|(_, ending)| ending)
            .unwrap_or_default()
            .as_str();

        let mut end = source.full_line_end(last_case.end());

        for line in UniversalNewlineIterator::with_offset(&source[usize::from(end)..], end) {
            if line.trim().is_empty() {
                continue;
            }
            if line.starts_with(&*body_indent) && line.trim_start().starts_with('#') {
                end = line.full_end();
            } else {
                break;
            }
        }

        let leading_newline = if source.line_start(end) == end {
            ""
        } else {
            line_ending
        };

        let explicit_patterns = |values: &[Type<'db>]| {
            let mut patterns = SmallVec::new();
            for value in values {
                // `case 1` matches both `1` and `True`, but `case True` matches only `True`.
                // Likewise, `case 0` covers both `0` and `False`.
                if let Some(boolean) = value.as_bool_literal()
                    && values
                        .iter()
                        .any(|other| other.as_int_literal() == Some(i64::from(boolean)))
                {
                    continue;
                }

                let pattern = if let Some(member) = value.as_enum_literal() {
                    let name = member.name(db);
                    // A guard could rebind the enum qualifier between the start of the match
                    // and the suggested cases.
                    if has_guard || !is_identifier(name) {
                        return None;
                    }
                    let qualifier = self.enum_qualifier(member, match_statement.start())?;
                    Either::Left(format!("{qualifier}.{name}"))
                } else {
                    Either::Right(value.display_literal_value_with(
                        db,
                        env,
                        display_settings.clone(),
                    ))
                };
                patterns.push(pattern);
            }
            Some(patterns)
        };

        // If any value cannot be named, use one wildcard for all the missing values.
        // Both the wildcard and a single missing value fit inline in the `SmallVec`.
        let mut patterns: SmallVec<[_; 1]> = missing
            .filter(|values| values.len() <= 5)
            .and_then(explicit_patterns)
            .unwrap_or_else(|| smallvec![Either::Left("_".to_string())]);

        // Give each pattern its own body unless adding more than three cases would at least
        // double the number of cases in the match.
        if patterns.len() > 3 && patterns.len() >= match_statement.cases.len() {
            patterns = smallvec![Either::Left(patterns.iter().join(" | "))];
        }

        let help = match (missing, patterns.len()) {
            (Some([_]), _) => "Add a `case` branch for the remaining value",
            (_, 1) => "Add a `case` branch for the remaining values",
            _ => "Add `case` branches for the remaining values",
        };
        let cases = patterns.iter().format_with("", |pattern, f| {
            f(&format_args!(
                "{case_indent}case {pattern}:{line_ending}\
                 {body_indent}raise NotImplementedError(\"TODO\"){line_ending}"
            ))
        });
        let edit = Edit::insertion(format!("{leading_newline}{cases}"), end);
        let fix = if SemanticModel::new(db, self.program_file()).definitely_has_builtin_binding(
            "NotImplementedError",
            match_statement.subject.as_ref().into(),
        ) {
            Fix::unsafe_edit(edit)
        } else {
            Fix::display_only_edit(edit)
        };
        Some((fix, help))
    }

    /// Find an in-scope reference to the enum class for a suggested `case`.
    ///
    /// Reuse a local definition or an existing runtime import, including an import alias. Return
    /// `None` if the reference has a visible shadowing or reassignment, or needs a new import.
    fn enum_qualifier(
        &self,
        member: EnumLiteralType<'db>,
        at: TextSize,
    ) -> Option<impl std::fmt::Display + 'db> {
        let db = self.db();
        let class = member.enum_class(db);
        let definition = class.definition(db)?;

        if definition.file(db) == self.file() {
            let definition_scope = definition.file_scope(db);
            let symbol_id = definition.place(db).as_symbol()?;
            let symbol = self.index.place_table(definition_scope).symbol(symbol_id);
            let name = symbol.name();

            if definition.full_range(db, self.module()).end() > at {
                return None;
            }

            let (scope, id, symbol) = self
                .index
                .visible_ancestor_scopes(self.scope().file_scope_id(db))
                .find_map(|(scope, _)| {
                    let places = self.index.place_table(scope);
                    let id = places.symbol_id(name)?;
                    let symbol = places.symbol(id);
                    (symbol.is_bound() || symbol.is_declared()).then_some((scope, id, symbol))
                })?;

            if scope != definition_scope || symbol.is_reassigned() {
                return None;
            }

            let mut bindings = self
                .index
                .use_def_map(db, scope)
                .end_of_scope_symbol_bindings(id);

            if bindings.next()?.binding.definition() != Some(definition) {
                return None;
            }

            return bindings.next().is_none().then_some(Either::Left(name));
        }

        if !definition.file_scope(db).is_global() {
            return None;
        }

        let module = file_to_module(db, class.program_file(db).resolver_file(db))?;
        let name = definition.name(db)?;

        let action = self.context.importer().import_for_diagnostic(
            ImportRequest::import_from(module.name(db), &name),
            self.scope().file_scope_id(db),
            at,
        )?;

        if action.import().is_some() {
            return None;
        }

        let qualifier = action.into_symbol_text();

        for member in self
            .index
            .visible_ancestor_scopes(self.scope().file_scope_id(db))
            .flat_map(|(scope, _)| self.index.place_table(scope).members())
        {
            if !PlaceExprRef::from(member).is_bound() {
                continue;
            }

            let bound = member.to_string();
            if *qualifier == *bound || qualifier.starts_with(&format!("{bound}.")) {
                return None;
            }
        }

        Some(Either::Right(qualifier))
    }
}

/// Return whether ignoring guards of unknown truthiness would make the match exhaustive.
///
/// `remaining` is the subject type after all unguarded cases and cases with always-true
/// guards have been accounted for.
fn guarded_patterns_cover_remaining<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    last_pattern: PatternPredicate<'db>,
    mut remaining: Type<'db>,
) -> bool {
    // For guards of unknown truthiness, subtract the values covered by the pattern alone.
    // A guard known to be false cannot contribute to exhaustiveness.
    for pattern in std::iter::successors(Some(last_pattern), |p| p.previous_predicate(db)) {
        if let Some(guard) = pattern.guard(db)
            && infer_predicate_truthiness(db, guard).is_ambiguous()
        {
            remaining = pattern_binding_fallthrough_type(db, env, pattern.kind(db), remaining);
            if remaining.is_never() {
                return true;
            }
        }
    }

    // Use the cheap `is_never()` check in the loop, then check equivalence once at the end
    // to catch types such as an alias for `Never`.
    remaining.is_equivalent_to(db, env, Type::Never)
}

/// Return whether `ty` includes a flag type that can have unnamed combinations.
fn contains_flag_instance<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
) -> bool {
    // Expand type variables so we can exclude individual flag literals. For example, in
    // `T | str` with `T` bound to `Literal[Permission.READ, Permission.WRITE]`, `T` is a
    // subtype of `Flag` but can only be one of the two named members.
    let expanded = ty
        .expand_top_level_aliases(db, env)
        .flatten_typevars(db, env);
    let flag = KnownClass::Flag.to_instance(db, env);
    let is_flag_instance =
        |ty: Type<'db>| !ty.is_never() && !ty.is_enum_literal() && ty.is_subtype_of(db, env, flag);

    // A type variable's bound can itself be an alias.
    match expanded.expand_top_level_aliases(db, env) {
        Type::Union(union) => union.elements(db).iter().copied().any(is_flag_instance),
        ty => is_flag_instance(ty),
    }
}

/// Enumerate the possible literal values of `ty` when its type shape is supported.
///
/// This expands unions, `bool`, enum instances whose members cover all their possible values, enum
/// complements, and intersections with a finite positive component as well as single literal
/// values. Type aliases, type-variable bounds, constraints, and `NewType` bases are expanded.
/// Values that cannot be proven disjoint from an intersection are retained, even if they might not
/// satisfy all its constraints. A type-variable bound or its constraints can include values that
/// are absent from a particular specialization. Returns `None` when enumeration cannot be
/// completed.
fn finite_values<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    ty: Type<'db>,
) -> Option<Vec<Type<'db>>> {
    /// Enumerate `ty`, returning `None` if its type identity is already being expanded.
    fn visit<'db>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
        active: &ActiveRecursionDetector<TypeIdentity<'db>>,
    ) -> Option<Vec<Type<'db>>> {
        active.visit(
            &ty.to_type_identity(db),
            || None,
            || match ty {
                Type::Union(union) => {
                    // Different union elements can yield the same value with different flags.
                    // For example, `True` is promotable when expanding `bool` and unpromotable
                    // in `Literal[True]`. Key by literal kind to ignore these flags and keep
                    // each value's first occurrence. Only Python's `None` has no literal kind here.
                    let mut values = FxIndexMap::default();
                    for element in union.elements(db) {
                        for value in visit(db, env, *element, active)? {
                            values.entry(value.as_literal_value_kind()).or_insert(value);
                        }
                    }
                    Some(values.into_values().collect())
                }

                Type::Intersection(intersection) => {
                    let candidates = intersection
                        .positive(db)
                        .iter()
                        .find_map(|element| visit(db, env, *element, active))?;
                    Some(
                        candidates
                            .into_iter()
                            .filter(|candidate| !candidate.is_disjoint_from(db, env, ty))
                            .collect(),
                    )
                }

                Type::NominalInstance(_) if ty.is_none(db) => Some(vec![ty]),

                Type::NominalInstance(_) if ty.is_bool(db) => {
                    Some(vec![Type::bool_literal(true), Type::bool_literal(false)])
                }

                Type::NominalInstance(instance) => {
                    Some(enum_member_literals(db, instance.class_literal(db, env), None)?.collect())
                }

                Type::LiteralValue(literal) => match literal.kind() {
                    LiteralValueTypeKind::Int(_)
                    | LiteralValueTypeKind::Bool(_)
                    | LiteralValueTypeKind::String(_)
                    | LiteralValueTypeKind::Bytes(_)
                    | LiteralValueTypeKind::Enum(_) => Some(vec![ty]),
                    LiteralValueTypeKind::LiteralString => None,
                },

                Type::EnumComplement(complement) => {
                    let mut values = Vec::new();
                    for value in complement.remaining_literal_types(db, env) {
                        if !value.is_never() {
                            values.extend(visit(db, env, value, active)?);
                        }
                    }
                    Some(values)
                }

                Type::TypeAlias(alias) => visit(db, env, alias.value_type(db), active),

                Type::Recursive(recursive) => {
                    let unfolded = recursive
                        .unfold(db, &recursive.environment(db))
                        .into_unfolded()?;
                    visit(db, env, unfolded, active)
                }

                Type::TypeVar(typevar) => {
                    let bounds = typevar.typevar(db).bound_or_constraints(db, env)?;
                    visit(db, env, bounds.as_type(db, env), active)
                }

                Type::NewTypeInstance(newtype) => {
                    visit(db, env, newtype.concrete_base_type(db), active)
                }

                Type::Dynamic(_)
                | Type::Divergent(_)
                | Type::RecursiveVar(_)
                | Type::Never
                | Type::FunctionLiteral(_)
                | Type::BoundMethod(_)
                | Type::KnownBoundMethod(_)
                | Type::WrapperDescriptor(_)
                | Type::DataclassDecorator(_)
                | Type::DataclassTransformer(_)
                | Type::Callable(_)
                | Type::ModuleLiteral(_)
                | Type::ClassLiteral(_)
                | Type::GenericAlias(_)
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
            },
        )
    }

    visit(db, env, ty, &ActiveRecursionDetector::default())
}
