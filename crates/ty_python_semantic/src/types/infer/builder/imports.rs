use ruff_db::diagnostic::{Annotation, Span};
use ruff_db::parsed::parsed_module;
use ruff_python_ast as ast;
use ruff_text_size::{Ranged, TextRange};
use ty_module_resolver::{
    Module, ModuleName, ModuleNameResolutionError, ModuleResolveMode, resolve_module, search_paths,
};

use crate::{
    Db, TypeQualifiers, add_inferred_python_version_hint_to_diagnostic,
    dependency::{DependencyProjectKind, missing_direct_dependency},
    diagnostic::LintEnabled,
    place::{
        Definedness, GlobalDeclarations, Place, PlaceAndQualifiers, Provenance, TypeOrigin,
        implicit_reexport, module_defines_dunder_all, module_may_define_getattr,
    },
    reachability::evaluate_reachability_with_cache,
    types::{
        DeclaredType, ModuleLiteralType, ModuleMemberLookup, Type,
        diagnostic::{
            IMPLICIT_REEXPORT, IMPORT_NOT_FOUND, MISSING_DIRECT_DEPENDENCY, MISSING_MODULE_MEMBER,
            POSSIBLY_MISSING_IMPORT, hint_if_stdlib_attribute_exists_on_other_versions,
            hint_if_stdlib_submodule_exists_on_other_versions,
        },
        infer::TypeInferenceBuilder,
        infer_definition_types,
    },
};
use ty_python_core::{ProgramFile, definition::Definition};

impl<'db, 'ast> TypeInferenceBuilder<'db, 'ast> {
    /// Binds an imported value without declaring its type, while preserving inherited `Final`
    /// metadata.
    ///
    /// An import does not itself constrain later assignments. Retaining the source type and
    /// qualifier for imported `Final` values lets the dedicated use-def queries preserve them
    /// through re-exports and reject later reassignment:
    ///
    /// ```python
    /// # values.py
    /// from typing import Final
    /// VALUE: Final[int] = 1
    ///
    /// # consumer.py
    /// from values import VALUE
    /// VALUE = 2  # invalid-assignment
    /// ```
    fn add_imported_binding(
        &mut self,
        alias: &'ast ast::Alias,
        definition: Definition<'db>,
        ty: Type<'db>,
        qualifiers: TypeQualifiers,
        provenance: Provenance<'db>,
    ) {
        self.add_binding(alias.into(), definition).insert(self, ty);

        if qualifiers.contains(TypeQualifiers::FINAL) {
            self.declarations.insert(
                definition,
                DeclaredType::new(Some(ty), TypeOrigin::Declared, qualifiers)
                    .with_provenance(provenance),
            );
        }
    }

    pub(super) fn infer_import_statement(&mut self, import: &ast::StmtImport) {
        let ast::StmtImport {
            names,
            is_lazy: _,
            range: _,
            node_index: _,
        } = import;

        for alias in names {
            self.infer_definition(alias);
        }
    }

    fn check_direct_dependency(&self, lint: LintEnabled, module: Module<'db>, range: TextRange) {
        if self.in_stub()
            || self.is_in_type_checking_block(self.scope(), range)
            || self
                .settings()
                .replace_imports_with_any
                .matches(module.name(self.db()))
                .is_include()
        {
            return;
        }

        let db = self.db();
        let Some(missing) = missing_direct_dependency(db, self.program_file(), module) else {
            return;
        };

        let Some(builder) = self.context.report_enabled_lint(lint, range) else {
            return;
        };

        let mut diagnostic = builder.into_diagnostic(format_args!(
            "Import of `{}` requires a direct dependency on `{}`",
            module.name(db),
            missing.distribution_name,
        ));
        match missing.project_kind {
            DependencyProjectKind::Project => diagnostic.help(format_args!(
                "Declare `{}` in `project.dependencies` or `project.optional-dependencies` in your `pyproject.toml`",
                missing.distribution_name,
            )),
            DependencyProjectKind::Script => diagnostic.help(format_args!(
                "Declare `{}` in the script's inline `dependencies` metadata",
                missing.distribution_name,
            )),
        }
        if missing.group_dependency {
            diagnostic.info("Dependency groups are only available to non-package files");
        }
        diagnostic.info(match missing.project_kind {
            DependencyProjectKind::Project => {
                "See https://docs.astral.sh/uv/concepts/projects/dependencies/"
            }
            DependencyProjectKind::Script => {
                "See https://docs.astral.sh/uv/guides/scripts/#declaring-script-dependencies"
            }
        });
    }

