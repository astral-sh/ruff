use ruff_db::diagnostic::{Annotation, Diagnostic, DiagnosticId, Span};
use ruff_text_size::TextRange;
use rustc_hash::FxHashSet;
use ty_python_core::ProgramFile;

use crate::Db;
use crate::lint::LintId;
use crate::suppression::suppressions;
use crate::types::{InferredImport, TypeCheckDiagnostics};

use super::imports::collect_imports;
use super::{DependencyProjectKind, PackageName, UNUSED_DEPENDENCY};

/// A PEP 723 requirement and the range of its quoted string in the Python source.
#[derive(Debug, Clone, PartialEq, Eq, get_size2::GetSize)]
pub struct ScriptDependency {
    name: PackageName,
    range: TextRange,
}

impl ScriptDependency {
    pub fn from_requirement(requirement: &str, range: TextRange) -> Option<Self> {
        Some(Self {
            name: PackageName::from_requirement(requirement)?,
            range,
        })
    }
}

pub(crate) fn check_unused_dependencies<'db>(
    db: &'db dyn Db,
    file: ProgramFile<'db>,
    imports: &[InferredImport],
    diagnostics: &mut TypeCheckDiagnostics,
) {
    let source = file.file(db);
    let lint = LintId::of(&UNUSED_DEPENDENCY);
    let Some(severity) = db.rule_selection(source).severity(lint) else {
        return;
    };
    let declarations = db.script_dependencies(source);
    if declarations.is_empty() {
        return;
    }
    let mut unused = unused_dependencies(db, file, imports);
    // uv's metadata can lag behind unsaved edits. Report only the first current
    // declaration of each unused distribution.
    for declaration in declarations {
        let name = declaration.name.as_str();
        if !unused.remove(name) {
            continue;
        }
        let range = declaration.range;
        if let Some(suppression) =
            suppressions(db, file.python_file(db)).find_suppression(range, lint)
        {
            diagnostics.mark_used(suppression.id());
            continue;
        }
        let mut diagnostic = Diagnostic::new(
            DiagnosticId::Lint(UNUSED_DEPENDENCY.name()),
            severity,
            format_args!("Dependency `{name}` is declared but never imported"),
        );
        diagnostic.annotate(Annotation::primary(Span::from(source).with_range(range)));
        diagnostic.set_documentation_url(Some(UNUSED_DEPENDENCY.documentation_url()));
        diagnostics.push(diagnostic);
    }
}

fn unused_dependencies<'db>(
    db: &'db dyn Db,
    script: ProgramFile<'db>,
    script_imports: &[InferredImport],
) -> FxHashSet<&'db str> {
    let Some(metadata) = db.dependency_metadata(script.file(db)) else {
        return FxHashSet::default();
    };
    let Some(project) = metadata.project_for_file(db, script) else {
        return FxHashSet::default();
    };
    if project.kind != DependencyProjectKind::Script || project.dependencies.is_empty() {
        return FxHashSet::default();
    }

    // A declaration may resolve to several versions or sources. Only report it when uv
    // identifies importable modules for every alternative and none of them are used.
    let importable: FxHashSet<_> = metadata.module_owners.values().flatten().collect();
    let dependencies = project.dependencies.iter().filter_map(|id| {
        let distribution = metadata.distributions.get(id)?;
        Some((id, distribution.name.as_str()))
    });
    let mut candidates: FxHashSet<_> = dependencies.clone().map(|(_, name)| name).collect();
    for (id, name) in dependencies {
        if !importable.contains(id) {
            candidates.remove(name);
        }
    }
    if candidates.is_empty() {
        return candidates;
    }

    let imports = collect_imports(db, script, script_imports);
    if imports.incomplete {
        return FxHashSet::default();
    }
    let resolved = imports
        .modules
        .into_iter()
        .flat_map(|module| metadata.import_owners(db, script, module));
    let unresolved = imports
        .unresolved
        .iter()
        .flat_map(|name| metadata.module_owners_for_name(name));
    for owner in resolved.chain(unresolved) {
        if project.dependencies.contains(owner)
            && let Some(distribution) = metadata.distributions.get(owner)
        {
            candidates.remove(distribution.name.as_str());
        }
    }
    candidates
}
