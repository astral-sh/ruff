use ruff_db::files::{File, FilePath, system_path_to_file};
use ruff_db::system::SystemPath;
use ruff_python_stdlib::sys::is_known_standard_library;
use ty_module_resolver::{
    ImportingFile, ModuleName, ResolverEnvironment, resolve_module, resolve_module_confident,
    resolve_real_module, resolve_real_module_confident,
};

use crate::ModuleDb;
use crate::collector::CollectedImport;

/// Collect all imports for a given Python file.
pub(crate) struct Resolver<'a> {
    db: &'a ModuleDb,
    file: Option<File>,
    environment: ResolverEnvironment<'a>,
}

impl<'a> Resolver<'a> {
    /// Initialize a [`Resolver`] with a given [`ModuleDb`].
    pub(crate) fn new(
        db: &'a ModuleDb,
        path: &SystemPath,
        environment: ResolverEnvironment<'a>,
    ) -> Self {
        // If we know the importing file we can potentially resolve more imports
        let file = system_path_to_file(db, path).ok();
        Self {
            db,
            file,
            environment,
        }
    }

    /// Resolve the [`CollectedImport`] into a [`FilePath`].
    pub(crate) fn resolve(&self, import: CollectedImport) -> impl Iterator<Item = &'a FilePath> {
        match import {
            CollectedImport::Import(import) => {
                // Attempt to resolve the module (e.g., given `import foo`, look for `foo`).
                let file = self.resolve_module(&import);

                // If the file is a stub, look for the corresponding source file.
                let source_file = file
                    .is_some_and(|file| file.extension() == Some("pyi"))
                    .then(|| self.resolve_real_module(&import))
                    .flatten();

                std::iter::once(file)
                    .chain(std::iter::once(source_file))
                    .flatten()
            }
            CollectedImport::ImportFrom(import) => {
                // Attempt to resolve the member (e.g., given `from foo import bar`, look for `foo.bar`).
                if let Some(file) = self.resolve_module(&import) {
                    // If the file is a stub, look for the corresponding source file.
                    let source_file = (file.extension() == Some("pyi"))
                        .then(|| self.resolve_real_module(&import))
                        .flatten();

                    return std::iter::once(Some(file))
                        .chain(std::iter::once(source_file))
                        .flatten();
                }

                // Attempt to resolve the module (e.g., given `from foo import bar`, look for `foo`).
                let parent = import.parent();
                let file = parent
                    .as_ref()
                    .and_then(|parent| self.resolve_module(parent));

                // If the file is a stub, look for the corresponding source file.
                let source_file = file
                    .is_some_and(|file| file.extension() == Some("pyi"))
                    .then(|| {
                        parent
                            .as_ref()
                            .and_then(|parent| self.resolve_real_module(parent))
                    })
                    .flatten();

                std::iter::once(file)
                    .chain(std::iter::once(source_file))
                    .flatten()
            }
            CollectedImport::StringImport(import, min_dots) => {
                // Try the full name first, then progressively shorter prefixes.
                // This handles cases like `"a.b.c.MyClass"` where `MyClass` is an
                // attribute of module `a.b.c`, not a submodule.
                let count = import.components().count();
                let (resolved, source_file) = import
                    .ancestors()
                    .take(count.saturating_sub(min_dots))
                    .find_map(|name| {
                        let file = self.resolve_module(&name)?;
                        // If the file is a stub, look for the corresponding source file.
                        if file.extension() == Some("pyi") {
                            Some((Some(file), self.resolve_real_module(&name)))
                        } else {
                            Some((Some(file), None))
                        }
                    })
                    .unwrap_or_default();

                std::iter::once(resolved)
                    .chain(std::iter::once(source_file))
                    .flatten()
            }
        }
    }

    /// Resolves a module name to a module.
    fn resolve_module(&self, module_name: &ModuleName) -> Option<&'a FilePath> {
        let module = match self.file {
            // `ruff_graph` does not vendor typeshed, so a stdlib import such as
            // `typing` cannot resolve to the standard library. Desperate resolution
            // would then treat a namespace-package directory as a search path and
            // match a sibling `typing.py`. Skip that fallback for stdlib names.
            Some(_) if self.is_standard_library_module(module_name) => {
                resolve_module_confident(self.db, self.environment, module_name)?
            }
            Some(file) => resolve_module(
                self.db,
                ImportingFile::File(file, self.environment),
                module_name,
            )?,
            None => resolve_module_confident(self.db, self.environment, module_name)?,
        };
        Some(module.file(self.db)?.path(self.db))
    }

    /// Resolves a module name to a module (stubs not allowed).
    fn resolve_real_module(&self, module_name: &ModuleName) -> Option<&'a FilePath> {
        let module = match self.file {
            // Same stdlib fallback restriction as `resolve_module`.
            Some(_) if self.is_standard_library_module(module_name) => {
                resolve_real_module_confident(self.db, self.environment, module_name)?
            }
            Some(file) => resolve_real_module(
                self.db,
                ImportingFile::File(file, self.environment),
                module_name,
            )?,
            None => resolve_real_module_confident(self.db, self.environment, module_name)?,
        };
        Some(module.file(self.db)?.path(self.db))
    }

    /// Returns `true` if `module_name` is a standard-library module for this resolver's Python version.
    fn is_standard_library_module(&self, module_name: &ModuleName) -> bool {
        is_known_standard_library(
            self.environment.python_version(self.db).minor,
            module_name.first_component(),
        )
    }
}