    /// Returns the file to check when `implicit-reexport` is enabled and the
    /// name comes from another runtime module. Stub lookup already excludes
    /// imports that the stub doesn't explicitly re-export.
    fn reexport_source(&self, module: Module<'db>) -> Option<ProgramFile<'db>> {
        if !self.context.is_lint_enabled(&IMPLICIT_REEXPORT) {
            return None;
        }
        let db = self.db();
        let file = module.file(db)?;
        if file.is_stub(db) || file == self.file() {
            return None;
        }
        Some(
            self.program_environment()
                .program(db)
                .program_file(db, file),
        )
    }

    /// Checks a named import or attribute read without changing its inferred type.
    /// Returns `true` on the first implicit re-export so a union receiver can
    /// stop after one diagnostic.
    ///
    /// ```python
    /// # api.py
    /// from models import User
    ///
    /// # main.py
    /// import api
    /// from api import User  # implicit re-export
    /// user = api.User()     # implicit re-export
    /// ```
    pub(super) fn check_implicit_reexport(
        &self,
        module: Module<'db>,
        name: &ast::Identifier,
        member: Place<'db>,
    ) -> bool {
        let db = self.db();
        if let Some(file) = self.reexport_source(module)
            && let Some(import) = implicit_reexport(db, file, name, member)
        {
            self.report_implicit_reexport(module.name(db), name, name, import);
            return true;
        }
        false
    }

    /// Highlights the use in the importing module and the import that introduced
    /// the name in the exporting module. For `from api import *`, `target` is
    /// the `*` and `name` identifies one implicit re-export it brings into scope.
    fn report_implicit_reexport(
        &self,
        module_name: &ModuleName,
        name: &str,
        target: &ast::Identifier,
        import: Definition<'db>,
    ) {
        let Some(builder) = self.context.report_lint(&IMPLICIT_REEXPORT, target) else {
            return;
        };
        let db = self.db();
        let mut diagnostic = builder.into_diagnostic(format_args!(
            "Module `{module_name}` does not explicitly export `{name}`"
        ));
        if target == "*" {
            diagnostic.set_primary_annotation_message(format_args!(
                "This wildcard import includes `{name}`"
            ));
            diagnostic.help(format_args!(
                "Import the names you need directly or list all public names in `{module_name}.__all__`"
            ));
        } else {
            diagnostic.help(format_args!(
                "Import the name directly from its defining module or add `{name}` to `{module_name}.__all__`"
            ));
        }
        let span = Span::from(import.file(db)).with_range(import_target_range(db, import));
        diagnostic.annotate(Annotation::secondary(span).message("Imported here"));
    }

    fn report_import_not_found(
        &self,
        range: TextRange,
        level: u32,
        module: Option<&str>,
        module_name: Option<&ModuleName>,
    ) {
        let db = self.db();

        if let Some(module_name) = &module_name
            && (self
                .settings()
                .allowed_unresolved_imports
                .matches(module_name)
                .is_include()
                || self
                    .settings()
                    .replace_imports_with_any
                    .matches(module_name)
                    .is_include())
        {
            return;
        }

        let Some(builder) = self.context.report_lint(&IMPORT_NOT_FOUND, range) else {
            return;
        };

        let mut diagnostic = builder.into_diagnostic(format_args!(
            "Cannot resolve imported module `{}`",
            format_import_from_module(level, module)
        ));

        if level == 0 {
            if let Some(module_name) = module_name {
                let resolver_environment = self.program_environment().program(db);
                let typeshed_versions = resolver_environment.search_paths(db).typeshed_versions();

                // Loop over ancestors in case we have info on the parent module but not submodule
                for module_name in module_name.ancestors() {
                    if let Some(version_range) = typeshed_versions.exact(&module_name) {
                        // We know it is a stdlib module on *some* Python versions...
                        let python_version = self.program_environment().python_version(db);
                        if !version_range.contains(python_version) {
                            // ...But not on *this* Python version.
                            diagnostic.info(format_args!(
                                "The stdlib module `{module_name}` is only available on Python {version_range}",
                                version_range = version_range.diagnostic_display(),
                            ));
                            add_inferred_python_version_hint_to_diagnostic(
                                db,
                                self.file(),
                                &mut diagnostic,
                                "resolving modules",
                            );
                            return;
                        }
                        // We found the most precise answer we could, stop searching
                        break;
                    }
                }
            }
        } else {
            let importing_file = self.context.importing_file();
            if let Some(better_level) = (0..level).rev().find(|reduced_level| {
                let Ok(module_name) =
                    ModuleName::from_identifier_parts(db, importing_file, module, *reduced_level)
                else {
                    return false;
                };
                resolve_module(db, importing_file, &module_name).is_some()
            }) {
                diagnostic
                    .help("The module can be resolved if the number of leading dots is reduced");
                diagnostic.help(format_args!(
                    "Did you mean `{}`?",
                    format_import_from_module(better_level, module)
                ));
                diagnostic.set_concise_message(format_args!(
                    "Cannot resolve imported module `{}` - did you mean `{}`?",
                    format_import_from_module(level, module),
                    format_import_from_module(better_level, module)
                ));
            }
        }

        // Add search paths information to the diagnostic
        // Use the same search paths function that is used in actual module resolution
        let verbose = db.verbose();
        let search_paths = search_paths(
            db,
            self.program_environment().resolver_environment(db),
            ModuleResolveMode::Typing,
        );

        diagnostic.info(format_args!(
            "Searched in the following paths during module resolution:"
        ));

        let mut search_paths = search_paths.enumerate().peekable();

        while let Some((index, path)) = search_paths.next() {
            if index > 4 && !verbose && search_paths.peek().is_some() {
                let more = search_paths.count() + 1;
                diagnostic.info(format_args!(
                    "  ... and {more} more paths. Run with `-v` to see all paths."
                ));
                break;
            }
            diagnostic.info(format_args!(
                "  {}. {} ({})",
                index + 1,
                path,
                path.describe_kind()
            ));
        }

        diagnostic.info(
            "make sure your Python environment is properly configured: \
                https://docs.astral.sh/ty/modules/#python-environment",
        );
    }

    pub(super) fn infer_import_definition(
        &mut self,
        alias: &'ast ast::Alias,
        definition: Definition<'db>,
    ) {
        let ast::Alias {
            range: _,
            node_index: _,
            name,
            asname,
        } = alias;

        // The name of the module being imported
        let Some(full_module_name) = ModuleName::new(name) else {
            tracing::debug!("Failed to resolve import due to invalid syntax");
            self.add_binding(alias.into(), definition)
                .insert(self, Type::unknown());
            return;
        };

        if self
            .settings()
            .replace_imports_with_any
            .matches(&full_module_name)
            .is_include()
        {
            self.add_binding(alias.into(), definition)
                .insert(self, Type::any());
            return;
        }

        // Resolve the module being imported.
        let Some(full_module_ty) = self.module_type_from_name(&full_module_name) else {
            self.report_import_not_found(alias.range(), 0, Some(name), Some(&full_module_name));
            self.add_binding(alias.into(), definition)
                .insert(self, Type::unknown());
            return;
        };

        if let Type::ModuleLiteral(module) = full_module_ty
            && let Some(lint) = self.context.enabled_lint(&MISSING_DIRECT_DEPENDENCY)
        {
            self.check_direct_dependency(lint, module.module(self.db()), alias.range());
        }

        let binding_ty = if asname.is_some() {
            // If we are renaming the imported module via an `as` clause, then we bind the resolved
            // module's type to that name, even if that module is nested.
            full_module_ty
        } else if full_module_name.contains('.') {
            // If there's no `as` clause and the imported module is nested, we're not going to bind
            // the resolved module itself into the current scope; we're going to bind the top-most
            // parent package of that module.
            let topmost_parent_name =
                ModuleName::new(full_module_name.components().next().unwrap()).unwrap();
            let Some(topmost_parent_ty) = self.module_type_from_name(&topmost_parent_name) else {
                self.add_binding(alias.into(), definition)
                    .insert(self, Type::unknown());
                return;
            };
            topmost_parent_ty
        } else {
            // If there's no `as` clause and the imported module isn't nested, then the imported
            // module _is_ what we bind into the current scope.
            full_module_ty
        };

        self.add_binding(alias.into(), definition)
            .insert(self, binding_ty);
    }

    pub(super) fn infer_import_from_statement(&mut self, import: &ast::StmtImportFrom) {
        let ast::StmtImportFrom {
            module: _,
            names,
            level: _,
            is_lazy: _,
            range: _,
            node_index: _,
        } = import;

        let module = self.check_import_from_module_is_resolvable(import);
        let import_range = import.module.as_ref().map_or(import.range(), Ranged::range);

        for alias in names {
            if &alias.name == "*" {
                if let Some(module) = module {
                    self.infer_star_import(alias, module);
                    // The dependency matters even when the module exports no names.
                    if let Some(lint) = self.context.enabled_lint(&MISSING_DIRECT_DEPENDENCY) {
                        self.check_direct_dependency(lint, module, import_range);
                    }
                }
                continue;
            }

            self.infer_definition(alias);
        }
    }

    /// Check the bindings introduced by `from module import *`. When checking the scope,
    /// we only need to infer a binding if assigning to the name or calling the module's
    /// `__getattr__` could produce a diagnostic. Name lookups infer the rest on demand.
    fn infer_star_import(&mut self, alias: &ast::Alias, module: Module<'db>) {
        let db = self.db();
        let definitions = self.index.definitions(db, alias);
        if definitions.is_empty() {
            return;
        }

        let env = self.program_environment();
        let infer_all =
            self.region.collects_bindings() || module_may_define_getattr(db, env, module);
        let declarations = GlobalDeclarations::new(db, env);
        let scope = self.scope().file_scope_id(db);
        debug_assert!(scope.is_global());
        let places = self.index.place_table(scope);
        let use_def = self.index.use_def_map(db, scope);

        // Every name imported via `__all__` is explicit, even if the list is computed.
        let mut reexports = self
            .reexport_source(module)
            .filter(|&file| {
                let replacements = &self.settings().replace_imports_with_any;
                !replacements.matches(module.name(db)).is_include()
                    && !module_defines_dunder_all(db, env, file)
            })
            .map(|file| (file, self.import_member_lookup(module)));

        for &definition in definitions {
            let symbol = definition.place(db).expect_symbol();
            let infer = infer_all || declarations.may_declare(places.symbol(symbol));
            if !infer && reexports.is_none() {
                continue;
            }

            let binding = use_def
                .reachable_symbol_bindings(symbol)
                .find(|binding| binding.binding.definition() == Some(definition));
            if let Some(binding) = binding
                && evaluate_reachability_with_cache(
                    db,
                    Some(self.reachability_cache()),
                    use_def.reachability_constraints(),
                    use_def.predicates(),
                    binding.reachability_constraint,
                )
                .is_always_false()
            {
                continue;
            }

            // Report at most one implicit re-export per wildcard import, even for
            // names whose bindings we only infer on demand.
            if let Some((file, lookup)) = reexports
                && let name = places.symbol(symbol).name()
                && let Ok(resolved) = lookup.static_member(db, env, name)
                && let Some(import) = implicit_reexport(db, file, name, resolved.member(db).place)
            {
                self.report_implicit_reexport(module.name(db), name, &alias.name, import);
                reexports = None;
            }

            if infer {
                self.extend_definition(definition, infer_definition_types(db, definition));
            }
        }
    }

    /// Resolve and return the module referred to by the `from` clause of an
    /// [`ast::StmtImportFrom`] node. For `from package import child`, this returns
    /// `package`, not `child`. Relative imports are resolved to an absolute module name.
    ///
    /// Return `None` if the module name is invalid or the module cannot be resolved.
    /// Emit an import-not-found diagnostic for resolution failures; syntax errors are
    /// reported elsewhere.
    fn check_import_from_module_is_resolvable(
        &mut self,
        import_from: &ast::StmtImportFrom,
    ) -> Option<Module<'db>> {
        let ast::StmtImportFrom { module, level, .. } = import_from;

        let db = self.db();

        // For diagnostics, we want to highlight the unresolvable
        // module and not the entire `from ... import ...` statement.
        let module_ref = module
            .as_ref()
            .map(ast::AnyNodeRef::from)
            .unwrap_or_else(|| ast::AnyNodeRef::from(import_from));
        let module = module.as_deref();

        tracing::trace!(
            "Resolving import statement from module `{}` into file `{}`",
            format_import_from_module(*level, module),
            self.file().path(db),
        );
        let importing_file = self.context.importing_file();
        let module_name = ModuleName::from_import_statement(db, importing_file, import_from);

        let module_name = match module_name {
            Ok(module_name) => module_name,
            Err(ModuleNameResolutionError::InvalidSyntax) => {
                tracing::debug!("Failed to resolve import due to invalid syntax");
                // Invalid syntax diagnostics are emitted elsewhere.
                return None;
            }
            Err(ModuleNameResolutionError::TooManyDots) => {
                tracing::debug!(
                    "Relative module resolution `{}` failed: too many leading dots",
                    format_import_from_module(*level, module),
                );
                self.report_import_not_found(module_ref.range(), *level, module, None);
                return None;
            }
            Err(ModuleNameResolutionError::UnknownCurrentModule) => {
                tracing::debug!(
                    "Relative module resolution `{}` failed: could not resolve file `{}` to a module \
                    (try adjusting configured search paths?)",
                    format_import_from_module(*level, module),
                    self.file().path(db)
                );
                self.report_import_not_found(module_ref.range(), *level, module, None);
                return None;
            }
        };

        let resolved = resolve_module(db, importing_file, &module_name);
        if resolved.is_none() {
            self.report_import_not_found(module_ref.range(), *level, module, Some(&module_name));
        }

        resolved
    }

