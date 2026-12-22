//! Diagnostics and fixes for non-exhaustive `match` statements.

use std::cell::Cell;

use itertools::{Either, Itertools};
use ruff_db::diagnostic::{Annotation, Diagnostic, Span};
use ruff_db::parsed::parsed_module;
use ruff_diagnostics::Fix;
use ruff_python_ast as ast;
use ruff_python_ast::visitor::{Visitor, walk_pattern};
use ruff_python_stdlib::identifiers::is_identifier;
use ruff_text_size::{Ranged, TextSize};
use rustc_hash::FxHashMap;
use smallvec::{SmallVec, smallvec};
use ty_module_resolver::file_to_module;
use ty_python_core::place::PlaceExpr;
use ty_python_core::predicate::PatternPredicate;
use ty_python_core::symbol::Symbol;
use ty_python_core::{PlaceExprRef, place_table, use_def_map};

use crate::diagnostic::format_enumeration;
use crate::importer::ImportRequest;
use crate::types::class::{ClassLiteral, DynamicEnumLiteral};
use crate::types::diagnostic::branch_insertion::append_branches;
use crate::types::display::DisplaySettings;
use crate::types::enums::enum_member_literals;
use crate::types::equality::{ComparisonSoundnessPolicy, equality_truthiness, is_same_enum_domain};
use crate::types::literal::{IntLiteralType, LiteralValueTypeKind};
use crate::types::match_pattern::value_pattern_fallthrough_type;
use crate::types::visitor::any_over_type_expanding_aliases;
use crate::types::{
    CycleDetector, IntersectionType, KnownClass, Type, diagnostic::NON_EXHAUSTIVE_MATCH,
    infer_predicate_truthiness, pattern_binding_fallthrough_type,
};
use crate::{Db, FxIndexMap, ProgramEnvironment, SemanticModel};

use super::TypeInferenceBuilder;

