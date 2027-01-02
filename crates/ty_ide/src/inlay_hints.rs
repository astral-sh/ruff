use std::{fmt, vec};
use ty_python_semantic::ProgramEnvironment;

use crate::{Db, FxIndexMap, HasNavigationTargets, NavigationTarget};
use ruff_db::parsed::{ParsedModuleRef, parsed_module};
use ruff_python_ast::token::{Tokens, parenthesized_range};
use ruff_python_ast::visitor::source_order::{self, SourceOrderVisitor, TraversalSignal};
use ruff_python_ast::{
    AnyNodeRef, ArgOrKeyword, Arguments, Expr, ExprAttribute, ExprName, ExprUnaryOp, Parameter,
    Parameters, PythonVersion, Stmt, StmtAssign, UnaryOp,
};
use ruff_python_stdlib::identifiers::is_identifier;
use ruff_text_size::{Ranged, TextRange, TextSize};
use ty_module_resolver::file_to_module;
use ty_python_core::{ProgramFile, semantic_index};
use ty_python_semantic::importer::{ImportAction, ImportRequest, Importer};
use ty_python_semantic::types::ide_support::{
    inlay_hint_call_argument_details, inlay_hint_parameter_type, inlay_hint_return_type,
};
use ty_python_semantic::types::{
    KnownInstanceType, Type, TypeDetail, TypeDisplayDetails, is_valid_annotation_target,
};
use ty_python_semantic::{HasType, SemanticModel};

#[derive(Debug, Clone)]
pub struct InlayHint {
    pub position: TextSize,
    pub kind: InlayHintKind,
    pub label: InlayHintLabel,
    pub text_edits: Vec<InlayHintTextEdit>,
}

impl InlayHint {
    fn variable_type<'db>(
        context: InlayHintImportContext<'_, 'db>,
        expr: &Expr,
        assignment: &StmtAssign,
        ty: Type<'db>,
        tokens: &Tokens,
    ) -> Option<Self> {
        let InlayHintImportContext { db, file, .. } = context;

        // A hint like `T: <TypeVar instance 'T'>` repeats the declaration in `T = TypeVar("T")`.
        // Compare definitions so that `Alias = T` still gets a hint identifying `T`.
        if let Type::KnownInstance(KnownInstanceType::TypeVar(typevar)) = ty
            && let Expr::Name(name) = expr
            && let Some(definition) = typevar.definition(db)
            && semantic_index(db, file).try_definition(db, name) == Some(definition)
        {
            return None;
        }

        let env = ProgramEnvironment::from_file(file);
        // Render the type to a string, and get subspans for all the types that make it up
        let details = ty.display(db, &env).to_string_parts();

        // Filter out repetitive hints like `x: T = T()`
        if call_matches_name(&assignment.value, &details.label) {
            return None;
        }

        let range =
            parenthesized_range(expr.into(), assignment.into(), tokens).unwrap_or(expr.range());
        Some(Self::type_annotation(
            context,
            expr.into(),
            range.end(),
            &details,
            ": ",
            matches!(assignment.targets.as_slice(), [target] if is_valid_annotation_target(db, file, target)),
        ))
    }

    fn type_annotation<'db>(
        context: InlayHintImportContext<'_, 'db>,
        scope_node: AnyNodeRef<'_>,
        position: TextSize,
        details: &TypeDisplayDetails<'db>,
        prefix: &str,
        mut allow_edits: bool,
    ) -> Self {
        let InlayHintImportContext { db, file, importer } = context;
        let env = ProgramEnvironment::from_file(file);
        let mut dynamic_importer = DynamicImporter::new(importer, scope_node);

        // Ok so the idea here is that we potentially have a random soup of spans here,
        // and each byte of the string can have at most one target associate with it.
        // Thankfully, they were generally pushed in print order, with the inner smaller types
        // appearing before the outer bigger ones.
        //
        // So we record where we are in the string, and every time we find a type, we
        // check if it's further along in the string. If it is, great, we give it the
        // span for its range, and then advance where we are.
        let mut offset = 0;

        // This edit label could be different from the original label if we need to
        // qualify certain imported symbols. `A` could turn into `foo.A`.
        let mut edit_label = details.label.clone();
        let mut edit_offset: isize = 0;

        let mut label_parts = vec![prefix.into()];
        for (target, detail) in details.targets.iter().zip(&details.details) {
            match detail {
                TypeDetail::Type(ty) => {
                    let start = target.start().to_usize();
                    let end = target.end().to_usize();
                    // If we skipped over some bytes, push them with no target
                    if start > offset {
                        label_parts.push(details.label[offset..start].into());
                    }

                    // Possibly import the current type and return the qualified name
                    let mut qualified_name = |dynamic_importer: &mut DynamicImporter<'_, 'db>| {
                        if !allow_edits {
                            return None;
                        }

                        let type_definition = ty.definition(db, &env)?;
                        let definition = type_definition.definition()?;

                        // Only module-level names can be imported with `from <module> import <name>`.
                        // If the definition lives in a class or function body we can't produce a safe edit.
                        if !definition.file_scope(db).is_global() {
                            allow_edits = false;
                            return None;
                        }

                        // Don't try to import symbols in scope
                        if definition.file(db) == file.file(db) {
                            return None;
                        }

                        let Some(module) =
                            file_to_module(db, definition.program_file(db).resolver_file(db))
                        else {
                            // Files that don't resolve to a module cannot be imported from.
                            // Do not provide edits unless the symbol is already in scope.
                            if !dynamic_importer.is_in_scope(
                                db,
                                &env,
                                ty,
                                &details.label[start..end],
                            ) {
                                allow_edits = false;
                            }
                            return None;
                        };

                        // Types like `ty_extensions.Unknown` only exist in stubs and cannot be
                        // imported at runtime, so we do not provide edits.
                        if module.is_known_stub_only(db) {
                            allow_edits = false;
                            return None;
                        }

                        let definition_name = definition.name(db);

                        // Fallback to the label if we cannot find the name
                        let definition_name = definition_name
                            .as_deref()
                            .unwrap_or(&details.label[start..end]);

                        // `types.GeneratorType` is only subscriptable at runtime on Python 3.13+.
                        if file.python_version(db) < PythonVersion::PY313
                            && module.is_known(db, ty_module_resolver::KnownModule::Types)
                            && matches!(definition_name, "GeneratorType" | "CoroutineType")
                        {
                            allow_edits = false;
                            return None;
                        }

                        if should_skip_import(db, module, *ty) {
                            return None;
                        }

                        let module_name = module.name(db).as_str();

                        dynamic_importer.import_symbol(
                            db,
                            &env,
                            ty,
                            module_name,
                            definition_name,
                            &details.label[start..end],
                        )
                    };

                    // Ok, this is the first type that claimed these bytes, give it the target
                    if start >= offset {
                        // Try to import the symbol and update the edit label if required
                        if let Some(qualified_name) = qualified_name(&mut dynamic_importer) {
                            let edit_start = (start.cast_signed() + edit_offset).cast_unsigned();
                            let edit_end = (end.cast_signed() + edit_offset).cast_unsigned();

                            edit_label.replace_range(edit_start..edit_end, &qualified_name);
                            edit_offset +=
                                qualified_name.len().cast_signed() - (end - start).cast_signed();
                        }

                        let target = ty.navigation_targets(db, &env).into_iter().next();

                        // Always use original text for the label part
                        label_parts.push(
                            InlayHintLabelPart::new(&details.label[start..end]).with_target(target),
                        );
                        offset = end;
                    }
                }
                TypeDetail::SignatureStart
                | TypeDetail::SignatureEnd
                | TypeDetail::Parameter(_) => {
                    // Don't care about these
                }
            }
        }

        // "flush" the rest of the label without any target
        if offset < details.label.len() {
            label_parts.push(details.label[offset..details.label.len()].into());
        }

        let text_edits = if details.is_valid_syntax && allow_edits {
            let mut text_edits = vec![InlayHintTextEdit {
                range: TextRange::new(position, position),
                new_text: format!("{prefix}{edit_label}"),
            }];

            text_edits.extend(dynamic_importer.text_edits());

            text_edits
        } else {
            vec![]
        };

        Self {
            position,
            kind: InlayHintKind::Type,
            label: InlayHintLabel { parts: label_parts },
            text_edits,
        }
    }

    fn call_argument_name(
        position: TextSize,
        name: &str,
        navigation_target: Option<NavigationTarget>,
    ) -> Self {
        let label_parts = vec![
            InlayHintLabelPart::new(name).with_target(navigation_target),
            "=".into(),
        ];

        Self {
            position,
            kind: InlayHintKind::CallArgumentName,
            label: InlayHintLabel { parts: label_parts },
            text_edits: vec![],
        }
    }

    /// Attach the edits that turn this positional argument into a keyword argument.
    fn enable_call_argument_edit(&mut self, argument: &Expr) {
        let needs_parentheses = match argument {
            // The named expression starts at the name on the left of `:=`. The hint starts
            // at that same name or at the outermost opening parenthesis if the argument is grouped.
            Expr::Named(_) => self.position == argument.start(),
            Expr::Generator(generator) => !generator.parenthesized,
            _ => false,
        };
        let mut prefix = InlayHintTextEdit {
            range: TextRange::empty(self.position),
            new_text: self.display().to_string(),
        };
        self.text_edits = if needs_parentheses {
            prefix.new_text.push('(');
            vec![
                prefix,
                InlayHintTextEdit {
                    range: TextRange::empty(argument.end()),
                    new_text: ")".to_owned(),
                },
            ]
        } else {
            vec![prefix]
        };
    }

    fn return_type<'db>(
        context: InlayHintImportContext<'_, 'db>,
        function: &ruff_python_ast::StmtFunctionDef,
        ty: Type<'db>,
    ) -> Self {
        let env = ProgramEnvironment::from_file(context.file);
        let details = ty.display(context.db, &env).to_string_parts();
        Self::type_annotation(
            context,
            function.into(),
            function.parameters.end(),
            &details,
            " -> ",
            true,
        )
    }

    pub fn display(&self) -> InlayHintDisplay<'_> {
        InlayHintDisplay { inlay_hint: self }
    }
}

#[derive(Debug, Clone)]
pub enum InlayHintKind {
    Type,
    CallArgumentName,
}

#[derive(Debug, Clone)]
pub struct InlayHintLabel {
    parts: Vec<InlayHintLabelPart>,
}

impl InlayHintLabel {
    pub fn parts(&self) -> &[InlayHintLabelPart] {
        &self.parts
    }

    pub fn into_parts(self) -> Vec<InlayHintLabelPart> {
        self.parts
    }
}

pub struct InlayHintDisplay<'a> {
    inlay_hint: &'a InlayHint,
}

impl fmt::Display for InlayHintDisplay<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> std::fmt::Result {
        for part in &self.inlay_hint.label.parts {
            write!(f, "{}", part.text)?;
        }
        Ok(())
    }
}

#[derive(Default, Debug, Clone)]
pub struct InlayHintLabelPart {
    text: String,

    target: Option<NavigationTarget>,
}

impl InlayHintLabelPart {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            target: None,
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn into_text(self) -> String {
        self.text
    }

    pub fn target(&self) -> Option<&NavigationTarget> {
        self.target.as_ref()
    }

    pub fn with_target(self, target: Option<NavigationTarget>) -> Self {
        Self { target, ..self }
    }
}

impl From<String> for InlayHintLabelPart {
    fn from(s: String) -> Self {
        Self {
            text: s,
            target: None,
        }
    }
}

impl From<&str> for InlayHintLabelPart {
    fn from(s: &str) -> Self {
        Self {
            text: s.to_string(),
            target: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct InlayHintTextEdit {
    pub range: TextRange,
    pub new_text: String,
}

pub fn inlay_hints(
    db: &dyn Db,
    file: ProgramFile<'_>,
    range: TextRange,
    settings: &InlayHintSettings,
) -> Vec<InlayHint> {
    let ast = parsed_module(db, file.python_file(db)).load(db);
    let mut visitor = InlayHintVisitor::new(db, file, &ast, range, settings);

    visitor.visit_body(ast.suite());

    visitor.hints
}

/// Settings to control the behavior of inlay hints.
#[derive(Clone, Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Each hint kind can be enabled independently"
)]
pub struct InlayHintSettings {
    /// Whether to show variable type hints.
    ///
    /// For example, this would enable / disable hints like the ones quoted below:
    /// ```python
    /// x": Literal[1]" = 1
    /// ```
    pub variable_types: bool,

    /// Whether to show inferred types for unannotated function parameters.
    pub parameter_types: bool,

    /// Whether to show call argument names.
    ///
    /// For example, this would enable / disable hints like the ones quoted below:
    /// ```python
    /// def foo(x: int): pass
    /// foo("x="1)
    /// ```
    pub call_argument_names: bool,

    /// Whether to show inferred return types on unannotated function definitions.
    /// Requires `analysis.return-type-inference` to be activated.
    pub return_types: bool,
    // Add any new setting that enables additional inlays to `any_enabled`.
}

impl InlayHintSettings {
    pub fn any_enabled(&self) -> bool {
        self.variable_types || self.parameter_types || self.call_argument_names || self.return_types
    }
}

impl Default for InlayHintSettings {
    fn default() -> Self {
        Self {
            variable_types: true,
            parameter_types: true,
            call_argument_names: true,
            return_types: true,
        }
    }
}

#[derive(Clone, Copy)]
struct InlayHintImportContext<'a, 'db> {
    db: &'db dyn Db,
    file: ProgramFile<'db>,
    importer: &'a Importer<'db>,
}

struct InlayHintVisitor<'a, 'db> {
    db: &'db dyn Db,
    model: SemanticModel<'db>,
    importer: Importer<'db>,
    tokens: &'db Tokens,
    hints: Vec<InlayHint>,
    pending_return_hint: Option<(&'a Parameters, InlayHint)>,
    assignment: Option<&'a StmtAssign>,
    range: TextRange,
    settings: &'a InlayHintSettings,
}

impl<'a, 'db> InlayHintVisitor<'a, 'db> {
    fn new(
        db: &'db dyn Db,
        file: ProgramFile<'db>,
        ast: &'db ParsedModuleRef,
        range: TextRange,
        settings: &'a InlayHintSettings,
    ) -> Self {
        Self {
            db,
            model: SemanticModel::new(db, file),
            importer: Importer::new(db, file, ast),
            tokens: ast.tokens(db),
            hints: Vec::new(),
            pending_return_hint: None,
            assignment: None,
            range,
            settings,
        }
    }

    fn import_context(&self) -> InlayHintImportContext<'_, 'db> {
        InlayHintImportContext {
            db: self.db,
            file: self.model.program_file(),
            importer: &self.importer,
        }
    }

    fn add_type_hint(&mut self, expr: &Expr) {
        let Some(assignment) = self.assignment else {
            return;
        };
        if !self.settings.variable_types || is_ignored_variable_assignment_target(expr) {
            return;
        }
        let Some(ty) = expr.inferred_type(&self.model) else {
            return;
        };

        if let Some(inlay_hint) =
            InlayHint::variable_type(self.import_context(), expr, assignment, ty, self.tokens)
        {
            self.hints.push(inlay_hint);
        }
    }

    fn add_call_argument_name(
        &mut self,
        argument: &Expr,
        arguments: &Arguments,
        name: &str,
        navigation_target: Option<NavigationTarget>,
        mode: ArgumentHintMode,
    ) {
        if name.starts_with('_') {
            return;
        }

        let range = parenthesized_range(argument.into(), arguments.into(), self.tokens)
            .unwrap_or(argument.range());
        let mut inlay_hint = InlayHint::call_argument_name(range.start(), name, navigation_target);
        match mode {
            ArgumentHintMode::DisplayOnly => {}
            ArgumentHintMode::Insertable => inlay_hint.enable_call_argument_edit(argument),
        }

        self.hints.push(inlay_hint);
    }
}

impl<'a> SourceOrderVisitor<'a> for InlayHintVisitor<'a, '_> {
    fn leave_node(&mut self, node: AnyNodeRef<'a>) {
        if let AnyNodeRef::Parameters(parameters) = node
            && let Some((_, hint)) = self
                .pending_return_hint
                .take_if(|(expected, _)| std::ptr::eq(*expected, parameters))
        {
            self.hints.push(hint);
        }
    }

    fn enter_node(&mut self, node: AnyNodeRef<'a>) -> TraversalSignal {
        if self.range.intersect(node.range()).is_some() {
            TraversalSignal::Traverse
        } else {
            TraversalSignal::Skip
        }
    }

    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        let node = AnyNodeRef::from(stmt);

        if !self.enter_node(node).is_traverse() {
            return;
        }

        match stmt {
            Stmt::Assign(assign) => {
                if !type_hint_is_excessive_for_expr(&assign.value) {
                    self.assignment = Some(assign);
                }
                for target in &assign.targets {
                    self.visit_expr(target);
                }
                self.assignment = None;

                self.visit_expr(&assign.value);

                return;
            }
            Stmt::Expr(expr) => {
                self.visit_expr(&expr.value);
                return;
            }
            Stmt::FunctionDef(function) => {
                let position = function.parameters.end();
                if self.settings.return_types
                    && self.range.contains_inclusive(position)
                    && let Some(ty) = inlay_hint_return_type(&self.model, function)
                {
                    self.pending_return_hint = Some((
                        function.parameters.as_ref(),
                        InlayHint::return_type(self.import_context(), function, ty),
                    ));
                }
            }
            // TODO
            Stmt::For(_) => {}
            _ => {}
        }

        source_order::walk_stmt(self, stmt);
    }

    fn visit_parameter(&mut self, parameter: &'a Parameter) {
        let position = parameter.name().end();
        if self.settings.parameter_types
            && self.range.contains_inclusive(position)
            && let Some(ty) = inlay_hint_parameter_type(&self.model, parameter)
        {
            let details = ty
                .display(self.db, &self.model.program_environment())
                .to_string_parts();

            self.hints.push(InlayHint::type_annotation(
                self.import_context(),
                parameter.into(),
                position,
                &details,
                ": ",
                false,
            ));
        }

        source_order::walk_parameter(self, parameter);
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        match expr {
            Expr::Name(ExprName { ctx, .. }) | Expr::Attribute(ExprAttribute { ctx, .. })
                if ctx.is_store() =>
            {
                self.add_type_hint(expr);
                source_order::walk_expr(self, expr);
            }
            Expr::Call(call) => {
                let details =
                    if self.settings.call_argument_names && !call.arguments.args.is_empty() {
                        inlay_hint_call_argument_details(self.db, &self.model, call)
                    } else {
                        None
                    };

                self.visit_expr(&call.func);

                // `argument_names` is keyed by positional-arg index, not source-order index,
                // so track them separately to stay in sync after keyword args appear mid-call.
                let mut positional_index = 0;
                for arg_or_keyword in call.arguments.iter_source_order() {
                    if let ArgOrKeyword::Arg(argument) = arg_or_keyword {
                        if let Some(details) = &details
                            && let Some((name, parameter_label_offset)) =
                                details.argument_names.get(&positional_index)
                            && !arg_matches_name(argument, name)
                        {
                            // A keyword cannot precede a plain positional argument. `args` also
                            // includes starred arguments. Changing `f(value(), *items())` to
                            // `f(x=value(), *items())` would evaluate `items()` first and could
                            // pass `x` twice.
                            let is_last_positional =
                                positional_index + 1 == call.arguments.args.len();
                            // For `def f(ｉｆ): ...`, `name` is already normalized to the
                            // reserved word `if`. Inserting `if=` would be a syntax error.
                            // Repeating an existing keyword, as in `f(x=1, x=2)`, would be too.
                            let mode = if is_last_positional
                                && !argument.is_starred_expr()
                                && is_identifier(name)
                                && call.arguments.find_keyword(name).is_none()
                            {
                                ArgumentHintMode::Insertable
                            } else {
                                ArgumentHintMode::DisplayOnly
                            };
                            self.add_call_argument_name(
                                argument,
                                &call.arguments,
                                name,
                                parameter_label_offset.map(NavigationTarget::from),
                                mode,
                            );
                        }

                        positional_index += 1;
                    }

                    self.visit_expr(arg_or_keyword.value());
                }
            }
            _ => {
                source_order::walk_expr(self, expr);
            }
        }
    }
}

/// Whether a parameter-name hint offers an edit to pass a positional argument by keyword.
///
/// Given `def f(x, y): ...`, the `x=` hint in `f(1, 2)` is display-only. Inserting it would
/// leave the positional argument `2` after the keyword argument `x=1`, which is a syntax error.
/// Accepting the `y=` hint produces `f(1, y=2)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArgumentHintMode {
    /// Show the parameter name without offering a text edit.
    DisplayOnly,
    /// Offer a text edit that converts the positional argument to a keyword argument.
    Insertable,
}

/// Given a positional argument, check if the expression is the "same name"
/// as the function argument itself.
///
/// This allows us to filter out repetitive inlay hints like `x=x`, `x=y.x`, etc.,
/// and suppresses hints for arguments that are already explicit keyword arguments.
fn arg_matches_name(argument: &Expr, name: &str) -> bool {
    let mut expr = argument;
    loop {
        match expr {
            // `x=x(1, 2)` counts as a match, recurse for it
            Expr::Call(expr_call) => expr = &expr_call.func,
            // `x=x[0]` is a match, recurse for it
            Expr::Subscript(expr_subscript) => expr = &expr_subscript.value,
            // `x=x` is a match
            Expr::Name(expr_name) => return name_matches_parameter(expr_name.id.as_str(), name),
            // `x=y.x` is a match
            Expr::Attribute(expr_attribute) => {
                return name_matches_parameter(expr_attribute.attr.as_str(), name);
            }
            _ => return false,
        }
    }
}

/// Returns `true` when `argument_name` case-insensitively matches the parameter
/// name, or has the parameter name as a full underscore-separated prefix or
/// suffix. The parameter name is accepted in its raw spelling; leading and
/// trailing underscores are ignored before matching.
fn name_matches_parameter(argument_name: &str, parameter_name: &str) -> bool {
    let argument_name = argument_name.to_lowercase();
    let parameter_name = parameter_name.trim_matches('_').to_lowercase();

    argument_name == parameter_name
        || argument_name
            .strip_prefix(parameter_name.as_str())
            .is_some_and(|suffix| suffix.starts_with('_'))
        || argument_name
            .strip_suffix(parameter_name.as_str())
            .is_some_and(|prefix| prefix.ends_with('_'))
}