    pub(super) fn infer_import_from_definition(
        &mut self,
        import_from: &ast::StmtImportFrom,
        alias: &'ast ast::Alias,
        definition: Definition<'db>,
    ) {
        let db = self.db();

        let importing_file = self.context.importing_file();
        let Ok(module_name) = ModuleName::from_import_statement(db, importing_file, import_from)
        else {
            self.add_binding(alias.into(), definition)
                .insert(self, Type::unknown());
            return;
        };

        let replacements = &self.settings().replace_imports_with_any;
        if replacements.matches(&module_name).is_include() {
            self.add_binding(alias.into(), definition)
                .insert(self, Type::any());
            return;
        }

        let Some(module) = resolve_module(db, importing_file, &module_name) else {
            self.add_binding(alias.into(), definition)
                .insert(self, Type::unknown());
            return;
        };

        let star_import = definition.kind(db).as_star_import();
        let name: &str = if let Some(star_import) = star_import {
            self.index
                .place_table(self.scope().file_scope_id(db))
                .symbol(star_import.symbol_id())
                .name()
        } else {
            &alias.name.id
        };

        let member = self.resolve_import_from_member(module, alias, name);
        let (ty, provenance) = match member.place {
            Place::Defined(place) => (place.ty, place.provenance),
            Place::Undefined => (Type::unknown(), Provenance::Unknown),
        };

        // Only replace the binding for `from pkg import child` if it imports the submodule
        // `pkg.child`, not a package attribute or an unrelated re-export.
        let imported_module = if let Type::ModuleLiteral(literal) = ty
            && let child = literal.module(db)
            && child.name(db).relative_to(&module_name).as_deref() == Some(name)
        {
            if replacements.matches(child.name(db)).is_include() {
                self.add_binding(alias.into(), definition)
                    .insert(self, Type::any());
                return;
            }
            child
        } else {
            module
        };

        // Check the imported value before assignment recovery can replace its type.
        if star_import.is_none() {
            let dependency_lint = self.context.enabled_lint(&MISSING_DIRECT_DEPENDENCY);
            // A re-exported submodule may already be `Any`. Match its full name
            // before checking either the dependency or the re-export.
            let replaced_submodule = ty == Type::any()
                && (dependency_lint.is_some() || self.context.is_lint_enabled(&IMPLICIT_REEXPORT))
                && ModuleName::new(name).is_some_and(|name| {
                    replacements.matches(&module_name.join(&name)).is_include()
                });
            if !replaced_submodule {
                if let Some(lint) = dependency_lint {
                    // A namespace's children can come from different distributions.
                    let range = import_from
                        .module
                        .as_ref()
                        .map_or(import_from.range(), Ranged::range);
                    self.check_direct_dependency(lint, imported_module, range);
                }
                if imported_module == module {
                    self.check_implicit_reexport(module, &alias.name, member.place);
                }
            }

            // TODO: Consider loading _both_ the attribute and any submodule and unioning them
            // together if the attribute exists but is possibly-unbound.
            if let Place::Defined(place) = member.place
                && place.definedness == Definedness::PossiblyUndefined
                && let Some(builder) = self
                    .context
                    .report_lint(&POSSIBLY_MISSING_IMPORT, ast::AnyNodeRef::Alias(alias))
            {
                builder.into_diagnostic(format_args!(
                    "Member `{name}` of module `{module_name}` may be missing",
                ));
            }
            self.check_deprecated(alias, ty);
        }
        self.add_imported_binding(alias, definition, ty, member.qualifiers, provenance);
    }

