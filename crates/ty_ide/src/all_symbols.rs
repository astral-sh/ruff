use compact_str::CompactString;
use rayon::prelude::*;
use ruff_db::files::File;
use ruff_text_size::TextRange;
use ty_module_resolver::{Module, all_modules};
use ty_project::{Db, parallel::ParallelIteratorExt};
use ty_python_core::ProgramFile;

use crate::{
    SymbolKind,
    symbols::{ImportedFrom, QueryPattern, SymbolInfo, symbols_for_file_global_only},
};

/// Get all symbols matching the query string.
///
/// Returns symbols from all files in the workspace and dependencies, filtered
/// by the query.
pub fn all_symbols<'db>(
    db: &'db dyn Db,
    importing_from: ProgramFile<'db>,
    query: &QueryPattern,
) -> Vec<AllSymbolInfo<'db>> {
    // If the query is empty, return immediately to avoid expensive file scanning
    if query.will_match_everything() {
        return Vec::new();
    }

    let all_symbols_span = tracing::debug_span!("all_symbols");
    let _span = all_symbols_span.enter();

    let program = importing_from.program(db);
    let resolver_environment = importing_from.resolver_environment(db);

    let results = all_modules(db, resolver_environment)
        .into_par_iter()
        .map_with_db(db, |db, module| {
            let name = module.name(db);

            let is_non_first_party = module.search_path(db).is_none_or(|sp| !sp.is_first_party());

            // Filter out non-first-party test and private modules, while retaining private
            // typeshed packages that are useful when writing type annotations.
            if is_non_first_party
                && (name.is_test_module()
                    || name.is_private() && !module.is_bundled_typing_stub(db))
            {
                return Vec::new();
            }

            let Some(file) = module.file(db) else {
                return Vec::new();
            };
            let program_file = ProgramFile::new(db, file, program);

            let symbols_for_file_span = tracing::debug_span!(
                parent: &all_symbols_span,
                "symbols_for_file_global_only",
                path = %file.path(db),
            );
            let _entered = symbols_for_file_span.entered();

            let module_name = name.as_str();
            let mut symbols = vec![];
            if query.is_match_symbol_name(module_name) {
                symbols.push(AllSymbolInfo::from_module(module_name, module, file));
            }
            for (_, symbol) in symbols_for_file_global_only(db, program_file).search(query) {
                // Test functions (starting with `test_`) in third-party
                // packages are almost never useful to import.
                if is_non_first_party && symbol.name.starts_with("test_") {
                    continue;
                }
                symbols.push(AllSymbolInfo::from_module_member(
                    module_name,
                    symbol,
                    module,
                    file,
                ));
            }
            symbols
        })
        .flat_map_iter(|symbols| symbols)
        .collect();

    let importer = ty_module_resolver::file_to_module(db, importing_from.resolver_file(db));
    merge::merge(db, results, importer.map(|module| module.name(db)))
}

/// Information about a module member. We store its name as part of the qualified name
/// so we can sort by both names without copying the member name or looking up the module.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ModuleMember {
    /// Byte offset of the dot separating the module and member names in `qualified`.
    /// The indexed name for a dotted import can itself contain dots.
    separator: usize,
    kind: SymbolKind,
    deprecated: bool,
    imported_from: Option<ImportedFrom>,
    name_range: TextRange,
    full_range: TextRange,
}

/// A symbol found in the workspace and dependencies, including the
/// file it was found in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllSymbolInfo<'db> {
    /// The module member, or `None` if this symbol is the module itself.
    member: Option<ModuleMember>,
    /// The fully qualified name of this symbol.
    qualified: CompactString,
    /// The module containing the symbol.
    module: Module<'db>,
    /// The file containing the symbol.
    ///
    /// This `File` is guaranteed to be the same
    /// as the `File` underlying `module`.
    file: File,
}