/// Given a function call, check if the expression is the "same name"
/// as the function being called.
///
/// This allows us to filter out repetitive inlay hints like `x: T = T(...)`.
/// While still allowing non-trivial ones like `x: T[U] = T()`.
fn call_matches_name(expr: &Expr, name: &str) -> bool {
    // Only care about function calls
    let Expr::Call(call) = expr else {
        return false;
    };

    match &*call.func {
        // `x: T = T()` is a match
        Expr::Name(expr_name) => expr_name.id.as_str() == name,
        // `x: T = a.T()` is a match
        Expr::Attribute(expr_attribute) => expr_attribute.attr.as_str() == name,
        _ => false,
    }
}

/// Given an expression that's the RHS of an assignment, would it be excessive to
/// emit an inlay type hint for the variable assigned to it?
///
/// This is used to suppress inlay hints for things like `x = 1`, `x, y = (1, 2)`, etc.
fn type_hint_is_excessive_for_expr(expr: &Expr) -> bool {
    match expr {
        // A tuple of all literals is excessive to typehint
        Expr::Tuple(expr_tuple) => expr_tuple.elts.iter().all(type_hint_is_excessive_for_expr),

        // Various Literal[...] types which are always excessive to hint
        Expr::BytesLiteral(_)
        | Expr::NumberLiteral(_)
        | Expr::BooleanLiteral(_)
        | Expr::StringLiteral(_) => true,
        // `None` isn't terribly verbose, but still redundant
        Expr::NoneLiteral(_) => true,
        // This one expands to `str` which isn't verbose but is redundant
        Expr::FString(_) => true,
        // This one expands to `Template` which isn't verbose but is redundant
        Expr::TString(_) => true,

        // You too `+1 and `-1`, get back here
        Expr::UnaryOp(ExprUnaryOp {
            op: UnaryOp::UAdd | UnaryOp::USub,
            operand,
            ..
        }) => matches!(**operand, Expr::NumberLiteral(_)),

        // Everything else is reasonable
        _ => false,
    }
}

fn should_skip_import(db: &dyn Db, module: ty_module_resolver::Module, ty: Type) -> bool {
    module.is_known(db, ty_module_resolver::KnownModule::Builtins) || ty.is_none(db)
}