    /// Builds the lookup shared by named and wildcard imports. Only packages
    /// with an explicitly imported child can have a member shadowed by that child.
    fn import_member_lookup(&self, module: Module<'db>) -> ModuleMemberLookup<'db> {
        let db = self.db();
        // The index records every ancestor of an explicit import.
        let check_children =
            module.kind(db).is_package() && self.index.imported_modules().contains(module.name(db));
        ModuleMemberLookup {
            module,
            importing_file: check_children.then_some(self.program_file()),
        }
    }

    /// Resolves a name imported by a `from` statement, preferring a submodule over a
    /// package's `__getattr__` fallback when there is no explicit attribute.
    fn resolve_import_from_member(
        &self,
        module: Module<'db>,
        alias: &ast::Alias,
        name: &str,
    ) -> PlaceAndQualifiers<'db> {
        let db = self.db();
        let module_name = module.name(db);
        let module_literal = || {
            let importing_file = module.kind(db).is_package().then_some(self.program_file());
            ModuleLiteralType::new(db, module, importing_file)
        };

        // Avoid looking up attributes on a module if a module imports from itself
        // at the module-global scope, where the import definition itself is one of the
        // bindings for the symbol being looked up, which would cause a query cycle.
        //
        // In nested scopes (e.g. function bodies), the module's global-scope definitions
        // are resolved independently, so there is no cycle risk and the lookup is safe.
        let skip_self_referential_member_lookup =
            Some(self.file()) == module.file(db) && self.scope().file_scope_id(db).is_global();

        // Although it isn't the runtime semantics, we go to some trouble to prioritize a submodule
        // over module `__getattr__`, because that's what other type checkers do.
        let mut from_module_getattr = None;

        // First try loading the requested attribute from the module.
        if !skip_self_referential_member_lookup {
            let lookup = self.import_member_lookup(module);
            let result = lookup.static_member(db, self.program_environment(), name);
            let error = result.err();
            let member = result
                .unwrap_or_else(|error| error.fallback_member(db))
                .member(db);
            if member
                .qualifiers
                .contains(TypeQualifiers::FROM_MODULE_GETATTR)
            {
                from_module_getattr = Some((member, error));
            } else if !member.is_undefined() {
                return member;
            }
        }

        // Member lookup only sees the submodules in the semantic index's `imported_modules`
        // set. The index omits `from` imports: without looking at other files, it can't
        // distinguish attributes from submodules or resolve relative imports. If we didn't
        // find an explicit attribute, try resolving the submodule now.
        let full_submodule_name =
            ModuleName::new(name).map(|final_part| module_name.join(&final_part));
        if let Some(submodule_type) = full_submodule_name
            .as_ref()
            .and_then(|submodule_name| self.module_type_from_name(submodule_name))
        {
            return Place::bound(submodule_type).into();
        }

        if let Some((member, error)) = from_module_getattr {
            if let Some(error) = error {
                error.report_module_getattr_import_diagnostic(
                    &self.context,
                    module_literal(),
                    alias,
                    name,
                );
            }
            return member;
        }

        if &alias.name == "*"
            || self
                .settings()
                .allowed_unresolved_imports
                .matches(full_submodule_name.as_ref().unwrap_or(module_name))
                .is_include()
        {
            return PlaceAndQualifiers::unbound();
        }

        let Some(builder) = self
            .context
            .report_lint(&MISSING_MODULE_MEMBER, ast::AnyNodeRef::Alias(alias))
        else {
            return PlaceAndQualifiers::unbound();
        };

        let mut diagnostic = builder.into_diagnostic(format_args!(
            "Module `{module_name}` has no member `{name}`"
        ));

        let mut submodule_hint_added = false;

        if let Some(full_submodule_name) = full_submodule_name {
            submodule_hint_added = hint_if_stdlib_submodule_exists_on_other_versions(
                db,
                self.file(),
                self.program_environment(),
                &mut diagnostic,
                &full_submodule_name,
                module,
            );
        }

        if !submodule_hint_added {
            hint_if_stdlib_attribute_exists_on_other_versions(
                db,
                self.program_file(),
                diagnostic,
                Type::ModuleLiteral(module_literal()),
                name,
                "resolving imports",
            );
        }

        PlaceAndQualifiers::unbound()
    }