impl<'db> AllSymbolInfo<'db> {
    fn from_module_member(
        module_name: &str,
        symbol: SymbolInfo<'_>,
        module: Module<'db>,
        file: File,
    ) -> AllSymbolInfo<'db> {
        let mut qualified = CompactString::with_capacity(module_name.len() + 1 + symbol.name.len());
        qualified.push_str(module_name);
        qualified.push('.');
        qualified.push_str(&symbol.name);
        AllSymbolInfo {
            member: Some(ModuleMember {
                separator: module_name.len(),
                kind: symbol.kind,
                deprecated: symbol.deprecated,
                imported_from: symbol.imported_from,
                name_range: symbol.name_range,
                full_range: symbol.full_range,
            }),
            qualified,
            module,
            file,
        }
    }

    /// Creates a new symbol referencing an entire module.
    fn from_module(module_name: &str, module: Module<'db>, file: File) -> AllSymbolInfo<'db> {
        AllSymbolInfo {
            member: None,
            qualified: module_name.into(),
            module,
            file,
        }
    }

    /// Returns the member name, or `None` if this symbol is the module itself.
    pub fn name_in_file(&self) -> Option<&str> {
        self.member
            .as_ref()
            .map(|member| &self.qualified[member.separator + 1..])
    }

    /// Returns the fully qualified name for this symbol.
    ///
    /// This includes the full absolute module name for the symbol.
    ///
    /// When this symbol corresponds to a module, then this is
    /// just the full absolute module name itself.
    pub fn qualified(&self) -> &str {
        &self.qualified
    }

    /// Returns the name matched against the query, which is the full
    /// module name for modules and the member name otherwise.
    fn name(&self) -> &str {
        self.name_in_file().unwrap_or_else(|| self.qualified())
    }

    /// Returns the absolute name of the module exporting this symbol.
    fn module_name(&self) -> &str {
        match &self.member {
            Some(member) => &self.qualified[..member.separator],
            None => self.qualified(),
        }
    }

    /// Returns the "kind" of this symbol.
    ///
    /// The kind of a symbol in the context of auto-import is
    /// determined on a best effort basis. It may be imprecise
    /// in some cases, e.g., reporting a module as a variable.
    pub fn kind(&self) -> SymbolKind {
        self.member
            .as_ref()
            .map(|member| member.kind)
            .unwrap_or(SymbolKind::Module)
    }

    /// Returns whether this symbol has a `@deprecated` decorator.
    pub fn deprecated(&self) -> bool {
        self.member.as_ref().is_some_and(|member| member.deprecated)
    }

    /// Returns the module this symbol is exported from.
    pub fn module(&self) -> Module<'db> {
        self.module
    }

    /// Returns the `File` corresponding to the module.
    ///
    /// This is always equivalent to
    /// `AllSymbolInfo::module().file().unwrap()`.
    pub fn file(&self) -> File {
        self.file
    }

    /// Returns the module that this symbol was re-exported from.
    ///
    /// This is only available for symbols that have been imported
    /// into `Self::module()` *and* are determined to be re-exports.
    fn imported_from(&self) -> Option<&str> {
        let import = self.member.as_ref()?.imported_from.as_ref()?;
        Some(import.module_name().as_str())
    }
}

mod merge {
    use rustc_hash::FxHashSet;
    use ty_module_resolver::ModuleName;
    use ty_project::Db;

    use super::AllSymbolInfo;