/// The maximum number of missing values for which we try to suggest explicit patterns.
/// If more values are missing, suggest a single `case _` to keep the fix short.
const MAX_EXPLICIT_VALUES: usize = 5;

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
        let expanded_subject = subject_type.expand_top_level_aliases(db, env);
        let alternatives = |ty: Type<'db>| match ty {
            Type::Union(union) => Either::Left(union.elements(db).iter().copied()),
            ty => Either::Right(std::iter::once(ty)),
        };

        // Flatten type variables separately in each alternative. Flattening `Color | T`
        // with an unbounded `T` would simplify `Color | object` to `object` and lose the
        // enum name. Split any union in a type variable's bound too, so we can see the
        // individual `NewType` wrappers and look up their bases.
        let expanded_types = alternatives(expanded_subject)
            .map(|ty| {
                ty.flatten_typevars(db, env)
                    .expand_top_level_aliases(db, env)
            })
            .flat_map(alternatives)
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
            // Reuse the expanded union so the domain check doesn't follow exponentially many
            // paths through aliases that refer to the same union.
            let is_single_enum_subject = missing_values
                .iter()
                .find_map(|value| value.as_enum_literal())
                .is_some_and(|member| is_same_enum_domain(db, env, expanded_subject, member));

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

        let has_guard = match_statement
            .cases
            .iter()
            .any(|case| case.guard.is_some());
        if has_guard && guard_explanation_within_budget(db, env, match_statement, remaining) {
            self.explain_match_guards(&mut diagnostic, last_pattern, remaining);
        }

        if let Some((fix, help)) = self.non_exhaustive_match_fix(
            match_statement,
            remaining,
            missing,
            &display_settings,
            has_guard,
        ) {
            diagnostic.help(help);
            diagnostic.set_fix(fix);
        }
    }

    /// Add an `info` message to a `non-exhaustive-match` diagnostic if ignoring guards of unknown
    /// truthiness would make the `match` exhaustive. When possible, underline one of those guards
    /// and explain why ty may not count its `case` toward exhaustiveness.
    ///
    /// For example, both guards below can fail, but only one can leave a value unhandled.
    ///
    /// ```python
    /// def report(ok: bool, verbose: bool, retry: bool) -> None:
    ///     match ok:
    ///         case True if verbose:
    ///             print("Success")
    ///         case True:
    ///             pass
    ///         case _ if retry:
    ///             print("Retrying")
    /// ```
    ///
    /// The unguarded `case True` handles `True` even if `verbose` is false. If `retry` is false,
    /// no case handles `False`, so ty attaches the note about guards to `retry`.
    ///
    /// ```text
    /// error[non-exhaustive-match]: Match is not exhaustive: value `False` is not covered
    ///  --> example.py:2:11
    ///   |
    /// 2 |     match ok:
    ///   |           ^^ Subject has type `bool`
    /// 3 |         case True if verbose:
    /// 4 |             print("Success")
    /// 5 |         case True:
    /// 6 |             pass
    /// 7 |         case _ if retry:
    ///   |                   ----- note: ty may not count a `case` toward exhaustiveness if its guard may be false
    /// info: This `match` would be exhaustive without guards
    /// help: Add a `case` branch for the remaining value
    ///    |
    /// 8  |             print("Retrying")
    /// 9  +         case False:
    /// 10 +             raise NotImplementedError("TODO")
    ///    |
    /// note: This is an unsafe fix and may change runtime behavior
    /// ```
    ///
    /// Only values in `remaining` matter when choosing a guard to underline. This type already
    /// excludes values known to be handled, including those covered by a guarded case.
    ///
    /// Consider guards of unknown truthiness in source order. Prefer the first that could leave
    /// a value unhandled if all other guards were removed. If none could, underline the first
    /// whose pattern covers a remaining value.
    fn explain_match_guards(
        &self,
        diagnostic: &mut Diagnostic,
        last_pattern: PatternPredicate<'db>,
        remaining: Type<'db>,
    ) {
        let db = self.db();
        let env = self.program_environment();

        // Follow each predicate back to its predecessor to check whether ignoring the ambiguous
        // guards makes the match exhaustive. Before subtracting each pattern, save what the later
        // patterns leave uncovered so we can choose a guard below.
        let mut guards = SmallVec::<[_; 1]>::new();
        let mut uncovered_after = remaining;
        let mut uncovered_before = remaining;
        for pattern in std::iter::successors(Some(last_pattern), |p| p.previous_predicate(db)) {
            let Some(guard) = pattern.guard(db) else {
                continue;
            };
            let truthiness = infer_predicate_truthiness(db, guard);
            let kind = pattern.kind(db);
            if truthiness.is_ambiguous() {
                guards.push((guard, kind, uncovered_after));
                if !uncovered_after.is_never() {
                    uncovered_after =
                        pattern_binding_fallthrough_type(db, env, kind, uncovered_after);
                }
            } else if truthiness.is_always_false() {
                // A guard that always fails cannot help establish exhaustiveness. But when
                // testing any other guard in isolation, we remove even `if False`. We can
                // subtract its pattern up front because we never highlight this guard.
                uncovered_before =
                    pattern_binding_fallthrough_type(db, env, kind, uncovered_before);
            }
        }

        if !uncovered_after.is_equivalent_to(db, env, Type::Never) {
            return;
        }
        diagnostic.info("This `match` would be exhaustive without guards");

        // Now visit the guards in source order to choose one to highlight. If a value escapes
        // both the earlier and the later patterns, only this case can cover it. Its guard alone
        // could therefore make the match non-exhaustive.
        let mut selected = None;
        for &(guard, kind, uncovered_after) in guards.iter().rev() {
            if uncovered_before.is_never() {
                break;
            }
            if !uncovered_before.is_disjoint_from(db, env, uncovered_after) {
                selected = Some(guard);
                break;
            }

            uncovered_before = pattern_binding_fallthrough_type(db, env, kind, uncovered_before);
        }

        // With two guarded wildcards, for example, neither guard matters on its own. Fall back
        // to the first guard whose pattern covers a value still missing from the match.
        let selected = selected.or_else(|| {
            guards.into_iter().rev().find_map(|(guard, kind, _)| {
                (pattern_binding_fallthrough_type(db, env, kind, remaining) != remaining)
                    .then_some(guard)
            })
        });
        if let Some(guard) = selected {
            let guard = guard.node_ref(db).node(self.module());
            diagnostic.annotate(self.context.secondary(guard).message(
                "note: ty may not count a `case` toward exhaustiveness if its guard may be false",
            ));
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
        remaining: Type<'db>,
        missing: Option<&[Type<'db>]>,
        display_settings: &DisplaySettings<'db>,
        has_guard: bool,
    ) -> Option<(Fix, &'static str)> {
        let db = self.db();
        let env = self.program_environment();
        let last_case = match_statement.cases.last()?;

        let explicit_patterns = |values: &[Type<'db>]| {
            let mut patterns = SmallVec::new();
            let mut qualifiers = FxHashMap::default();
            for value in self.distinct_pattern_values(remaining, values)? {
                let pattern = if let Some(member) = value.as_enum_literal() {
                    let name = member.name(db);
                    // A guard could rebind the enum qualifier between the start of the match
                    // and the suggested cases.
                    if has_guard || !is_identifier(name) {
                        return None;
                    }
                    let class = member.enum_class(db);
                    let qualifier = qualifiers
                        .entry(class)
                        .or_insert_with(|| {
                            self.enum_pattern_qualifier(class, match_statement.start())
                        })
                        .as_deref()?;
                    Either::Left(format!("{qualifier}.{name}"))
                } else if let Some(IntLiteralType::Big(integer)) = value.as_int_literal()
                    && !integer.fits_decimal_limit(db)
                {
                    // We write integer patterns in decimal. CPython may reject the resulting
                    // pattern even if it accepted the original non-decimal literal.
                    return None;
                } else {
                    Either::Right(value.display_literal_value_with(
                        db,
                        env,
                        display_settings.clone().preserve_long_unions_and_literals(),
                    ))
                };
                patterns.push(pattern);
            }
            Some(patterns)
        };

        // If any value cannot be named, use one wildcard for all the missing values.
        // Both the wildcard and a single missing value fit inline in the `SmallVec`.
        let mut patterns: SmallVec<[_; 1]> = missing
            .filter(|values| values.len() <= MAX_EXPLICIT_VALUES)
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
        let headers = patterns
            .iter()
            .map(|pattern| std::fmt::from_fn(move |f| write!(f, "case {pattern}")));
        let edit = append_branches(
            &self.context,
            last_case,
            headers,
            r#"raise NotImplementedError("TODO")"#,
        )?;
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

    /// Choose which missing values to turn into patterns, omitting values already covered by
    /// another suggested pattern.
    ///
    /// `values` enumerates the possible values of `remaining`, expanding type variable bounds.
    /// Return `None` if a value pattern might not even match its own value (for example, an enum
    /// with a custom `__eq__`) or if ty can't prove the reduced set of patterns covers `remaining`.
    fn distinct_pattern_values(
        &self,
        remaining: Type<'db>,
        values: &[Type<'db>],
    ) -> Option<SmallVec<[Type<'db>; MAX_EXPLICIT_VALUES]>> {
        let db = self.db();
        let env = self.program_environment();
        let policy =
            ComparisonSoundnessPolicy::from_analysis_settings(db.analysis_settings(self.file()));
        // `True`, `False` and `None` match by identity. Value patterns use `==`.
        let matches_by_identity =
            |pattern: Type<'db>| pattern.is_bool_literal() || pattern.is_none(db);
        let covers = |pattern, value| {
            if matches_by_identity(pattern) {
                pattern == value
            } else {
                equality_truthiness(db, env, value, pattern, policy).is_always_true()
            }
        };

        let mut patterns = SmallVec::new();
        for &value in values {
            if !covers(value, value) {
                return None;
            }
            // Keep the first of two equivalent patterns, such as `Code.ONE` and `1` for an
            // `IntEnum`. But if `True` comes before `1`, replace it. Only `case 1` covers both.
            if patterns.iter().any(|&pattern| covers(pattern, value)) {
                continue;
            }
            patterns.retain(|pattern| !covers(value, *pattern));
            patterns.push(value);
        }

        // Before suggesting fewer patterns, check that they narrow the original type to
        // `Never`. If `T` is bound to an `IntEnum` with `Code.ONE == 1`, `case 1` matches
        // `Code.ONE` at runtime, but narrowing `Literal[1] | T` can leave `Code.ONE` in `T`.
        if patterns.len() < values.len() {
            let mut unmatched = remaining;
            for &pattern in &patterns {
                unmatched = if matches_by_identity(pattern) {
                    IntersectionType::from_positive_and_negative(db, env, unmatched, pattern)
                } else {
                    value_pattern_fallthrough_type(db, env, unmatched, pattern, policy)?
                };
            }
            if !unmatched.is_equivalent_to(db, env, Type::Never) {
                return None;
            }
        }
        Some(patterns)
    }

    /// Return a name for the enum that a suggested pattern can use at offset `at`,
    /// e.g. `palette.Color` in `case palette.Color.RED:`.
    ///
    /// Reuse the defining name in this file or an existing import, which may be aliased.
    /// Return `None` if the name is shadowed, reassigned, or unsuitable for a value pattern.
    fn enum_pattern_qualifier(&self, class: ClassLiteral<'db>, at: TextSize) -> Option<String> {
        let db = self.db();
        let definition = class.definition(db)?;
        let definition_scope = definition.file_scope(db);
        let current_scope = self.scope().file_scope_id(db);
        let symbol_id = definition.place(db).as_symbol()?;
        let use_def = use_def_map(db, definition.scope(db));

        // Both the local lookup and the importer use the enum's defining name. An alias
        // can still refer to the enum after that name has been rebound or deleted.
        let bound = use_def
            .end_of_scope_symbol_bindings(symbol_id)
            .as_single()?
            .binding
            .definition()?;
        if bound != definition {
            return None;
        }

        let table = place_table(db, definition.scope(db));
        let name = table.symbol(symbol_id).name();
        let qualifier = if definition.file(db) == self.file() {
            let visible_scope =
                self.index
                    .visible_ancestor_scopes(current_scope)
                    .find_map(|(scope, _)| {
                        let symbol = self.index.place_table(scope).symbol_by_name(name)?;
                        (symbol.is_bound() || symbol.is_declared()).then_some(scope)
                    })?;

            if visible_scope != definition_scope {
                return None;
            }

            // A function body can refer to an enum defined later in an enclosing scope.
            // Only eager lookups require the definition to precede the match.
            if definition.full_range(db, self.module()).end() > at
                && self
                    .index
                    .is_eager_relative_to(current_scope, definition_scope)
            {
                return None;
            }

            // A forward reference in an annotation can set `is_reassigned` even if the
            // class is the only binding. Check the reachable definitions directly, ignoring
            // the initial unbound state.
            if !use_def
                .reachable_symbol_bindings(symbol_id)
                .all(|binding| binding.binding.is_undefined_or(|bound| bound == definition))
            {
                return None;
            }

            name.to_string()
        } else {
            if !definition_scope.is_global() {
                return None;
            }

            let module = file_to_module(db, class.program_file(db).resolver_file(db))?.name(db);
            let importer = self.context.importer();
            let mut action = importer.import_for_diagnostic(
                ImportRequest::import_from(module, name),
                current_scope,
                at,
            )?;
            if action.import().is_some() {
                // The importer may suggest an edit to extend `from colors import ...` even
                // when `import colors` is already available. Force a module import to try
                // `colors.Color`, accepting it only if it needs no edit.
                action = importer
                    .import_for_diagnostic(
                        ImportRequest::import(module, name).force(),
                        current_scope,
                        at,
                    )
                    .filter(|action| action.import().is_none())?;
            }
            action.symbol_text().to_owned()
        };

        // The first component of a value pattern cannot be the wildcard `_`. A `global`
        // or `nonlocal` declaration could follow the match, making a reference to that
        // name here a syntax error.
        let root = qualifier.split('.').next()?;
        if root == "_"
            || self
                .index
                .place_table(current_scope)
                .symbol_by_name(root)
                .is_some_and(Symbol::has_scope_declaration)
        {
            return None;
        }

        // The importer checks the root name `pkg`. Assigning to or deleting `pkg.colors`
        // or `pkg.colors.Color` can also invalidate a reference to the enum.
        if qualifier.contains('.') {
            let place = PlaceExpr::from_dotted_name(&qualifier);
            for (scope, _) in self.index.visible_ancestor_scopes(current_scope) {
                let table = self.index.place_table(scope);
                if table
                    .place_id(&place)
                    .into_iter()
                    .chain(table.parents(&place))
                    .any(|id| match table.place(id) {
                        PlaceExprRef::Member(member) => member.is_bound_or_deleted(),
                        PlaceExprRef::Symbol(_) => false,
                    })
                {
                    return None;
                }
            }
        }

        Some(qualifier)
    }
}

/// Return whether the estimated cost of explaining the guards fits within the budget.
///
/// Subtracting many guarded patterns can repeatedly rebuild a growing set of exclusions.
/// Even with just a few guards, choosing one to highlight can require comparing every element
/// of the union left by earlier patterns with every element of the union left by later patterns.
/// To limit both costs, cap the number of guarded pattern nodes times the number of types
/// visited in `remaining`.
fn guard_explanation_within_budget<'db>(
    db: &'db dyn Db,
    env: &ProgramEnvironment<'db>,
    match_statement: &ast::StmtMatch,
    remaining: Type<'db>,
) -> bool {
    const MAX_PATTERN_CHECKS: usize = 256;

    // A single case can contain many alternatives, as in `case 1 | 2 | 3 if flag`.
    struct PatternCounter {
        nodes: usize,
    }

    impl<'ast> Visitor<'ast> for PatternCounter {
        fn visit_pattern(&mut self, pattern: &'ast ast::Pattern) {
            self.nodes += 1;
            if self.nodes <= MAX_PATTERN_CHECKS {
                walk_pattern(self, pattern);
            }
        }

        fn visit_expr(&mut self, _: &'ast ast::Expr) {}
    }

    let mut patterns = PatternCounter { nodes: 0 };
    for case in &match_statement.cases {
        if case.guard.is_none() {
            continue;
        }
        patterns.visit_pattern(&case.pattern);
        if patterns.nodes > MAX_PATTERN_CHECKS {
            return false;
        }
    }

    // Count union elements even inside tuples and aliases. Revisiting a recursive alias
    // also returns `true`, so we skip the explanation if expansion could continue indefinitely.
    let checks = Cell::new(0);
    !any_over_type_expanding_aliases(db, env, remaining, |_| {
        checks.update(|count| count + patterns.nodes);
        checks.get() > MAX_PATTERN_CHECKS
    })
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
    // Three inline slots balance detector size against heap allocations for active visits.
    // In 115 calls to `finite_values` in `non_exhaustive_match.md`, the third slot reduced
    // the number of calls where the active visit stack spilled to the heap from 12 to 4.
    // A fourth slot reduced it to 1. Each extra slot added 64 bytes per detector on aarch64
    // Linux. Ecosystem profiling also led to a capacity of three for single `Type` keys in
    // https://github.com/astral-sh/ruff/pull/26181.
    type FiniteValuesVisitor<'db> = CycleDetector<'db, (), Type<'db>, Option<Vec<Type<'db>>>, 3>;

    /// Enumerate the possible literal values of `ty`, returning `None` on cycles.
    /// Reuse completed expansions because a type variable's bound can reach the same
    /// alias along exponentially many paths.
    fn visit<'db>(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: Type<'db>,
        visitor: &FiniteValuesVisitor<'db>,
    ) -> Option<Vec<Type<'db>>> {
        match ty {
            Type::Union(union) => visitor.visit(db, ty, || {
                // Different union elements can yield the same value with different flags.
                // For example, `True` is promotable when expanding `bool` and unpromotable
                // in `Literal[True]`. Key by literal kind to ignore these flags and keep
                // each value's first occurrence. Only Python's `None` has no literal kind here.
                let mut values = FxIndexMap::default();
                for element in union.elements(db) {
                    for value in visit(db, env, *element, visitor)? {
                        values.entry(value.as_literal_value_kind()).or_insert(value);
                    }
                }
                Some(values.into_values().collect())
            }),

            Type::Intersection(intersection) => visitor.visit(db, ty, || {
                let candidates = intersection
                    .positive(db)
                    .iter()
                    .find_map(|element| visit(db, env, *element, visitor))?;
                Some(
                    candidates
                        .into_iter()
                        .filter(|candidate| !candidate.is_disjoint_from(db, env, ty))
                        .collect(),
                )
            }),

            Type::NominalInstance(_) if ty.is_none(db) => Some(vec![ty]),

            Type::NominalInstance(_) if ty.is_bool(db) => {
                Some(vec![Type::bool_literal(true), Type::bool_literal(false)])
            }

            Type::NominalInstance(instance) => {
                enum_member_literals(db, instance.class_literal(db, env)).map(Iterator::collect)
            }

            Type::LiteralValue(literal) => match literal.kind() {
                LiteralValueTypeKind::Int(_)
                | LiteralValueTypeKind::Bool(_)
                | LiteralValueTypeKind::String(_)
                | LiteralValueTypeKind::Bytes(_)
                | LiteralValueTypeKind::Enum(_) => Some(vec![ty]),
                LiteralValueTypeKind::LiteralString => None,
            },

            Type::EnumComplement(complement) => visitor.visit(db, ty, || {
                let mut values = Vec::new();
                for value in complement.remaining_literal_types(db, env) {
                    if !value.is_never() {
                        values.extend(visit(db, env, value, visitor)?);
                    }
                }
                Some(values)
            }),

            Type::TypeAlias(alias) => {
                visitor.visit(db, ty, || visit(db, env, alias.value_type(db), visitor))
            }

            Type::Recursive(recursive) => visitor.visit(db, ty, || {
                let unfolded = recursive
                    .unfold(db, &recursive.environment(db))
                    .into_unfolded()?;
                visit(db, env, unfolded, visitor)
            }),

            Type::TypeVar(typevar) => visitor.visit(db, ty, || {
                let bounds = typevar.typevar(db).bound_or_constraints(db, env)?;
                visit(db, env, bounds.as_type(db, env), visitor)
            }),

            Type::NewTypeInstance(newtype) => visitor.visit(db, ty, || {
                visit(db, env, newtype.concrete_base_type(db), visitor)
            }),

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
        }
    }

    visit(db, env, ty, &FiniteValuesVisitor::new(None))
}