    /// Infer the implicit local definition `x = <module 'whatever.thispackage.x'>` that
    /// `from .x.y import z` or `from whatever.thispackage.x.y` can introduce in `__init__.py(i)`.
    ///
    /// For the definition `z`, see [`TypeInferenceBuilder::infer_import_from_definition`].
    ///
    /// The runtime semantic of this kind of statement is to introduce a variable in the global
    /// scope of this module *the first time it's imported in the entire program*. This
    /// implementation just blindly introduces a local variable wherever the `from..import` is
    /// (if the imports actually resolve).
    ///
    /// That gap between the semantics and implementation are currently the responsibility of the
    /// code that actually creates these kinds of Definitions (so blindly introducing a local
    /// is all we need to be doing here).
    pub(super) fn infer_import_from_submodule_definition(
        &mut self,
        import_from: &'ast ast::StmtImportFrom,
        definition: Definition<'db>,
    ) {
        let db = self.db();
        let importing_file = self.context.importing_file();

        // Get this package's absolute module name by resolving `.`, and make sure it exists
        let Ok(thispackage_name) = ModuleName::package_for_file(db, importing_file) else {
            self.add_binding(import_from.into(), definition)
                .insert(self, Type::unknown());
            return;
        };

        let Some(module) = resolve_module(db, importing_file, &thispackage_name) else {
            self.add_binding(import_from.into(), definition)
                .insert(self, Type::unknown());
            return;
        };

        // We have `from whatever.thispackage.x.y ...` or `from .x.y ...`
        // and we want to extract `x` (to ultimately construct `whatever.thispackage.x`):

        // First we normalize to `whatever.thispackage.x.y`
        let Some(final_part) = ModuleName::from_identifier_parts(
            db,
            importing_file,
            import_from.module.as_deref(),
            import_from.level,
        )
        .ok()
        // `whatever.thispackage.x.y` => `x.y`
        .and_then(|submodule_name| submodule_name.relative_to(&thispackage_name))
        // `x.y` => `x`
        .and_then(|relative_submodule_name| {
            relative_submodule_name
                .components()
                .next()
                .and_then(ModuleName::new)
        }) else {
            self.add_binding(import_from.into(), definition)
                .insert(self, Type::unknown());
            return;
        };

        // `x` => `whatever.thispackage.x`
        let mut full_submodule_name = thispackage_name.clone();
        full_submodule_name.extend(&final_part);

        // Try to actually resolve the import `whatever.thispackage.x`
        if let Some(submodule_type) = self.module_type_from_name(&full_submodule_name) {
            // Success, introduce a binding!
            //
            // We explicitly don't introduce a *declaration* because it's actual ok
            // (and fairly common) to overwrite this import with a function or class
            // and we don't want it to be a type error to do so.
            self.add_binding(import_from.into(), definition)
                .insert(self, submodule_type);
            return;
        }

        // That didn't work, try to produce diagnostics
        self.add_binding(import_from.into(), definition)
            .insert(self, Type::unknown());

        if self
            .settings()
            .allowed_unresolved_imports
            .matches(&full_submodule_name)
            .is_include()
        {
            return;
        }

        let Some(builder) = self.context.report_lint(
            &IMPORT_NOT_FOUND,
            ast::AnyNodeRef::StmtImportFrom(import_from),
        ) else {
            return;
        };

        let mut diagnostic = builder.into_diagnostic(format_args!(
            "Module `{thispackage_name}` has no submodule `{final_part}`"
        ));

        hint_if_stdlib_submodule_exists_on_other_versions(
            self.db(),
            self.file(),
            self.program_environment(),
            &mut diagnostic,
            &full_submodule_name,
            module,
        );
    }
}

/// Returns the range of the import alias in the exporting module. Tracking
/// this query keeps the caller from depending directly on that module's AST.
#[salsa::tracked(returns(copy), heap_size = ruff_memory_usage::heap_size)]
fn import_target_range<'db>(db: &'db dyn Db, import: Definition<'db>) -> TextRange {
    let module = parsed_module(db, import.python_file(db)).load(db);
    import.kind(db).target_range(&module)
}

fn format_import_from_module(level: u32, module: Option<&str>) -> String {
    format!(
        "{}{}",
        ".".repeat(level as usize),
        module.unwrap_or_default()
    )
}