    /// This merges symbols within a package hierarchy, preferring symbols
    /// in the top-most module for a particular package.
    ///
    /// We follow chains of re-exports with the same name. Each re-export
    /// records the module it was imported from.
    ///
    /// Here's a real example to gain some intuition. The `pandas`
    /// library, as of 2026-01-13, defines its `pandas.read_csv` function
    /// in `pandas.io.parsers.readers`. It is then re-exported in
    /// `pandas.io.parsers`. Then re-exported again in `pandas.io.api`. And
    /// finally re-exported once more in the top-level `pandas` module. We
    /// want to merge all of these into the symbol identified in `pandas`.
    /// The "merge" here mostly just refers to preferring the `SymbolKind`
    /// associated with the original definition and not the re-export.
    /// (Because the `SymbolKind` on a re-export is necessarily imprecise.)
    ///
    /// Ultimately, this is a heuristic, as the following points convey:
    ///
    /// * One thing we specifically and intentionally do not handle here
    ///   is the case where a symbol is re-exported under a different name.
    ///   We could adapt the logic here to deal with that, but at time of
    ///   writing (2026-01-13), it wasn't clear whether we actually want to
    ///   do this or not. We might *want* to include both symbols.
    /// * Another thing we might consider doing differently here is to not
    ///   completely remove symbols deeper in the package hierarchy, and
    ///   instead just expose the fact that they are redundant somehow on
    ///   `AllSymbolInfo`. Then callers (like for completions) might just
    ///   choose to rank the redundant symbols much lower. But for now, we
    ///   just remove them entirely.
    /// * If all re-exports are in other packages, we keep them all. For
    ///   example, if only `pandas` re-exports a symbol from `numpy`, we
    ///   include both and merge the original symbol's metadata into the
    ///   re-export. If there's also a re-export in the original package,
    ///   the shortest path there determines which deeper re-exports we
    ///   drop across all packages.
    pub(super) fn merge<'db>(
        db: &'db dyn Db,
        mut symbols: Vec<AllSymbolInfo<'db>>,
        importer: Option<&ModuleName>,
    ) -> Vec<AllSymbolInfo<'db>> {
        symbols.sort_unstable_by(|s1, s2| cmp(db, s1, s2));

        // Merge adjacent members with the same name. A module is never a
        // re-export and ends the current group, even when its name matches.
        let mut group = Group::default();
        let mut remove = vec![false; symbols.len()];
        let mut remaining = remove.as_mut_slice();
        for members in symbols.chunk_by_mut(|a, b| {
            a.name_in_file()
                .is_some_and(|name| b.name_in_file() == Some(name))
        }) {
            let (flags, rest) = remaining.split_at_mut(members.len());
            if members.len() > 1 {
                group.merge(db, members, flags, importer);
            }
            remaining = rest;
        }

        // Merging only changes the kind and deprecation status. The surviving
        // symbols are still sorted by name, module, and file.
        let mut remove = remove.into_iter();
        symbols.retain(|_| !remove.next().expect("one flag per symbol"));
        symbols
    }

    /// Scratch space for a *candidate* group of symbols that may form a re-export chain.
    ///
    /// The symbols share a name but may be unrelated. Some, all or none of these
    /// symbols may get merged together.
    ///
    /// All indices are relative to the start of the group.
    #[derive(Default)]
    struct Group {
        /// Members introduced by an import.
        reexports: Vec<usize>,
        /// All direct and transitive re-exports of the current definition.
        reachable: FxHashSet<usize>,
        /// Members whose modules we still need to check for re-exports.
        stack: Vec<usize>,
    }

    impl Group {
        /// Merge information into re-exports and mark redundant members for removal.
        /// Even a redundant member can be part of another chain of re-exports.
        fn merge(
            &mut self,
            db: &dyn Db,
            members: &mut [AllSymbolInfo<'_>],
            remove: &mut [bool],
            importer: Option<&ModuleName>,
        ) {
            self.reexports.clear();
            for (i, member) in members.iter().enumerate() {
                if member.imported_from().is_some() {
                    self.reexports.push(i);
                }
            }
            if self.reexports.is_empty() {
                return;
            }

            // A package can import this module before initializing its re-exports.
            // If another source is known, drop the parent and any aliases that
            // depend on it before choosing the shortest remaining public path.
            if let Some(importer) = importer {
                for (i, member) in members.iter().enumerate() {
                    let Some(source) = member.imported_from() else {
                        continue;
                    };
                    // A relative import such as `from . import _impl as Pretty`
                    // refers to this module itself, not another candidate.
                    if source != member.module_name()
                        && importer.starts_with(member.module().name(db))
                        && members.iter().any(|other| other.module_name() == source)
                    {
                        remove[i] = true;
                        self.find_reexports(members, i);
                        self.reachable.iter().for_each(|&j| remove[j] = true);
                    }
                }
                self.reexports.retain(|&i| !remove[i]);
            }

            for origin_index in 0..members.len() {
                let origin = &members[origin_index];
                if origin.imported_from().is_some() {
                    continue;
                }
                self.find_reexports(members, origin_index);
                if self.reachable.is_empty() {
                    continue;
                }

                let origin_module_name = origin.module().name(db);
                let kind = origin.kind();
                let deprecated = origin.deprecated();
                let top = origin_module_name.first_component();
                let mut min_reexport_len = None;
                #[expect(
                    clippy::iter_over_hash_type,
                    reason = "each re-export update is independent and the minimum is commutative"
                )]
                for &reexport_index in &self.reachable {
                    let reexport = &mut members[reexport_index];
                    // Symbol extraction doesn't follow imports, so a re-export often
                    // looks like a variable. Propagate the original kind and deprecation
                    // status even when the re-export is in another package.
                    if let Some(reexport_member) = &mut reexport.member {
                        reexport_member.kind = kind;
                        reexport_member.deprecated = deprecated;
                    }

                    // Only re-exports in the original package set the minimum depth.
                    let reexport_module_name = reexport.module().name(db);
                    if top != reexport_module_name.first_component() {
                        continue;
                    }
                    let len = reexport_module_name.components().count();
                    if min_reexport_len.map(|min| len < min).unwrap_or(true) {
                        min_reexport_len = Some(len);
                    }
                }

                let Some(mut min_reexport_len) = min_reexport_len else {
                    // When we couldn't find *any* other re-exports
                    // within the same package hierarchy as the original
                    // definition, then we're done.
                    continue;
                };
                let origin_len = origin_module_name.components().count();
                min_reexport_len = std::cmp::min(min_reexport_len, origin_len);
                // At this point, we want to keep all symbols that
                // are equivalent to the minimum length we found. This
                // may include or exclude the original definition.
                if origin_len > min_reexport_len {
                    remove[origin_index] = true;
                }
                #[expect(
                    clippy::iter_over_hash_type,
                    reason = "each re-export removal flag is updated independently"
                )]
                for &reexport_index in &self.reachable {
                    let reexport = &members[reexport_index];
                    if reexport.module().name(db).components().count() > min_reexport_len {
                        remove[reexport_index] = true;
                    }
                }
            }
        }

        /// Follow chains of re-exports from the original definition. Use an
        /// explicit stack since the length of a chain depends on user code.
        fn find_reexports(&mut self, members: &[AllSymbolInfo<'_>], origin: usize) {
            self.reachable.clear();

            // Starting from the original definition, find all members of this group
            // imported directly from its module. Repeat for each newly discovered
            // re-export until we've found all transitive re-exports.
            self.stack.push(origin);
            while let Some(index) = self.stack.pop() {
                let module = members[index].module_name();
                for &i in &self.reexports {
                    if members[i].imported_from() == Some(module) && self.reachable.insert(i) {
                        self.stack.push(i);
                    }
                }
            }
        }
    }

    fn cmp<'a>(
        db: &'a dyn Db,
        sym1: &'a AllSymbolInfo<'_>,
        sym2: &'a AllSymbolInfo<'_>,
    ) -> std::cmp::Ordering {
        sym1.name()
            .cmp(sym2.name())
            .then_with(|| sym1.module_name().cmp(sym2.module_name()))
            .then_with(|| sym1.file.path(db).as_str().cmp(sym2.file.path(db).as_str()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::CursorTest;
    use crate::tests::IntoDiagnostic;
    use insta::assert_snapshot;
    use ruff_db::diagnostic::{
        Annotation, Diagnostic, DiagnosticId, LintName, Severity, Span, SubDiagnostic,
        SubDiagnosticSeverity,
    };

    #[test]
    fn internal_import_avoids_parent_reexport() {
        let test = CursorTest::builder()
            .source("pkg/mod.py", "<CURSOR>")
            .source(
                "pkg/__init__.py",
                "from .mod import use\nfrom .impl import zqzqzq as zqzqzq\n",
            )
            .source("pkg/impl.py", "def zqzqzq(): pass\n")
            .build();

        assert_snapshot!(test.all_symbols("zqzqzq"), @"
        info[all-symbols]: AllSymbolInfo
         --> pkg/impl.py:1:5
          |
        1 | def zqzqzq(): pass
          |     ^^^^^^
        info: Function zqzqzq
        ");
    }

    #[test]
    fn internal_import_avoids_transitive_parent_reexport() {
        let test = CursorTest::builder()
            .source("pkg/sub/mod.py", "<CURSOR>")
            .source("pkg/__init__.py", "")
            .source(
                "pkg/sub/__init__.py",
                "from .mod import use\nfrom ..lib.impl import zqzqzq as zqzqzq\n",
            )
            .source("pkg/api.py", "from pkg.sub import zqzqzq as zqzqzq\n")
            .source("pkg/lib/__init__.py", "")
            .source("pkg/lib/impl.py", "def zqzqzq(): pass\n")
            .build();

        assert_snapshot!(test.all_symbols("zqzqzq"), @"
        info[all-symbols]: AllSymbolInfo
         --> pkg/lib/impl.py:1:5
          |
        1 | def zqzqzq(): pass
          |     ^^^^^^
        info: Function zqzqzq
        ");
    }

    #[test]
    fn internal_import_avoids_parent_reexport_from_another_package() {
        let test = CursorTest::builder()
            .source("pkg/mod.py", "<CURSOR>")
            .source(
                "pkg/__init__.py",
                "from .mod import use\nfrom shared.impl import zqzqzq as zqzqzq\n",
            )
            .source("shared/__init__.py", "")
            .source("shared/impl.py", "def zqzqzq(): pass\n")
            .build();

        assert_snapshot!(test.all_symbols("zqzqzq"), @"
        info[all-symbols]: AllSymbolInfo
         --> shared/impl.py:1:5
          |
        1 | def zqzqzq(): pass
          |     ^^^^^^
        info: Function zqzqzq
        ");
    }

    #[test]
    fn relative_module_alias_keeps_its_only_source() {
        let test = CursorTest::builder()
            .source("pkg/mod.py", "<CURSOR>")
            .source(
                "pkg/__init__.py",
                "from . import _impl as Pretty\n__all__ = ['Pretty']\n",
            )
            .source("pkg/_impl.py", "")
            .source("pkg/api.py", "from pkg import Pretty as Pretty\n")
            .build();

        let symbols = test.all_symbols("Pretty");
        assert!(
            symbols.contains("from . import _impl as Pretty"),
            "{symbols}"
        );
    }

    /// Tests that we merge redundant re-exports in a real world use case.
    ///
    /// This mimics how pandas exports `read_csv` in its top-level module
    /// but where it is actually defined in a deeper module. Note though
    /// that we use `zqzqzq` instead of `read_csv` to make our fuzzy query
    /// return only exactly what we care about.
    #[test]
    fn pandas_read_csv_merged_all() {
        let test = CursorTest::builder()
            .source("main.py", "<CURSOR>")
            .source(
                "pandas/__init__.py",
                "
from pandas.io.api import zqzqzq
__all__ = ['zqzqzq']
",
            )
            .source("pandas/io/__init__.py", "")
            .source(
                "pandas/io/api.py",
                "
from pandas.io.parsers import zqzqzq
__all__ = ['zqzqzq']
",
            )
            .source(
                "pandas/io/parsers/__init__.py",
                "
from pandas.io.parsers.readers import zqzqzq
__all__ = ['zqzqzq']
",
            )
            .source(
                "pandas/io/parsers/readers.py",
                "
def zqzqzq():
    pass
",
            )
            .build();

        assert_snapshot!(test.all_symbols("zqzqzq"), @"
        info[all-symbols]: AllSymbolInfo
         --> pandas/__init__.py:2:27
          |
        2 | from pandas.io.api import zqzqzq
          |                           ^^^^^^
        info: Function zqzqzq
        ");
    }

    /// Like `pandas_read_csv_merged_all`, but is a sanity
    /// check that re-exports via a redundant alias work too.
    #[test]
    fn pandas_read_csv_merged_redundant_export() {
        let test = CursorTest::builder()
            .source("main.py", "<CURSOR>")
            .source(
                "pandas/__init__.py",
                "
from pandas.io.api import zqzqzq as zqzqzq
",
            )
            .source("pandas/io/__init__.py", "")
            .source(
                "pandas/io/api.py",
                "
from pandas.io.parsers import zqzqzq as zqzqzq
",
            )
            .source(
                "pandas/io/parsers/__init__.py",
                "
from pandas.io.parsers.readers import zqzqzq as zqzqzq
",
            )
            .source(
                "pandas/io/parsers/readers.py",
                "
def zqzqzq():
    pass
",
            )
            .build();

        assert_snapshot!(test.all_symbols("zqzqzq"), @"
        info[all-symbols]: AllSymbolInfo
         --> pandas/__init__.py:2:37
          |
        2 | from pandas.io.api import zqzqzq as zqzqzq
          |                                     ^^^^^^
        info: Function zqzqzq
        ");
    }

    /// Like `pandas_read_csv_merged_all`, but is a sanity
    /// check that re-exports via a wild card work too.
    #[test]
    fn pandas_read_csv_merged_wildcard() {
        let test = CursorTest::builder()
            .source("main.py", "<CURSOR>")
            .source(
                "pandas/__init__.py",
                "
from pandas.io.api import *
",
            )
            .source("pandas/io/__init__.py", "")
            .source(
                "pandas/io/api.py",
                "
from pandas.io.parsers import *
",
            )
            .source(
                "pandas/io/parsers/__init__.py",
                "
from pandas.io.parsers.readers import *
",
            )
            .source(
                "pandas/io/parsers/readers.py",
                "
def zqzqzq():
    pass
",
            )
            .build();

        assert_snapshot!(test.all_symbols("zqzqzq"), @"
        info[all-symbols]: AllSymbolInfo
         --> pandas/__init__.py:2:27
          |
        2 | from pandas.io.api import *
          |                           ^
        info: Function zqzqzq
        ");

        let symbols = all_symbols(
            &test.db,
            test.program_file(test.cursor.file),
            &QueryPattern::fuzzy("zqzqzq"),
        );
        let member = symbols
            .iter()
            .find_map(|info| info.member.as_ref())
            .expect("wildcard-imported member");
        assert_eq!(member.full_range, member.name_range);
    }

    /// This tests that when we have multiple re-exports
    /// available at the same "module" depth in the same
    /// package, then we include both of them.
    ///
    /// In this test, that's `pandas.io.api.zqzqzq` and
    /// `pandas.io.parsers.zqzqzq`.
    ///
    /// Notice that the original definition,
    /// `pandas.io.parsers.readers.zqzqzq` is excluded
    /// since it is at a deeper level of nesting than
    /// the re-exports.
    #[test]
    fn redundant_reexported_merged_multiple_symbols_retained() {
        let test = CursorTest::builder()
            .source("main.py", "<CURSOR>")
            .source("pandas/__init__.py", "")
            .source("pandas/io/__init__.py", "")
            .source(
                "pandas/io/api.py",
                "
from pandas.io.parsers import zqzqzq
__all__ = ['zqzqzq']
",
            )
            .source(
                "pandas/io/parsers/__init__.py",
                "
from pandas.io.parsers.readers import zqzqzq
__all__ = ['zqzqzq']
",
            )
            .source(
                "pandas/io/parsers/readers.py",
                "
def zqzqzq():
    pass
",
            )
            .build();

        assert_snapshot!(test.all_symbols("zqzqzq"), @"
        info[all-symbols]: AllSymbolInfo
         --> pandas/io/api.py:2:31
          |
        2 | from pandas.io.parsers import zqzqzq
          |                               ^^^^^^
        info: Function zqzqzq

        info[all-symbols]: AllSymbolInfo
         --> pandas/io/parsers/__init__.py:2:39
          |
        2 | from pandas.io.parsers.readers import zqzqzq
          |                                       ^^^^^^
        info: Function zqzqzq
        ");
    }

    /// This test inverts `pandas_read_csv_merged_all` such that
    /// the original definition is at the top-level and the re-exports
    /// are beneath it.
    ///
    /// In this case, we drop all of the re-exports and retain the
    /// original definition (because it is at the top of the package
    /// hierarchy).
    #[test]
    fn redundant_reexported_merged_definition_at_top_level() {
        let test = CursorTest::builder()
            .source("main.py", "<CURSOR>")
            .source(
                "pandas/__init__.py",
                "
def zqzqzq():
    pass
",
            )
            .source("pandas/io/__init__.py", "")
            .source(
                "pandas/io/api.py",
                "
from pandas import zqzqzq
__all__ = ['zqzqzq']
",
            )
            .source(
                "pandas/io/parsers/__init__.py",
                "
from pandas.io.api import zqzqzq
__all__ = ['zqzqzq']
",
            )
            .source(
                "pandas/io/parsers/readers.py",
                "
from pandas.io.parsers import zqzqzq
__all__ = ['zqzqzq']
",
            )
            .build();

        assert_snapshot!(test.all_symbols("zqzqzq"), @"
        info[all-symbols]: AllSymbolInfo
         --> pandas/__init__.py:2:5
          |
        2 | def zqzqzq():
          |     ^^^^^^
        info: Function zqzqzq
        ");
    }

    /// This test ensures that we don't drop re-exports when
    /// their top-level modules are different. That is, we only
    /// consider re-exports redundant when they are within the
    /// same package hierarchy.
    #[test]
    fn redundant_reexported_not_merged_across_top_level_modules() {
        let test = CursorTest::builder()
            .source("main.py", "<CURSOR>")
            .source(
                "pandas/__init__.py",
                "
def zqzqzq():
    pass
",
            )
            .source("sub1/__init__.py", "")
            .source("sub1/sub2/__init__.py", "")
            .source("sub1/sub2/sub3.py", "from pandas import zqzqzq as zqzqzq")
            .build();

        assert_snapshot!(test.all_symbols("zqzqzq"), @"
        info[all-symbols]: AllSymbolInfo
         --> pandas/__init__.py:2:5
          |
        2 | def zqzqzq():
          |     ^^^^^^
        info: Function zqzqzq

        info[all-symbols]: AllSymbolInfo
         --> sub1/sub2/sub3.py:1:30
          |
        1 | from pandas import zqzqzq as zqzqzq
          |                              ^^^^^^
        info: Function zqzqzq
        ");
    }

    /// This test is like `redundant_reexported_not_merged_across_top_level_modules`,
    /// but it includes an additional re-export with a module root
    /// (`sub1`) different from the original definition (`pandas`).
    ///
    /// At time of writing (2026-01-13), the redundant re-exports from
    /// `sub1` are not merged together. Arguably they should be, but it
    /// requires more work to get right.
    #[test]
    fn redundant_reexported_some_merged_across_top_level_modules() {
        let test = CursorTest::builder()
            .source("main.py", "<CURSOR>")
            .source(
                "pandas/__init__.py",
                "
def zqzqzq():
    pass
",
            )
            .source("sub1/__init__.py", "from pandas import zqzqzq as zqzqzq")
            .source("sub1/sub2/__init__.py", "")
            .source("sub1/sub2/sub3.py", "from pandas import zqzqzq as zqzqzq")
            .build();

        assert_snapshot!(test.all_symbols("zqzqzq"), @"
        info[all-symbols]: AllSymbolInfo
         --> pandas/__init__.py:2:5
          |
        2 | def zqzqzq():
          |     ^^^^^^
        info: Function zqzqzq

        info[all-symbols]: AllSymbolInfo
         --> sub1/__init__.py:1:30
          |
        1 | from pandas import zqzqzq as zqzqzq
          |                              ^^^^^^
        info: Function zqzqzq

        info[all-symbols]: AllSymbolInfo
         --> sub1/sub2/sub3.py:1:30
          |
        1 | from pandas import zqzqzq as zqzqzq
          |                              ^^^^^^
        info: Function zqzqzq
        ");
    }

    #[test]
    fn all_symbols_multi_file() {
        // We use odd symbol names here so that we can
        // write queries that target them specifically
        // and (hopefully) nothing else.
        let test = CursorTest::builder()
            .source(
                "utils.py",
                "
def abcdefghijklmnop():
    '''A helpful utility function'''
    pass
",
            )
            .source(
                "models.py",
                "
class Abcdefghijklmnop:
    '''A data model class'''
    def __init__(self):
        pass
",
            )
            .source(
                "constants.py",
                "
ABCDEFGHIJKLMNOP = 'https://api.example.com'
<CURSOR>",
            )
            .build();

        assert_snapshot!(test.all_symbols("acegikmo"), @"
        info[all-symbols]: AllSymbolInfo
         --> constants.py:2:1
          |
        2 | ABCDEFGHIJKLMNOP = 'https://api.example.com'
          | ^^^^^^^^^^^^^^^^
        info: Constant ABCDEFGHIJKLMNOP

        info[all-symbols]: AllSymbolInfo
         --> models.py:2:7
          |
        2 | class Abcdefghijklmnop:
          |       ^^^^^^^^^^^^^^^^
        info: Class Abcdefghijklmnop

        info[all-symbols]: AllSymbolInfo
         --> utils.py:2:5
          |
        2 | def abcdefghijklmnop():
          |     ^^^^^^^^^^^^^^^^
        info: Function abcdefghijklmnop
        ");
    }

    /// Tests that first-party test modules are NOT filtered out.
    /// This ensures developers can still auto-import from their own test code.
    #[test]
    fn first_party_test_modules_not_filtered() {
        let test = CursorTest::builder()
            .source("main.py", "<CURSOR>")
            .source("mypackage/__init__.py", "")
            .source("mypackage/tests/__init__.py", "")
            .source(
                "mypackage/tests/test_utils.py",
                "
def test_helper_xyzxyzxyz():
    '''A test helper function'''
    pass
",
            )
            .build();

        // First-party test symbols should still be available
        // (both test_ prefixed and non-test_ prefixed)
        assert_snapshot!(test.all_symbols("xyzxyzxyz"), @"
        info[all-symbols]: AllSymbolInfo
         --> mypackage/tests/test_utils.py:2:5
          |
        2 | def test_helper_xyzxyzxyz():
          |     ^^^^^^^^^^^^^^^^^^^^^
        info: Function test_helper_xyzxyzxyz
        ");
    }

    /// Tests that test modules and test functions are filtered out from
    /// third-party (site-packages) code.
    #[test]
    fn third_party_test_modules_filtered() {
        let test = CursorTest::builder()
            .with_site_packages()
            .source("main.py", "<CURSOR>")
            // Regular third-party module (should be included)
            .site_packages("thirdparty/__init__.py", "def useful_xyzxyzxyz(): pass")
            // A test module (should be filtered)
            .site_packages("thirdparty/tests/__init__.py", "")
            // Another test module (should also be filtered).
            .site_packages(
                "thirdparty/tests/test_core.py",
                "def check_xyzxyzxyz(): pass",
            )
            // A conftest module (should be filtered)
            .site_packages("thirdparty/conftest.py", "def fixture_xyzxyzxyz(): pass")
            // A module with test_ functions (test_ functions should be filtered)
            .site_packages(
                "thirdparty/utils.py",
                "def helper_xyzxyzxyz(): pass\ndef test_something_xyzxyzxyz(): pass",
            )
            .build();

        assert_snapshot!(test.all_symbols("xyzxyzxyz"), @"
        info[all-symbols]: AllSymbolInfo
         --> site-packages/thirdparty/utils.py:1:5
          |
        1 | def helper_xyzxyzxyz(): pass
          |     ^^^^^^^^^^^^^^^^
        info: Function helper_xyzxyzxyz

        info[all-symbols]: AllSymbolInfo
         --> site-packages/thirdparty/__init__.py:1:5
          |
        1 | def useful_xyzxyzxyz(): pass
          |     ^^^^^^^^^^^^^^^^
        info: Function useful_xyzxyzxyz
        ");
    }

    /// Tests that first-party "private" modules are NOT filtered out.
    /// This ensures developers can still auto-import from their unexported
    /// modules.
    #[test]
    fn first_party_underscore_modules_not_filtered() {
        let test = CursorTest::builder()
            .source("main.py", "<CURSOR>")
            .source("mypackage/__init__.py", "")
            .source("mypackage/_test/__init__.py", "ZQZQZQ = 1")
            .source("mypackage/_tests/__init__.py", "ZQZQZQ = 1")
            .source("mypackage/_testing/__init__.py", "ZQZQZQ = 1")
            .source("mypackage/_foo/__init__.py", "ZQZQZQ = 1")
            .build();

        assert_snapshot!(test.all_symbols("zqzqzq"), @"
        info[all-symbols]: AllSymbolInfo
         --> mypackage/_foo/__init__.py:1:1
          |
        1 | ZQZQZQ = 1
          | ^^^^^^
        info: Constant ZQZQZQ

        info[all-symbols]: AllSymbolInfo
         --> mypackage/_test/__init__.py:1:1
          |
        1 | ZQZQZQ = 1
          | ^^^^^^
        info: Constant ZQZQZQ

        info[all-symbols]: AllSymbolInfo
         --> mypackage/_testing/__init__.py:1:1
          |
        1 | ZQZQZQ = 1
          | ^^^^^^
        info: Constant ZQZQZQ

        info[all-symbols]: AllSymbolInfo
         --> mypackage/_tests/__init__.py:1:1
          |
        1 | ZQZQZQ = 1
          | ^^^^^^
        info: Constant ZQZQZQ
        ");
    }

    /// Tests that non-first-party "private" modules ARE filtered out.
    #[test]
    fn third_party_underscore_modules_are_filtered() {
        let test = CursorTest::builder()
            .with_site_packages()
            .source("main.py", "<CURSOR>")
            .site_packages("thirdparty/__init__.py", "ZQZQZQ = 1")
            .site_packages("thirdparty/_test/__init__.py", "ZQZQZQ = 1")
            .site_packages("thirdparty/_tests/__init__.py", "ZQZQZQ = 1")
            .site_packages("thirdparty/_testing/__init__.py", "ZQZQZQ = 1")
            .site_packages("thirdparty/_foo/__init__.py", "ZQZQZQ = 1")
            .build();

        assert_snapshot!(test.all_symbols("zqzqzq"), @"
        info[all-symbols]: AllSymbolInfo
         --> site-packages/thirdparty/__init__.py:1:1
          |
        1 | ZQZQZQ = 1
          | ^^^^^^
        info: Constant ZQZQZQ
        ");
    }

    impl CursorTest {
        fn all_symbols(&self, query: &str) -> String {
            let symbols = all_symbols(
                &self.db,
                self.program_file(self.cursor.file),
                &QueryPattern::fuzzy(query),
            );

            if symbols.is_empty() {
                return "No symbols found".to_string();
            }

            self.render_diagnostics(symbols)
        }
    }

    impl IntoDiagnostic for AllSymbolInfo<'_> {
        fn into_diagnostic(self) -> Diagnostic {
            let info_text = format!("{} {}", self.kind().to_string(), self.name());
            let sub = SubDiagnostic::new(SubDiagnosticSeverity::Info, info_text);

            let mut main = Diagnostic::new(
                DiagnosticId::Lint(LintName::of("all-symbols")),
                Severity::Info,
                "AllSymbolInfo".to_string(),
            );

            let mut span = Span::from(self.file());
            if let Some(ref member) = self.member {
                span = span.with_range(member.name_range);
            }
            main.annotate(Annotation::primary(span));
            main.sub(sub);

            main
        }
    }
}