fn is_ignored_variable_assignment_target(expr: &Expr) -> bool {
    let Expr::Name(name) = expr else {
        return false;
    };

    let name = name.id.as_str();
    let is_dunder = name.starts_with("__") && name.ends_with("__") && name.len() > 4;

    name.starts_with('_') && !is_dunder
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct DynamicallyImportedMember {
    module: String,
    name: String,
}

struct DynamicImporter<'a, 'db> {
    importer: &'a Importer<'db>,
    /// The node at which to resolve name conflicts for this hint.
    scope_node: AnyNodeRef<'a>,
    /// Deduplicate imports within this hint, preserving their order. Each hint must
    /// include its own imports because hints can be applied independently.
    dynamic_imports: FxIndexMap<DynamicallyImportedMember, ImportAction>,
}

impl<'a, 'db> DynamicImporter<'a, 'db> {
    fn new(importer: &'a Importer<'db>, scope_node: AnyNodeRef<'a>) -> Self {
        Self {
            importer,
            scope_node,
            dynamic_imports: FxIndexMap::default(),
        }
    }

    /// Checks if a given symbol is already in scope.
    /// Returns `true` if `name` refers to the same definition as `ty`.
    fn is_in_scope(
        &self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: &Type<'db>,
        name: &str,
    ) -> bool {
        self.importer
            .members_in_scope_at(self.scope_node, self.scope_node.start())
            .find_member(name)
            .is_some_and(|member| member.ty.definition(db, env) == ty.definition(db, env))
    }

    /// Attempts to import a given symbol.
    /// If the symbol in the text edit needs to be qualified, we return the qualified symbol text.
    fn import_symbol(
        &mut self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        ty: &Type<'db>,
        module_name: &str,
        symbol_name: &str,
        label_text: &str,
    ) -> Option<String> {
        let members = self
            .importer
            .members_for_import(self.scope_node, module_name, symbol_name);

        // Check if the label is like `foo.A`
        let mut is_possibly_qualified_name = label_text.contains('.');

        if let Some(member) = members.find_member(symbol_name) {
            if member.ty.definition(db, env) == ty.definition(db, env) {
                return None;
            }

            // There is another member in scope with the same name,
            // so we need to qualify this so we don't reference the
            // in scope member.
            is_possibly_qualified_name = true;
        }

        let key = DynamicallyImportedMember {
            module: module_name.to_string(),
            name: symbol_name.to_string(),
        };

        let action = self.dynamic_imports.entry(key).or_insert_with(|| {
            let request = if is_possibly_qualified_name {
                ImportRequest::import(module_name, symbol_name).force()
            } else {
                ImportRequest::import_from(module_name, symbol_name)
            };

            self.importer.import(request, &members)
        });

        qualified_symbol_text(action).map(str::to_string)
    }

    /// Builds the text edits from all collected imports.
    fn text_edits(&self) -> Vec<InlayHintTextEdit> {
        self.dynamic_imports
            .values()
            .filter_map(|import_action| {
                import_action.import().and_then(|edit| {
                    edit.content().map(|content| InlayHintTextEdit {
                        range: edit.range(),
                        new_text: content.to_string(),
                    })
                })
            })
            .collect()
    }
}

/// If the import action requires qualifying the symbol (e.g. `import foo` instead of
/// `from foo import A`), returns the qualified symbol text. Otherwise returns `None`.
fn qualified_symbol_text(import_action: &ImportAction) -> Option<&str> {
    if import_action.import().is_some() {
        return None;
    }
    Some(import_action.symbol_text())
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::NavigationTarget;
    use crate::tests::{
        IntoDiagnostic, diagnostic_touches_vendored_file, pytest_cursor_test_builder,
    };
    use insta::{assert_snapshot, internals::SettingsBindDropGuard};
    use itertools::Itertools;
    use ruff_db::{
        Db as _,
        diagnostic::{
            Annotation, Diagnostic, DiagnosticId, DisplayDiagnosticConfig, LintName, Severity,
            Span, SubDiagnostic, SubDiagnosticSeverity,
        },
        files::{File, FileRange, system_path_to_file},
        source::source_text,
    };
    use ruff_diagnostics::{Edit, Fix};
    use ruff_python_trivia::textwrap::dedent;
    use ruff_text_size::TextSize;

    use ruff_db::system::{
        DbWithTestSystem, DbWithWritableSystem, SystemPathBuf, SystemVirtualPath,
    };
    use ty_project::metadata::options::{AnalysisOptions, Options};
    use ty_project::{Db as _, ProjectMetadata, SemanticDb as _};
    use ty_python_core::semantic_index;
    use ty_python_semantic::ReturnTypeInference;

    /// For a given Python function definition and a call to that function,
    /// return the edited Python source code after inlay hints have been applied to the function call.
    ///
    /// For example, `apply_inlay_hints("def f(x): ...\n", "f(y := 1)")` returns `"f(x=(y := 1))"`.
    #[track_caller]
    fn apply_inlay_hints(definition: &str, call: &str) -> String {
        let mut source = format!("{definition}{call}");
        let mut test = inlay_hint_test(&format!("{definition}<START>{call}<END>"));
        let hints = test.collect_hints(&InlayHintSettings::default());

        let edits = hints.iter().flat_map(|hint| &hint.text_edits);
        apply_edits(&mut source, edits);

        test.assert_syntax_error_counts_do_not_increase(&source);
        source.strip_prefix(definition).unwrap().to_owned()
    }

    fn inlay_hint_test(source: &str) -> InlayHintTest {
        inlay_hint_test_with_options(source, Options::default())
    }

    fn inlay_hint_test_with_options(source: &str, options: Options) -> InlayHintTest {
        let mut project = ProjectMetadata::new("test", SystemPathBuf::from("/"));
        project.set_override_options(options);

        inlay_hint_test_with_db(ty_project::TestDb::new(project), "main.py", source)
    }

    fn return_type_hint_test(source: &str) -> InlayHintTest {
        inlay_hint_test_with_options(
            source,
            Options {
                analysis: Some(AnalysisOptions {
                    return_type_inference: Some(ReturnTypeInference::Always),
                    ..AnalysisOptions::default()
                }),
                ..Options::default()
            },
        )
    }

    #[test]
    fn parameter_hints_show_fixture_types_by_default() {
        let mut test = pytest_inlay_hint_test(
            "
            import pytest

            @pytest.fixture
            def username() -> str: ...

            class TestUser:
                def test_user(self, username): ...
            ",
        );

        assert_snapshot!(test.inlay_hints(), @"

        import pytest

        @pytest.fixture
        def username() -> str: ...

        class TestUser:
            def test_user(self, username[: str]): ...

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:36
           |
        LL |     def test_user(self, username[: str]): ...
           |                                    ^^^
        ");
    }

    #[test]
    fn parameter_hints_skip_unknown_types() {
        let mut test = inlay_hint_test("def test_user(missing) -> None: pass");

        assert_snapshot!(test.inlay_hints(), @"def test_user(missing) -> None: pass");
    }

    #[test]
    fn disabling_parameter_hints_hides_fixture_types() {
        let mut test = pytest_inlay_hint_test(
            "
            import pytest

            @pytest.fixture
            def username() -> str: ...

            class TestUser:
                def test_user(self, username): ...
            ",
        );

        assert_snapshot!(
            test.inlay_hints_with_settings(&InlayHintSettings {
                parameter_types: false,
                ..InlayHintSettings::default()
            }),
            @"

        import pytest

        @pytest.fixture
        def username() -> str: ...

        class TestUser:
            def test_user(self, username): ...
        "
        );
    }

    #[test]
    fn inferred_return_types() {
        let mut test = return_type_hint_test(
            r#"
        def unannotated(x: int):
            return str(x)

        def annotated() -> int:
            return 1
        "#,
        );
        assert_snapshot!(test.inlay_hints(), @r#"

        def unannotated(x: int)[ -> str]:
            return str([object=]x)

        def annotated() -> int:
            return 1

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:29
           |
        LL | def unannotated(x: int)[ -> str]:
           |                             ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:22
           |
        LL |     def __new__(cls, object: object = "") -> Self: ...
           |                      ^^^^^^
        info: Source
          --> main2.py:LL:17
           |
        LL |     return str([object=]x)
           |                 ^^^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        1 |
          - def unannotated(x: int):
          -     return str(x)
        2 + def unannotated(x: int) -> str:
        3 +     return str(object=x)
        4 |
          |
        "#);

        let mut test = return_type_hint_test(
            r#"
        class C:
            value: str

            def method(self):
                return self.value
        "#,
        );
        assert_snapshot!(test.inlay_hints(), @"

        class C:
            value: str

            def method(self)[ -> str | Unknown]:
                return self.value

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:26
           |
        LL |     def method(self)[ -> str | Unknown]:
           |                          ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/ty_extensions/_internal.pyi:LL:1
           |
        LL | Unknown: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:32
           |
        LL |     def method(self)[ -> str | Unknown]:
           |                                ^^^^^^^
        ");

        let mut test = return_type_hint_test(
            r#"
        class C:
            value: str

            @property
            def text(self):
                return self.value
        "#,
        );
        assert_snapshot!(test.inlay_hints(), @"

        class C:
            value: str

            @property
            def text(self)[ -> str | Unknown]:
                return self.value

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:24
           |
        LL |     def text(self)[ -> str | Unknown]:
           |                        ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/ty_extensions/_internal.pyi:LL:1
           |
        LL | Unknown: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:30
           |
        LL |     def text(self)[ -> str | Unknown]:
           |                              ^^^^^^^
        ");

        let mut test = return_type_hint_test(
            r#"
        def stringify(function):
            def wrapper():
                return str(function())

            return wrapper

        @stringify
        def number():
            return 42
        "#,
        );
        assert_snapshot!(test.inlay_hints(), @r#"

        def stringify(function)[ -> () -> str]:
            def wrapper()[ -> str]:
                return str([object=]function())

            return wrapper

        @stringify
        def number()[ -> Literal[42]]:
            return 42

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:35
           |
        LL | def stringify(function)[ -> () -> str]:
           |                                   ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:23
           |
        LL |     def wrapper()[ -> str]:
           |                       ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:22
           |
        LL |     def __new__(cls, object: object = "") -> Self: ...
           |                      ^^^^^^
        info: Source
          --> main2.py:LL:21
           |
        LL |         return str([object=]function())
           |                     ^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:18
           |
        LL | def number()[ -> Literal[42]]:
           |                  ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:26
           |
        LL | def number()[ -> Literal[42]]:
           |                          ^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
           |
        1  + from typing import Literal
        2  |
        3  | def stringify(function):
           -     def wrapper():
           -         return str(function())
        4  +     def wrapper() -> str:
        5  +         return str(object=function())
        6  |
        7  |     return wrapper
        8  |
        9  | @stringify
           - def number():
        10 + def number() -> Literal[42]:
        11 |     return 42
           |
        "#);

        // We do not infer return types for overloaded functions.
        let mut test = return_type_hint_test(
            r#"
        from typing import overload


        @overload
        def overloaded(x: int) -> int: ...
        @overload
        def overloaded(x: str) -> str: ...
        def overloaded(x):
            return "a" if isinstance(x, str) else 0
        "#,
        );
        assert_snapshot!(test.inlay_hints(), @r#"

        from typing import overload


        @overload
        def overloaded(x: int) -> int: ...
        @overload
        def overloaded(x: str) -> str: ...
        def overloaded(x):
            return "a" if isinstance(x, str) else 0
        "#);

        let mut test = return_type_hint_test(
            r#"
        async def asynchronous(x: int):
            return f"{x}"
        "#,
        );
        assert_snapshot!(test.inlay_hints(), @r#"

        async def asynchronous(x: int)[ -> str]:
            return f"{x}"

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:36
           |
        LL | async def asynchronous(x: int)[ -> str]:
           |                                    ^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        1 |
          - async def asynchronous(x: int):
        2 + async def asynchronous(x: int) -> str:
        3 |     return f"{x}"
          |
        "#);

        let mut test = return_type_hint_test(
            r#"
        def generator():
            yield 1
            return "done"
        "#,
        );
        test.db.set_python_version(PythonVersion::PY313);
        assert_snapshot!(test.inlay_hints(), @r#"

        def generator()[ -> GeneratorType[Literal[1], Any, Literal["done"]]]:
            yield 1
            return "done"

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/types.pyi:LL:7
           |
        LL | class GeneratorType(Generator[_YieldT_co, _SendT_contra, _ReturnT_co]):
           |       ^^^^^^^^^^^^^
        info: Source
          --> main2.py:LL:21
           |
        LL | def generator()[ -> GeneratorType[Literal[1], Any, Literal["done"]]]:
           |                     ^^^^^^^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:35
           |
        LL | def generator()[ -> GeneratorType[Literal[1], Any, Literal["done"]]]:
           |                                   ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:43
           |
        LL | def generator()[ -> GeneratorType[Literal[1], Any, Literal["done"]]]:
           |                                           ^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:7
           |
        LL | class Any:
           |       ^^^
        info: Source
          --> main2.py:LL:47
           |
        LL | def generator()[ -> GeneratorType[Literal[1], Any, Literal["done"]]]:
           |                                               ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:52
           |
        LL | def generator()[ -> GeneratorType[Literal[1], Any, Literal["done"]]]:
           |                                                    ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:60
           |
        LL | def generator()[ -> GeneratorType[Literal[1], Any, Literal["done"]]]:
           |                                                            ^^^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        1 + from types import GeneratorType
        2 + from typing import Literal
        3 + from typing import Any
        4 |
          - def generator():
        5 + def generator() -> GeneratorType[Literal[1], Any, Literal["done"]]:
        6 |     yield 1
          |
        "#);

        let mut test = return_type_hint_test(
            r#"
        async def async_generator():
            yield 1
        "#,
        );
        assert_snapshot!(test.inlay_hints(), @"

        async def async_generator()[ -> AsyncGeneratorType[Literal[1], Any]]:
            yield 1

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/types.pyi:LL:7
           |
        LL | class AsyncGeneratorType(AsyncGenerator[_YieldT_co, _SendT_contra]):
           |       ^^^^^^^^^^^^^^^^^^
        info: Source
          --> main2.py:LL:33
           |
        LL | async def async_generator()[ -> AsyncGeneratorType[Literal[1], Any]]:
           |                                 ^^^^^^^^^^^^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:52
           |
        LL | async def async_generator()[ -> AsyncGeneratorType[Literal[1], Any]]:
           |                                                    ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:60
           |
        LL | async def async_generator()[ -> AsyncGeneratorType[Literal[1], Any]]:
           |                                                            ^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:7
           |
        LL | class Any:
           |       ^^^
        info: Source
          --> main2.py:LL:64
           |
        LL | async def async_generator()[ -> AsyncGeneratorType[Literal[1], Any]]:
           |                                                                ^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        1 + from types import AsyncGeneratorType
        2 + from typing import Literal
        3 + from typing import Any
        4 |
          - async def async_generator():
        5 + async def async_generator() -> AsyncGeneratorType[Literal[1], Any]:
        6 |     yield 1
          |
        ");
    }

    #[test]
    fn return_type_hint_imports() {
        let mut test = return_type_hint_test(
            r#"
        from module import make

        def create():
            return make()
        "#,
        );
        test.with_extra_file(
            "module.py",
            &dedent(
                r#"
        class Item: ...

        def make() -> Item: ...
        "#,
            ),
        );
        assert_snapshot!(test.inlay_hints(), @"

        from module import make

        def create()[ -> Item]:
            return make()

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> module.py:2:7
          |
        2 | class Item: ...
          |       ^^^^
        info: Source
         --> main2.py:4:18
          |
        4 | def create()[ -> Item]:
          |                  ^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        1 |
          - from module import make
        2 + from module import make, Item
        3 |
          - def create():
        4 + def create() -> Item:
        5 |     return make()
          |
        ");
    }

    struct InlayHintTest {
        db: ty_project::TestDb,
        file: File,
        range: TextRange,
        _insta_settings_guard: SettingsBindDropGuard,
    }

    impl InlayHintTest {
        /// Returns the inlay hints for the given test case.
        ///
        /// All inlay hints are generated using the applicable settings. Use
        /// [`inlay_hints_with_settings`] to generate hints with custom settings.
        ///
        /// [`inlay_hints_with_settings`]: Self::inlay_hints_with_settings
        fn inlay_hints(&mut self) -> String {
            self.inlay_hints_with_settings(&InlayHintSettings::default())
        }

        fn with_extra_file(&mut self, file_name: &str, content: &str) {
            self.db.write_file(file_name, content).unwrap();
        }

        fn collect_hints(&self, settings: &InlayHintSettings) -> Vec<InlayHint> {
            inlay_hints(
                &self.db,
                ProgramFile::new(
                    &self.db,
                    self.file,
                    self.db.program_environment().program(&self.db),
                ),
                self.range,
                settings,
            )
        }

        /// Assert that `source`, with the hint edits applied, has no more parse errors and no
        /// more semantic syntax errors than the original file. Existing errors in incomplete
        /// code may remain.
        #[track_caller]
        fn assert_syntax_error_counts_do_not_increase(&mut self, source: &str) {
            #[track_caller]
            fn assert_error_count_did_not_increase<T: fmt::Display>(
                kind: &str,
                original: &[T],
                edited: &[T],
                source: &str,
            ) {
                assert!(
                    edited.len() <= original.len(),
                    "Inlay hint edits increased the number of {kind} from {} to {}.
{}
Source with applied edits:
{source}",
                    original.len(),
                    edited.len(),
                    edited.iter().join("\n"),
                );
            }

            let db = &mut self.db;
            let path = SystemVirtualPath::new("assert-syntax://edited.py");
            db.write_virtual_file(path, source);
            let virtual_file = db.files().virtual_file(db, path);

            let original = db.program_file(self.file);
            let edited = db.program_file(virtual_file.file());
            let parsed = |file: ProgramFile<'_>| parsed_module(db, file.python_file(db)).load(db);
            assert_error_count_did_not_increase(
                "parse errors",
                parsed(original).errors(),
                parsed(edited).errors(),
                source,
            );
            assert_error_count_did_not_increase(
                "semantic syntax errors",
                semantic_index(db, original).semantic_syntax_errors(),
                semantic_index(db, edited).semantic_syntax_errors(),
                source,
            );

            virtual_file.close(db);
            db.memory_file_system().remove_virtual_file(path).unwrap();
        }

        /// Returns the inlay hints for the given test case with custom settings.
        fn inlay_hints_with_settings(&mut self, settings: &InlayHintSettings) -> String {
            let hints = self.collect_hints(settings);

            let mut inlay_hint_buf = source_text(&self.db, self.file).as_str().to_string();
            let mut text_edit_buf = inlay_hint_buf.clone();

            let mut tbd_diagnostics = Vec::new();

            let mut offset = 0;

            let mut all_edits = Vec::new();

            for hint in hints {
                let end_position = hint.position.to_usize() + offset;
                let mut hint_str = "[".to_string();

                for part in hint.label.parts() {
                    if let Some(target) = part.target().cloned() {
                        let part_position = u32::try_from(end_position + hint_str.len()).unwrap();
                        let part_len = u32::try_from(part.text().len()).unwrap();
                        let label_range =
                            TextRange::at(TextSize::new(part_position), TextSize::new(part_len));
                        tbd_diagnostics.push((label_range, target));
                    }
                    hint_str.push_str(part.text());
                }

                all_edits.extend(hint.text_edits);

                hint_str.push(']');
                offset += hint_str.len();

                inlay_hint_buf.insert_str(end_position, &hint_str);
            }

            // Hints can be applied independently, but these snapshots combine all edits.
            // Deduplicate imports shared by multiple hints before applying them together.
            let all_edits: Vec<_> = all_edits
                .into_iter()
                .unique_by(|edit| (edit.range, edit.new_text.clone()))
                .collect();
            apply_edits(&mut text_edit_buf, &all_edits);

            if !all_edits.is_empty() {
                self.assert_syntax_error_counts_do_not_increase(&text_edit_buf);
            }
            self.db.write_file("main2.py", &inlay_hint_buf).unwrap();
            let inlayed_file =
                system_path_to_file(&self.db, "main2.py").expect("newly written file to existing");

            let location_diagnostics = tbd_diagnostics.into_iter().map(|(label_range, target)| {
                InlayHintLocationDiagnostic::new(FileRange::new(inlayed_file, label_range), &target)
            });

            let mut rendered_diagnostics = location_diagnostics
                .map(|diagnostic| self.render_diagnostic(diagnostic))
                .join("");

            if !rendered_diagnostics.is_empty() {
                rendered_diagnostics = format!(
                    "{}{}",
                    crate::MarkupKind::PlainText.horizontal_line(),
                    rendered_diagnostics
                        .strip_suffix("\n")
                        .unwrap_or(&rendered_diagnostics)
                );
            }

            let fixes = if let Some((first_edit, rest)) = all_edits.split_first() {
                let edit_diagnostic = InlayHintEditDiagnostic::new(self.file, first_edit, rest);
                let text_edit_buf = self.render_diagnostic(edit_diagnostic);

                format!(
                    "{}{}",
                    crate::MarkupKind::PlainText.horizontal_line(),
                    text_edit_buf
                )
            } else {
                String::new()
            };

            format!("{inlay_hint_buf}{rendered_diagnostics}{fixes}")
        }

        fn render_diagnostic<D>(&self, diagnostic: D) -> String
        where
            D: IntoDiagnostic,
        {
            use std::fmt::Write;

            let mut buf = String::new();

            let config = DisplayDiagnosticConfig::new("ty").color(false);

            let diag = diagnostic.into_diagnostic();
            let config =
                config.anonymized_line_numbers(diagnostic_touches_vendored_file(&self.db, &diag));
            write!(buf, "{}", diag.display(&self.db, &config)).unwrap();

            buf
        }
    }

    /// Apply edits from right to left so each replacement leaves the remaining offsets unchanged.
    fn apply_edits<'a>(
        source: &mut String,
        edits: impl IntoIterator<Item = &'a InlayHintTextEdit>,
    ) {
        for edit in edits
            .into_iter()
            .sorted_by_key(|edit| edit.range.start())
            .rev()
        {
            source.replace_range(edit.range.to_std_range(), &edit.new_text);
        }
    }

    #[test]
    fn test_assign_statement() {
        // The type hint and its edit follow the whole assignment target, including its parentheses.
        let mut test = inlay_hint_test(
            "
            def i(x: int, /) -> int:
                return x

            x = 1
            y = x
            ((z)) = i(1)
            w = z
            aa = b'foo'
            bb = aa
            ",
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        def i(x: int, /) -> int:
            return x

        x = 1
        y[: Literal[1]] = x
        ((z))[: int] = i(1)
        w[: int] = z
        aa = b'foo'
        bb[: Literal[b"foo"]] = aa

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | y[: Literal[1]] = x
           |     ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:13
           |
        LL | y[: Literal[1]] = x
           |             ^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:9
           |
        LL | ((z))[: int] = i(1)
           |         ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | w[: int] = z
           |     ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:6
           |
        LL | bb[: Literal[b"foo"]] = aa
           |      ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class bytes(Sequence[int]):
           |       ^^^^^
        info: Source
          --> main2.py:LL:14
           |
        LL | bb[: Literal[b"foo"]] = aa
           |              ^^^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
           |
        1  + from typing import Literal
        2  |
        --------------------------------------------------------------------------------
        6  | x = 1
           - y = x
           - ((z)) = i(1)
           - w = z
        7  + y: Literal[1] = x
        8  + ((z)): int = i(1)
        9  + w: int = z
        10 | aa = b'foo'
           - bb = aa
        11 + bb: Literal[b"foo"] = aa
           |
        "#);
    }

    #[test]
    fn test_unpacked_tuple_assignment() {
        let mut test = inlay_hint_test(
            "
            def i(x: int, /) -> int:
                return x
            def s(x: str, /) -> str:
                return x

            x1, y1 = (1, 'abc')
            x2, y2 = (x1, y1)
            x3, y3 = (i(1), s('abc'))
            x4, y4 = (x3, y3)
            ",
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        def i(x: int, /) -> int:
            return x
        def s(x: str, /) -> str:
            return x

        x1, y1 = (1, 'abc')
        x2[: Literal[1]], y2[: Literal["abc"]] = (x1, y1)
        x3[: int], y3[: str] = (i(1), s('abc'))
        x4[: int], y4[: str] = (x3, y3)

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:6
           |
        LL | x2[: Literal[1]], y2[: Literal["abc"]] = (x1, y1)
           |      ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:14
           |
        LL | x2[: Literal[1]], y2[: Literal["abc"]] = (x1, y1)
           |              ^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:24
           |
        LL | x2[: Literal[1]], y2[: Literal["abc"]] = (x1, y1)
           |                        ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:32
           |
        LL | x2[: Literal[1]], y2[: Literal["abc"]] = (x1, y1)
           |                                ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:6
           |
        LL | x3[: int], y3[: str] = (i(1), s('abc'))
           |      ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:17
           |
        LL | x3[: int], y3[: str] = (i(1), s('abc'))
           |                 ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:6
           |
        LL | x4[: int], y4[: str] = (x3, y3)
           |      ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:17
           |
        LL | x4[: int], y4[: str] = (x3, y3)
           |                 ^^^
        "#);
    }

    #[test]
    fn test_starred_unpacked_tuple_assignment() {
        let mut test = inlay_hint_test(
            "
            def foo(x: tuple[int, ...]):
                (a, *b) = x
            ",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(x: tuple[int, ...]):
            (a[: int], *b[: list[int]]) = x

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:10
           |
        LL |     (a[: int], *b[: list[int]]) = x
           |          ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:21
           |
        LL |     (a[: int], *b[: list[int]]) = x
           |                     ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:26
           |
        LL |     (a[: int], *b[: list[int]]) = x
           |                          ^^^
        ");
    }

    #[test]
    fn test_leading_underscore_variable_assignment_has_no_type_inlay_hint() {
        let mut test = inlay_hint_test(
            "
            def i(x: int, /) -> int:
                return x

            _ = i(1)
            _ignored = i(1)
            __ignored = i(1)
            ",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def i(x: int, /) -> int:
            return x

        _ = i(1)
        _ignored = i(1)
        __ignored = i(1)
        ");
    }

    #[test]
    fn test_leading_underscore_variable_in_tuple_assignment_has_no_type_inlay_hint() {
        let mut test = inlay_hint_test(
            "
            def i(x: int, /) -> int:
                return x
            def s(x: str, /) -> str:
                return x

            x, _ignored = (i(1), s('abc'))
            __ignored, y = (i(1), s('abc'))
            ",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def i(x: int, /) -> int:
            return x
        def s(x: str, /) -> str:
            return x

        x[: int], _ignored = (i(1), s('abc'))
        __ignored, y[: str] = (i(1), s('abc'))

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | x[: int], _ignored = (i(1), s('abc'))
           |     ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:16
           |
        LL | __ignored, y[: str] = (i(1), s('abc'))
           |                ^^^
        ");
    }

    #[test]
    fn test_dunder_variable_assignment_has_type_inlay_hint() {
        let mut test = inlay_hint_test(
            "
            def i(x: int, /) -> int:
                return x

            __special__ = i(1)
            ",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def i(x: int, /) -> int:
            return x

        __special__[: int] = i(1)

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:15
           |
        LL | __special__[: int] = i(1)
           |               ^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        4 |
          - __special__ = i(1)
        5 + __special__: int = i(1)
          |
        ");
    }

    #[test]
    fn test_multiple_assignment() {
        let mut test = inlay_hint_test(
            "
            def i(x: int, /) -> int:
                return x
            def s(x: str, /) -> str:
                return x

            x1, y1 = 1, 'abc'
            x2, y2 = x1, y1
            x3, y3 = i(1), s('abc')
            x4, y4 = x3, y3
            ",
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        def i(x: int, /) -> int:
            return x
        def s(x: str, /) -> str:
            return x

        x1, y1 = 1, 'abc'
        x2[: Literal[1]], y2[: Literal["abc"]] = x1, y1
        x3[: int], y3[: str] = i(1), s('abc')
        x4[: int], y4[: str] = x3, y3

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:6
           |
        LL | x2[: Literal[1]], y2[: Literal["abc"]] = x1, y1
           |      ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:14
           |
        LL | x2[: Literal[1]], y2[: Literal["abc"]] = x1, y1
           |              ^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:24
           |
        LL | x2[: Literal[1]], y2[: Literal["abc"]] = x1, y1
           |                        ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:32
           |
        LL | x2[: Literal[1]], y2[: Literal["abc"]] = x1, y1
           |                                ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:6
           |
        LL | x3[: int], y3[: str] = i(1), s('abc')
           |      ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:17
           |
        LL | x3[: int], y3[: str] = i(1), s('abc')
           |                 ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:6
           |
        LL | x4[: int], y4[: str] = x3, y3
           |      ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:17
           |
        LL | x4[: int], y4[: str] = x3, y3
           |                 ^^^
        "#);
    }

    #[test]
    fn test_tuple_assignment() {
        let mut test = inlay_hint_test(
            "
            def i(x: int, /) -> int:
                return x
            def s(x: str, /) -> str:
                return x

            x = (1, 'abc')
            y = x
            z = (i(1), s('abc'))
            w = z
            ",
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        def i(x: int, /) -> int:
            return x
        def s(x: str, /) -> str:
            return x

        x = (1, 'abc')
        y[: tuple[Literal[1], Literal["abc"]]] = x
        z[: tuple[int, str]] = (i(1), s('abc'))
        w[: tuple[int, str]] = z

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class tuple(Sequence[_T_co]):
           |       ^^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | y[: tuple[Literal[1], Literal["abc"]]] = x
           |     ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:11
           |
        LL | y[: tuple[Literal[1], Literal["abc"]]] = x
           |           ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:19
           |
        LL | y[: tuple[Literal[1], Literal["abc"]]] = x
           |                   ^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:23
           |
        LL | y[: tuple[Literal[1], Literal["abc"]]] = x
           |                       ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:31
           |
        LL | y[: tuple[Literal[1], Literal["abc"]]] = x
           |                               ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class tuple(Sequence[_T_co]):
           |       ^^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | z[: tuple[int, str]] = (i(1), s('abc'))
           |     ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:11
           |
        LL | z[: tuple[int, str]] = (i(1), s('abc'))
           |           ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:16
           |
        LL | z[: tuple[int, str]] = (i(1), s('abc'))
           |                ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class tuple(Sequence[_T_co]):
           |       ^^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | w[: tuple[int, str]] = z
           |     ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:11
           |
        LL | w[: tuple[int, str]] = z
           |           ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:16
           |
        LL | w[: tuple[int, str]] = z
           |                ^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
           |
        1  + from typing import Literal
        2  |
        --------------------------------------------------------------------------------
        8  | x = (1, 'abc')
           - y = x
           - z = (i(1), s('abc'))
           - w = z
        9  + y: tuple[Literal[1], Literal["abc"]] = x
        10 + z: tuple[int, str] = (i(1), s('abc'))
        11 + w: tuple[int, str] = z
           |
        "#);
    }

    #[test]
    fn test_nested_tuple_assignment() {
        let mut test = inlay_hint_test(
            "
            def i(x: int, /) -> int:
                return x
            def s(x: str, /) -> str:
                return x

            x1, (y1, z1) = (1, ('abc', 2))
            x2, (y2, z2) = (x1, (y1, z1))
            x3, (y3, z3) = (i(1), (s('abc'), i(2)))
            x4, (y4, z4) = (x3, (y3, z3))",
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        def i(x: int, /) -> int:
            return x
        def s(x: str, /) -> str:
            return x

        x1, (y1, z1) = (1, ('abc', 2))
        x2[: Literal[1]], (y2[: Literal["abc"]], z2[: Literal[2]]) = (x1, (y1, z1))
        x3[: int], (y3[: str], z3[: int]) = (i(1), (s('abc'), i(2)))
        x4[: int], (y4[: str], z4[: int]) = (x3, (y3, z3))
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:6
           |
        LL | x2[: Literal[1]], (y2[: Literal["abc"]], z2[: Literal[2]]) = (x1, (y1, z1))
           |      ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:14
           |
        LL | x2[: Literal[1]], (y2[: Literal["abc"]], z2[: Literal[2]]) = (x1, (y1, z1))
           |              ^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:25
           |
        LL | x2[: Literal[1]], (y2[: Literal["abc"]], z2[: Literal[2]]) = (x1, (y1, z1))
           |                         ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:33
           |
        LL | x2[: Literal[1]], (y2[: Literal["abc"]], z2[: Literal[2]]) = (x1, (y1, z1))
           |                                 ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:47
           |
        LL | x2[: Literal[1]], (y2[: Literal["abc"]], z2[: Literal[2]]) = (x1, (y1, z1))
           |                                               ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:55
           |
        LL | x2[: Literal[1]], (y2[: Literal["abc"]], z2[: Literal[2]]) = (x1, (y1, z1))
           |                                                       ^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:6
           |
        LL | x3[: int], (y3[: str], z3[: int]) = (i(1), (s('abc'), i(2)))
           |      ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:18
           |
        LL | x3[: int], (y3[: str], z3[: int]) = (i(1), (s('abc'), i(2)))
           |                  ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:29
           |
        LL | x3[: int], (y3[: str], z3[: int]) = (i(1), (s('abc'), i(2)))
           |                             ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:6
           |
        LL | x4[: int], (y4[: str], z4[: int]) = (x3, (y3, z3))
           |      ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:18
           |
        LL | x4[: int], (y4[: str], z4[: int]) = (x3, (y3, z3))
           |                  ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:29
           |
        LL | x4[: int], (y4[: str], z4[: int]) = (x3, (y3, z3))
           |                             ^^^
        "#);
    }

    #[test]
    fn test_assign_statement_with_type_annotation() {
        let mut test = inlay_hint_test(
            "
            def i(x: int, /) -> int:
                return x

            x: int = 1
            y = x
            z: int = i(1)
            w = z",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def i(x: int, /) -> int:
            return x

        x: int = 1
        y[: Literal[1]] = x
        z: int = i(1)
        w[: int] = z
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | y[: Literal[1]] = x
           |     ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:13
           |
        LL | y[: Literal[1]] = x
           |             ^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | w[: int] = z
           |     ^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        1 + from typing import Literal
        2 |
        --------------------------------------------------------------------------------
        6 | x: int = 1
          - y = x
        7 + y: Literal[1] = x
        8 | z: int = i(1)
          - w = z
        9 + w: int = z
          |
        ");
    }

    #[test]
    fn test_assign_statement_out_of_range() {
        let mut test = inlay_hint_test(
            "
            def i(x: int, /) -> int:
                return x
            <START>x = i(1)<END>
            z = x",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def i(x: int, /) -> int:
            return x
        x[: int] = i(1)
        z = x
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | x[: int] = i(1)
           |     ^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        3 |     return x
          - x = i(1)
        4 + x: int = i(1)
        5 | z = x
          |
        ");
    }

    #[test]
    fn test_assign_attribute_of_instance() {
        let mut test = inlay_hint_test(
            "
            class A:
                def __init__(self, y):
                    self.x = int(1)
                    self.y = y

            a = A(2)
            a.y = int(3)
            ",
        );

        assert_snapshot!(test.inlay_hints(), @"

        class A:
            def __init__(self, y):
                self.x = int(1)
                self.y[: Unknown] = y

        a = A([y=]2)
        a.y = int(3)

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/ty_extensions/_internal.pyi:LL:1
           |
        LL | Unknown: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:18
           |
        LL |         self.y[: Unknown] = y
           |                  ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:24
          |
        3 |     def __init__(self, y):
          |                        ^
        info: Source
         --> main2.py:7:8
          |
        7 | a = A([y=]2)
          |        ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        6 |
          - a = A(2)
        7 + a = A(y=2)
        8 | a.y = int(3)
          |
        ");
    }

    #[test]
    fn attribute_hint_edits_require_a_method_receiver() {
        let test = inlay_hint_test(
            "
            class C:
                def method(this, other: C, s: str) -> None:
                    this.a = len(s)
                    other.a = len(s)
                    def inner() -> None:
                        this.b = len(s)

                @staticmethod
                def static(self: C, s: str) -> None:
                    self.a = len(s)
            ",
        );
        let hints = test.collect_hints(&InlayHintSettings {
            variable_types: true,
            parameter_types: false,
            call_argument_names: false,
            return_types: false,
        });
        let [receiver, other, captured, static_param] = hints.as_slice() else {
            panic!("Expected four attribute hints, got {hints:?}");
        };
        for hint in &hints {
            assert_eq!(hint.display().to_string(), ": int");
        }
        assert!(!receiver.text_edits.is_empty());
        assert!(other.text_edits.is_empty());
        assert!(!captured.text_edits.is_empty());
        assert!(static_param.text_edits.is_empty());
    }

    #[test]
    fn test_match_name_binding() {
        let mut test = inlay_hint_test(
            r#"
            def my_func(command: str):
                match command.split():
                    case ["get", ab]:
                        x = ab
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        def my_func(command: str):
            match command.split():
                case ["get", ab]:
                    x[: str] = ab

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:17
           |
        LL |             x[: str] = ab
           |                 ^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        4 |         case ["get", ab]:
          -             x = ab
        5 +             x: str = ab
          |
        "#);
    }

    #[test]
    fn test_match_rest_binding() {
        let mut test = inlay_hint_test(
            r#"
            def my_func(command: str):
                match command.split():
                    case ["get", *ab]:
                        x = ab
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        def my_func(command: str):
            match command.split():
                case ["get", *ab]:
                    x[: list[str]] = ab

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:17
           |
        LL |             x[: list[str]] = ab
           |                 ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:22
           |
        LL |             x[: list[str]] = ab
           |                      ^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        4 |         case ["get", *ab]:
          -             x = ab
        5 +             x: list[str] = ab
          |
        "#);
    }

    #[test]
    fn test_match_as_binding() {
        let mut test = inlay_hint_test(
            r#"
            def my_func(command: str):
                match command.split():
                    case ["get", ("a" | "b") as ab]:
                        x = ab
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        def my_func(command: str):
            match command.split():
                case ["get", ("a" | "b") as ab]:
                    x[: Literal["a", "b"]] = ab

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:17
           |
        LL |             x[: Literal["a", "b"]] = ab
           |                 ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:25
           |
        LL |             x[: Literal["a", "b"]] = ab
           |                         ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:30
           |
        LL |             x[: Literal["a", "b"]] = ab
           |                              ^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        1 + from typing import Literal
        2 |
        3 | def my_func(command: str):
        4 |     match command.split():
        5 |         case ["get", ("a" | "b") as ab]:
          -             x = ab
        6 +             x: Literal["a", "b"] = ab
          |
        "#);
    }

    #[test]
    fn test_match_keyword_binding() {
        let mut test = inlay_hint_test(
            r#"
            class Click:
                __match_args__ = ("position", "button")
                def __init__(self, pos, btn):
                    self.position: int = pos
                    self.button: str = btn

            def my_func(event: Click):
                match event:
                    case Click(x, button=ab):
                        x = ab
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        class Click:
            __match_args__ = ("position", "button")
            def __init__(self, pos, btn):
                self.position: int = pos
                self.button: str = btn

        def my_func(event: Click):
            match event:
                case Click(x, button=ab):
                    x[: str] = ab

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:17
           |
        LL |             x[: str] = ab
           |                 ^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
           |
        10 |         case Click(x, button=ab):
           -             x = ab
        11 +             x: str = ab
           |
        "#);
    }

    #[test]
    fn test_typevar_name_binding() {
        let mut test = inlay_hint_test(
            r#"
            type Alias1[AB: int = bool] = tuple[AB, list[AB]]
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @"

        type Alias1[AB: int = bool] = tuple[AB, list[AB]]
        ");
    }

    #[test]
    fn test_typevar_spec_binding() {
        let mut test = inlay_hint_test(
            r#"
            from typing import Callable
            type Alias2[**AB = [int, str]] = Callable[AB, tuple[AB]]
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @"

        from typing import Callable
        type Alias2[**AB = [int, str]] = Callable[AB, tuple[AB]]
        ");
    }

    #[test]
    fn test_typevar_tuple_binding() {
        let mut test = inlay_hint_test(
            r#"
            type Alias3[*AB = ()] = tuple[tuple[*AB], tuple[*AB]]
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @"

        type Alias3[*AB = ()] = tuple[tuple[*AB], tuple[*AB]]
        ");
    }

    #[test]
    fn test_many_literals() {
        let mut test = inlay_hint_test(
            r#"
            a = 1
            b = 1.0
            c = True
            d = None
            e = "hello"
            f = 'there'
            g = f"{e} {f}"
            h = t"wow %d"
            i = b'\x00'
            j = +1
            k = -1.0
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        a = 1
        b = 1.0
        c = True
        d = None
        e = "hello"
        f = 'there'
        g = f"{e} {f}"
        h = t"wow %d"
        i = b'/x00'
        j = +1
        k = -1.0
        "#);
    }

    #[test]
    fn test_many_literals_tuple() {
        let mut test = inlay_hint_test(
            r#"
            a = (1, 2)
            b = (1.0, 2.0)
            c = (True, False)
            d = (None, None)
            e = ("hel", "lo")
            f = ('the', 're')
            g = (f"{ft}", f"{ft}")
            h = (t"wow %d", t"wow %d")
            i = (b'\x01', b'\x02')
            j = (+1, +2.0)
            k = (-1, -2.0)
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        a = (1, 2)
        b = (1.0, 2.0)
        c = (True, False)
        d = (None, None)
        e = ("hel", "lo")
        f = ('the', 're')
        g = (f"{ft}", f"{ft}")
        h = (t"wow %d", t"wow %d")
        i = (b'/x01', b'/x02')
        j = (+1, +2.0)
        k = (-1, -2.0)
        "#);
    }

    #[test]
    fn test_many_literals_unpacked_tuple() {
        let mut test = inlay_hint_test(
            r#"
            a1, a2 = (1, 2)
            b1, b2 = (1.0, 2.0)
            c1, c2 = (True, False)
            d1, d2 = (None, None)
            e1, e2 = ("hel", "lo")
            f1, f2 = ('the', 're')
            g1, g2 = (f"{ft}", f"{ft}")
            h1, h2 = (t"wow %d", t"wow %d")
            i1, i2 = (b'\x01', b'\x02')
            j1, j2 = (+1, +2.0)
            k1, k2 = (-1, -2.0)
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        a1, a2 = (1, 2)
        b1, b2 = (1.0, 2.0)
        c1, c2 = (True, False)
        d1, d2 = (None, None)
        e1, e2 = ("hel", "lo")
        f1, f2 = ('the', 're')
        g1, g2 = (f"{ft}", f"{ft}")
        h1, h2 = (t"wow %d", t"wow %d")
        i1, i2 = (b'/x01', b'/x02')
        j1, j2 = (+1, +2.0)
        k1, k2 = (-1, -2.0)
        "#);
    }

    #[test]
    fn test_many_literals_multiple() {
        let mut test = inlay_hint_test(
            r#"
            a1, a2 = 1, 2
            b1, b2 = 1.0, 2.0
            c1, c2 = True, False
            d1, d2 = None, None
            e1, e2 = "hel", "lo"
            f1, f2 = 'the', 're'
            g1, g2 = f"{ft}", f"{ft}"
            h1, h2 = t"wow %d", t"wow %d"
            i1, i2 = b'\x01', b'\x02'
            j1, j2 = +1, +2.0
            k1, k2 = -1, -2.0
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        a1, a2 = 1, 2
        b1, b2 = 1.0, 2.0
        c1, c2 = True, False
        d1, d2 = None, None
        e1, e2 = "hel", "lo"
        f1, f2 = 'the', 're'
        g1, g2 = f"{ft}", f"{ft}"
        h1, h2 = t"wow %d", t"wow %d"
        i1, i2 = b'/x01', b'/x02'
        j1, j2 = +1, +2.0
        k1, k2 = -1, -2.0
        "#);
    }

    #[test]
    fn test_many_literals_list() {
        let mut test = inlay_hint_test(
            r#"
            a = [1, 2]
            b = [1.0, 2.0]
            c = [True, False]
            d = [None, None]
            e = ["hel", "lo"]
            f = ['the', 're']
            g = [f"{ft}", f"{ft}"]
            h = [t"wow %d", t"wow %d"]
            i = [b'\x01', b'\x02']
            j = [+1, +2.0]
            k = [-1, -2.0]
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        a[: list[int]] = [1, 2]
        b[: list[float]] = [1.0, 2.0]
        c[: list[bool]] = [True, False]
        d[: list[None | Unknown]] = [None, None]
        e[: list[str]] = ["hel", "lo"]
        f[: list[str]] = ['the', 're']
        g[: list[str]] = [f"{ft}", f"{ft}"]
        h[: list[Template]] = [t"wow %d", t"wow %d"]
        i[: list[bytes]] = [b'/x01', b'/x02']
        j[: list[float]] = [+1, +2.0]
        k[: list[float]] = [-1, -2.0]

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | a[: list[int]] = [1, 2]
           |     ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:10
           |
        LL | a[: list[int]] = [1, 2]
           |          ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | b[: list[float]] = [1.0, 2.0]
           |     ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class float:
           |       ^^^^^
        info: Source
          --> main2.py:LL:10
           |
        LL | b[: list[float]] = [1.0, 2.0]
           |          ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | c[: list[bool]] = [True, False]
           |     ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class bool(int):
           |       ^^^^
        info: Source
          --> main2.py:LL:10
           |
        LL | c[: list[bool]] = [True, False]
           |          ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | d[: list[None | Unknown]] = [None, None]
           |     ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/types.pyi:LL:7
           |
        LL | class NoneType:
           |       ^^^^^^^^
        info: Source
          --> main2.py:LL:10
           |
        LL | d[: list[None | Unknown]] = [None, None]
           |          ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/ty_extensions/_internal.pyi:LL:1
           |
        LL | Unknown: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:17
           |
        LL | d[: list[None | Unknown]] = [None, None]
           |                 ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | e[: list[str]] = ["hel", "lo"]
           |     ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:10
           |
        LL | e[: list[str]] = ["hel", "lo"]
           |          ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | f[: list[str]] = ['the', 're']
           |     ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:10
           |
        LL | f[: list[str]] = ['the', 're']
           |          ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | g[: list[str]] = [f"{ft}", f"{ft}"]
           |     ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:10
           |
        LL | g[: list[str]] = [f"{ft}", f"{ft}"]
           |          ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | h[: list[Template]] = [t"wow %d", t"wow %d"]
           |     ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/string/templatelib.pyi:LL:7
           |
        LL | class Template:  # TODO: consider making `Template` generic on `TypeVarTuple`
           |       ^^^^^^^^
        info: Source
          --> main2.py:LL:10
           |
        LL | h[: list[Template]] = [t"wow %d", t"wow %d"]
           |          ^^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | i[: list[bytes]] = [b'/x01', b'/x02']
           |     ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class bytes(Sequence[int]):
           |       ^^^^^
        info: Source
          --> main2.py:LL:10
           |
        LL | i[: list[bytes]] = [b'/x01', b'/x02']
           |          ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | j[: list[float]] = [+1, +2.0]
           |     ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class float:
           |       ^^^^^
        info: Source
          --> main2.py:LL:10
           |
        LL | j[: list[float]] = [+1, +2.0]
           |          ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | k[: list[float]] = [-1, -2.0]
           |     ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class float:
           |       ^^^^^
        info: Source
          --> main2.py:LL:10
           |
        LL | k[: list[float]] = [-1, -2.0]
           |          ^^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
           |
        1  + from string.templatelib import Template
        2  |
           - a = [1, 2]
           - b = [1.0, 2.0]
           - c = [True, False]
        3  + a: list[int] = [1, 2]
        4  + b: list[float] = [1.0, 2.0]
        5  + c: list[bool] = [True, False]
        6  | d = [None, None]
           - e = ["hel", "lo"]
           - f = ['the', 're']
           - g = [f"{ft}", f"{ft}"]
           - h = [t"wow %d", t"wow %d"]
           - i = [b'/x01', b'/x02']
           - j = [+1, +2.0]
           - k = [-1, -2.0]
        7  + e: list[str] = ["hel", "lo"]
        8  + f: list[str] = ['the', 're']
        9  + g: list[str] = [f"{ft}", f"{ft}"]
        10 + h: list[Template] = [t"wow %d", t"wow %d"]
        11 + i: list[bytes] = [b'/x01', b'/x02']
        12 + j: list[float] = [+1, +2.0]
        13 + k: list[float] = [-1, -2.0]
           |
        "#);
    }

    #[test]
    fn test_enum_literal() {
        let mut test = inlay_hint_test(
            r#"
            from enum import Enum

            class Color(Enum):
                RED = 1
                BLUE = 2

            x = Color.RED
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @"

        from enum import Enum

        class Color(Enum):
            RED = 1
            BLUE = 2

        x[: Literal[Color.RED]] = Color.RED

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | x[: Literal[Color.RED]] = Color.RED
           |     ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:4:7
          |
        4 | class Color(Enum):
          |       ^^^^^
        info: Source
         --> main2.py:8:13
          |
        8 | x[: Literal[Color.RED]] = Color.RED
          |             ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:5:5
          |
        5 |     RED = 1
          |     ^^^
        info: Source
         --> main2.py:8:19
          |
        8 | x[: Literal[Color.RED]] = Color.RED
          |                   ^^^
        ");
    }

    #[test]
    fn enum_member_name_that_is_not_an_identifier() {
        // Both branches get a hint. Only the first offers an edit because `Color["not-green"]`
        // isn't a valid argument to `Literal` in a type annotation.
        let test = inlay_hint_test(
            r#"
            from enum import Enum

            Color = Enum("Color", ["RED", "not-green"])

            def f(color: Color) -> None:
                <START>if color is Color.RED:
                    red = color
                else:
                    other = color<END>
            "#,
        );

        let hints = test.collect_hints(&InlayHintSettings::default());
        assert_eq!(hints.len(), 2);
        assert_eq!(hints[0].display().to_string(), ": Literal[Color.RED]");
        assert!(!hints[0].text_edits.is_empty());
        assert_eq!(
            hints[1].display().to_string(),
            r#": Literal[Color["not-green"]]"#
        );
        assert!(hints[1].text_edits.is_empty());
    }

    #[test]
    fn test_simple_init_call() {
        let mut test = inlay_hint_test(
            r#"
            class MyClass:
                def __init__(self):
                    self.x: int = 1

            x = MyClass()
            y = (MyClass(), MyClass())
            a, b = MyClass(), MyClass()
            c, d = (MyClass(), MyClass())
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @"

        class MyClass:
            def __init__(self):
                self.x: int = 1

        x = MyClass()
        y[: tuple[MyClass, MyClass]] = (MyClass(), MyClass())
        a[: MyClass], b[: MyClass] = MyClass(), MyClass()
        c[: MyClass], d[: MyClass] = (MyClass(), MyClass())

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class tuple(Sequence[_T_co]):
           |       ^^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | y[: tuple[MyClass, MyClass]] = (MyClass(), MyClass())
           |     ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:7
          |
        2 | class MyClass:
          |       ^^^^^^^
        info: Source
         --> main2.py:7:11
          |
        7 | y[: tuple[MyClass, MyClass]] = (MyClass(), MyClass())
          |           ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:7
          |
        2 | class MyClass:
          |       ^^^^^^^
        info: Source
         --> main2.py:7:20
          |
        7 | y[: tuple[MyClass, MyClass]] = (MyClass(), MyClass())
          |                    ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:7
          |
        2 | class MyClass:
          |       ^^^^^^^
        info: Source
         --> main2.py:8:5
          |
        8 | a[: MyClass], b[: MyClass] = MyClass(), MyClass()
          |     ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:7
          |
        2 | class MyClass:
          |       ^^^^^^^
        info: Source
         --> main2.py:8:19
          |
        8 | a[: MyClass], b[: MyClass] = MyClass(), MyClass()
          |                   ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:7
          |
        2 | class MyClass:
          |       ^^^^^^^
        info: Source
         --> main2.py:9:5
          |
        9 | c[: MyClass], d[: MyClass] = (MyClass(), MyClass())
          |     ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:7
          |
        2 | class MyClass:
          |       ^^^^^^^
        info: Source
         --> main2.py:9:19
          |
        9 | c[: MyClass], d[: MyClass] = (MyClass(), MyClass())
          |                   ^^^^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        6 | x = MyClass()
          - y = (MyClass(), MyClass())
        7 + y: tuple[MyClass, MyClass] = (MyClass(), MyClass())
        8 | a, b = MyClass(), MyClass()
          |
        ");
    }

    #[test]
    fn test_generic_init_call() {
        let mut test = inlay_hint_test(
            r#"
            class MyClass[T, U]:
                def __init__(self, x: list[T], y: tuple[U, U]):
                    self.x = x
                    self.y = y

            x = MyClass([42], ("a", "b"))
            y = (MyClass([42], ("a", "b")), MyClass([42], ("a", "b")))
            a, b = MyClass([42], ("a", "b")), MyClass([42], ("a", "b"))
            c, d = (MyClass([42], ("a", "b")), MyClass([42], ("a", "b")))
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        class MyClass[T, U]:
            def __init__(self, x: list[T], y: tuple[U, U]):
                self.x[: list[T@MyClass]] = x
                self.y[: tuple[U@MyClass, U@MyClass]] = y

        x[: MyClass[int, str]] = MyClass([x=][42], [y=]("a", "b"))
        y[: tuple[MyClass[int, str], MyClass[int, str]]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
        a[: MyClass[int, str]], b[: MyClass[int, str]] = MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b"))
        c[: MyClass[int, str]], d[: MyClass[int, str]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:18
           |
        LL |         self.x[: list[T@MyClass]] = x
           |                  ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class tuple(Sequence[_T_co]):
           |       ^^^^^
        info: Source
          --> main2.py:LL:18
           |
        LL |         self.y[: tuple[U@MyClass, U@MyClass]] = y
           |                  ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:7
          |
        2 | class MyClass[T, U]:
          |       ^^^^^^^
        info: Source
         --> main2.py:7:5
          |
        7 | x[: MyClass[int, str]] = MyClass([x=][42], [y=]("a", "b"))
          |     ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:13
           |
        LL | x[: MyClass[int, str]] = MyClass([x=][42], [y=]("a", "b"))
           |             ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:18
           |
        LL | x[: MyClass[int, str]] = MyClass([x=][42], [y=]("a", "b"))
           |                  ^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:24
          |
        3 |     def __init__(self, x: list[T], y: tuple[U, U]):
          |                        ^
        info: Source
         --> main2.py:7:35
          |
        7 | x[: MyClass[int, str]] = MyClass([x=][42], [y=]("a", "b"))
          |                                   ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:36
          |
        3 |     def __init__(self, x: list[T], y: tuple[U, U]):
          |                                    ^
        info: Source
         --> main2.py:7:45
          |
        7 | x[: MyClass[int, str]] = MyClass([x=][42], [y=]("a", "b"))
          |                                             ^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class tuple(Sequence[_T_co]):
           |       ^^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | y[: tuple[MyClass[int, str], MyClass[int, str]]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
           |     ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:7
          |
        2 | class MyClass[T, U]:
          |       ^^^^^^^
        info: Source
         --> main2.py:8:11
          |
        8 | y[: tuple[MyClass[int, str], MyClass[int, str]]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
          |           ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:19
           |
        LL | y[: tuple[MyClass[int, str], MyClass[int, str]]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
           |                   ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:24
           |
        LL | y[: tuple[MyClass[int, str], MyClass[int, str]]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
           |                        ^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:7
          |
        2 | class MyClass[T, U]:
          |       ^^^^^^^
        info: Source
         --> main2.py:8:30
          |
        8 | y[: tuple[MyClass[int, str], MyClass[int, str]]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
          |                              ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:38
           |
        LL | y[: tuple[MyClass[int, str], MyClass[int, str]]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
           |                                      ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:43
           |
        LL | y[: tuple[MyClass[int, str], MyClass[int, str]]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
           |                                           ^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:24
          |
        3 |     def __init__(self, x: list[T], y: tuple[U, U]):
          |                        ^
        info: Source
         --> main2.py:8:62
          |
        8 | y[: tuple[MyClass[int, str], MyClass[int, str]]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
          |                                                              ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:36
          |
        3 |     def __init__(self, x: list[T], y: tuple[U, U]):
          |                                    ^
        info: Source
         --> main2.py:8:72
          |
        8 | y[: tuple[MyClass[int, str], MyClass[int, str]]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
          |                                                                        ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:24
          |
        3 |     def __init__(self, x: list[T], y: tuple[U, U]):
          |                        ^
        info: Source
         --> main2.py:8:97
          |
        8 | y[: tuple[MyClass[int, str], MyClass[int, str]]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
          |                                                                                                 ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:36
          |
        3 |     def __init__(self, x: list[T], y: tuple[U, U]):
          |                                    ^
        info: Source
         --> main2.py:8:107
          |
        8 | y[: tuple[MyClass[int, str], MyClass[int, str]]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
          |                                                                                                           ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:7
          |
        2 | class MyClass[T, U]:
          |       ^^^^^^^
        info: Source
         --> main2.py:9:5
          |
        9 | a[: MyClass[int, str]], b[: MyClass[int, str]] = MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b"))
          |     ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:13
           |
        LL | a[: MyClass[int, str]], b[: MyClass[int, str]] = MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b"))
           |             ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:18
           |
        LL | a[: MyClass[int, str]], b[: MyClass[int, str]] = MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b"))
           |                  ^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:7
          |
        2 | class MyClass[T, U]:
          |       ^^^^^^^
        info: Source
         --> main2.py:9:29
          |
        9 | a[: MyClass[int, str]], b[: MyClass[int, str]] = MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b"))
          |                             ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:37
           |
        LL | a[: MyClass[int, str]], b[: MyClass[int, str]] = MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b"))
           |                                     ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:42
           |
        LL | a[: MyClass[int, str]], b[: MyClass[int, str]] = MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b"))
           |                                          ^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:24
          |
        3 |     def __init__(self, x: list[T], y: tuple[U, U]):
          |                        ^
        info: Source
         --> main2.py:9:59
          |
        9 | a[: MyClass[int, str]], b[: MyClass[int, str]] = MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b"))
          |                                                           ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:36
          |
        3 |     def __init__(self, x: list[T], y: tuple[U, U]):
          |                                    ^
        info: Source
         --> main2.py:9:69
          |
        9 | a[: MyClass[int, str]], b[: MyClass[int, str]] = MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b"))
          |                                                                     ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:24
          |
        3 |     def __init__(self, x: list[T], y: tuple[U, U]):
          |                        ^
        info: Source
         --> main2.py:9:94
          |
        9 | a[: MyClass[int, str]], b[: MyClass[int, str]] = MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b"))
          |                                                                                              ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:36
          |
        3 |     def __init__(self, x: list[T], y: tuple[U, U]):
          |                                    ^
        info: Source
         --> main2.py:9:104
          |
        9 | a[: MyClass[int, str]], b[: MyClass[int, str]] = MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b"))
          |                                                                                                        ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:7
          |
        2 | class MyClass[T, U]:
          |       ^^^^^^^
        info: Source
          --> main2.py:10:5
           |
        10 | c[: MyClass[int, str]], d[: MyClass[int, str]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
           |     ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:13
           |
        LL | c[: MyClass[int, str]], d[: MyClass[int, str]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
           |             ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:18
           |
        LL | c[: MyClass[int, str]], d[: MyClass[int, str]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
           |                  ^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:7
          |
        2 | class MyClass[T, U]:
          |       ^^^^^^^
        info: Source
          --> main2.py:10:29
           |
        10 | c[: MyClass[int, str]], d[: MyClass[int, str]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
           |                             ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:37
           |
        LL | c[: MyClass[int, str]], d[: MyClass[int, str]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
           |                                     ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:42
           |
        LL | c[: MyClass[int, str]], d[: MyClass[int, str]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
           |                                          ^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:24
          |
        3 |     def __init__(self, x: list[T], y: tuple[U, U]):
          |                        ^
        info: Source
          --> main2.py:10:60
           |
        10 | c[: MyClass[int, str]], d[: MyClass[int, str]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
           |                                                            ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:36
          |
        3 |     def __init__(self, x: list[T], y: tuple[U, U]):
          |                                    ^
        info: Source
          --> main2.py:10:70
           |
        10 | c[: MyClass[int, str]], d[: MyClass[int, str]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
           |                                                                      ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:24
          |
        3 |     def __init__(self, x: list[T], y: tuple[U, U]):
          |                        ^
        info: Source
          --> main2.py:10:95
           |
        10 | c[: MyClass[int, str]], d[: MyClass[int, str]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
           |                                                                                               ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:36
          |
        3 |     def __init__(self, x: list[T], y: tuple[U, U]):
          |                                    ^
        info: Source
          --> main2.py:10:105
           |
        10 | c[: MyClass[int, str]], d[: MyClass[int, str]] = (MyClass([x=][42], [y=]("a", "b")), MyClass([x=][42], [y=]("a", "b")))
           |                                                                                                         ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
           |
        6  |
           - x = MyClass([42], ("a", "b"))
           - y = (MyClass([42], ("a", "b")), MyClass([42], ("a", "b")))
           - a, b = MyClass([42], ("a", "b")), MyClass([42], ("a", "b"))
           - c, d = (MyClass([42], ("a", "b")), MyClass([42], ("a", "b")))
        7  + x: MyClass[int, str] = MyClass([42], y=("a", "b"))
        8  + y: tuple[MyClass[int, str], MyClass[int, str]] = (MyClass([42], y=("a", "b")), MyClass([42], y=("a", "b")))
        9  + a, b = MyClass([42], y=("a", "b")), MyClass([42], y=("a", "b"))
        10 + c, d = (MyClass([42], y=("a", "b")), MyClass([42], y=("a", "b")))
           |
        "#);
    }

    #[test]
    fn test_disabled_variable_types() {
        let mut test = inlay_hint_test(
            "
            def i(x: int, /) -> int:
                return x

            x = i(1)
            ",
        );

        assert_snapshot!(
            test.inlay_hints_with_settings(&InlayHintSettings {
                variable_types: false,
                ..Default::default()
            }),
            @"

        def i(x: int, /) -> int:
            return x

        x = i(1)
        "
        );
    }

    #[test]
    fn test_function_call_with_positional_or_keyword_parameter() {
        // Both the hint and its edit go before the argument's outermost parentheses.
        let mut test = inlay_hint_test(
            "
            def foo(x: int): pass
            foo(1)
            foo(((2)))",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(x: int): pass
        foo([x=]1)
        foo([x=]((2)))
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(x: int): pass
          |         ^
        info: Source
         --> main2.py:3:6
          |
        3 | foo([x=]1)
          |      ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(x: int): pass
          |         ^
        info: Source
         --> main2.py:4:6
          |
        4 | foo([x=]((2)))
          |      ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        2 | def foo(x: int): pass
          - foo(1)
          - foo(((2)))
        3 + foo(x=1)
        4 + foo(x=((2)))
          |
        ");
    }

    #[test]
    fn accepting_keyword_argument_hints_produces_valid_python() {
        const DEFINITION: &str = "def f(x): ...\n";

        fn apply_keyword_hint(call: &str) -> String {
            apply_inlay_hints(DEFINITION, call)
        }

        // An assignment expression or a sole generator argument can use the call's parentheses.
        // Inserting just `x=` would produce `f(x=y := 1)` or `f(x=i for i in [1])`. Both are invalid.
        // As a keyword value, the expression needs its own pair, which may already be present.
        assert_snapshot!(apply_keyword_hint("f(y := 1)"), @"f(x=(y := 1))");
        assert_snapshot!(apply_keyword_hint("f((y := 1))"), @"f(x=(y := 1))");
        assert_snapshot!(apply_keyword_hint("f(f(y := 1))"), @"f(x=f(x=(y := 1)))");

        assert_snapshot!(apply_keyword_hint("f(i for i in [1])"), @"f(x=(i for i in [1]))");
        assert_snapshot!(apply_keyword_hint("f((i for i in [1]))"), @"f(x=(i for i in [1]))");
    }

    #[test]
    fn test_function_call_with_positional_or_keyword_parameter_redundant_name() {
        let mut test = inlay_hint_test(
            "
            def foo(x: int): pass
            x = 1
            y = 2
            foo(x)
            foo(y)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(x: int): pass
        x = 1
        y = 2
        foo(x)
        foo([x=]y)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(x: int): pass
          |         ^
        info: Source
         --> main2.py:6:6
          |
        6 | foo([x=]y)
          |      ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        5 | foo(x)
          - foo(y)
        6 + foo(x=y)
          |
        ");
    }

    #[test]
    fn test_function_call_with_positional_or_keyword_parameter_redundant_attribute() {
        let mut test = inlay_hint_test(
            "
            def foo(x: int): pass
            class MyClass:
                def __init__(self):
                    self.x: int = 1
                    self.y: int = 2
            val = MyClass()

            foo(val.x)
            foo(val.y)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(x: int): pass
        class MyClass:
            def __init__(self):
                self.x: int = 1
                self.y: int = 2
        val = MyClass()

        foo(val.x)
        foo([x=]val.y)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(x: int): pass
          |         ^
        info: Source
          --> main2.py:10:6
           |
        10 | foo([x=]val.y)
           |      ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
           |
        9  | foo(val.x)
           - foo(val.y)
        10 + foo(x=val.y)
           |
        ");
    }

    #[test]
    fn test_function_call_with_positional_or_keyword_parameter_redundant_attribute_not() {
        // This one checks that we don't allow elide `x=` for `x.y`
        let mut test = inlay_hint_test(
            "
            def foo(x: int): pass
            class MyClass:
                def __init__(self):
                    self.x: int = 1
                    self.y: int = 2
            x = MyClass()

            foo(x.x)
            foo(x.y)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(x: int): pass
        class MyClass:
            def __init__(self):
                self.x: int = 1
                self.y: int = 2
        x = MyClass()

        foo(x.x)
        foo([x=]x.y)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(x: int): pass
          |         ^
        info: Source
          --> main2.py:10:6
           |
        10 | foo([x=]x.y)
           |      ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
           |
        9  | foo(x.x)
           - foo(x.y)
        10 + foo(x=x.y)
           |
        ");
    }

    #[test]
    fn test_function_call_with_positional_or_keyword_parameter_redundant_call() {
        let mut test = inlay_hint_test(
            "
            def foo(x: int): pass
            class MyClass:
                def __init__(self):
                def x() -> int:
                    return 1
                def y() -> int:
                    return 2
            val = MyClass()

            foo(val.x())
            foo(val.y())",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(x: int): pass
        class MyClass:
            def __init__(self):
            def x() -> int:
                return 1
            def y() -> int:
                return 2
        val = MyClass()

        foo(val.x())
        foo([x=]val.y())
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(x: int): pass
          |         ^
        info: Source
          --> main2.py:12:6
           |
        12 | foo([x=]val.y())
           |      ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
           |
        11 | foo(val.x())
           - foo(val.y())
        12 + foo(x=val.y())
           |
        ");
    }

    #[test]
    fn test_function_call_with_positional_or_keyword_parameter_redundant_complex() {
        let mut test = inlay_hint_test(
            "
            from typing import List

            def foo(x: int): pass
            class MyClass:
                def __init__(self):
                def x() -> List[int]:
                    return 1
                def y() -> List[int]:
                    return 2
            val = MyClass()

            foo(val.x()[0])
            foo(val.y()[1])",
        );

        assert_snapshot!(test.inlay_hints(), @"

        from typing import List

        def foo(x: int): pass
        class MyClass:
            def __init__(self):
            def x() -> List[int]:
                return 1
            def y() -> List[int]:
                return 2
        val = MyClass()

        foo(val.x()[0])
        foo([x=]val.y()[1])
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:4:9
          |
        4 | def foo(x: int): pass
          |         ^
        info: Source
          --> main2.py:14:6
           |
        14 | foo([x=]val.y()[1])
           |      ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
           |
        13 | foo(val.x()[0])
           - foo(val.y()[1])
        14 + foo(x=val.y()[1])
           |
        ");
    }

    #[test]
    fn test_function_call_with_positional_or_keyword_parameter_redundant_subscript() {
        let mut test = inlay_hint_test(
            "
            def foo(x: int): pass
            x = [1]
            y = [2]

            foo(x[0])
            foo(y[0])",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(x: int): pass
        x[: list[int]] = [1]
        y[: list[int]] = [2]

        foo(x[0])
        foo([x=]y[0])
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | x[: list[int]] = [1]
           |     ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:10
           |
        LL | x[: list[int]] = [1]
           |          ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | y[: list[int]] = [2]
           |     ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:10
           |
        LL | y[: list[int]] = [2]
           |          ^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(x: int): pass
          |         ^
        info: Source
         --> main2.py:7:6
          |
        7 | foo([x=]y[0])
          |      ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        2 | def foo(x: int): pass
          - x = [1]
          - y = [2]
        3 + x: list[int] = [1]
        4 + y: list[int] = [2]
        5 |
        6 | foo(x[0])
          - foo(y[0])
        7 + foo(x=y[0])
          |
        ");
    }

    #[test]
    fn test_function_call_with_positional_only_parameter() {
        let mut test = inlay_hint_test(
            "
            def foo(x: int, /): pass
            foo(1)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(x: int, /): pass
        foo(1)
        ");
    }

    #[test]
    fn test_function_call_with_variadic_parameter() {
        let mut test = inlay_hint_test(
            "
            def foo(*args: int): pass
            foo(1)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(*args: int): pass
        foo(1)
        ");
    }

    #[test]
    fn argument_name_hint_before_variadic_arguments_has_no_edit() {
        // The second argument binds to `*rest` and has no hint. Keep the hint for `x` visible,
        // but inserting it would turn `f(1, 2)` into the invalid call `f(x=1, 2)`.
        let mut test = inlay_hint_test(
            "
            def f(x, *rest): ...
            f(1)
            f(1, 2)
            ",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def f(x, *rest): ...
        f([x=]1)
        f([x=]1, 2)

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:7
          |
        2 | def f(x, *rest): ...
          |       ^
        info: Source
         --> main2.py:3:4
          |
        3 | f([x=]1)
          |    ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:7
          |
        2 | def f(x, *rest): ...
          |       ^
        info: Source
         --> main2.py:4:4
          |
        4 | f([x=]1, 2)
          |    ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        2 | def f(x, *rest): ...
          - f(1)
        3 + f(x=1)
        4 | f(1, 2)
          |
        ");
    }

    #[test]
    fn argument_name_hint_before_starred_argument_has_no_edit() {
        let test = inlay_hint_test(
            "
            def f(x, *rest): ...
            f(1, *[2])
            ",
        );
        let [hint] = test
            .collect_hints(&InlayHintSettings::default())
            .try_into()
            .unwrap();

        // The unpacked `2` goes into `rest`, so only `1` gets a hint. Inserting `x=` would
        // produce `f(x=1, *[2])`. Python would raise a `TypeError` at runtime because the
        // unpacked `2` and the keyword argument `x=1` both supply `x`.
        assert_eq!(hint.display().to_string(), "x=");
        assert!(hint.text_edits.is_empty());
    }

    #[test]
    fn argument_name_hint_for_parameter_that_normalizes_to_a_keyword() {
        // Python accepts the fullwidth spelling in the definition. Inserting the normalized
        // hint would produce `f(if=1)`, which is a syntax error.
        let mut test = inlay_hint_test(
            "
            def f(ｉｆ): ...
            f(1)
            ",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def f(ｉｆ): ...
        f([if=]1)

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:7
          |
        2 | def f(ｉｆ): ...
          |       ^^^^
        info: Source
         --> main2.py:3:4
          |
        3 | f([if=]1)
          |    ^^
        ");

        // The soft keyword `match` can be used directly as a keyword argument.
        assert_snapshot!(apply_inlay_hints("def f(match): ...\n", "f(1)"), @"f(match=1)");
    }

    #[test]
    fn argument_name_hint_for_keyword_already_in_call_has_no_edit() {
        // The original call would raise `TypeError` at runtime. Inserting `x=` would make
        // it a syntax error instead, because `f(x=1, x=2)` repeats an explicit keyword.
        let mut test = inlay_hint_test(
            "
            def f(x): ...
            f(1, x=2)
            ",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def f(x): ...
        f([x=]1, x=2)

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:7
          |
        2 | def f(x): ...
          |       ^
        info: Source
         --> main2.py:3:4
          |
        3 | f([x=]1, x=2)
          |    ^
        ");
    }

    #[test]
    fn test_function_call_with_keyword_variadic_parameter() {
        let mut test = inlay_hint_test(
            "
            def foo(**kwargs: int): pass
            foo(x=1)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(**kwargs: int): pass
        foo(x=1)
        ");
    }

    #[test]
    fn test_function_call_with_keyword_only_parameter() {
        let mut test = inlay_hint_test(
            "
            def foo(*, x: int): pass
            foo(x=1)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(*, x: int): pass
        foo(x=1)
        ");
    }

    #[test]
    fn test_function_call_with_unpacked_tuple_argument() {
        // When an unpacked tuple fills multiple parameters, no hint should be shown
        // for that argument because showing a single parameter name would be misleading.
        let mut test = inlay_hint_test(
            "
            def foo(a: str, b: int, c: int, d: str): ...
            t: tuple[int, int] = (23, 42)
            foo('foo', *t, d='bar')",
        );

        // `*t` fills both `b` and `c`, so no hint is shown for it
        assert_snapshot!(test.inlay_hints(), @"

        def foo(a: str, b: int, c: int, d: str): ...
        t: tuple[int, int] = (23, 42)
        foo([a=]'foo', *t, d='bar')
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(a: str, b: int, c: int, d: str): ...
          |         ^
        info: Source
         --> main2.py:4:6
          |
        4 | foo([a=]'foo', *t, d='bar')
          |      ^
        ");
    }

    #[test]
    fn test_function_call_with_unpacked_tuple_argument_single_element() {
        // When an unpacked tuple fills only one parameter, a hint should be shown.
        let mut test = inlay_hint_test(
            "
            def foo(a: str, b: int, c: str): ...
            t: tuple[int] = (42,)
            foo('foo', *t, 'bar')",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(a: str, b: int, c: str): ...
        t: tuple[int] = (42,)
        foo([a=]'foo', [b=]*t, [c=]'bar')
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(a: str, b: int, c: str): ...
          |         ^
        info: Source
         --> main2.py:4:6
          |
        4 | foo([a=]'foo', [b=]*t, [c=]'bar')
          |      ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:17
          |
        2 | def foo(a: str, b: int, c: str): ...
          |                 ^
        info: Source
         --> main2.py:4:17
          |
        4 | foo([a=]'foo', [b=]*t, [c=]'bar')
          |                 ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:25
          |
        2 | def foo(a: str, b: int, c: str): ...
          |                         ^
        info: Source
         --> main2.py:4:25
          |
        4 | foo([a=]'foo', [b=]*t, [c=]'bar')
          |                         ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        3 | t: tuple[int] = (42,)
          - foo('foo', *t, 'bar')
        4 + foo('foo', *t, c='bar')
          |
        ");
    }

    #[test]
    fn test_function_call_last_plain_positional_before_starred_argument() {
        // Both hints are display-only. In `foo(a=1, *t)`, the unpacked `2` would fill `a`,
        // so `a=1` would supply it again.
        let mut test = inlay_hint_test(
            "
            def foo(a: int, b: int): ...
            t: tuple[int] = (2,)
            foo(1, *t)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(a: int, b: int): ...
        t: tuple[int] = (2,)
        foo([a=]1, [b=]*t)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(a: int, b: int): ...
          |         ^
        info: Source
         --> main2.py:4:6
          |
        4 | foo([a=]1, [b=]*t)
          |      ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:17
          |
        2 | def foo(a: int, b: int): ...
          |                 ^
        info: Source
         --> main2.py:4:13
          |
        4 | foo([a=]1, [b=]*t)
          |             ^
        ");
    }

    #[test]
    fn test_function_call_only_starred_argument_has_no_edit() {
        let mut test = inlay_hint_test(
            "
            def foo(a: int): ...
            t: tuple[int] = (1,)
            foo(*t)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(a: int): ...
        t: tuple[int] = (1,)
        foo([a=]*t)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(a: int): ...
          |         ^
        info: Source
         --> main2.py:4:6
          |
        4 | foo([a=]*t)
          |      ^
        ");
    }

    #[test]
    fn test_function_call_positional_only_and_positional_or_keyword_parameters() {
        let mut test = inlay_hint_test(
            "
            def foo(x: int, /, y: int): pass
            foo(1, 2)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(x: int, /, y: int): pass
        foo(1, [y=]2)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:20
          |
        2 | def foo(x: int, /, y: int): pass
          |                    ^
        info: Source
         --> main2.py:3:9
          |
        3 | foo(1, [y=]2)
          |         ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        2 | def foo(x: int, /, y: int): pass
          - foo(1, 2)
        3 + foo(1, y=2)
          |
        ");
    }

    #[test]
    fn test_function_call_positional_only_and_variadic_parameters() {
        let mut test = inlay_hint_test(
            "
            def foo(x: int, /, *args: int): pass
            foo(1, 2, 3)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(x: int, /, *args: int): pass
        foo(1, 2, 3)
        ");
    }

    #[test]
    fn test_function_call_positional_only_and_keyword_variadic_parameters() {
        let mut test = inlay_hint_test(
            "
            def foo(x: int, /, **kwargs: int): pass
            foo(1, x=2)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(x: int, /, **kwargs: int): pass
        foo(1, x=2)
        ");
    }

    #[test]
    fn test_class_constructor_call_init() {
        let mut test = inlay_hint_test(
            "
            class Foo:
                def __init__(self, x: int): pass
            Foo(1)
            f = Foo(1)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        class Foo:
            def __init__(self, x: int): pass
        Foo([x=]1)
        f = Foo([x=]1)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:24
          |
        3 |     def __init__(self, x: int): pass
          |                        ^
        info: Source
         --> main2.py:4:6
          |
        4 | Foo([x=]1)
          |      ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:24
          |
        3 |     def __init__(self, x: int): pass
          |                        ^
        info: Source
         --> main2.py:5:10
          |
        5 | f = Foo([x=]1)
          |          ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        3 |     def __init__(self, x: int): pass
          - Foo(1)
          - f = Foo(1)
        4 + Foo(x=1)
        5 + f = Foo(x=1)
          |
        ");
    }

    #[test]
    fn test_named_tuple_constructor_call() {
        let mut test = inlay_hint_test(
            "
            from typing import NamedTuple

            class Foo(NamedTuple):
                x: int
                y: str

            Foo(1, 'a')",
        );

        assert_snapshot!(test.inlay_hints(), @"

        from typing import NamedTuple

        class Foo(NamedTuple):
            x: int
            y: str

        Foo([x=]1, [y=]'a')
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:5:5
          |
        5 |     x: int
          |     ^
        info: Source
         --> main2.py:8:6
          |
        8 | Foo([x=]1, [y=]'a')
          |      ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:6:5
          |
        6 |     y: str
          |     ^
        info: Source
         --> main2.py:8:13
          |
        8 | Foo([x=]1, [y=]'a')
          |             ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        7 |
          - Foo(1, 'a')
        8 + Foo(1, y='a')
          |
        ");
    }

    #[test]
    fn test_class_constructor_call_new() {
        let mut test = inlay_hint_test(
            "
            class Foo:
                def __new__(cls, x: int): pass
            Foo(1)
            f = Foo(1)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        class Foo:
            def __new__(cls, x: int): pass
        Foo([x=]1)
        f = Foo([x=]1)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:22
          |
        3 |     def __new__(cls, x: int): pass
          |                      ^
        info: Source
         --> main2.py:4:6
          |
        4 | Foo([x=]1)
          |      ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:22
          |
        3 |     def __new__(cls, x: int): pass
          |                      ^
        info: Source
         --> main2.py:5:10
          |
        5 | f = Foo([x=]1)
          |          ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        3 |     def __new__(cls, x: int): pass
          - Foo(1)
          - f = Foo(1)
        4 + Foo(x=1)
        5 + f = Foo(x=1)
          |
        ");
    }

    #[test]
    fn test_class_constructor_call_meta_class_call() {
        let mut test = inlay_hint_test(
            "
            class MetaFoo:
                def __call__(self, x: int): pass
            class Foo(metaclass=MetaFoo):
                pass
            Foo(1)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        class MetaFoo:
            def __call__(self, x: int): pass
        class Foo(metaclass=MetaFoo):
            pass
        Foo([x=]1)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:24
          |
        3 |     def __call__(self, x: int): pass
          |                        ^
        info: Source
         --> main2.py:6:6
          |
        6 | Foo([x=]1)
          |      ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        5 |     pass
          - Foo(1)
        6 + Foo(x=1)
          |
        ");
    }

    #[test]
    fn test_callable_call() {
        let mut test = inlay_hint_test(
            "
            from typing import Callable
            def foo(x: Callable[[int], int]):
                x(1)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        from typing import Callable
        def foo(x: Callable[[int], int]):
            x(1)
        ");
    }

    #[test]
    fn test_instance_method_call() {
        let mut test = inlay_hint_test(
            "
            class Foo:
                def bar(self, y: int): pass
            Foo().bar(2)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        class Foo:
            def bar(self, y: int): pass
        Foo().bar([y=]2)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:19
          |
        3 |     def bar(self, y: int): pass
          |                   ^
        info: Source
         --> main2.py:4:12
          |
        4 | Foo().bar([y=]2)
          |            ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        3 |     def bar(self, y: int): pass
          - Foo().bar(2)
        4 + Foo().bar(y=2)
          |
        ");
    }

    #[test]
    fn instance_method_overload_self_type() {
        let mut test = inlay_hint_test(
            r#"
            from typing import overload

            class Parent:
                @overload
                def choose(self: "Child", child_value: int) -> None: ...
                @overload
                def choose(self: "Parent", parent_value: int) -> None: ...
                def choose(self, value: int) -> None: ...

            class Child(Parent): pass

            def f(parent: Parent, child: Child):
                parent.choose(1)
                child.choose(2)"#,
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        from typing import overload

        class Parent:
            @overload
            def choose(self: "Child", child_value: int) -> None: ...
            @overload
            def choose(self: "Parent", parent_value: int) -> None: ...
            def choose(self, value: int) -> None: ...

        class Child(Parent): pass

        def f(parent: Parent, child: Child):
            parent.choose([parent_value=]1)
            child.choose([child_value=]2)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:8:32
          |
        8 |     def choose(self: "Parent", parent_value: int) -> None: ...
          |                                ^^^^^^^^^^^^
        info: Source
          --> main2.py:14:20
           |
        14 |     parent.choose([parent_value=]1)
           |                    ^^^^^^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:6:31
          |
        6 |     def choose(self: "Child", child_value: int) -> None: ...
          |                               ^^^^^^^^^^^
        info: Source
          --> main2.py:15:19
           |
        15 |     child.choose([child_value=]2)
           |                   ^^^^^^^^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
           |
        13 | def f(parent: Parent, child: Child):
           -     parent.choose(1)
           -     child.choose(2)
        14 +     parent.choose(parent_value=1)
        15 +     child.choose(child_value=2)
           |
        "#);
    }

    #[test]
    fn test_class_method_call() {
        let mut test = inlay_hint_test(
            "
            class Foo:
                @classmethod
                def bar(cls, y: int): pass
            Foo.bar(2)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        class Foo:
            @classmethod
            def bar(cls, y: int): pass
        Foo.bar([y=]2)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:4:18
          |
        4 |     def bar(cls, y: int): pass
          |                  ^
        info: Source
         --> main2.py:5:10
          |
        5 | Foo.bar([y=]2)
          |          ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        4 |     def bar(cls, y: int): pass
          - Foo.bar(2)
        5 + Foo.bar(y=2)
          |
        ");
    }

    #[test]
    fn test_static_method_call() {
        let mut test = inlay_hint_test(
            "
            class Foo:
                @staticmethod
                def bar(y: int): pass
            Foo.bar(2)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        class Foo:
            @staticmethod
            def bar(y: int): pass
        Foo.bar([y=]2)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:4:13
          |
        4 |     def bar(y: int): pass
          |             ^
        info: Source
         --> main2.py:5:10
          |
        5 | Foo.bar([y=]2)
          |          ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        4 |     def bar(y: int): pass
          - Foo.bar(2)
        5 + Foo.bar(y=2)
          |
        ");
    }

    #[test]
    fn test_function_call_with_union_type() {
        let mut test = inlay_hint_test(
            "
            def foo(x: int | str): pass
            foo(1)
            foo('abc')",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(x: int | str): pass
        foo([x=]1)
        foo([x=]'abc')
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(x: int | str): pass
          |         ^
        info: Source
         --> main2.py:3:6
          |
        3 | foo([x=]1)
          |      ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(x: int | str): pass
          |         ^
        info: Source
         --> main2.py:4:6
          |
        4 | foo([x=]'abc')
          |      ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        2 | def foo(x: int | str): pass
          - foo(1)
          - foo('abc')
        3 + foo(x=1)
        4 + foo(x='abc')
          |
        ");
    }

    #[test]
    fn test_function_call_multiple_positional_arguments() {
        let mut test = inlay_hint_test(
            "
            def foo(x: int, y: str, z: bool): pass
            foo(1, 'hello', True)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(x: int, y: str, z: bool): pass
        foo([x=]1, [y=]'hello', [z=]True)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(x: int, y: str, z: bool): pass
          |         ^
        info: Source
         --> main2.py:3:6
          |
        3 | foo([x=]1, [y=]'hello', [z=]True)
          |      ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:17
          |
        2 | def foo(x: int, y: str, z: bool): pass
          |                 ^
        info: Source
         --> main2.py:3:13
          |
        3 | foo([x=]1, [y=]'hello', [z=]True)
          |             ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:25
          |
        2 | def foo(x: int, y: str, z: bool): pass
          |                         ^
        info: Source
         --> main2.py:3:26
          |
        3 | foo([x=]1, [y=]'hello', [z=]True)
          |                          ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        2 | def foo(x: int, y: str, z: bool): pass
          - foo(1, 'hello', True)
        3 + foo(1, 'hello', z=True)
          |
        ");
    }

    #[test]
    fn test_function_call_multiple_positional_arguments_before_keyword() {
        let mut test = inlay_hint_test(
            "
            def add(x: int, b, y: int) -> int:
                return x + y

            total = add(3, 2, y=4)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def add(x: int, b, y: int) -> int:
            return x + y

        total[: int] = add([x=]3, [b=]2, y=4)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:9
           |
        LL | total[: int] = add([x=]3, [b=]2, y=4)
           |         ^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def add(x: int, b, y: int) -> int:
          |         ^
        info: Source
         --> main2.py:5:21
          |
        5 | total[: int] = add([x=]3, [b=]2, y=4)
          |                     ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:17
          |
        2 | def add(x: int, b, y: int) -> int:
          |                 ^
        info: Source
         --> main2.py:5:28
          |
        5 | total[: int] = add([x=]3, [b=]2, y=4)
          |                            ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        4 |
          - total = add(3, 2, y=4)
        5 + total: int = add(3, b=2, y=4)
          |
        ");
    }

    #[test]
    fn test_function_call_mixed_positional_and_keyword() {
        let mut test = inlay_hint_test(
            "
            def foo(x: int, y: str, z: bool): pass
            foo(1, z=True, y='hello')",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(x: int, y: str, z: bool): pass
        foo([x=]1, z=True, y='hello')
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(x: int, y: str, z: bool): pass
          |         ^
        info: Source
         --> main2.py:3:6
          |
        3 | foo([x=]1, z=True, y='hello')
          |      ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        2 | def foo(x: int, y: str, z: bool): pass
          - foo(1, z=True, y='hello')
        3 + foo(x=1, z=True, y='hello')
          |
        ");
    }

    #[test]
    fn test_function_call_positional_after_keyword_in_source_order() {
        // ty should continue to map positional args correctly in invalid or in-progress code,
        // even if a keyword arg appears earlier in source order.
        let mut test = inlay_hint_test(
            "
            def foo(x: int, y: str): pass
            foo(y='hello', 1)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(x: int, y: str): pass
        foo(y='hello', [y=]1)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:17
          |
        2 | def foo(x: int, y: str): pass
          |                 ^
        info: Source
         --> main2.py:3:17
          |
        3 | foo(y='hello', [y=]1)
          |                 ^
        ");
    }

    #[test]
    fn test_function_call_with_default_parameters() {
        let mut test = inlay_hint_test(
            "
            def foo(x: int, y: str = 'default', z: bool = False): pass
            foo(1)
            foo(1, 'custom')
            foo(1, 'custom', True)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(x: int, y: str = 'default', z: bool = False): pass
        foo([x=]1)
        foo([x=]1, [y=]'custom')
        foo([x=]1, [y=]'custom', [z=]True)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(x: int, y: str = 'default', z: bool = False): pass
          |         ^
        info: Source
         --> main2.py:3:6
          |
        3 | foo([x=]1)
          |      ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(x: int, y: str = 'default', z: bool = False): pass
          |         ^
        info: Source
         --> main2.py:4:6
          |
        4 | foo([x=]1, [y=]'custom')
          |      ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:17
          |
        2 | def foo(x: int, y: str = 'default', z: bool = False): pass
          |                 ^
        info: Source
         --> main2.py:4:13
          |
        4 | foo([x=]1, [y=]'custom')
          |             ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(x: int, y: str = 'default', z: bool = False): pass
          |         ^
        info: Source
         --> main2.py:5:6
          |
        5 | foo([x=]1, [y=]'custom', [z=]True)
          |      ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:17
          |
        2 | def foo(x: int, y: str = 'default', z: bool = False): pass
          |                 ^
        info: Source
         --> main2.py:5:13
          |
        5 | foo([x=]1, [y=]'custom', [z=]True)
          |             ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:37
          |
        2 | def foo(x: int, y: str = 'default', z: bool = False): pass
          |                                     ^
        info: Source
         --> main2.py:5:27
          |
        5 | foo([x=]1, [y=]'custom', [z=]True)
          |                           ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        2 | def foo(x: int, y: str = 'default', z: bool = False): pass
          - foo(1)
          - foo(1, 'custom')
          - foo(1, 'custom', True)
        3 + foo(x=1)
        4 + foo(1, y='custom')
        5 + foo(1, 'custom', z=True)
          |
        ");
    }

    #[test]
    fn test_nested_function_calls() {
        let mut test = inlay_hint_test(
            "
            def foo(x: int) -> int:
                return x * 2

            def bar(y: str) -> str:
                return y

            def baz(a: int, b: str, c: bool): pass

            baz(foo(5), bar(bar('test')), True)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(x: int) -> int:
            return x * 2

        def bar(y: str) -> str:
            return y

        def baz(a: int, b: str, c: bool): pass

        baz([a=]foo([x=]5), [b=]bar([y=]bar([y=]'test')), [c=]True)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:8:9
          |
        8 | def baz(a: int, b: str, c: bool): pass
          |         ^
        info: Source
          --> main2.py:10:6
           |
        10 | baz([a=]foo([x=]5), [b=]bar([y=]bar([y=]'test')), [c=]True)
           |      ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(x: int) -> int:
          |         ^
        info: Source
          --> main2.py:10:14
           |
        10 | baz([a=]foo([x=]5), [b=]bar([y=]bar([y=]'test')), [c=]True)
           |              ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:8:17
          |
        8 | def baz(a: int, b: str, c: bool): pass
          |                 ^
        info: Source
          --> main2.py:10:22
           |
        10 | baz([a=]foo([x=]5), [b=]bar([y=]bar([y=]'test')), [c=]True)
           |                      ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:5:9
          |
        5 | def bar(y: str) -> str:
          |         ^
        info: Source
          --> main2.py:10:30
           |
        10 | baz([a=]foo([x=]5), [b=]bar([y=]bar([y=]'test')), [c=]True)
           |                              ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:5:9
          |
        5 | def bar(y: str) -> str:
          |         ^
        info: Source
          --> main2.py:10:38
           |
        10 | baz([a=]foo([x=]5), [b=]bar([y=]bar([y=]'test')), [c=]True)
           |                                      ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:8:25
          |
        8 | def baz(a: int, b: str, c: bool): pass
          |                         ^
        info: Source
          --> main2.py:10:52
           |
        10 | baz([a=]foo([x=]5), [b=]bar([y=]bar([y=]'test')), [c=]True)
           |                                                    ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
           |
        9  |
           - baz(foo(5), bar(bar('test')), True)
        10 + baz(foo(x=5), bar(y=bar(y='test')), c=True)
           |
        ");
    }

    #[test]
    fn test_method_chaining() {
        let mut test = inlay_hint_test(
            "
            class A:
                def foo(self, value: int) -> 'A':
                    return self
                def bar(self, name: str) -> 'A':
                    return self
                def baz(self): pass
            A().foo(42).bar('test').baz()",
        );

        assert_snapshot!(test.inlay_hints(), @"

        class A:
            def foo(self, value: int) -> 'A':
                return self
            def bar(self, name: str) -> 'A':
                return self
            def baz(self): pass
        A().foo([value=]42).bar([name=]'test').baz()
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:19
          |
        3 |     def foo(self, value: int) -> 'A':
          |                   ^^^^^
        info: Source
         --> main2.py:8:10
          |
        8 | A().foo([value=]42).bar([name=]'test').baz()
          |          ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:5:19
          |
        5 |     def bar(self, name: str) -> 'A':
          |                   ^^^^
        info: Source
         --> main2.py:8:26
          |
        8 | A().foo([value=]42).bar([name=]'test').baz()
          |                          ^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        7 |     def baz(self): pass
          - A().foo(42).bar('test').baz()
        8 + A().foo(value=42).bar(name='test').baz()
          |
        ");
    }

    #[test]
    fn test_nested_keyword_function_calls() {
        let mut test = inlay_hint_test(
            "
            def foo(x: str) -> str:
                return x
            def bar(y: int): pass
            bar(y=foo('test'))
            ",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(x: str) -> str:
            return x
        def bar(y: int): pass
        bar(y=foo([x=]'test'))

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(x: str) -> str:
          |         ^
        info: Source
         --> main2.py:5:12
          |
        5 | bar(y=foo([x=]'test'))
          |            ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        4 | def bar(y: int): pass
          - bar(y=foo('test'))
        5 + bar(y=foo(x='test'))
          |
        ");
    }

    #[test]
    fn test_lambda_function_calls() {
        let mut test = inlay_hint_test(
            "
            foo = lambda x: x * 2
            bar = lambda a, b: a + b
            foo(5)
            bar(1, 2)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        foo[: (x) -> Unknown] = lambda x: x * 2
        bar[: (a, b) -> Unknown] = lambda a, b: a + b
        foo([x=]5)
        bar([a=]1, [b=]2)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/ty_extensions/_internal.pyi:LL:1
           |
        LL | Unknown: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:14
           |
        LL | foo[: (x) -> Unknown] = lambda x: x * 2
           |              ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/ty_extensions/_internal.pyi:LL:1
           |
        LL | Unknown: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:17
           |
        LL | bar[: (a, b) -> Unknown] = lambda a, b: a + b
           |                 ^^^^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        3 | bar = lambda a, b: a + b
          - foo(5)
          - bar(1, 2)
        4 + foo(x=5)
        5 + bar(1, b=2)
          |
        ");
    }

    #[test]
    fn test_literal_string() {
        let mut test = inlay_hint_test(
            r#"
            from typing import LiteralString
            def my_func(x: LiteralString):
                y = x
            my_func(x="hello")"#,
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        from typing import LiteralString
        def my_func(x: LiteralString):
            y[: LiteralString] = x
        my_func(x="hello")
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:5
           |
        LL |     LiteralString: _SpecialForm
           |     ^^^^^^^^^^^^^
        info: Source
          --> main2.py:LL:9
           |
        LL |     y[: LiteralString] = x
           |         ^^^^^^^^^^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        3 | def my_func(x: LiteralString):
          -     y = x
        4 +     y: LiteralString = x
        5 | my_func(x="hello")
          |
        "#);
    }

    #[test]
    fn test_literal_group() {
        let mut test = inlay_hint_test(
            r#"
            def branch(cond: int):
                if cond < 10:
                    x = 1
                elif cond < 20:
                    x = 2
                elif cond < 30:
                    x = 3
                elif cond < 40:
                    x = "hello"
                else:
                    x = None
                y = x"#,
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        def branch(cond: int):
            if cond < 10:
                x = 1
            elif cond < 20:
                x = 2
            elif cond < 30:
                x = 3
            elif cond < 40:
                x = "hello"
            else:
                x = None
            y[: Literal[1, 2, 3, "hello"] | None] = x
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:9
           |
        LL |     y[: Literal[1, 2, 3, "hello"] | None] = x
           |         ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:17
           |
        LL |     y[: Literal[1, 2, 3, "hello"] | None] = x
           |                 ^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:20
           |
        LL |     y[: Literal[1, 2, 3, "hello"] | None] = x
           |                    ^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:23
           |
        LL |     y[: Literal[1, 2, 3, "hello"] | None] = x
           |                       ^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:26
           |
        LL |     y[: Literal[1, 2, 3, "hello"] | None] = x
           |                          ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/types.pyi:LL:7
           |
        LL | class NoneType:
           |       ^^^^^^^^
        info: Source
          --> main2.py:LL:37
           |
        LL |     y[: Literal[1, 2, 3, "hello"] | None] = x
           |                                     ^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
           |
        1  + from typing import Literal
        2  |
        --------------------------------------------------------------------------------
        13 |         x = None
           -     y = x
        14 +     y: Literal[1, 2, 3, "hello"] | None = x
           |
        "#);
    }

    #[test]
    fn test_generic_alias() {
        let mut test = inlay_hint_test(
            r"
            class Foo[T]: ...

            a = Foo[int]",
        );

        assert_snapshot!(test.inlay_hints(), @"

        class Foo[T]: ...

        a[: <class 'Foo[int]'>] = Foo[int]
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:7
          |
        2 | class Foo[T]: ...
          |       ^^^
        info: Source
         --> main2.py:4:13
          |
        4 | a[: <class 'Foo[int]'>] = Foo[int]
          |             ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:17
           |
        LL | a[: <class 'Foo[int]'>] = Foo[int]
           |                 ^^^
        ");
    }

    #[test]
    fn test_subclass_type() {
        let mut test = inlay_hint_test(
            r"
            def f(x: list[str]):
                y = type(x)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def f(x: list[str]):
            y[: type[list[str]]] = type(x)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class type:
           |       ^^^^
        info: Source
          --> main2.py:LL:9
           |
        LL |     y[: type[list[str]]] = type(x)
           |         ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:14
           |
        LL |     y[: type[list[str]]] = type(x)
           |              ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:19
           |
        LL |     y[: type[list[str]]] = type(x)
           |                   ^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        2 | def f(x: list[str]):
          -     y = type(x)
        3 +     y: type[list[str]] = type(x)
          |
        ");
    }

    #[test]
    fn test_property_literal_type() {
        let mut test = inlay_hint_test(
            r"
            class F:
                @property
                def whatever(self): ...

            ab = F.whatever",
        );

        assert_snapshot!(test.inlay_hints(), @"

        class F:
            @property
            def whatever(self): ...

        ab[: property] = F.whatever
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:4:9
          |
        4 |     def whatever(self): ...
          |         ^^^^^^^^
        info: Source
         --> main2.py:6:6
          |
        6 | ab[: property] = F.whatever
          |      ^^^^^^^^
        ");
    }

    #[test]
    fn test_complex_parameter_combinations() {
        let mut test = inlay_hint_test(
            "
            def foo(a: int, b: str, /, c: float, d: bool = True, *, e: int, f: str = 'default'): pass
            foo(1, 'pos', 3.14, False, e=42)
            foo(1, 'pos', 3.14, e=42, f='custom')",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(a: int, b: str, /, c: float, d: bool = True, *, e: int, f: str = 'default'): pass
        foo(1, 'pos', [c=]3.14, [d=]False, e=42)
        foo(1, 'pos', [c=]3.14, e=42, f='custom')
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:28
          |
        2 | def foo(a: int, b: str, /, c: float, d: bool = True, *, e: int, f: str = 'default'): pass
          |                            ^
        info: Source
         --> main2.py:3:16
          |
        3 | foo(1, 'pos', [c=]3.14, [d=]False, e=42)
          |                ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:38
          |
        2 | def foo(a: int, b: str, /, c: float, d: bool = True, *, e: int, f: str = 'default'): pass
          |                                      ^
        info: Source
         --> main2.py:3:26
          |
        3 | foo(1, 'pos', [c=]3.14, [d=]False, e=42)
          |                          ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:28
          |
        2 | def foo(a: int, b: str, /, c: float, d: bool = True, *, e: int, f: str = 'default'): pass
          |                            ^
        info: Source
         --> main2.py:4:16
          |
        4 | foo(1, 'pos', [c=]3.14, e=42, f='custom')
          |                ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        2 | def foo(a: int, b: str, /, c: float, d: bool = True, *, e: int, f: str = 'default'): pass
          - foo(1, 'pos', 3.14, False, e=42)
          - foo(1, 'pos', 3.14, e=42, f='custom')
        3 + foo(1, 'pos', 3.14, d=False, e=42)
        4 + foo(1, 'pos', c=3.14, e=42, f='custom')
          |
        ");
    }

    #[test]
    fn test_function_calls_different_file() {
        let mut test = inlay_hint_test(
            "
            from foo import bar

            bar(1)",
        );

        test.with_extra_file(
            "foo.py",
            "
        def bar(x: int | str):
            pass",
        );

        assert_snapshot!(test.inlay_hints(), @"

        from foo import bar

        bar([x=]1)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> foo.py:2:17
          |
        2 |         def bar(x: int | str):
          |                 ^
        info: Source
         --> main2.py:4:6
          |
        4 | bar([x=]1)
          |      ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        3 |
          - bar(1)
        4 + bar(x=1)
          |
        ");
    }

    #[test]
    fn test_overloaded_function_calls() {
        let mut test = inlay_hint_test(
            "
            from typing import overload

            @overload
            def foo(x: int) -> str: ...
            @overload
            def foo(x: str) -> int: ...
            def foo(x):
                return x

            foo(42)
            foo('hello')",
        );

        assert_snapshot!(test.inlay_hints(), @"

        from typing import overload

        @overload
        def foo(x: int) -> str: ...
        @overload
        def foo(x: str) -> int: ...
        def foo(x):
            return x

        foo([x=]42)
        foo([x=]'hello')
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:5:9
          |
        5 | def foo(x: int) -> str: ...
          |         ^
        info: Source
          --> main2.py:11:6
           |
        11 | foo([x=]42)
           |      ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:7:9
          |
        7 | def foo(x: str) -> int: ...
          |         ^
        info: Source
          --> main2.py:12:6
           |
        12 | foo([x=]'hello')
           |      ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
           |
        10 |
           - foo(42)
           - foo('hello')
        11 + foo(x=42)
        12 + foo(x='hello')
           |
        ");
    }

    #[test]
    fn test_overloaded_function_calls_different_params() {
        let mut test = inlay_hint_test(
            "
            from typing import overload, Optional, Sequence

            @overload
            def S(name: str, is_symmetric: Optional[bool] = None) -> str: ...
            @overload
            def S(*names: str, is_symmetric: Optional[bool] = None) -> Sequence[str]: ...
            def S():
                pass

            b = S('x', 'y')",
        );

        // The call S('x', 'y') should match the second overload (*names: str),
        // and since *names is variadic, no parameter name hints should be shown.
        // Before the fix, this incorrectly showed `name=` and `is_symmetric=` hints
        // from the first overload.
        assert_snapshot!(test.inlay_hints(), @"

        from typing import overload, Optional, Sequence

        @overload
        def S(name: str, is_symmetric: Optional[bool] = None) -> str: ...
        @overload
        def S(*names: str, is_symmetric: Optional[bool] = None) -> Sequence[str]: ...
        def S():
            pass

        b[: Sequence[str]] = S('x', 'y')
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:7
           |
        LL | class Sequence(Reversible[_T_co], Collection[_T_co]):
           |       ^^^^^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | b[: Sequence[str]] = S('x', 'y')
           |     ^^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:14
           |
        LL | b[: Sequence[str]] = S('x', 'y')
           |              ^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
           |
        10 |
           - b = S('x', 'y')
        11 + b: Sequence[str] = S('x', 'y')
           |
        ");
    }

    #[test]
    fn test_overloaded_function_calls_no_matching_overload() {
        let mut test = inlay_hint_test(
            "
            from typing import overload

            @overload
            def f(x: int) -> str: ...
            @overload
            def f(x: str, y: str) -> int: ...
            def f(x):
                return x

            f([])
            ",
        );

        // Neither overload matches via type checking (list[Unknown] is neither int nor str),
        // so `matching_overloads()` returns empty. The arity-based fallback picks the first
        // overload (1 matched arg out of 1 required), and we should see the `x=` hint.
        assert_snapshot!(test.inlay_hints(), @"

        from typing import overload

        @overload
        def f(x: int) -> str: ...
        @overload
        def f(x: str, y: str) -> int: ...
        def f(x):
            return x

        f([x=][])

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:5:7
          |
        5 | def f(x: int) -> str: ...
          |       ^
        info: Source
          --> main2.py:11:4
           |
        11 | f([x=][])
           |    ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
           |
        10 |
           - f([])
        11 + f(x=[])
           |
        ");
    }

    #[test]
    fn test_disabled_function_argument_names() {
        let mut test = inlay_hint_test(
            "
        def foo(x: int): pass
        foo(1)",
        );

        assert_snapshot!(test.inlay_hints_with_settings(&InlayHintSettings {
            call_argument_names: false,
            ..Default::default()
        }), @"

        def foo(x: int): pass
        foo(1)
        ");
    }

    #[test]
    fn test_function_call_argument_name_suppressed_by_case_insensitive_exact_match() {
        let mut test = inlay_hint_test(
            "
            def foo(test: int, param: int): pass
            TEST = 1
            PARAM = 1

            foo(TEST, PARAM)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(test: int, param: int): pass
        TEST = 1
        PARAM = 1

        foo(TEST, PARAM)
        ");
    }

    #[test]
    fn test_function_call_argument_name_suppressed_by_normalized_parameter_name() {
        let mut test = inlay_hint_test(
            "
            def trailing(param_: int): pass
            def leading(_param: int): pass
            param = 1

            trailing(param)
            leading(param)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def trailing(param_: int): pass
        def leading(_param: int): pass
        param = 1

        trailing(param)
        leading(param)
        ");
    }

    #[test]
    fn test_function_call_argument_name_suppressed_by_segment_prefix_or_suffix() {
        let mut test = inlay_hint_test(
            "
            def foo(param: int): pass
            param = 1
            param_end = 1
            start_param = 1

            foo(param)
            foo(param_end)
            foo(start_param)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(param: int): pass
        param = 1
        param_end = 1
        start_param = 1

        foo(param)
        foo(param_end)
        foo(start_param)
        ");
    }

    #[test]
    fn test_function_call_argument_name_shown_for_near_matches() {
        let mut test = inlay_hint_test(
            "
            def foo(param: int): pass
            param2 = 1
            my_param2 = 1
            parameter = 1

            foo(param2)
            foo(my_param2)
            foo(parameter)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(param: int): pass
        param2 = 1
        my_param2 = 1
        parameter = 1

        foo([param=]param2)
        foo([param=]my_param2)
        foo([param=]parameter)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(param: int): pass
          |         ^^^^^
        info: Source
         --> main2.py:7:6
          |
        7 | foo([param=]param2)
          |      ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(param: int): pass
          |         ^^^^^
        info: Source
         --> main2.py:8:6
          |
        8 | foo([param=]my_param2)
          |      ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(param: int): pass
          |         ^^^^^
        info: Source
         --> main2.py:9:6
          |
        9 | foo([param=]parameter)
          |      ^^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        6 |
          - foo(param2)
          - foo(my_param2)
          - foo(parameter)
        7 + foo(param=param2)
        8 + foo(param=my_param2)
        9 + foo(param=parameter)
          |
        ");
    }

    #[test]
    fn test_function_call_argument_name_suppression_matches_full_segment_sequence() {
        let mut test = inlay_hint_test(
            "
            def foo(focus_range: int): pass
            focus_range = 1
            FOCUS_RANGE = 1
            focus_range_end = 1
            start_focus_range = 1
            focus_end_range = 1

            foo(focus_range)
            foo(FOCUS_RANGE)
            foo(focus_range_end)
            foo(start_focus_range)
            foo(focus_end_range)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(focus_range: int): pass
        focus_range = 1
        FOCUS_RANGE = 1
        focus_range_end = 1
        start_focus_range = 1
        focus_end_range = 1

        foo(focus_range)
        foo(FOCUS_RANGE)
        foo(focus_range_end)
        foo(start_focus_range)
        foo([focus_range=]focus_end_range)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(focus_range: int): pass
          |         ^^^^^^^^^^^
        info: Source
          --> main2.py:13:6
           |
        13 | foo([focus_range=]focus_end_range)
           |      ^^^^^^^^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
           |
        12 | foo(start_focus_range)
           - foo(focus_end_range)
        13 + foo(focus_range=focus_end_range)
           |
        ");
    }

    #[test]
    fn test_function_call_out_of_range() {
        let mut test = inlay_hint_test(
            "
            <START>def foo(x: int): pass
            def bar(y: int): pass
            foo(1)<END>
            bar(2)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(x: int): pass
        def bar(y: int): pass
        foo([x=]1)
        bar(2)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:9
          |
        2 | def foo(x: int): pass
          |         ^
        info: Source
         --> main2.py:4:6
          |
        4 | foo([x=]1)
          |      ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        3 | def bar(y: int): pass
          - foo(1)
        4 + foo(x=1)
        5 | bar(2)
          |
        ");
    }

    #[test]
    fn test_function_call_with_argument_name_starting_with_underscore() {
        let mut test = inlay_hint_test(
            "
            def foo(_x: int, y: int): pass
            foo(1, 2)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(_x: int, y: int): pass
        foo(1, [y=]2)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:18
          |
        2 | def foo(_x: int, y: int): pass
          |                  ^
        info: Source
         --> main2.py:3:9
          |
        3 | foo(1, [y=]2)
          |         ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        2 | def foo(_x: int, y: int): pass
          - foo(1, 2)
        3 + foo(1, y=2)
          |
        ");
    }

    #[test]
    fn test_function_call_different_formatting() {
        let mut test = inlay_hint_test(
            "
            def foo(
                x: int,
                y: int
            ): ...

            foo(1, 2)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(
            x: int,
            y: int
        ): ...

        foo([x=]1, [y=]2)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:5
          |
        3 |     x: int,
          |     ^
        info: Source
         --> main2.py:7:6
          |
        7 | foo([x=]1, [y=]2)
          |      ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:4:5
          |
        4 |     y: int
          |     ^
        info: Source
         --> main2.py:7:13
          |
        7 | foo([x=]1, [y=]2)
          |             ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        6 |
          - foo(1, 2)
        7 + foo(1, y=2)
          |
        ");
    }

    #[test]
    fn test_function_signature_inlay_hint() {
        let mut test = inlay_hint_test(
            "
        def foo(x: int, *y: bool, z: str | int | list[str]): ...

        a = foo",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def foo(x: int, *y: bool, z: str | int | list[str]): ...

        a[: def foo(x: int, *y: bool, z: str | int | list[str]) -> Unknown] = foo
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:16
           |
        LL | a[: def foo(x: int, *y: bool, z: str | int | list[str]) -> Unknown] = foo
           |                ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class bool(int):
           |       ^^^^
        info: Source
          --> main2.py:LL:25
           |
        LL | a[: def foo(x: int, *y: bool, z: str | int | list[str]) -> Unknown] = foo
           |                         ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:34
           |
        LL | a[: def foo(x: int, *y: bool, z: str | int | list[str]) -> Unknown] = foo
           |                                  ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:40
           |
        LL | a[: def foo(x: int, *y: bool, z: str | int | list[str]) -> Unknown] = foo
           |                                        ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:46
           |
        LL | a[: def foo(x: int, *y: bool, z: str | int | list[str]) -> Unknown] = foo
           |                                              ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:51
           |
        LL | a[: def foo(x: int, *y: bool, z: str | int | list[str]) -> Unknown] = foo
           |                                                   ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/ty_extensions/_internal.pyi:LL:1
           |
        LL | Unknown: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:60
           |
        LL | a[: def foo(x: int, *y: bool, z: str | int | list[str]) -> Unknown] = foo
           |                                                            ^^^^^^^
        ");
    }

    #[test]
    fn test_module_inlay_hint() {
        let mut test = inlay_hint_test(
            "
        import foo

        a = foo",
        );

        test.with_extra_file("foo.py", "'''Foo module'''");

        assert_snapshot!(test.inlay_hints(), @"

        import foo

        a[: <module 'foo'>] = foo
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/types.pyi:LL:7
           |
        LL | class ModuleType:
           |       ^^^^^^^^^^
        info: Source
          --> main2.py:LL:6
           |
        LL | a[: <module 'foo'>] = foo
           |      ^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> foo.py:1:1
          |
        1 | '''Foo module'''
          | ^^^^^^^^^^^^^^^^
        info: Source
         --> main2.py:4:14
          |
        4 | a[: <module 'foo'>] = foo
          |              ^^^
        ");
    }

    #[test]
    fn test_literal_type_alias_inlay_hint() {
        let mut test = inlay_hint_test(
            "
        from typing import Literal

        a = Literal['a', 'b', 'c']",
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        from typing import Literal

        a[: <special-form 'Literal["a", "b", "c"]'>] = Literal['a', 'b', 'c']
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:20
           |
        LL | a[: <special-form 'Literal["a", "b", "c"]'>] = Literal['a', 'b', 'c']
           |                    ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:28
           |
        LL | a[: <special-form 'Literal["a", "b", "c"]'>] = Literal['a', 'b', 'c']
           |                            ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:33
           |
        LL | a[: <special-form 'Literal["a", "b", "c"]'>] = Literal['a', 'b', 'c']
           |                                 ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:38
           |
        LL | a[: <special-form 'Literal["a", "b", "c"]'>] = Literal['a', 'b', 'c']
           |                                      ^^^
        "#);
    }

    #[test]
    fn test_wrapper_descriptor_inlay_hint() {
        let mut test = inlay_hint_test(
            "
        from types import FunctionType

        a = FunctionType.__get__",
        );

        assert_snapshot!(test.inlay_hints(), @"

        from types import FunctionType

        a[: <wrapper-descriptor '__get__' of 'function' objects>] = FunctionType.__get__
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/types.pyi:LL:7
           |
        LL | class WrapperDescriptorType:
           |       ^^^^^^^^^^^^^^^^^^^^^
        info: Source
          --> main2.py:LL:6
           |
        LL | a[: <wrapper-descriptor '__get__' of 'function' objects>] = FunctionType.__get__
           |      ^^^^^^^^^^^^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/types.pyi:LL:7
           |
        LL | class FunctionType:
           |       ^^^^^^^^^^^^
        info: Source
          --> main2.py:LL:39
           |
        LL | a[: <wrapper-descriptor '__get__' of 'function' objects>] = FunctionType.__get__
           |                                       ^^^^^^^^
        ");
    }

    #[test]
    fn test_method_wrapper_inlay_hint() {
        let mut test = inlay_hint_test(
            "
        def f(): ...

        a = f.__call__",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def f(): ...

        a[: <method-wrapper '__call__' of function 'f'>] = f.__call__
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/types.pyi:LL:7
           |
        LL | class MethodWrapperType:
           |       ^^^^^^^^^^^^^^^^^
        info: Source
          --> main2.py:LL:6
           |
        LL | a[: <method-wrapper '__call__' of function 'f'>] = f.__call__
           |      ^^^^^^^^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/types.pyi:LL:9
           |
        LL |     def __call__(self, *args: Any, **kwargs: Any) -> Any:
           |         ^^^^^^^^
        info: Source
          --> main2.py:LL:22
           |
        LL | a[: <method-wrapper '__call__' of function 'f'>] = f.__call__
           |                      ^^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/types.pyi:LL:7
           |
        LL | class FunctionType:
           |       ^^^^^^^^^^^^
        info: Source
          --> main2.py:LL:35
           |
        LL | a[: <method-wrapper '__call__' of function 'f'>] = f.__call__
           |                                   ^^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:5
          |
        2 | def f(): ...
          |     ^
        info: Source
         --> main2.py:4:45
          |
        4 | a[: <method-wrapper '__call__' of function 'f'>] = f.__call__
          |                                             ^
        ");
    }

    #[test]
    fn test_newtype_inlay_hint() {
        let mut test = inlay_hint_test(
            "
        from typing import NewType

        N = NewType('N', str)

        Y = N",
        );

        assert_snapshot!(test.inlay_hints(), @"

        from typing import NewType

        N[: <NewType pseudo-class 'N'>] = NewType([name=]'N', [tp=]str)

        Y[: <NewType pseudo-class 'N'>] = N
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:7
           |
        LL | class NewType:
           |       ^^^^^^^
        info: Source
          --> main2.py:LL:6
           |
        LL | N[: <NewType pseudo-class 'N'>] = NewType([name=]'N', [tp=]str)
           |      ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:4:1
          |
        4 | N = NewType('N', str)
          | ^
        info: Source
         --> main2.py:4:28
          |
        4 | N[: <NewType pseudo-class 'N'>] = NewType([name=]'N', [tp=]str)
          |                            ^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:24
           |
        LL |     def __init__(self, name: str, tp: Any) -> None: ...  # AnnotationForm
           |                        ^^^^
        info: Source
          --> main2.py:LL:44
           |
        LL | N[: <NewType pseudo-class 'N'>] = NewType([name=]'N', [tp=]str)
           |                                            ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:35
           |
        LL |     def __init__(self, name: str, tp: Any) -> None: ...  # AnnotationForm
           |                                   ^^
        info: Source
          --> main2.py:LL:56
           |
        LL | N[: <NewType pseudo-class 'N'>] = NewType([name=]'N', [tp=]str)
           |                                                        ^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:7
           |
        LL | class NewType:
           |       ^^^^^^^
        info: Source
          --> main2.py:LL:6
           |
        LL | Y[: <NewType pseudo-class 'N'>] = N
           |      ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:4:1
          |
        4 | N = NewType('N', str)
          | ^
        info: Source
         --> main2.py:6:28
          |
        6 | Y[: <NewType pseudo-class 'N'>] = N
          |                            ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        3 |
          - N = NewType('N', str)
        4 + N = NewType('N', tp=str)
        5 |
          |
        ");
    }

    // The hint for `other` should show the field's type without offering to insert it
    // as an annotation, since `<TypeVar instance 'T'>` isn't valid Python syntax.
    #[test]
    fn field_with_typevar_default_has_no_annotation_edit() {
        let test = inlay_hint_test(
            "
            from dataclasses import dataclass, field
            from typing import TypeVar

            T = TypeVar('T')

            @dataclass
            class C:
                item: object = field(default=T)
                <START>other = item<END>
            ",
        );

        let hints = test.collect_hints(&InlayHintSettings::default());
        assert_eq!(hints.len(), 1);
        assert_eq!(
            hints[0].display().to_string(),
            ": dataclasses.Field[<TypeVar instance 'T'>]"
        );
        assert!(hints[0].text_edits.is_empty());
    }

    #[test]
    fn test_meta_typevar_inlay_hint() {
        let mut test = inlay_hint_test(
            "
        def f[T](x: type[T]):
            y = x",
        );

        assert_snapshot!(test.inlay_hints(), @"

        def f[T](x: type[T]):
            y[: type[T@f]] = x
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class type:
           |       ^^^^
        info: Source
          --> main2.py:LL:9
           |
        LL |     y[: type[T@f]] = x
           |         ^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:2:7
          |
        2 | def f[T](x: type[T]):
          |       ^
        info: Source
         --> main2.py:3:14
          |
        3 |     y[: type[T@f]] = x
          |              ^^^
        ");
    }

    #[test]
    fn test_subscripted_protocol_inlay_hint() {
        let mut test = inlay_hint_test(
            "
        from typing import Protocol, TypeVar
        T = TypeVar('T')
        Strange = Protocol[T]",
        );

        assert_snapshot!(test.inlay_hints(), @"

        from typing import Protocol, TypeVar
        T = TypeVar([name=]'T')
        Strange[: <special-form 'typing.Protocol[T]'>] = Protocol[T]
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:13
           |
        LL |             name: str,
           |             ^^^^
        info: Source
          --> main2.py:LL:14
           |
        LL | T = TypeVar([name=]'T')
           |              ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Protocol: type[_Protocol]
           | ^^^^^^^^
        info: Source
          --> main2.py:LL:26
           |
        LL | Strange[: <special-form 'typing.Protocol[T]'>] = Protocol[T]
           |                          ^^^^^^^^^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:1
          |
        3 | T = TypeVar('T')
          | ^
        info: Source
         --> main2.py:4:42
          |
        4 | Strange[: <special-form 'typing.Protocol[T]'>] = Protocol[T]
          |                                          ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        2 | from typing import Protocol, TypeVar
          - T = TypeVar('T')
        3 + T = TypeVar(name='T')
        4 | Strange = Protocol[T]
          |
        ");
    }

    #[test]
    fn test_paramspec_creation_inlay_hint() {
        let mut test = inlay_hint_test(
            "
        from typing import ParamSpec
        P = ParamSpec('P')",
        );

        assert_snapshot!(test.inlay_hints(), @"

        from typing import ParamSpec
        P = ParamSpec([name=]'P')
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:13
           |
        LL |             name: str,
           |             ^^^^
        info: Source
          --> main2.py:LL:16
           |
        LL | P = ParamSpec([name=]'P')
           |                ^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        2 | from typing import ParamSpec
          - P = ParamSpec('P')
        3 + P = ParamSpec(name='P')
          |
        ");
    }

    #[test]
    fn test_typealiastype_creation_inlay_hint() {
        let mut test = inlay_hint_test(
            "
        from typing_extensions import TypeAliasType
        A = TypeAliasType('A', str)",
        );

        assert_snapshot!(test.inlay_hints(), @"

        from typing_extensions import TypeAliasType
        A = TypeAliasType([name=]'A', [value=]str)
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:22
           |
        LL |                 cls, name: str, value: Any, *, type_params: tuple[_TypeParameter, ...] = (), qualname: str | None = None
           |                      ^^^^
        info: Source
          --> main2.py:LL:20
           |
        LL | A = TypeAliasType([name=]'A', [value=]str)
           |                    ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:33
           |
        LL |                 cls, name: str, value: Any, *, type_params: tuple[_TypeParameter, ...] = (), qualname: str | None = None
           |                                 ^^^^^
        info: Source
          --> main2.py:LL:32
           |
        LL | A = TypeAliasType([name=]'A', [value=]str)
           |                                ^^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        2 | from typing_extensions import TypeAliasType
          - A = TypeAliasType('A', str)
        3 + A = TypeAliasType('A', value=str)
          |
        ");
    }

    #[test]
    fn test_typevartuple_creation_inlay_hint() {
        let mut test = inlay_hint_test(
            "
        from typing_extensions import TypeVarTuple
        Ts = TypeVarTuple('Ts')",
        );

        assert_snapshot!(test.inlay_hints(), @"

        from typing_extensions import TypeVarTuple
        Ts = TypeVarTuple([name=]'Ts')
        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:17
           |
        LL |                 name: str,
           |                 ^^^^
        info: Source
          --> main2.py:LL:20
           |
        LL | Ts = TypeVarTuple([name=]'Ts')
           |                    ^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        2 | from typing_extensions import TypeVarTuple
          - Ts = TypeVarTuple('Ts')
        3 + Ts = TypeVarTuple(name='Ts')
          |
        ");
    }

    #[test]
    fn inferred_unknown_type() {
        // We do not suggest edits/imports for ty-internal types (Unknown), even if they are nested.
        let mut test = return_type_hint_test(
            r#"
        def twice(value):
            return [value, value]
        "#,
        );
        assert_snapshot!(test.inlay_hints(), @"

        def twice(value)[ -> list[Unknown]]:
            return [value, value]

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:22
           |
        LL | def twice(value)[ -> list[Unknown]]:
           |                      ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/ty_extensions/_internal.pyi:LL:1
           |
        LL | Unknown: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:27
           |
        LL | def twice(value)[ -> list[Unknown]]:
           |                           ^^^^^^^
        ");

        // We still suggest edits/imports for a user-defined class named Unknown.
        let mut test = return_type_hint_test(
            r#"
        from module import make_unknown

        def custom_unknown():
            return make_unknown()
        "#,
        );
        test.with_extra_file(
            "module.py",
            &dedent(
                r#"
        class Unknown: ...

        def make_unknown() -> Unknown:
            return Unknown()
        "#,
            ),
        );
        assert_snapshot!(test.inlay_hints(), @"

        from module import make_unknown

        def custom_unknown()[ -> Unknown]:
            return make_unknown()

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> module.py:2:7
          |
        2 | class Unknown: ...
          |       ^^^^^^^
        info: Source
         --> main2.py:4:26
          |
        4 | def custom_unknown()[ -> Unknown]:
          |                          ^^^^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        1 |
          - from module import make_unknown
        2 + from module import make_unknown, Unknown
        3 |
          - def custom_unknown():
        4 + def custom_unknown() -> Unknown:
        5 |     return make_unknown()
          |
        ");
    }

    #[test]
    fn typeshed_helper_type() {
        // We do not suggest edits/imports for typeshed-internal types (PathEntryFinderProtocol).
        let mut test = inlay_hint_test(
            r#"
        import pkgutil

        finder = pkgutil.get_importer(path_item=".")
        "#,
        );
        assert_snapshot!(test.inlay_hints(), @r#"

        import pkgutil

        finder[: PathEntryFinderProtocol | None] = pkgutil.get_importer(path_item=".")

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/_typeshed/importlib.pyi:LL:7
           |
        LL | class PathEntryFinderProtocol(Protocol):
           |       ^^^^^^^^^^^^^^^^^^^^^^^
        info: Source
          --> main2.py:LL:10
           |
        LL | finder[: PathEntryFinderProtocol | None] = pkgutil.get_importer(path_item=".")
           |          ^^^^^^^^^^^^^^^^^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/types.pyi:LL:7
           |
        LL | class NoneType:
           |       ^^^^^^^^
        info: Source
          --> main2.py:LL:36
           |
        LL | finder[: PathEntryFinderProtocol | None] = pkgutil.get_importer(path_item=".")
           |                                    ^^^^
        "#);
    }

    #[test]
    fn hover_type_with_top_materialization() {
        let mut test = inlay_hint_test(
            r#"
                from typing import Any
                from ty_extensions import Top

                def f(xyxy: Top[list[Any]]):
                    x = xyxy
                "#,
        );

        assert_snapshot!(test.inlay_hints(), @"

        from typing import Any
        from ty_extensions import Top

        def f(xyxy: Top[list[Any]]):
            x[: Top[list[Any]]] = xyxy

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/ty_extensions/__init__.pyi:LL:1
           |
        LL | Top: _SpecialForm
           | ^^^
        info: Source
          --> main2.py:LL:9
           |
        LL |     x[: Top[list[Any]]] = xyxy
           |         ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:13
           |
        LL |     x[: Top[list[Any]]] = xyxy
           |             ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:7
           |
        LL | class Any:
           |       ^^^
        info: Source
          --> main2.py:LL:18
           |
        LL |     x[: Top[list[Any]]] = xyxy
           |                  ^^^
        ");
    }

    #[test]
    fn test_auto_import_with_qualification_of_names() {
        let mut test = inlay_hint_test(
            "
            import foo

            a = foo.C().foo()
            ",
        );

        test.with_extra_file(
            "foo.py",
            "
            import bar

            class A[T]: ...

            class B[T]: ...

            class C:
                def foo(self) -> B[A[bar.D[int, list[str | A[B[int]]]]]]:
                    raise NotImplementedError
                    ",
        );

        test.with_extra_file(
            "bar.py",
            "
            class D[T, U]: ...
            ",
        );

        assert_snapshot!(test.inlay_hints(), @"

        import foo

        a[: B[A[D[int, list[str | A[B[int]]]]]]] = foo.C().foo()

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> foo.py:6:19
          |
        6 |             class B[T]: ...
          |                   ^
        info: Source
         --> main2.py:4:5
          |
        4 | a[: B[A[D[int, list[str | A[B[int]]]]]]] = foo.C().foo()
          |     ^

        info[inlay-hint-location]: Inlay Hint Target
         --> foo.py:4:19
          |
        4 |             class A[T]: ...
          |                   ^
        info: Source
         --> main2.py:4:7
          |
        4 | a[: B[A[D[int, list[str | A[B[int]]]]]]] = foo.C().foo()
          |       ^

        info[inlay-hint-location]: Inlay Hint Target
         --> bar.py:2:19
          |
        2 |             class D[T, U]: ...
          |                   ^
        info: Source
         --> main2.py:4:9
          |
        4 | a[: B[A[D[int, list[str | A[B[int]]]]]]] = foo.C().foo()
          |         ^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:11
           |
        LL | a[: B[A[D[int, list[str | A[B[int]]]]]]] = foo.C().foo()
           |           ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:16
           |
        LL | a[: B[A[D[int, list[str | A[B[int]]]]]]] = foo.C().foo()
           |                ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:21
           |
        LL | a[: B[A[D[int, list[str | A[B[int]]]]]]] = foo.C().foo()
           |                     ^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> foo.py:4:19
          |
        4 |             class A[T]: ...
          |                   ^
        info: Source
         --> main2.py:4:27
          |
        4 | a[: B[A[D[int, list[str | A[B[int]]]]]]] = foo.C().foo()
          |                           ^

        info[inlay-hint-location]: Inlay Hint Target
         --> foo.py:6:19
          |
        6 |             class B[T]: ...
          |                   ^
        info: Source
         --> main2.py:4:29
          |
        4 | a[: B[A[D[int, list[str | A[B[int]]]]]]] = foo.C().foo()
          |                             ^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:31
           |
        LL | a[: B[A[D[int, list[str | A[B[int]]]]]]] = foo.C().foo()
           |                               ^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        1 + from bar import D
        2 |
        3 | import foo
        4 |
          - a = foo.C().foo()
        5 + a: foo.B[foo.A[D[int, list[str | foo.A[foo.B[int]]]]]] = foo.C().foo()
          |
        ");
    }

    #[test]
    fn test_auto_import_with_update_import_from_statement() {
        let mut test = inlay_hint_test(
            "
            from foo import C

            a = C().foo()
            ",
        );

        test.with_extra_file(
            "foo.py",
            "
            import bar

            class A[T]: ...

            class B[T]: ...

            class C:
                def foo(self) -> B[A[bar.D[int, list[str | A[B[int]]]]]]:
                    raise NotImplementedError
                    ",
        );

        test.with_extra_file(
            "bar.py",
            "
            class D[T, U]: ...
            ",
        );

        assert_snapshot!(test.inlay_hints(), @"

        from foo import C

        a[: B[A[D[int, list[str | A[B[int]]]]]]] = C().foo()

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> foo.py:6:19
          |
        6 |             class B[T]: ...
          |                   ^
        info: Source
         --> main2.py:4:5
          |
        4 | a[: B[A[D[int, list[str | A[B[int]]]]]]] = C().foo()
          |     ^

        info[inlay-hint-location]: Inlay Hint Target
         --> foo.py:4:19
          |
        4 |             class A[T]: ...
          |                   ^
        info: Source
         --> main2.py:4:7
          |
        4 | a[: B[A[D[int, list[str | A[B[int]]]]]]] = C().foo()
          |       ^

        info[inlay-hint-location]: Inlay Hint Target
         --> bar.py:2:19
          |
        2 |             class D[T, U]: ...
          |                   ^
        info: Source
         --> main2.py:4:9
          |
        4 | a[: B[A[D[int, list[str | A[B[int]]]]]]] = C().foo()
          |         ^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:11
           |
        LL | a[: B[A[D[int, list[str | A[B[int]]]]]]] = C().foo()
           |           ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:16
           |
        LL | a[: B[A[D[int, list[str | A[B[int]]]]]]] = C().foo()
           |                ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:21
           |
        LL | a[: B[A[D[int, list[str | A[B[int]]]]]]] = C().foo()
           |                     ^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> foo.py:4:19
          |
        4 |             class A[T]: ...
          |                   ^
        info: Source
         --> main2.py:4:27
          |
        4 | a[: B[A[D[int, list[str | A[B[int]]]]]]] = C().foo()
          |                           ^

        info[inlay-hint-location]: Inlay Hint Target
         --> foo.py:6:19
          |
        6 |             class B[T]: ...
          |                   ^
        info: Source
         --> main2.py:4:29
          |
        4 | a[: B[A[D[int, list[str | A[B[int]]]]]]] = C().foo()
          |                             ^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class int:
           |       ^^^
        info: Source
          --> main2.py:LL:31
           |
        LL | a[: B[A[D[int, list[str | A[B[int]]]]]]] = C().foo()
           |                               ^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        1 + from bar import D
        2 |
          - from foo import C
        3 + from foo import C, B, A
        4 |
          - a = C().foo()
        5 + a: B[A[D[int, list[str | A[B[int]]]]]] = C().foo()
          |
        ");
    }

    #[test]
    fn test_auto_import_symbol_imported_from_different_path() {
        let mut test = inlay_hint_test(
            "
            from foo import D

            class Baz: ...

            a = D(Baz)
            ",
        );

        test.with_extra_file(
            "foo/__init__.py",
            "
            from foo.bar import D
                    ",
        );

        test.with_extra_file(
            "foo/bar.py",
            "
            class D[T]:
                def __init__(self, x: type[T]):
                    pass
            ",
        );

        assert_snapshot!(test.inlay_hints(), @"

        from foo import D

        class Baz: ...

        a[: D[Baz]] = D([x=]Baz)

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> foo/bar.py:2:19
          |
        2 |             class D[T]:
          |                   ^
        info: Source
         --> main2.py:6:5
          |
        6 | a[: D[Baz]] = D([x=]Baz)
          |     ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:4:7
          |
        4 | class Baz: ...
          |       ^^^
        info: Source
         --> main2.py:6:7
          |
        6 | a[: D[Baz]] = D([x=]Baz)
          |       ^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> foo/bar.py:3:36
          |
        3 |                 def __init__(self, x: type[T]):
          |                                    ^
        info: Source
         --> main2.py:6:18
          |
        6 | a[: D[Baz]] = D([x=]Baz)
          |                  ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        5 |
          - a = D(Baz)
        6 + a: D[Baz] = D(x=Baz)
          |
        ");
    }

    #[test]
    fn auto_import_each_hint_independently() {
        // Each hint needs its own imports, even when another hint uses the same types.
        // Repeated types within a hint should only produce one import per symbol.
        let mut test =
            inlay_hint_test("from module import y\nx = (y, 1, y, 1)\nx = (y, 1, y, 1)\n");
        test.with_extra_file(
            "module.py",
            &dedent(
                r#"
        class Y: ...
        y: Y
        "#,
            ),
        );
        let hints = test.collect_hints(&InlayHintSettings::default());

        assert_eq!(hints.len(), 2);
        let source = source_text(&test.db, test.file);
        let edited_sources = hints
            .into_iter()
            .map(|hint| {
                let mut edited = source.as_str().to_string();
                apply_edits(&mut edited, &hint.text_edits);
                edited
            })
            .join("\n");

        assert_snapshot!(edited_sources, @"
        from typing import Literal
        from module import y, Y
        x: tuple[Y, Literal[1], Y, Literal[1]] = (y, 1, y, 1)
        x = (y, 1, y, 1)

        from typing import Literal
        from module import y, Y
        x = (y, 1, y, 1)
        x: tuple[Y, Literal[1], Y, Literal[1]] = (y, 1, y, 1)
        ");
    }

    #[test]
    fn test_auto_import_typing_literal() {
        let mut test = inlay_hint_test(
            r#"
            from typing import Any

            def foo(x: Any):
                a = getattr(x, 'foo', "some")
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        from typing import Any

        def foo(x: Any):
            a[: Any | Literal["some"]] = getattr(x, 'foo', "some")

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:7
           |
        LL | class Any:
           |       ^^^
        info: Source
          --> main2.py:LL:9
           |
        LL |     a[: Any | Literal["some"]] = getattr(x, 'foo', "some")
           |         ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:15
           |
        LL |     a[: Any | Literal["some"]] = getattr(x, 'foo', "some")
           |               ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class str(Sequence[str]):
           |       ^^^
        info: Source
          --> main2.py:LL:23
           |
        LL |     a[: Any | Literal["some"]] = getattr(x, 'foo', "some")
           |                       ^^^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        1 |
          - from typing import Any
        2 + from typing import Any, Literal
        3 |
        4 | def foo(x: Any):
          -     a = getattr(x, 'foo', "some")
        5 +     a: Any | Literal["some"] = getattr(x, 'foo', "some")
          |
        "#);
    }

    #[test]
    fn test_auto_import_other_symbols() {
        let mut test = inlay_hint_test(
            r#"
            from foo import foo

            a = foo()
            "#,
        );

        test.with_extra_file(
            "foo.py",
            r#"
        from typing import TypeVar, Any

        def foo() -> dict[TypeVar, Any] | None: ...
        "#,
        );

        assert_snapshot!(test.inlay_hints(), @"

        from foo import foo

        a[: dict[TypeVar, Any] | None] = foo()

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class dict(MutableMapping[_KT, _VT]):
           |       ^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | a[: dict[TypeVar, Any] | None] = foo()
           |     ^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:7
           |
        LL | class TypeVar:
           |       ^^^^^^^
        info: Source
          --> main2.py:LL:10
           |
        LL | a[: dict[TypeVar, Any] | None] = foo()
           |          ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:7
           |
        LL | class Any:
           |       ^^^
        info: Source
          --> main2.py:LL:19
           |
        LL | a[: dict[TypeVar, Any] | None] = foo()
           |                   ^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/types.pyi:LL:7
           |
        LL | class NoneType:
           |       ^^^^^^^^
        info: Source
          --> main2.py:LL:26
           |
        LL | a[: dict[TypeVar, Any] | None] = foo()
           |                          ^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        1 + from typing import TypeVar
        2 + from typing import Any
        3 |
        4 | from foo import foo
        5 |
          - a = foo()
        6 + a: dict[TypeVar, Any] | None = foo()
          |
        ");
    }

    /// Tests that if we have an inlay hint containing two symbols with the same name
    /// from unimported modules, then we add two `import <module>` statements, and
    /// qualify both symbols (<module1.<symbol1>, <module2.<symbol1>).
    #[test]
    fn test_auto_import_same_name_different_modules_both_qualified() {
        let mut test = inlay_hint_test(
            r#"
            from foo import foo

            a = foo()
            "#,
        );

        test.with_extra_file(
            "foo.py",
            r#"
        import bar
        import baz

        def foo() -> bar.A | baz.A:
            return bar.A()
        "#,
        );

        test.with_extra_file(
            "bar.py",
            r#"
            class A: ...
        "#,
        );

        test.with_extra_file(
            "baz.py",
            r#"
            class A: ...
        "#,
        );

        assert_snapshot!(test.inlay_hints(), @"

        from foo import foo

        a[: bar.A | baz.A] = foo()

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> bar.py:2:19
          |
        2 |             class A: ...
          |                   ^
        info: Source
         --> main2.py:4:5
          |
        4 | a[: bar.A | baz.A] = foo()
          |     ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> baz.py:2:19
          |
        2 |             class A: ...
          |                   ^
        info: Source
         --> main2.py:4:13
          |
        4 | a[: bar.A | baz.A] = foo()
          |             ^^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        1 + import bar
        2 + import baz
        3 |
        4 | from foo import foo
        5 |
          - a = foo()
        6 + a: bar.A | baz.A = foo()
          |
        ");
    }

    /// Tests that if we have an inlay hint containing two symbols with the same name
    /// from two modules, one which is imported already via a "import from" statement,
    /// then we still add two `import <module>` statements.
    ///
    /// We also show here that we don't add repeated import statements.
    #[test]
    fn test_auto_import_same_name_different_modules_one_qualified() {
        let mut test = inlay_hint_test(
            r#"
               from foo import foo
               from bar import B

               a = foo()
               "#,
        );

        test.with_extra_file(
            "foo.py",
            r#"
           import bar
           import baz

           def foo() -> bar.A | baz.A | list[bar.A | baz.A]:
               return bar.A()
           "#,
        );

        test.with_extra_file(
            "bar.py",
            r#"
               class A: ...
               class B: ...
           "#,
        );

        test.with_extra_file(
            "baz.py",
            r#"
               class A: ...
           "#,
        );

        assert_snapshot!(test.inlay_hints(), @"

        from foo import foo
        from bar import B

        a[: bar.A | baz.A | list[bar.A | baz.A]] = foo()

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> bar.py:2:22
          |
        2 |                class A: ...
          |                      ^
        info: Source
         --> main2.py:5:5
          |
        5 | a[: bar.A | baz.A | list[bar.A | baz.A]] = foo()
          |     ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> baz.py:2:22
          |
        2 |                class A: ...
          |                      ^
        info: Source
         --> main2.py:5:13
          |
        5 | a[: bar.A | baz.A | list[bar.A | baz.A]] = foo()
          |             ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:21
           |
        LL | a[: bar.A | baz.A | list[bar.A | baz.A]] = foo()
           |                     ^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> bar.py:2:22
          |
        2 |                class A: ...
          |                      ^
        info: Source
         --> main2.py:5:26
          |
        5 | a[: bar.A | baz.A | list[bar.A | baz.A]] = foo()
          |                          ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> baz.py:2:22
          |
        2 |                class A: ...
          |                      ^
        info: Source
         --> main2.py:5:34
          |
        5 | a[: bar.A | baz.A | list[bar.A | baz.A]] = foo()
          |                                  ^^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        1 + import bar
        2 + import baz
        3 |
        4 | from foo import foo
        5 | from bar import B
        6 |
          - a = foo()
        7 + a: bar.A | baz.A | list[bar.A | baz.A] = foo()
          |
        ");
    }

    /// Tests that if we have an inlay hint containing a symbol that is referenced
    /// in another module, that we qualify the inlay hint symbol with the module name,
    /// so we don't accidentally reference the in scope symbol.
    #[test]
    fn test_auto_import_symbol_in_scope_same_name() {
        let mut test = inlay_hint_test(
            r#"
                from dataclasses import dataclass
                import foo

                class A: ...

                @dataclass
                class B[T]:
                    x: T

                b = B(foo.A())
               "#,
        );

        test.with_extra_file(
            "foo.py",
            r#"
            class A: ...
           "#,
        );

        assert_snapshot!(test.inlay_hints(), @"

        from dataclasses import dataclass
        import foo

        class A: ...

        @dataclass
        class B[T]:
            x: T

        b[: B[A]] = B([x=]foo.A())

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:8:7
          |
        8 | class B[T]:
          |       ^
        info: Source
          --> main2.py:11:5
           |
        11 | b[: B[A]] = B([x=]foo.A())
           |     ^

        info[inlay-hint-location]: Inlay Hint Target
         --> foo.py:2:19
          |
        2 |             class A: ...
          |                   ^
        info: Source
          --> main2.py:11:7
           |
        11 | b[: B[A]] = B([x=]foo.A())
           |       ^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:9:5
          |
        9 |     x: T
          |     ^
        info: Source
          --> main2.py:11:16
           |
        11 | b[: B[A]] = B([x=]foo.A())
           |                ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
           |
        10 |
           - b = B(foo.A())
        11 + b: B[foo.A] = B(x=foo.A())
           |
        ");
    }

    #[test]
    fn test_auto_import_enum_member() {
        let mut test = inlay_hint_test(
            r#"
            from test import Color

            x = Color.RED
            "#,
        );

        test.with_extra_file(
            "test.py",
            r#"
            from enum import Enum

            class Color(Enum):
                RED = 1
                BLUE = 2
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @"

        from test import Color

        x[: Literal[Color.RED]] = Color.RED

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | x[: Literal[Color.RED]] = Color.RED
           |     ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> test.py:4:19
          |
        4 |             class Color(Enum):
          |                   ^^^^^
        info: Source
         --> main2.py:4:13
          |
        4 | x[: Literal[Color.RED]] = Color.RED
          |             ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> test.py:5:17
          |
        5 |                 RED = 1
          |                 ^^^
        info: Source
         --> main2.py:4:19
          |
        4 | x[: Literal[Color.RED]] = Color.RED
          |                   ^^^
        ");
    }

    /// Regression test for astral-sh/ty#3313: applying the inlay hint on `y`
    /// previously added `Inner` to `from module import Outer`, but `Inner` is
    /// a nested class inside `Outer`, not a top-level symbol of `module`.
    #[test]
    fn test_auto_import_nested_class() {
        let mut test = inlay_hint_test(
            r#"
            from module import Outer


            def wrap[T](x: T) -> list[T]:
                return [x]

            y = wrap(Outer.Inner())
            "#,
        );

        test.with_extra_file(
            "module.py",
            r#"
            class Outer:
                class Inner: ...
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @"

        from module import Outer


        def wrap[T](x: T) -> list[T]:
            return [x]

        y[: list[Inner]] = wrap([x=]Outer.Inner())

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/builtins.pyi:LL:7
           |
        LL | class list(MutableSequence[_T]):
           |       ^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | y[: list[Inner]] = wrap([x=]Outer.Inner())
           |     ^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> module.py:3:23
          |
        3 |                 class Inner: ...
          |                       ^^^^^
        info: Source
         --> main2.py:8:10
          |
        8 | y[: list[Inner]] = wrap([x=]Outer.Inner())
          |          ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:5:13
          |
        5 | def wrap[T](x: T) -> list[T]:
          |             ^
        info: Source
         --> main2.py:8:26
          |
        8 | y[: list[Inner]] = wrap([x=]Outer.Inner())
          |                          ^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        7 |
          - y = wrap(Outer.Inner())
        8 + y = wrap(x=Outer.Inner())
          |
        ");
    }

    #[test]
    fn test_auto_import_enum_member_unimported_class() {
        let mut test = inlay_hint_test(
            r#"
            import test

            x = test.Color.RED
            "#,
        );

        test.with_extra_file(
            "test.py",
            r#"
            from enum import Enum

            class Color(Enum):
                RED = 1
                BLUE = 2
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @"

        import test

        x[: Literal[Color.RED]] = test.Color.RED

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
          --> stdlib/typing.pyi:LL:1
           |
        LL | Literal: _SpecialForm
           | ^^^^^^^
        info: Source
          --> main2.py:LL:5
           |
        LL | x[: Literal[Color.RED]] = test.Color.RED
           |     ^^^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> test.py:4:19
          |
        4 |             class Color(Enum):
          |                   ^^^^^
        info: Source
         --> main2.py:4:13
          |
        4 | x[: Literal[Color.RED]] = test.Color.RED
          |             ^^^^^

        info[inlay-hint-location]: Inlay Hint Target
         --> test.py:5:17
          |
        5 |                 RED = 1
          |                 ^^^
        info: Source
         --> main2.py:4:19
          |
        4 | x[: Literal[Color.RED]] = test.Color.RED
          |                   ^^^
        ");
    }

    #[test]
    fn test_auto_import_method_returning_nested_class() {
        let mut test = inlay_hint_test(
            r#"
            from module import Outer

            x = Outer().make()
            "#,
        );

        test.with_extra_file(
            "module.py",
            r#"
            class Outer:
                class Inner: ...

                def make(self) -> "Outer.Inner":
                    return Outer.Inner()
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @"

        from module import Outer

        x[: Inner] = Outer().make()

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> module.py:3:23
          |
        3 |                 class Inner: ...
          |                       ^^^^^
        info: Source
         --> main2.py:4:5
          |
        4 | x[: Inner] = Outer().make()
          |     ^^^^^
        ");
    }

    #[test]
    fn test_auto_import_same_file_method_returning_nested_class() {
        let mut test = inlay_hint_test(
            r#"
            class Outer:
                class Inner: ...

                def make(self) -> "Outer.Inner":
                    return Outer.Inner()

            x = Outer().make()
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @r#"

        class Outer:
            class Inner: ...

            def make(self) -> "Outer.Inner":
                return Outer.Inner()

        x[: Inner] = Outer().make()

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> main.py:3:11
          |
        3 |     class Inner: ...
          |           ^^^^^
        info: Source
         --> main2.py:8:5
          |
        8 | x[: Inner] = Outer().make()
          |     ^^^^^
        "#);
    }

    #[test]
    fn test_auto_import_sibling_in_directory_with_invalid_module_name() {
        let mut test = inlay_hint_test_with_db(
            ty_project::TestDb::new(ProjectMetadata::new("test", SystemPathBuf::from("/"))),
            "daily-report/main.py",
            r#"
            from settings import load_settings

            settings = load_settings()
            "#,
        );

        test.with_extra_file(
            "daily-report/settings.py",
            r#"
class Settings: ...

def load_settings() -> Settings:
    return Settings()
"#,
        );

        assert_snapshot!(test.inlay_hints(), @"

        from settings import load_settings

        settings[: Settings] = load_settings()

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> daily-report/settings.py:2:7
          |
        2 | class Settings: ...
          |       ^^^^^^^^
        info: Source
         --> main2.py:4:12
          |
        4 | settings[: Settings] = load_settings()
          |            ^^^^^^^^
        ");
    }

    #[test]
    fn test_auto_import_sibling_in_directory_with_invalid_module_name_already_imported() {
        let mut test = inlay_hint_test_with_db(
            ty_project::TestDb::new(ProjectMetadata::new("test", SystemPathBuf::from("/"))),
            "daily-report/main.py",
            r#"
            from settings import Settings, load_settings

            settings = load_settings()
            "#,
        );

        test.with_extra_file(
            "daily-report/settings.py",
            r#"
class Settings: ...

def load_settings() -> Settings:
    return Settings()
"#,
        );

        assert_snapshot!(test.inlay_hints(), @"

        from settings import Settings, load_settings

        settings[: Settings] = load_settings()

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> daily-report/settings.py:2:7
          |
        2 | class Settings: ...
          |       ^^^^^^^^
        info: Source
         --> main2.py:4:12
          |
        4 | settings[: Settings] = load_settings()
          |            ^^^^^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> daily-report/main.py:1:1
          |
        3 |
          - settings = load_settings()
        4 + settings: Settings = load_settings()
          |
        ");
    }

    #[test]
    fn test_auto_import_sibling_at_workspace_root() {
        let mut test = inlay_hint_test(
            r#"
            from settings import load_settings

            settings = load_settings()
            "#,
        );

        test.with_extra_file(
            "settings.py",
            r#"
class Settings: ...

def load_settings() -> Settings:
    return Settings()
"#,
        );

        assert_snapshot!(test.inlay_hints(), @"

        from settings import load_settings

        settings[: Settings] = load_settings()

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> settings.py:2:7
          |
        2 | class Settings: ...
          |       ^^^^^^^^
        info: Source
         --> main2.py:4:12
          |
        4 | settings[: Settings] = load_settings()
          |            ^^^^^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> main.py:1:1
          |
        1 |
          - from settings import load_settings
        2 + from settings import load_settings, Settings
        3 |
          - settings = load_settings()
        4 + settings: Settings = load_settings()
          |
        ");
    }

    #[test]
    fn test_auto_import_same_file_in_directory_with_invalid_module_name() {
        let mut test = inlay_hint_test_with_db(
            ty_project::TestDb::new(ProjectMetadata::new("test", SystemPathBuf::from("/"))),
            "daily-report/main.py",
            r#"
            class Settings: ...

            def load_settings() -> Settings:
                return Settings()

            settings = load_settings()
            "#,
        );

        assert_snapshot!(test.inlay_hints(), @"

        class Settings: ...

        def load_settings() -> Settings:
            return Settings()

        settings[: Settings] = load_settings()

        ---------------------------------------------
        info[inlay-hint-location]: Inlay Hint Target
         --> daily-report/main.py:2:7
          |
        2 | class Settings: ...
          |       ^^^^^^^^
        info: Source
         --> main2.py:7:12
          |
        7 | settings[: Settings] = load_settings()
          |            ^^^^^^^^

        ---------------------------------------------
        info[inlay-hint-edit]: Inlay hint edits
        --> daily-report/main.py:1:1
          |
        6 |
          - settings = load_settings()
        7 + settings: Settings = load_settings()
          |
        ");
    }

    struct InlayHintLocationDiagnostic {
        source: FileRange,
        target: FileRange,
    }

    impl InlayHintLocationDiagnostic {
        fn new(source: FileRange, target: &NavigationTarget) -> Self {
            Self {
                source,
                target: FileRange::new(target.file(), target.focus_range()),
            }
        }
    }

    impl IntoDiagnostic for InlayHintLocationDiagnostic {
        fn into_diagnostic(self) -> Diagnostic {
            let mut source = SubDiagnostic::new(SubDiagnosticSeverity::Info, "Source");

            source.annotate(Annotation::primary(
                Span::from(self.source.file()).with_range(self.source.range()),
            ));

            let mut main = Diagnostic::new(
                DiagnosticId::Lint(LintName::of("inlay-hint-location")),
                Severity::Info,
                "Inlay Hint Target".to_string(),
            );

            main.annotate(Annotation::primary(
                Span::from(self.target.file()).with_range(self.target.range()),
            ));

            main.sub(source);

            main
        }
    }

    struct InlayHintEditDiagnostic<'a> {
        file: File,
        first_edit: &'a InlayHintTextEdit,
        rest: &'a [InlayHintTextEdit],
    }

    impl<'a> InlayHintEditDiagnostic<'a> {
        fn new(
            file: File,
            first_edit: &'a InlayHintTextEdit,
            rest: &'a [InlayHintTextEdit],
        ) -> Self {
            Self {
                file,
                first_edit,
                rest,
            }
        }
    }

    impl IntoDiagnostic for InlayHintEditDiagnostic<'_> {
        fn into_diagnostic(self) -> Diagnostic {
            let mut main = Diagnostic::new(
                DiagnosticId::Lint(LintName::of("inlay-hint-edit")),
                Severity::Info,
                "Inlay hint edits".to_string(),
            );

            let mut annotation = Annotation::primary(Span::from(self.file));
            annotation.hide_snippet(true);
            main.annotate(annotation);

            // These fixes aren't actually safe but using `safe` has the benefit over unsafe
            // that it doesn't render a noisy "This is an unsafe fix" note
            let fix = Fix::safe_edits(
                self.first_edit.to_fix_edit(),
                self.rest.iter().map(InlayHintTextEdit::to_fix_edit),
            );

            main.set_fix(fix);

            main
        }
    }

    impl InlayHintTextEdit {
        fn to_fix_edit(&self) -> Edit {
            if self.range.is_empty() {
                Edit::insertion(self.new_text.clone(), self.range.start())
            } else {
                Edit::range_replacement(self.new_text.clone(), self.range)
            }
        }
    }

    fn pytest_inlay_hint_test(source: &str) -> InlayHintTest {
        let db = pytest_cursor_test_builder().build_db_with_site_packages();

        inlay_hint_test_with_db(db, "test_user.py", source)
    }

    fn inlay_hint_test_with_db(
        mut db: ty_project::TestDb,
        file_name: &str,
        source: &str,
    ) -> InlayHintTest {
        const START: &str = "<START>";
        const END: &str = "<END>";

        let source = dedent(source);

        let start = source.find(START);
        let end = source
            .find(END)
            .map(|x| if start.is_some() { x - START.len() } else { x })
            .unwrap_or(source.len());

        let range = TextRange::new(
            TextSize::try_from(start.unwrap_or_default()).unwrap(),
            TextSize::try_from(end).unwrap(),
        );

        let source = source.replace(START, "");
        let source = source.replace(END, "");

        let path = db.project().root(&db).join(file_name);
        db.write_file(&path, source)
            .expect("write to memory file system to be successful");

        let file = system_path_to_file(&db, &path).expect("newly written file to exist");

        let mut insta_settings = insta::Settings::clone_current();
        insta_settings.add_filter(r#"\\(\w\w|\.|")"#, "/$1");

        let insta_settings_guard = insta_settings.bind_to_scope();

        InlayHintTest {
            db,
            file,
            range,
            _insta_settings_guard: insta_settings_guard,
        }
    }
}
