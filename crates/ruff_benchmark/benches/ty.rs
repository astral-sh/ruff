#![allow(clippy::disallowed_names)]
use ruff_benchmark::criterion;
use ruff_benchmark::real_world_projects::{
    InstalledProject, RealWorldProject, TY_ECOSYSTEM_PIN, check_project,
};

use std::cell::LazyCell;
use std::fmt::Write;
use std::ops::Range;

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use itertools::Itertools;
use rustc_hash::FxHashSet;

use ruff_benchmark::TestFile;
use ruff_db::diagnostic::{Diagnostic, DiagnosticId, Severity};
use ruff_db::files::{File, system_path_to_file};
use ruff_db::source::source_text;
use ruff_db::system::{
    DbWithWritableSystem as _, InMemorySystem, MemoryFileSystem, SystemPath, SystemPathBuf,
    TestSystem,
};
use ruff_ranged_value::RangedValue;
use ty_project::metadata::options::{AnalysisOptions, EnvironmentOptions, Options, Rules};
use ty_project::metadata::python_version::SupportedPythonVersion;
use ty_project::metadata::value::RelativePathBuf;
use ty_project::watch::{ChangeEvent, ChangedKind};
use ty_project::{CheckMode, Db, ProjectDatabase, ProjectMetadata, SemanticDb as _};
use ty_python_semantic::lint::Level;

mod ty_shared;

use ty_shared::{
    Case, MicroCaseOptions, setup_micro_case, setup_micro_case_with_options, setup_rayon,
};

struct FileCase {
    db: ProjectDatabase,
    fs: MemoryFileSystem,
    file: File,
    file_path: SystemPathBuf,
}

// "https://raw.githubusercontent.com/python/cpython/8e8a4baf652f6e1cee7acde9d78c4b6154539748/Lib/tomllib";
static TOMLLIB_FILES: [TestFile; 4] = [
    TestFile::new(
        "tomllib/__init__.py",
        include_str!("../resources/tomllib/__init__.py"),
    ),
    TestFile::new(
        "tomllib/_parser.py",
        include_str!("../resources/tomllib/_parser.py"),
    ),
    TestFile::new(
        "tomllib/_re.py",
        include_str!("../resources/tomllib/_re.py"),
    ),
    TestFile::new(
        "tomllib/_types.py",
        include_str!("../resources/tomllib/_types.py"),
    ),
];

/// A structured set of fields we use to do diagnostic comparisons.
///
/// This helps assert benchmark results. Previously, we would compare
/// the actual diagnostic output, but using `insta` inside benchmarks is
/// problematic, and updating the strings otherwise when diagnostic rendering
/// changes is a PITA.
type KeyDiagnosticFields = (
    DiagnosticId,
    Option<&'static str>,
    Option<Range<usize>>,
    &'static str,
    Severity,
);

static EXPECTED_TOMLLIB_DIAGNOSTICS: &[KeyDiagnosticFields] = &[];

fn tomllib_path(file: &TestFile) -> SystemPathBuf {
    SystemPathBuf::from("src").join(file.name())
}

fn setup_tomllib_case() -> FileCase {
    let system = TestSystem::default();
    let fs = system.memory_file_system().clone();

    fs.write_files_all(
        TOMLLIB_FILES
            .iter()
            .map(|file| (tomllib_path(file), file.code().to_string())),
    )
    .unwrap();

    let src_root = SystemPath::new("/src");
    let mut metadata = ProjectMetadata::discover(src_root, &system).unwrap();
    metadata.set_override_options(Options {
        environment: Some(EnvironmentOptions {
            python_version: Some(RangedValue::cli(SupportedPythonVersion::Py312)),
            ..EnvironmentOptions::default()
        }),
        analysis: Some(AnalysisOptions {
            respect_type_ignore_comments: Some(false),
            ..AnalysisOptions::default()
        }),
        ..Options::default()
    });

    let mut db = ProjectDatabase::fallible(metadata, system).unwrap();
    let mut tomllib_files = FxHashSet::default();
    let mut re: Option<File> = None;

    for test_file in &TOMLLIB_FILES {
        let file = system_path_to_file(&db, tomllib_path(test_file)).unwrap();
        if test_file.name().ends_with("_re.py") {
            re = Some(file);
        }
        tomllib_files.insert(file);
    }

    let re = re.unwrap();

    db.set_check_mode(CheckMode::OpenFiles);
    db.project().set_open_files(&mut db, tomllib_files);

    let re_path = re.path(&db).as_system_path().unwrap().to_owned();
    FileCase {
        db,
        fs,
        file: re,
        file_path: re_path,
    }
}

fn benchmark_incremental(criterion: &mut Criterion) {
    fn setup() -> FileCase {
        let case = setup_tomllib_case();

        let result: Vec<_> = case.db.check();

        assert_diagnostics(&case.db, &result, EXPECTED_TOMLLIB_DIAGNOSTICS);

        case.fs
            .write_file_all(
                &case.file_path,
                format!(
                    "{}\n# A comment\n",
                    source_text(&case.db, case.file).as_str()
                ),
            )
            .unwrap();

        case
    }

    fn incremental(case: &mut FileCase) {
        let FileCase { db, .. } = case;

        db.apply_changes(&[ChangeEvent::Changed {
            path: case.file_path.clone(),
            kind: ChangedKind::FileContent,
        }]);

        let result = db.check();

        assert_eq!(result.len(), EXPECTED_TOMLLIB_DIAGNOSTICS.len());
    }

    setup_rayon();

    criterion.bench_function("ty_check_file[incremental]", |b| {
        b.iter_batched_ref(setup, incremental, BatchSize::SmallInput);
    });
}

fn benchmark_cold(criterion: &mut Criterion) {
    setup_rayon();

    criterion.bench_function("ty_check_file[cold]", |b| {
        b.iter_batched_ref(
            setup_tomllib_case,
            |case| {
                let FileCase { db, .. } = case;
                let result: Vec<_> = db.check();

                assert_diagnostics(db, &result, EXPECTED_TOMLLIB_DIAGNOSTICS);
            },
            BatchSize::SmallInput,
        );
    });
}

#[track_caller]
fn assert_diagnostics(db: &dyn Db, diagnostics: &[Diagnostic], expected: &[KeyDiagnosticFields]) {
    let normalized: Vec<_> = diagnostics
        .iter()
        .map(|diagnostic| {
            (
                diagnostic.id(),
                diagnostic
                    .primary_span()
                    .map(|span| span.expect_ty_file())
                    .map(|file| file.path(db).as_str()),
                diagnostic
                    .primary_span()
                    .and_then(|span| span.range())
                    .map(Range::<usize>::from),
                diagnostic.headline_message(),
                diagnostic.severity(),
            )
        })
        .collect();
    assert_eq!(&normalized, expected);
}

fn benchmark_micro_case(criterion: &mut Criterion, name: &str, code: &str) {
    setup_rayon();

    criterion.bench_function(name, |b| {
        b.iter_batched_ref(
            || setup_micro_case(code),
            |case| {
                let Case { db } = case;
                let result = db.check();
                assert_eq!(result.len(), 0);
            },
            BatchSize::SmallInput,
        );
    });
}

/// Shared recursive references should reuse constructor bodies when aliases are unfolded.
fn benchmark_mutually_recursive_aliases(criterion: &mut Criterion) {
    // Cover both sparse and dense references between specialized aliases.
    for (aliases, references) in [(16, 3), (8, 8)] {
        let mut code = String::from("from typing import TypeVar\nT = TypeVar('T')\n");
        for alias in 0..aliases {
            write!(code, "A{alias} = tuple[T").unwrap();
            for target in 0..aliases {
                if (target + aliases - alias) % aliases < references {
                    write!(code, ", 'A{target}[T] | None'").unwrap();
                }
            }
            writeln!(code, "]").unwrap();
        }
        for alias in 0..aliases {
            writeln!(
                code,
                "def inspect_{alias}(value: A{alias}[int]) -> int:\n    return value[0]"
            )
            .unwrap();
        }
        benchmark_micro_case(
            criterion,
            &format!("ty_micro[mutually_recursive_aliases_{aliases}_{references}]"),
            &code,
        );
    }
}

/// Dense recursive definitions should not accumulate obsolete cycle-recovery results.
fn benchmark_dense_recursive_alias_definitions(criterion: &mut Criterion) {
    let aliases = 8;
    let mut code = String::new();
    for alias in 0..aliases {
        write!(code, "A{alias} = tuple[int").unwrap();
        for target in 0..aliases {
            write!(code, ", 'A{target}'").unwrap();
        }
        writeln!(code, "]").unwrap();
    }
    // Only define aliases: using them would also measure recursive unfolding.
    benchmark_micro_case(
        criterion,
        &format!("ty_micro[dense_recursive_alias_definitions_{aliases}]"),
        &code,
    );
}

fn benchmark_many_string_assignments(criterion: &mut Criterion) {
    // This is a micro benchmark, but it is effectively identical to a code sample
    // observed "in the wild":
    let code = "
        def f(x) -> str:
            s = ''
            # Each conditional doubles the size of the union of string literal types,
            # so if we go up to attr10, we have 2**10 = 1024 string literal types
            if x.attr1:
                s += 'attr1'
            if x.attr2:
                s += 'attr2'
            if x.attr3:
                s += 'attr3'
            if x.attr4:
                s += 'attr4'
            if x.attr5:
                s += 'attr5'
            if x.attr6:
                s += 'attr6'
            if x.attr7:
                s += 'attr7'
            if x.attr8:
                s += 'attr8'
            if x.attr9:
                s += 'attr9'
            if x.attr10:
                s += 'attr10'
            # The above checked how fast we are in building the union; this checks how
            # we manage it once it is built. If implemented naively, this has to check
            # each member of the union for compatibility with the Sized protocol.
            if len(s) > 0:
                s = s[:-3]
            return s
    ";

    benchmark_micro_case(criterion, "ty_micro[many_string_assignments]", code);
}

fn benchmark_many_tuple_assignments(criterion: &mut Criterion) {
    // This is a micro benchmark, but it is effectively identical to a code sample
    // observed in https://github.com/astral-sh/ty/issues/362
    let code = "
        def flag() -> bool:
            return True

        t = ()
        if flag():
            t += (1,)
        if flag():
            t += (2,)
        if flag():
            t += (3,)
        if flag():
            t += (4,)
        if flag():
            t += (5,)
        if flag():
            t += (6,)
        if flag():
            t += (7,)
        if flag():
            t += (8,)

        # Perform some kind of operation on the union type
        print(1 in t)
    ";

    benchmark_micro_case(criterion, "ty_micro[many_tuple_assignments]", code);
}

fn benchmark_tuple_implicit_instance_attributes(criterion: &mut Criterion) {
    // This is a regression benchmark for a case that used to hang:
    // https://github.com/astral-sh/ty/issues/765
    let code = "
        from typing import Any

        class A:
            foo: tuple[Any, ...]

        class B(A):
            def __init__(self, parent: 'C', x: tuple[Any]):
                self.foo = parent.foo + x

        class C(A):
            def __init__(self, parent: B, x: tuple[Any]):
                self.foo = parent.foo + x
    ";

    benchmark_micro_case(criterion, "ty_micro[many_tuple_assignments]", code);
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/4466>.
///
/// Uses of empty dictionaries in a nested conditional constrain their initializers. Without
/// normalization, these constraints gain another layer of dictionary types on each cycle iteration.
fn benchmark_recursive_collection_use_constraints(criterion: &mut Criterion) {
    let code = "
        def f(flag: bool):
            x = {}
            y = {}
            return {'a': x, 'b': {'c': y} if flag else {'d': {'e': y}}}
    ";

    benchmark_micro_case(
        criterion,
        "ty_micro[recursive_collection_use_constraints]",
        code,
    );
}

fn benchmark_complex_constrained_attributes_1(criterion: &mut Criterion) {
    setup_rayon();

    // This is a regression benchmark for https://github.com/astral-sh/ty/issues/627.
    // Before this was fixed, the following sample would take >1s to type check.
    let code = "
        class C:
            def f(self: 'C'):
                if isinstance(self.a, str):
                    return

                if isinstance(self.b, str):
                    return
                if isinstance(self.b, str):
                    return
                if isinstance(self.b, str):
                    return
                if isinstance(self.b, str):
                    return
                if isinstance(self.b, str):
                    return
                if isinstance(self.b, str):
                    return
                if isinstance(self.b, str):
                    return
                if isinstance(self.b, str):
                    return
                if isinstance(self.b, str):
                    return
                if isinstance(self.b, str):
                    return
                if isinstance(self.b, str):
                    return
                if isinstance(self.b, str):
                    return
    ";

    criterion.bench_function("ty_micro[complex_constrained_attributes_1]", |b| {
        b.iter_batched_ref(
            || setup_micro_case(code),
            |case| {
                let Case { db } = case;
                let result = db.check();
                assert!(!result.is_empty());
            },
            BatchSize::SmallInput,
        );
    });
}

fn benchmark_complex_constrained_attributes_2(criterion: &mut Criterion) {
    // This is similar to the case above, but now the attributes are actually defined.
    // https://github.com/astral-sh/ty/issues/711
    let code = "
        class C:
            def f(self: 'C'):
                if isinstance(self.a, str):
                    return

                if isinstance(self.b, str):
                    return
                if isinstance(self.b, str):
                    return
                if isinstance(self.b, str):
                    return
                if isinstance(self.b, str):
                    return
                if isinstance(self.b, str):
                    return
                if isinstance(self.b, str):
                    return
                if isinstance(self.b, str):
                    return

                self.a = ''
                self.b = ''
    ";

    benchmark_micro_case(
        criterion,
        "ty_micro[complex_constrained_attributes_2]",
        code,
    );
}

fn benchmark_complex_constrained_attributes_3(criterion: &mut Criterion) {
    // This is a regression test for https://github.com/astral-sh/ty/issues/758
    let code = "
        class GridOut:
            def __init__(self: 'GridOut') -> None:
                self._buffer = b''
                self._position = 0

            def _read_size_or_line(self: 'GridOut', size: int = -1):
                if size > self._position:
                    size = self._position
                    pass
                if size == 0:
                    return bytes()

                while size > 0:
                    if self._buffer:
                        buf = self._buffer
                        self._buffer = b''
                    else:
                        buf = b''

                    if len(buf) > size:
                        self._buffer = buf
                        self._position -= len(self._buffer)
    ";

    benchmark_micro_case(
        criterion,
        "ty_micro[complex_constrained_attributes_3]",
        code,
    );
}

fn benchmark_many_enum_members(criterion: &mut Criterion) {
    const NUM_ENUM_MEMBERS: usize = 512;

    let mut code = "
        from enum import Enum

        class E(Enum):
    "
    .to_string();

    for i in 0..NUM_ENUM_MEMBERS {
        writeln!(
            &mut code,
            "
            m{i} = {i}
            "
        )
        .ok();
    }

    code.push_str(
        "

        print((",
    );

    for i in 0..NUM_ENUM_MEMBERS {
        write!(
            &mut code,
            "
            E.m{i}, "
        )
        .ok();
    }

    code.push_str(
        "
        ))",
    );

    benchmark_micro_case(criterion, "ty_micro[many_enum_members]", &code);
}

/// Each early return excludes the next declared member from the remaining cases.
fn benchmark_str_enum_member_guards(criterion: &mut Criterion) {
    const NUM_MEMBERS: usize = 400;

    let mut code = String::from("from enum import StrEnum\n\nclass Code(StrEnum):\n");
    for index in 0..NUM_MEMBERS {
        writeln!(code, "    M{index} = 'm{index}'").unwrap();
    }
    code.push_str("\ndef dispatch(code: Code) -> int:\n");
    for index in 0..NUM_MEMBERS {
        writeln!(
            code,
            "    if code == Code.M{index}:\n        return {index}"
        )
        .unwrap();
    }

    benchmark_micro_case(criterion, "ty_micro[str_enum_member_guards]", &code);
}

/// Regression benchmark for membership narrowing over a large enum.
///
/// The right-hand-side union should be evaluated one listed member at a time. Evaluating it as a
/// single union expands the complete enum once per function instead.
fn benchmark_large_enum_membership(criterion: &mut Criterion) {
    const NUM_ENUM_MEMBERS: usize = 512;
    const NUM_FUNCTIONS: usize = 128;

    let mut code = "
        from enum import Enum

        class E(Enum):"
        .to_string();

    for i in 0..NUM_ENUM_MEMBERS {
        write!(
            &mut code,
            "
            m{i} = {i}"
        )
        .ok();
    }

    code.push('\n');

    for i in 0..NUM_FUNCTIONS {
        writeln!(
            &mut code,
            "
        def check_{i}(value: E) -> E:
            if value in (E.m0, E.m1):
                return value
            return value"
        )
        .ok();
    }
    code.push('\n');

    benchmark_micro_case(criterion, "ty_micro[large_enum_membership]", &code);
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/3830>.
fn benchmark_narrowed_str_enum_comparison(criterion: &mut Criterion) {
    const NUM_ENUM_MEMBERS: usize = 256;

    let mut code = "
        from enum import StrEnum

        class LargeEnum(StrEnum):"
        .to_string();

    for index in 0..NUM_ENUM_MEMBERS {
        write!(
            &mut code,
            "
            VALUE_{index} = 'value_{index}'"
        )
        .ok();
    }
    code.push_str(
        "

        def compare(left: LargeEnum, right: LargeEnum):
            if right and left != right:
                return
            return left == right",
    );

    benchmark_micro_case(criterion, "ty_micro[narrowed_str_enum_comparison]", &code);
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/4069>.
///
/// Compare a large enum with optional enum fields in a chain of conditions.
fn benchmark_optional_str_enum_comparison(criterion: &mut Criterion) {
    const NUM_ENUM_MEMBERS: usize = 256;

    let mut code = "
        from dataclasses import dataclass
        from enum import StrEnum

        class ModelSlug(StrEnum):
    "
    .to_string();

    for index in 0..NUM_ENUM_MEMBERS {
        writeln!(
            &mut code,
            "
            M{index} = 'm{index}'
            "
        )
        .ok();
    }
    code.push_str(
        "

        @dataclass
        class Category:
            default_model: ModelSlug | None = None
            browsing_model: ModelSlug | None = None
            code_interpreter_model: ModelSlug | None = None
            plugins_model: ModelSlug | None = None
            dalle_model: ModelSlug | None = None


        def belongs(slug: ModelSlug, category: Category) -> bool:
            return (
                category.default_model == slug
                or category.browsing_model == slug
                or category.code_interpreter_model == slug
                or category.plugins_model == slug
                or category.dalle_model == slug
            )
        ",
    );

    benchmark_micro_case(criterion, "ty_micro[optional_str_enum_comparison]", &code);
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/5206>.
///
/// Calling `.lower()` prevents ty from ruling out aliases. Building a union of
/// exclusions for `text` used to require comparing every pair of enum members.
fn benchmark_str_enum_exclusions(criterion: &mut Criterion) {
    let mut code = String::from("from enum import StrEnum\n\nclass Code(StrEnum):\n");
    for index in 0..256 {
        writeln!(code, "    M{index} = 'M{index}'.lower()").ok();
    }
    code.push_str(
        "
def unmatched(code: Code, text: str) -> str | None:
    if code == text:
        return None
    return text
",
    );

    benchmark_micro_case(criterion, "ty_micro[str_enum_exclusions]", &code);
}

/// Compare an enum with the union of strings inferred for its members' values.
fn benchmark_str_enum_value_comparison(criterion: &mut Criterion) {
    let mut code = String::from("from enum import StrEnum\n\nclass Code(StrEnum):\n");
    for index in 0..256 {
        writeln!(code, "    M{index} = 'm{index}'").unwrap();
    }
    code.push_str(
        "
def match_code(code: Code, other: Code) -> Code | None:
    if code == other.value:
        return code
    return None
",
    );

    benchmark_micro_case(criterion, "ty_micro[str_enum_value_comparison]", &code);
}

/// Ensure explicit enum-literal unions are compared as value sets, not member pairs.
fn benchmark_enum_literal_union_comparison(criterion: &mut Criterion) {
    const NUM_ENUM_MEMBERS: usize = 256;

    let mut code = "
        from enum import StrEnum
        from typing import Literal

        class LargeEnum(StrEnum):
    "
    .to_string();

    for index in 0..NUM_ENUM_MEMBERS {
        writeln!(
            &mut code,
            "
            VALUE_{index} = 'value_{index}'
            "
        )
        .ok();
    }

    code.push_str(
        "
        Left = Literal[
        ",
    );

    for index in 0..NUM_ENUM_MEMBERS / 2 {
        writeln!(
            &mut code,
            "
            LargeEnum.VALUE_{index},"
        )
        .ok();
    }

    code.push_str(
        "
        ]

        Right = Literal[
        ",
    );

    for index in NUM_ENUM_MEMBERS / 2..NUM_ENUM_MEMBERS {
        writeln!(
            &mut code,
            "
            LargeEnum.VALUE_{index},"
        )
        .ok();
    }

    code.push_str(
        "
        ]

        def compare(left: Left, right: Right):
            return left == right
        ",
    );

    benchmark_micro_case(criterion, "ty_micro[enum_literal_union_comparison]", &code);
}

/// Ensure the comparison profile is reused instead of scanning every member per expression.
fn benchmark_repeated_str_enum_comparisons(criterion: &mut Criterion) {
    const NUM_ENUM_MEMBERS: usize = 1_024;
    const NUM_COMPARISONS: usize = 1_000;

    let mut code = "
        from enum import StrEnum

        class LargeEnum(StrEnum):
    "
    .to_string();

    for index in 0..NUM_ENUM_MEMBERS {
        writeln!(
            &mut code,
            "
            VALUE_{index} = 'value_{index}'
            "
        )
        .ok();
    }

    code.push_str(
        "

        def compare(left: LargeEnum, right: LargeEnum):
        ",
    );

    for _ in 0..NUM_COMPARISONS {
        code.push_str(
            "
            left == right
            ",
        );
    }

    benchmark_micro_case(criterion, "ty_micro[repeated_str_enum_comparisons]", &code);
}

/// Ensure comparison constraints between two large scalar enums do not compare every member pair.
fn benchmark_cross_str_enum_comparison(criterion: &mut Criterion) {
    const NUM_ENUM_MEMBERS: usize = 256;

    let mut code = "
        from enum import StrEnum
    "
    .to_string();

    for side in ["Left", "Right"] {
        writeln!(
            &mut code,
            "
        class {side}(StrEnum):"
        )
        .ok();

        for index in 0..NUM_ENUM_MEMBERS {
            writeln!(
                &mut code,
                "
            VALUE_{index} = 'value_{index}'
            "
            )
            .ok();
        }
    }

    code.push_str(
        "

        def compare(left: Left, right: Right):
            if left != right:
                return
            return left == right
        ",
    );

    benchmark_micro_case(criterion, "ty_micro[cross_str_enum_comparison]", &code);
}

/// Ensure comparisons of unions spanning several scalar enum classes avoid member-pair expansion.
fn benchmark_mixed_str_enum_comparison(criterion: &mut Criterion) {
    const NUM_ENUM_CLASSES: usize = 8;
    const NUM_ENUM_MEMBERS: usize = 32;

    let mut code = "
        from enum import StrEnum
    "
    .to_string();

    for side in ["Left", "Right"] {
        for class_index in 0..NUM_ENUM_CLASSES {
            writeln!(
                &mut code,
                "
        class {side}{class_index}(StrEnum):"
            )
            .ok();

            for member_index in 0..NUM_ENUM_MEMBERS {
                writeln!(
                    &mut code,
                    "
            VALUE_{member_index} = 'class_{class_index}_value_{member_index}'"
                )
                .ok();
            }
        }
    }

    let class_union = |side| {
        (0..NUM_ENUM_CLASSES)
            .map(|index| format!("{side}{index}"))
            .join(" | ")
    };

    writeln!(
        &mut code,
        "
        def compare(left: {}, right: {}):
            if left != right:
                return
            return left == right",
        class_union("Left"),
        class_union("Right"),
    )
    .ok();

    benchmark_micro_case(criterion, "ty_micro[mixed_str_enum_comparison]", &code);
}

/// Each half has 1,296 possible spellings. The final addition widens to `str` long before
/// it would need to construct all 1,679,616 four-character codes.
fn benchmark_string_literal_concatenation(criterion: &mut Criterion) {
    let symbols = ('0'..='9')
        .chain('A'..='Z')
        .map(|symbol| format!("'{symbol}'"))
        .join(", ");
    let code = format!(
        "
        from typing import Literal

        Symbol = Literal[{symbols}]

        def code(a: Symbol, b: Symbol, c: Symbol, d: Symbol) -> str:
            return (a + b) + (c + d)
        "
    );
    benchmark_micro_case(criterion, "ty_micro[string_literal_concatenation]", &code);
}

/// Encoding four base-48 digits gives more than five million possible integers.
fn benchmark_integer_literal_arithmetic(criterion: &mut Criterion) {
    let digits = (0..48).join(", ");
    let code = format!(
        "
        from typing import Literal

        Digit = Literal[{digits}]

        def encode(a: Digit, b: Digit, c: Digit, d: Digit) -> int:
            high = a * 48 + b
            low = c * 48 + d
            return high * (48 * 48) + low
        "
    );
    benchmark_micro_case(criterion, "ty_micro[integer_literal_arithmetic]", &code);
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/4924>.
fn benchmark_string_literal_union_comparison(criterion: &mut Criterion) {
    const NUM_MEMBERS: usize = 400;
    let literal_members = |start| {
        (start..start + NUM_MEMBERS)
            .map(|index| format!("'k{index}'"))
            .join(", ")
    };
    let members = literal_members(0);
    let other_members = literal_members(NUM_MEMBERS / 2);
    let overlapping_generator_filter = format!(
        "
        OtherKind = Literal[{other_members}]

        class Target:
            kind: OtherKind

        def find(items: list[Item], target: Target) -> str | None:
            return next((item.kind for item in items if item.kind == target.kind), None)
        "
    );
    // One mixed set exercises both literal lookups and the fallback comparison with `str`.
    let mixed_membership = format!(
        "
        def contains(item: Item, extra: str) -> bool:
            return item.kind in {{{other_members}, extra}}
        "
    );

    for (name, body) in [
        (
            "equality",
            "
        def compare(left: Item, right: Item) -> bool:
            return left.kind == right.kind
            ",
        ),
        (
            "generator_filter",
            "
        def find(items: list[Item], target: Item) -> Item | None:
            return next((item for item in items if item.kind == target.kind), None)
            ",
        ),
        (
            "overlapping_generator_filter",
            overlapping_generator_filter.as_str(),
        ),
        ("mixed_membership", mixed_membership.as_str()),
    ] {
        let code = format!(
            "
        from typing import Literal

        Kind = Literal[{members}]

        class Item:
            kind: Kind
        {body}"
        );
        benchmark_micro_case(
            criterion,
            &format!("ty_micro[string_literal_union_{name}_{NUM_MEMBERS}]"),
            &code,
        );
    }
}

/// Micro-benchmark that tests our performance when slicing and unpacking
/// a very large tuple that has many varied literal strings inside it.
///
/// Adapted from <https://github.com/MMD-Blender/blender_mmd_tools/blob/6ae13d6039763b6813832622c13da464983e93b3/mmd_tools/m17n.py>
fn benchmark_very_large_tuple(criterion: &mut Criterion) {
    /// Number of entries in the tuple -- must be >64 to trigger the literal-promotion optimization
    const NUM_ENTRIES: usize = 65;

    let mut code = "
        translations_tuple = ("
        .to_string();

    for i in 0..NUM_ENTRIES {
        writeln!(
            &mut code,
            "
            (('*', 'Description {i}'), (('ref.path.{i}',), ()), ('ja_JP', '翻訳{i}', (False, ())), ('zh_HANS', '翻译{i}', (False, ()))),"
        )
        .ok();
    }

    code.push_str(
        "
        )
        ",
    );

    // This slice operation (msg[2:]) is what triggers the expensive type inference:
    // ty must compute the union of all possible slice results.
    code.push_str(
        "
        for msg in translations_tuple:
            for lang, trans, (is_fuzzy, comments) in msg[2:]:
                pass
        ",
    );

    benchmark_micro_case(criterion, "ty_micro[very_large_tuple]", &code);
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/4883>.
/// Each tuple contains two elements of the same type. Comparing both pairs independently doubles
/// the work at each level.
fn benchmark_nested_tuple_comparison(criterion: &mut Criterion) {
    const DEPTH: usize = 12;
    let mut code = String::from("type T0 = tuple[int]\n");
    for level in 1..=DEPTH {
        let previous = level - 1;
        writeln!(&mut code, "type T{level} = tuple[T{previous}, T{previous}]").ok();
    }
    writeln!(
        &mut code,
        "\ndef compare(a: T{DEPTH}, b: T{DEPTH}) -> bool:\n    return a == b"
    )
    .ok();

    benchmark_micro_case(criterion, "ty_micro[nested_tuple_comparison_eq_12]", &code);
}

fn benchmark_many_enum_members_2(criterion: &mut Criterion) {
    const NUM_ENUM_MEMBERS: usize = 48;

    let mut code = "
        from enum import Enum
        from typing_extensions import assert_never

        class E(Enum):
    "
    .to_string();

    for i in 0..NUM_ENUM_MEMBERS {
        writeln!(
            &mut code,
            "
            m{i} = {i}
            "
        )
        .ok();
    }

    code.push_str(
        "
            def method(self):
                match self:",
    );

    for i in 0..NUM_ENUM_MEMBERS {
        write!(
            &mut code,
            "
                    case E.m{i}:
                        pass"
        )
        .ok();
    }

    code.push_str(
        "
                    case _:
                        assert_never(self)",
    );

    benchmark_micro_case(criterion, "ty_micro[many_enum_members_2]", &code);
}

/// Regression benchmark for protocol-to-protocol non-assignability when the target protocol
/// has one more member than the source protocol.
///
/// Without the member-count gate, repeated return-type checks spend time comparing every shared
/// protocol member before eventually failing on the missing one.
fn benchmark_many_protocol_members_mismatch(criterion: &mut Criterion) {
    const NUM_MEMBERS: usize = 800;
    const NUM_FUNCTIONS: usize = 400;

    setup_rayon();

    let mut code = "
        from typing import Protocol

        class Small(Protocol):"
        .to_string();

    for i in 0..NUM_MEMBERS {
        write!(
            &mut code,
            "
            member_{i}: int"
        )
        .ok();
    }

    code.push_str(
        "

        class Big(Protocol):",
    );

    for i in 0..=NUM_MEMBERS {
        write!(
            &mut code,
            "
            member_{i}: int"
        )
        .ok();
    }

    code.push('\n');
    for i in 0..NUM_FUNCTIONS {
        writeln!(
            &mut code,
            "
        def check_{i}(value: Small) -> Big:
            return value"
        )
        .ok();
    }
    code.push('\n');

    criterion.bench_function("ty_micro[many_protocol_members_mismatch]", |b| {
        b.iter_batched_ref(
            || setup_micro_case(&code),
            |case| {
                let Case { db } = case;
                let result = db.check();
                assert_eq!(result.len(), NUM_FUNCTIONS);
            },
            BatchSize::SmallInput,
        );
    });
}

/// Each call copies the same schema and overrides a different field. Interning a new
/// schema for each override retains a quadratic number of fields.
fn benchmark_typed_dict_copy_with_overrides(criterion: &mut Criterion) {
    const FIELDS: usize = 256;

    let mut code =
        "from typing import TypedDict\n\nclass Row(TypedDict, total=False):\n".to_string();
    for i in 0..FIELDS {
        writeln!(code, "    field{i}: int").ok();
    }
    code.push_str("\ndef variants(row: Row):\n");
    for i in 0..FIELDS {
        writeln!(code, "    yield Row(row, field{i}=1)").ok();
    }
    benchmark_micro_case(criterion, "ty_micro[typed_dict_copy_with_overrides]", &code);
}

/// Literal-key groups should skip generic default inference for unrelated keys.
fn benchmark_typed_dict_get_many_groups(criterion: &mut Criterion) {
    let mut code =
        "from typing import Literal, TypedDict\n\nclass Fields(TypedDict, total=False):\n"
            .to_string();
    for i in 0..200 {
        writeln!(code, "    a{i}: Literal[{i}]\n    b{i}: Literal[{i}]").ok();
    }
    code.push_str("\ndef check(data: Fields):\n");
    for i in 0..200 {
        writeln!(code, "    data.get(\"a{i}\", None)").ok();
    }
    benchmark_micro_case(criterion, "ty_micro[typed_dict_get_many_groups]", &code);
}

/// Each variant gives `tag` and `kind` a distinct literal type. Using all those types as
/// contexts for the default would repeat inference of the inner `get` for each variant.
fn benchmark_typed_dict_nested_get(criterion: &mut Criterion) {
    const VARIANTS: usize = 32;

    let mut code = "from typing import Literal, TypedDict, Union\n".to_string();
    for i in 0..VARIANTS {
        writeln!(code, "class Node{i}(TypedDict, total=False):").ok();
        writeln!(
            code,
            "    tag: Literal[{i}]\n    kind: Literal[{i}]\n    metadata: dict[str, object]"
        )
        .ok();
    }
    let variants = (0..VARIANTS)
        .map(|i| format!("Node{i}"))
        .collect::<Vec<_>>()
        .join(", ");
    writeln!(code, "Schema = Union[{variants}]").ok();
    code.push_str("def metadata(child: Schema, parent: Schema):\n");
    code.push_str("    return child.get('metadata', parent.get('metadata', {}))\n");
    benchmark_micro_case(criterion, "ty_micro[typed_dict_nested_get]", &code);
}

/// Regression benchmarks for ty#4269: recursive protocol inference and assignment diagnostics.
///
/// Explicit receiver annotations can repeatedly expand inherited recursive protocol members
/// during constructor inference or diagnostic collection.
fn benchmark_inherited_recursive_protocol(criterion: &mut Criterion) {
    const NUM_METHODS: usize = 8;

    setup_rayon();

    let mut code = "
        from __future__ import annotations

        from collections.abc import Callable, Iterable
        from typing import Protocol

        class Chain[T](Protocol):
            def value(self) -> T:
                raise RuntimeError
    "
    .to_string();

    for i in 0..NUM_METHODS {
        writeln!(
            &mut code,
            "
            def method_{i}[A, B](self: Chain[tuple[A, B]], callback: Callable[[A, B], T]) -> Chain[T]:
                raise RuntimeError"
        )
        .ok();
    }

    code.push_str(
        "
        class Concrete[T](Chain[T]):

            def __init__(self, values: Iterable[T]) -> None: ...
        ",
    );

    let constructor_scenario = "
        value: Chain[int] = Concrete(())
    ";

    let diagnostic_scenario = "
        def diagnose[T](value: Concrete[T]) -> None:
            invalid: Chain[int] = value
    ";

    let scenarios = [
        (
            "ty_micro[inherited_recursive_protocol_constructor]",
            constructor_scenario,
            0,
        ),
        (
            "ty_micro[inherited_recursive_protocol_diagnostic]",
            diagnostic_scenario,
            1,
        ),
    ];

    for (name, scenario, expected_diagnostics) in scenarios {
        let code = format!("{code}{scenario}");
        criterion.bench_function(name, |b| {
            b.iter_batched_ref(
                || setup_micro_case(&code),
                |case| assert_eq!(case.db.check().len(), expected_diagnostics),
                BatchSize::SmallInput,
            );
        });
    }
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/4961>.
///
/// The inner constructor call matches both arms of `V | Declaration[K, V]`. Even without an
/// expected type for the outer call, feeding the merged binding back into the inner call can
/// add another `Declaration` layer on every inference pass.
fn benchmark_nested_generic_constructor_arguments(criterion: &mut Criterion) {
    for (suffix, choices) in [
        ("", "V | Declaration[K, V]"),
        ("_aliased", "Choice[K, V] | None"),
    ] {
        let code = format!(
            r#"
            from __future__ import annotations

            type Choice[K, V] = V | Declaration[K, V]

            class Declaration[K, V]:
                def __init__(self, key: K | None = None, *choices: {choices}): ...

            class Attribute[V](Declaration[str, V]): ...
            class SubFactory[V](Declaration[str, V]): ...

            Declaration("name", Declaration("name", Attribute(), SubFactory()), None)
        "#
        );
        benchmark_micro_case(
            criterion,
            &format!("ty_micro[nested_generic_constructor_arguments{suffix}]"),
            &code,
        );
    }

    // Keep the attribute unannotated. An explicit `: object` lets the solver prefer the expected
    // type in nested calls, which can mask repeated growth of the type arguments of A and B.
    let attr = "
            class Example:
                tree = object()

                def update(self):
                    self.tree";

    for (suffix, field, target) in [
        ("inferred_attribute", "", attr),
        // Adding a writable `value` makes `Tree` invariant in `T`.
        ("inferred_attribute_invariant", "value: T", attr),
        ("annotated", "", "tree: Tree[A[Any] | int | None]"),
        ("annotated_any", "", "tree: Tree[A[Any] | Any | int | None]"),
    ] {
        let code = format!(
            r#"
            from typing import Any

            class Tree[T]:
                {field}
                def __init__(self, *xs: "T | Tree[T]"): ...

            class A[T](Tree[T]): ...
            class B[T](Tree[T]): ...

            {target} = Tree(Tree(Tree(A(), B()), None), None)
        "#
        );
        benchmark_micro_case(
            criterion,
            &format!("ty_micro[nested_generic_constructor_arguments_{suffix}]"),
            &code,
        );
    }

    // A inherits the constructor. A and B forward T, specialize K differently, and
    // introduce a type parameter that doesn't occur in Tree.
    benchmark_micro_case(
        criterion,
        "ty_micro[nested_generic_constructor_arguments_inferred_attribute_inherited]",
        &format!(
            r#"
            class Tree[T, K]:
                def __init__(self, *xs: "T | Tree[T, K]"): ...

            class A[T, Tag](Tree[T, int]): ...
            class B[T, Tag](Tree[T, bool]): ...

            {attr} = Tree(Tree(A(A(), B()), None), None)
        "#
        ),
    );

    // In Bokeh's Either constructor, the literal union comes from a fixed sibling.
    // Solving again without the nested call is expensive even though no hint can grow.
    benchmark_micro_case(
        criterion,
        "ty_micro[nested_generic_constructor_arguments_literal_union]",
        r#"
        from typing import Literal

        class Property[G]:
            get: G

        class Either[G, S]:
            values: tuple[G, S]

            def __init__[A, B](self: "Either[A | B, A | B]", x: type[Property[A]], y: Property[B]): ...

        type Marker = Literal[
            "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p"
        ]
        MarkerType = Property[Marker]
        Either(MarkerType, Property[str]())
        "#,
    );
}

/// Each additional argument allows more inference passes. Using the whole list as
/// context for its own elements can add a layer of `list` on every pass.
fn benchmark_generic_list_arguments(criterion: &mut Criterion) {
    benchmark_micro_case(
        criterion,
        "ty_micro[generic_intersection_arguments]",
        "
        from ty_extensions import Intersection

        def first[T](*xs: Intersection[T, list[T]]) -> T:
            return xs[0]

        first([], [], [], [], [], [], [], [], [], [])
        ",
    );

    // The union is inside the tuple, so the argument can't be restricted to list[T].
    benchmark_micro_case(
        criterion,
        "ty_micro[tuple_with_ambiguous_list_arguments]",
        "
        def f[T](*xs: tuple[T | list[T]]) -> None: ...

        f(([1],), ([1],), ([1],), ([1],), ([1],), ([1],), ([1],), ([1],), ([1],))
        ",
    );

    // Even when the tuple arguments don't get the combined hint, a list[T]
    // sibling can pass it back to them on the next inference pass.
    benchmark_micro_case(
        criterion,
        "ty_micro[tuple_with_ambiguous_list_arguments_and_sibling]",
        r#"
        def f[T](out: list[T], *xs: tuple[T | list[T]]) -> T:
            return out[0]

        f([], ([1],), (["s"],), ([],), ([],), ([],), ([],), ([],), ([],), ([],), ([],))
        "#,
    );

    // The typed lists can't both match list[T] with the same T. Even a
    // nonempty literal can pass a growing hint to its siblings.
    for (suffix, value) in [
        ("", "[]"),
        ("_nested", "[[1]]"),
        ("_conditional", "[[1]] if flag else 0"),
    ] {
        benchmark_micro_case(
            criterion,
            &format!("ty_micro[conflicting_list_arguments{suffix}]"),
            &format!(
                "
                def f[T](*xs: T | list[T]) -> None: ...

                def _(a: list[int], b: list[str], flag: bool):
                    f(a, b, {value}, {value}, {value}, {value}, {value}, {value})
                "
            ),
        );
    }
}

/// Regression benchmark for ty#4269: inherited receiver binding with nested type variables.
///
/// The nominal relation constrains `T` inside the source's union argument. Ignoring that
/// evidence repeatedly expands the recursive overloads while binding `chain`.
fn benchmark_nested_recursive_protocol_receiver(criterion: &mut Criterion) {
    let code = "
        from __future__ import annotations

        from typing import Protocol, overload

        class Chain[T](Protocol):
            def value(self) -> T: ...
            @overload
            def chain[S, O1](self: Chain[S], o1: O1, /) -> Chain[S | O1]: ...
            @overload
            def chain[S, O1, O2](self: Chain[S], o1: O1, o2: O2, /) -> Chain[S | O1 | O2]: ...
            @overload
            def chain[S, O1, O2, O3](self: Chain[S], o1: O1, o2: O2, o3: O3, /) -> Chain[S | O1 | O2 | O3]: ...
            def chain[S, O](self: Chain[S], *others: O) -> Chain[S | O]: ...

        class Concrete[T](Chain[T]): ...

        def check[T, S](base: Concrete[T | list[T]], *others: S) -> None:
            base.chain(*others)
    ";

    benchmark_micro_case(
        criterion,
        "ty_micro[nested_recursive_protocol_receiver]",
        code,
    );
}

/// Regression benchmark for ty#4269: materialized recursive protocol comparisons.
///
/// Comparing the tuple-specific receiver with the gradual overload can repeatedly expand
/// `child` into deeper tuple specializations. The finite `value` requirement establishes the
/// needed constraints without that expansion.
fn benchmark_materialized_recursive_protocol_overload(criterion: &mut Criterion) {
    let code = "
        from __future__ import annotations

        from collections.abc import Callable
        from typing import Any, Protocol, overload

        class Chain[T](Protocol):
            def value(self) -> T: ...
            def child(self) -> Chain[tuple[T]]: ...
            @overload
            def map_star[A, B, R](self: Chain[tuple[A, B]], callback: Callable[[A, B], R]) -> Chain[R]: ...
            @overload
            def map_star[R](self: Chain[tuple[Any, ...]], callback: Callable[..., R]) -> Chain[R]: ...

        def check(value: Chain[tuple[int, str]]) -> None:
            value.map_star(lambda first, second: 1)
    ";

    benchmark_micro_case(
        criterion,
        "ty_micro[materialized_recursive_protocol_overload]",
        code,
    );
}

/// Regression benchmark for subtyping between materialized recursive protocols.
///
/// Subtyping checks between materialized specializations of a recursive protocol should terminate even
/// though the recursive methods repeatedly introduce type variables and nested specializations.
fn benchmark_materialized_recursive_protocol_subtyping(criterion: &mut Criterion) {
    let code = "
        from __future__ import annotations

        from typing import Any, Protocol
        from ty_extensions import Top, static_assert
        from ty_extensions._internal import ConstraintSet, is_constraint_set_subtype_of

        class Chain[T](Protocol):
            marker: Any
            def value(self) -> T: ...
            def child[U](self, other: U) -> Chain[tuple[T, U]]: ...
            def pair(self) -> Chain[tuple[T, T]]: ...
            def window(self) -> Chain[Chain[T]]: ...
            def concat[U](self, other: Chain[U]) -> Chain[T | U]: ...

        def _[T]():
            constraints = is_constraint_set_subtype_of(Top[Chain[T]], Top[Chain[object]])
            static_assert(constraints == ConstraintSet.upper_bound(T, object))
    ";

    benchmark_micro_case(
        criterion,
        "ty_micro[materialized_recursive_protocol_subtyping]",
        code,
    );
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/4629>.
///
/// Comparing a materialized recursive protocol to its original type can repeatedly expand
/// the protocol's members when they contain the protocol inside a generic type.
fn benchmark_recursive_protocol_materialization_scaling(criterion: &mut Criterion) {
    const NUM_METHODS: usize = 192;
    let mut code = "
        from __future__ import annotations

        from typing import Protocol
        from ty_extensions import Top, static_assert
        from ty_extensions._internal import is_subtype_of

        class Node(Protocol):"
        .to_string();

    for i in 0..NUM_METHODS {
        write!(
            &mut code,
            "
            def edit_{i}(self, nodes: list[Node]) -> list[Node]: ..."
        )
        .ok();
    }

    code.push_str(
        "

        static_assert(is_subtype_of(Top[Node], Node))
        ",
    );

    benchmark_micro_case(
        criterion,
        &format!("ty_micro[recursive_protocol_materialization_{NUM_METHODS}]"),
        &code,
    );
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/5041>.
///
/// Applying `Top` to a nested generic isolates the cost of materialization in overloaded calls.
/// Covariant layers reuse the top materialization. Contravariant layers alternate between top
/// and bottom, so computing an unused top materialization can also lead to exponential work.
fn benchmark_nested_generic_materialization(criterion: &mut Criterion) {
    const DEPTH: usize = 20;
    let nested = format!("{}Any{}", "Row[".repeat(DEPTH), "]".repeat(DEPTH));
    for variance in ["covariant", "contravariant"] {
        let code = format!(
            r#"
            from typing import Any, Generic, TypeVar
            from ty_extensions import Top

            T = TypeVar("T", {variance}=True)
            class Row(Generic[T]): ...

            def f(x: Top[{nested}]): ...
            "#
        );
        benchmark_micro_case(
            criterion,
            &format!("ty_micro[nested_{variance}_materialization_{DEPTH}]"),
            &code,
        );
    }
}

/// Checking the constructor's bounds searches the same child alias in each container.
fn benchmark_shared_alias_bounds(criterion: &mut Criterion) {
    let code = r#"
        type Node[T] = str | list[T] | dict[str, T] | tuple[T, ...]
        type Data = Node[Node[Node[Node[Node[Node[Node[Node[Node[str]]]]]]]]]

        def copy(data: dict[str, Data]) -> dict[str, Data]:
            return dict(data)
    "#;
    benchmark_micro_case(criterion, "ty_micro[shared_alias_bounds]", code);
}

/// Materializing nested callables reuses shared parameter and return types. A recursive leaf
/// permits reuse after its cycle closes; a cycle through the whole graph also needs reuse while
/// the cycle is still active. Both cases should avoid exponential work as the nesting grows.
fn benchmark_recursive_callable_materialization(criterion: &mut Criterion) {
    const CYCLE_DEPTH: usize = 10;

    // Implicit aliases in the leaf case expose shared callables directly, without an
    // intervening cache for each named type alias.
    for (name, depth, recursive_target, alias_prefix) in [
        ("leaf", 12, "Recursive".to_string(), ""),
        ("cycle", CYCLE_DEPTH, format!("A{CYCLE_DEPTH}"), "type "),
    ] {
        let mut code = format!(
            "
            from collections.abc import Callable
            from ty_extensions import Top

            type Recursive = Callable[..., {recursive_target}]
            {alias_prefix}A0 = Recursive"
        );

        for index in 1..=depth {
            let previous = index - 1;
            write!(
                &mut code,
                "\n            {alias_prefix}A{index} = Callable[[A{previous}, A{previous}], A{previous}]"
            )
            .ok();
        }
        write!(&mut code, "\n            def f(value: Top[A{depth}]): ...").ok();

        benchmark_micro_case(
            criterion,
            &format!("ty_micro[recursive_callable_materialization_{name}_{depth}]"),
            &code,
        );
    }
}

/// Comparing a recursive protocol whose specializations grow should not repeatedly expand its
/// members.
fn benchmark_recursive_protocol_growing_specialization(criterion: &mut Criterion) {
    let mut code = "
        from __future__ import annotations

        from typing import Protocol
        from ty_extensions import Top, static_assert
        from ty_extensions._internal import is_subtype_of

        class Node[T](Protocol):
            def value(self) -> T: ..."
        .to_string();
    for i in 0..16 {
        write!(
            &mut code,
            "
            def child_{i}(self) -> Node[tuple[T, T]]: ..."
        )
        .ok();
    }
    code.push_str(
        "

        static_assert(is_subtype_of(Top[Node[int]], Node[int]))
        ",
    );

    benchmark_micro_case(
        criterion,
        "ty_micro[recursive_protocol_growing_specialization]",
        &code,
    );
}

/// Regression benchmark for a recursive protocol with a specialized receiver.
///
/// Comparing these types can repeatedly bind `read` to deeper specializations of `Node`.
fn benchmark_recursive_protocol_specialized_receiver(criterion: &mut Criterion) {
    let code = "
        from __future__ import annotations

        from typing import Protocol
        from ty_extensions import Top, static_assert
        from ty_extensions._internal import is_subtype_of

        class Node[T](Protocol):
            def child(self) -> Node[tuple[T, T]]: ...
            def read(self: Node[int]) -> int: ...

        static_assert(is_subtype_of(Top[Node[int]], Node[int]))
    ";

    benchmark_micro_case(
        criterion,
        "ty_micro[recursive_protocol_specialized_receiver]",
        code,
    );
}

/// Regression benchmark for a recursively specialized context-manager yield type.
fn benchmark_async_context_manager_recursive_protocol(criterion: &mut Criterion) {
    let code = "
        from __future__ import annotations

        from collections.abc import AsyncGenerator
        from contextlib import asynccontextmanager
        from typing import Protocol

        class Stream[T](Protocol):
            def flatten(self: Stream[Stream[T]]) -> None: ...

        @asynccontextmanager
        async def open_stream(value: Stream[int]) -> AsyncGenerator[Stream[int], None]:
            yield value
    ";

    benchmark_micro_case(
        criterion,
        "ty_micro[async_context_manager_recursive_protocol]",
        code,
    );
}

/// Regression benchmark for large calls to a gradual variadic tail.
///
/// Without the gradual-call shortcut, every positional argument type is folded into the same
/// `*args` parameter type, making the call checker repeatedly grow a large union.
fn benchmark_gradual_vararg_call(criterion: &mut Criterion) {
    const NUM_ARGUMENTS: usize = 256;

    let mut code = "
        from typing import Any

        def accepts_anything(first: int, *args: Any, **kwargs: Any) -> None: ...

        accepts_anything(
            0,"
    .to_string();

    for i in 0..NUM_ARGUMENTS {
        write!(
            &mut code,
            "
            ('field_{i}', {i}),"
        )
        .ok();
    }

    code.push_str(
        "
        )",
    );

    benchmark_micro_case(criterion, "ty_micro[gradual_vararg_call]", &code);
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/4990>.
fn benchmark_list_of_generic_callable(criterion: &mut Criterion) {
    let code = "
        type Box[T] = list[T]

        def f[
            A: (int, str, bytes, range, slice),
            B: (int, str, bytes, range, slice),
            C: (int, str, bytes, range, slice),
            D: (int, str, bytes, range, slice),
            E: (int, str, bytes, range, slice),
        ](a: Box[A], b: Box[B], c: Box[C], d: Box[D], e: Box[E]) -> None: ...

        funcs = [f]
    ";

    benchmark_micro_case(criterion, "ty_micro[list_of_generic_callable]", code);
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/4796>.
///
/// Capturing independently bounded generic overloads must not enumerate every combination of
/// signatures specialized to their declared bounds.
fn benchmark_paramspec_bounded_overloads(criterion: &mut Criterion) {
    let mut code = "
        from typing import Callable, Literal, overload

        class Array[S: tuple[int, ...]]:
            def shape(self) -> S:
                raise NotImplementedError
        "
    .to_string();

    for index in 0..6 {
        writeln!(
            &mut code,
            "
        @overload
        def overloaded[S: tuple[int, ...]](value: Array[S], tag: Literal[{index}]) -> None: ..."
        )
        .ok();
    }

    code.push_str(
        "
        def overloaded(*args, **kwargs) -> None: ...

        def capture[**P](callback: Callable[P, object]) -> None: ...

        capture(overloaded)
        ",
    );

    benchmark_micro_case(criterion, "ty_micro[paramspec_bounded_overloads]", &code);
}

/// Regression benchmark for many precise arguments flowing into one variadic parameter.
///
/// The declared type is intentionally non-gradual, so argument checks still run. The important
/// part is that the call checker should not repeatedly rebuild a growing union for `*args`.
fn benchmark_vararg_parameter_type_accumulation(criterion: &mut Criterion) {
    const NUM_ARGUMENTS: usize = 256;

    let mut code = "
        def accepts_objects(first: int, *args: object) -> None: ...

        accepts_objects(
            0,"
    .to_string();

    for i in 0..NUM_ARGUMENTS {
        write!(
            &mut code,
            "
            ('field_{i}', {i}),"
        )
        .ok();
    }

    code.push_str(
        "
        )",
    );

    benchmark_micro_case(
        criterion,
        "ty_micro[vararg_parameter_type_accumulation]",
        &code,
    );
}

/// Regression benchmark for contextual inference of `TypedDict.get` with a large literal union.
///
/// Passing the result to a typed function should not retry inference against each literal in the
/// expected type: <https://github.com/astral-sh/ty/issues/4419>.
fn benchmark_typed_dict_get_large_literal_union(criterion: &mut Criterion) {
    const NUM_LITERAL_MEMBERS: usize = 1024;

    let mut code = "
        from typing import Literal, TypedDict

        Icon = Literal["
        .to_string();
    for i in 0..NUM_LITERAL_MEMBERS {
        write!(
            &mut code,
            "
            'icon_{i}',"
        )
        .ok();
    }
    code.push_str(
        "
        ]

        class Message(TypedDict, total=False):
            icon: Icon

        def accept_icon(icon: Icon | None) -> None: ...

        def check(message: Message, default: Icon | None) -> None:
            accept_icon(message.get('icon', default))
        ",
    );

    benchmark_micro_case(
        criterion,
        "ty_micro[typed_dict_get_large_literal_union]",
        &code,
    );
}

/// A union with no `TypedDict` members needs no speculative passes over the nested list.
fn benchmark_dict_literal_union_context(criterion: &mut Criterion) {
    let mut code = String::new();
    for i in 0..100 {
        writeln!(
            code,
            "row_{i}: None | int | str | dict[str, list[int]] = {{'items': [1, 2, 3]}}"
        )
        .unwrap();
    }
    benchmark_micro_case(
        criterion,
        "ty_micro[dict_literal_union_context_plain]",
        &code,
    );
}

/// Measure the cost of validating many subclasses of a wide `TypedDict`.
fn benchmark_typed_dict_shared_base(criterion: &mut Criterion) {
    const SUBCLASSES: usize = 200;

    let mut code = String::from("from typing import TypedDict\n\nclass Base(TypedDict):\n");
    for i in 0..200 {
        writeln!(code, "    field_{i}: int").unwrap();
    }
    for i in 0..SUBCLASSES {
        writeln!(code, "\nclass Child{i}(Base):\n    extra_{i}: str").unwrap();
    }
    benchmark_micro_case(criterion, "ty_micro[typed_dict_shared_base]", &code);

    // Synthesizing `get` also needs the fields in declaration order.
    for i in 0..SUBCLASSES {
        writeln!(
            code,
            "\ndef read_{i}(row: Child{i}) -> int:\n    return row.get('field_0')"
        )
        .unwrap();
    }
    benchmark_micro_case(criterion, "ty_micro[typed_dict_shared_base_get]", &code);
}

fn benchmark_typed_dict_union_assignability(criterion: &mut Criterion) {
    let variants = |name: &str, count| {
        (0..count)
            .map(|i| format!("{name}[Literal[{i}]]"))
            .join(", ")
    };

    // Each source only matches Default. Checking child before tag compares Leaf to Nodes
    // for every source and target pair. The trailing None prevents caching the whole union
    // result, so each comparison walks all the arms even when the Node results are cached.
    let [nodes, sources, targets] = ["Node", "Source", "Target"].map(|name| variants(name, 160));
    let nullable = format!(
        "
        from typing import Literal, TypedDict, Union

        class Leaf(TypedDict):
            extra: int

        class Node[T](TypedDict):
            value: T

        Nodes = Union[{nodes}, None]

        class Source[T](TypedDict):
            child: Leaf
            tag: T

        class Target[T](TypedDict):
            child: Nodes
            tag: T

        class Default(TypedDict):
            child: Leaf

        Sources = Union[{sources}]
        Targets = Union[{targets}, Default]

        def assign(source: Sources) -> Targets:
            return source
        "
    );
    benchmark_micro_case(
        criterion,
        "ty_micro[nullable_typed_dict_union_assignability]",
        &nullable,
    );

    // The envelopes compare the same two recursive schemas before checking their tags.
    // Once the individual comparisons complete, each source node can reuse its result
    // against the entire target schema.
    let [sources, targets, source_envelopes, target_envelopes] =
        ["Source", "Target", "SourceEnvelope", "TargetEnvelope"].map(|name| variants(name, 59));
    let recursive = format!(
        "
        from typing import Literal, NotRequired, TypedDict, Union
        from typing_extensions import ReadOnly

        class Source[T](TypedDict):
            tag: T
            child: ReadOnly[NotRequired['Sources']]

        class Target[T](TypedDict):
            tag: T
            child: ReadOnly[NotRequired['Targets']]

        Sources = Union[{sources}]
        Targets = Union[{targets}]

        class SourceEnvelope[T](TypedDict):
            child: ReadOnly[Sources]
            tag: T

        class TargetEnvelope[T](TypedDict):
            child: ReadOnly[Targets]
            tag: T

        SourceEnvelopes = Union[{source_envelopes}]
        TargetEnvelopes = Union[{target_envelopes}]

        def assign(source: SourceEnvelopes) -> TargetEnvelopes:
            return source
        "
    );
    benchmark_micro_case(
        criterion,
        "ty_micro[recursive_typed_dict_union_assignability]",
        &recursive,
    );

    // Pydantic copies values of its CoreSchema union and compares them to any_schema().
    // Method redundancy and reflected operator priority both compare schema pairs. The
    // shared recursive field sorts before the tag that distinguishes the two variants.
    let mut tagged = String::from(
        "from typing import Literal, NotRequired, TypedDict\n\n\
         class AnySchema(TypedDict):\n    type: Literal['any']\n    serialization: NotRequired['Schema']\n",
    );
    let mut schema = String::from("Schema = AnySchema");
    for i in 0..32 {
        writeln!(
            tagged,
            "\nclass Schema{i}(TypedDict):\n    type: Literal['tag{i}']\n    serialization: NotRequired['Schema']"
        )
        .unwrap();
        write!(schema, " | Schema{i}").unwrap();
    }
    writeln!(tagged, "\n{schema}\n").unwrap();
    tagged.push_str(
        "def any_schema() -> AnySchema:\n    return {'type': 'any'}\n\n\
         def check(schema: Schema) -> bool:\n    return schema.copy() != any_schema()\n",
    );
    benchmark_micro_case(
        criterion,
        "ty_micro[recursive_tagged_schema_methods]",
        &tagged,
    );
}

fn benchmark_union_construction(criterion: &mut Criterion) {
    const NUM_CLASSES: usize = 256;

    let mut construction = String::new();
    let mut type_form =
        String::from("from typing_extensions import TypeForm\nclass CommonBase: ...\n");
    for index in 0..NUM_CLASSES {
        writeln!(construction, "class C{index}[T]: ...").ok();
        writeln!(type_form, "class C{index}[T](CommonBase): ...").ok();
    }
    let members = (0..NUM_CLASSES)
        .map(|index| format!("C{index}[int]"))
        .join(" | ");

    // The unused alias measures the cost of building a runtime union in a single expression.
    // Nothing asks for the type it denotes, so the union can stay unnormalized.
    writeln!(construction, "Alias = {members}").ok();
    benchmark_micro_case(
        criterion,
        "ty_micro[generic_union_construction_256]",
        &construction,
    );

    // Storing the union in an unannotated tuple makes ty infer it in a value context. The later
    // assignment forces ty to normalize the stored union to check it against `TypeForm[CommonBase]`.
    writeln!(type_form, "stored = ({members},)").ok();
    type_form.push_str("checked: tuple[TypeForm[CommonBase], ...] = stored\n");
    benchmark_micro_case(
        criterion,
        "ty_micro[generic_union_type_form_256]",
        &type_form,
    );

    // Each notification fetches a different event, as in the Stripe SDK.
    // The call and the await compare the same event classes, all of which inherit from Event[int].
    let mut notifications = String::from("from typing import Union\nclass Event[T]: ...\n");
    for index in 0..NUM_CLASSES {
        writeln!(
            notifications,
            "class Event{index}(Event[int]): ...\nclass C{index}:\n    async def fetch(self) -> Event{index}:\n        return Event{index}()"
        )
        .ok();
    }
    let handlers = (0..NUM_CLASSES).map(|index| format!("C{index}")).join(", ");
    writeln!(
        notifications,
        "async def handle(item: Union[{handlers}]):\n    return await item.fetch()"
    )
    .ok();
    benchmark_micro_case(
        criterion,
        "ty_micro[await_coroutine_union_256]",
        &notifications,
    );

    // Looking up one inherited method binds the same function to each subclass. Building
    // the union of bound methods should avoid caching a comparison for every receiver pair.
    let mut methods = String::from("class Base:\n    def link(self) -> None: ...\n");
    for index in 0..NUM_CLASSES {
        writeln!(methods, "class C{index}(Base): ...").ok();
    }
    let instances = (0..NUM_CLASSES)
        .map(|index| format!("C{index}()"))
        .join(", ");
    writeln!(
        methods,
        "def lookup():\n    for item in [{instances}]:\n        _ = item.link"
    )
    .ok();
    benchmark_micro_case(criterion, "ty_micro[inherited_method_union_256]", &methods);

    let class_methods = methods.replace("def link(self)", "@classmethod\n    def link(cls)");
    benchmark_micro_case(
        criterion,
        "ty_micro[inherited_classmethod_union_256]",
        &class_methods,
    );

    // A registry can mix a union of model instances with the model classes themselves.
    // Each class object has the same metaclass, unrelated to every instance in the union.
    let mut mixed = String::from("from typing import Union\n");
    for index in 0..NUM_CLASSES {
        writeln!(mixed, "class C{index}: ...").ok();
    }
    let classes = (0..NUM_CLASSES).map(|index| format!("C{index}")).join(", ");
    writeln!(
        mixed,
        "def collect(value: Union[{classes}]):\n    return [value, {classes}]"
    )
    .ok();
    benchmark_micro_case(criterion, "ty_micro[class_and_instance_union_256]", &mixed);

    // Each class method returns an instance of its receiver class. To rule out one model
    // as the expected return type for the whole call, it suffices to check a sibling.
    let mut factories = String::from(
        "from typing import Union\nclass Model:\n    @classmethod\n    def parse[M: Model](cls: type[M], data: str) -> M: return cls()\n",
    );
    for index in 0..NUM_CLASSES {
        writeln!(factories, "class C{index}(Model): ...").ok();
    }
    writeln!(
        factories,
        "Models = Union[{classes}]\ndef parse(cls: type[Models], data: str) -> Models:\n    return cls.parse(data)"
    )
    .ok();
    benchmark_micro_case(criterion, "ty_micro[generic_factory_union_256]", &factories);

    // Each assignment extends a previously inferred union by one literal. The final union is unused,
    // but rescanning the growing prefix at each assignment would still make construction quadratic.
    let mut split = String::from("from typing import Literal\nU1 = Literal[0] | Literal[1]\n");
    for i in 2..=1024 {
        writeln!(split, "U{i} = U{} | Literal[{i}]", i - 1).ok();
    }
    benchmark_micro_case(criterion, "ty_micro[split_literal_union_1024]", &split);
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/5208>.
///
/// Each dictionary merge adds one member to the union of possible registry values.
fn benchmark_dict_merge_chain(criterion: &mut Criterion) {
    const COUNT: usize = 128;

    let mut code = String::new();
    for i in 0..COUNT {
        writeln!(code, "class C{i}: ...").ok();
        writeln!(code, "cfg{i} = {{'{i}': {{'cls': C{i}, 'enabled': True}}}}").ok();
    }
    let operands = (0..COUNT).map(|i| format!("cfg{i}")).join(" | ");
    writeln!(code, "registry = {operands}").ok();
    benchmark_micro_case(criterion, "ty_micro[dict_merge_chain_128]", &code);
}

fn benchmark_literal_union_aliases(criterion: &mut Criterion) {
    let members = (1..=4000).join(", ");

    // Keeping the single literal alongside Codes should not require negating all of Codes.
    let codes = format!(
        "
        from typing import Literal

        type Codes = Literal[{members}]

        def zero() -> Literal[0] | Codes:
            return 0
        "
    );
    benchmark_micro_case(
        criterion,
        "ty_micro[literal_union_alias_of_literals_4000]",
        &codes,
    );

    // Integer covers every literal in the group. Returning an arbitrary int forces ty to check it.
    let integer = format!(
        "
        from typing import Literal

        type Integer = int

        def identity(value: int) -> Literal[{members}] | Integer:
            return value
        "
    );
    benchmark_micro_case(
        criterion,
        "ty_micro[literal_union_alias_of_int_4000]",
        &integer,
    );
}

/// Benchmark for narrowing a large union type through multiple match statements.
///
/// This is extracted from egglog-python's `pretty.py`, where a ~30-class union type
/// (`AllDecls`) is narrowed by exhaustive match statements.
///
/// Sample code structure:
/// ```python
/// from __future__ import annotations
/// from dataclasses import dataclass
///
/// @dataclass
/// class C0:
///     value: int
/// ...
///
/// AllDecls = C0 | C1 | ...
///
/// def process(decl: AllDecls) -> None:
///     match decl:
///         case C0(): pass
///         ...
///         case _: pass
/// ```
fn benchmark_large_union_narrowing(criterion: &mut Criterion) {
    const NUM_CLASSES: usize = 30;
    const NUM_MATCH_BRANCHES: usize = 29;

    let mut code = "
        from __future__ import annotations
        from dataclasses import dataclass"
        .to_string();

    for i in 0..NUM_CLASSES {
        write!(
            &mut code,
            "

        @dataclass
        class C{i}:
            value: int"
        )
        .ok();
    }

    let class_union = (0..NUM_CLASSES).map(|i| format!("C{i}")).join(" | ");
    write!(
        &mut code,
        "

        AllDecls = {class_union}

        def process(decl: AllDecls) -> None:
            match decl:"
    )
    .ok();

    for i in 0..NUM_MATCH_BRANCHES {
        write!(
            &mut code,
            "
                case C{i}():
                    pass"
        )
        .ok();
    }

    code.push_str(
        "
                case _:
                    pass

        ",
    );

    benchmark_micro_case(criterion, "ty_micro[large_union_narrowing]", &code);
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/4815>.
///
/// The three OR patterns stay fixed as the subject union grows. Using `typing.Union` avoids
/// the separate cost of inferring a long chain of `|` expressions.
fn benchmark_class_or_pattern_captures(criterion: &mut Criterion) {
    const NUM_CLASSES: usize = 90;
    let mut code = "
        from typing import Union"
        .to_string();

    for i in 0..NUM_CLASSES {
        writeln!(
            code,
            "
        class C{i}:
            value: int"
        )
        .ok();
    }

    let members = (0..NUM_CLASSES).map(|i| format!("C{i}")).join(", ");
    writeln!(
        code,
        "
        def get_value(subject: Union[{members}]) -> int | None:
            match subject:
                case C0(value=v) | C1(value=v) | C2(value=v):
                    return v
                case C3(value=v) | C4(value=v) | C5(value=v):
                    return v
                case C6(value=v) | C7(value=v) | C8(value=v):
                    return v
                case _:
                    return None"
    )
    .ok();

    benchmark_micro_case(
        criterion,
        &format!("ty_micro[class_or_pattern_captures_{NUM_CLASSES}]"),
        &code,
    );
}

/// Each case can fail because the pattern fails or because the guard fails.
/// The resulting intersections share many of the same classes and exclusions.
/// Returning `x` forces ty to build their union after the final case.
fn benchmark_guarded_class_match(criterion: &mut Criterion) {
    const NUM_CASES: usize = 9;

    let mut code = String::from("class Ready: pass\n");
    for i in 0..NUM_CASES {
        writeln!(code, "class C{i}: pass").unwrap();
    }
    code.push_str("def dispatch(x: object):\n    match x:\n");
    for i in 0..NUM_CASES {
        writeln!(
            code,
            "        case C{i}() if isinstance(x, Ready): return {i}"
        )
        .unwrap();
    }
    code.push_str("    return x\n");

    benchmark_micro_case(criterion, "ty_micro[guarded_class_match]", &code);
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/5187>.
///
/// Each class can have a subclass that implements `Mapping`. Computing what reaches the
/// second case used to negate a union of intersections, one per class, at exponential cost.
fn benchmark_mapping_class_pattern_fallthrough(criterion: &mut Criterion) {
    const NUM_CLASSES: usize = 12;
    let classes = (0..NUM_CLASSES)
        .map(|i| format!("class C{i}: ..."))
        .join("\n");
    let members = (0..NUM_CLASSES).map(|i| format!("C{i}")).join(", ");
    let code = format!(
        "from collections.abc import Mapping
from typing import Union

{classes}

def f(subject: Union[{members}]) -> None:
    match subject:
        case Mapping():
            pass
        case C0():
            pass
"
    );

    benchmark_micro_case(
        criterion,
        &format!("ty_micro[mapping_class_pattern_fallthrough_{NUM_CLASSES}]"),
        &code,
    );
}

/// Each successful `isinstance` check adds another class to the intersection.
/// Inferring the result of the next call should avoid rebuilding that intersection.
fn benchmark_positive_intersection_narrowing(criterion: &mut Criterion) {
    const NUM_CLASSES: usize = 128;
    let classes = (0..NUM_CLASSES)
        .map(|i| format!("class C{i}: ..."))
        .join("\n");
    let checks = (0..NUM_CLASSES)
        .map(|i| format!("isinstance(x, C{i})"))
        .join(" and ");
    let code = format!("{classes}\n\ndef f(x: object) -> bool:\n    return {checks}\n");
    benchmark_micro_case(
        criterion,
        "ty_micro[positive_intersection_narrowing]",
        &code,
    );
}

/// Benchmark for narrowing through a long `isinstance` elif chain.
///
/// This pattern is common in visitor-style dispatch code (e.g. koda-validate's
/// `generate_schema_validator`) where a base class parameter is narrowed through
/// many sequential `isinstance` checks.
///
/// Sample code structure:
/// ```python
/// class Base: ...
/// class C0(Base): ...
/// class C1(Base): ...
/// ...
///
/// def f(obj: Base) -> None:
///     if isinstance(obj, C0):
///         pass
///     elif isinstance(obj, C1):
///         pass
///     ...
/// ```
fn benchmark_large_isinstance_narrowing(criterion: &mut Criterion) {
    const NUM_CLASSES: usize = 50;

    let mut code = "
        class Base: ..."
        .to_string();

    for i in 0..NUM_CLASSES {
        write!(
            &mut code,
            "
        class C{i}(Base): ..."
        )
        .ok();
    }

    code.push('\n');

    code.push_str(
        "
        def f(obj: Base) -> None:",
    );

    for i in 0..NUM_CLASSES {
        let keyword = if i == 0 { "if" } else { "elif" };

        write!(
            &mut code,
            "
            {keyword} isinstance(obj, C{i}):
                pass",
        )
        .ok();
    }

    benchmark_micro_case(criterion, "ty_micro[large_isinstance_narrowing]", &code);
}

/// Each failed check narrows `Self` by one more subclass. Expanding `Self` to
/// its bound should reuse the comparisons between the preceding exclusions.
fn benchmark_isinstance_self_narrowing(criterion: &mut Criterion) {
    const NUM_CLASSES: usize = 128;
    let mut code = String::from("class Base(list[int]):\n    def dispatch(self) -> int:\n");
    for i in 0..NUM_CLASSES {
        writeln!(code, "        if isinstance(self, C{i}): return {i}").unwrap();
    }
    code.push_str("        return -1\n");
    for i in 0..NUM_CLASSES {
        writeln!(code, "class C{i}(Base): ...").unwrap();
    }

    benchmark_micro_case(criterion, "ty_micro[isinstance_self_narrowing]", &code);
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/5227>.
///
/// Reaching each class pattern excludes every preceding class. Rechecking all
/// pairs of exclusions at every case makes the whole function cubic.
fn benchmark_class_pattern_fallthrough(criterion: &mut Criterion) {
    let mut code = String::new();
    for i in 0..128 {
        writeln!(code, "class C{i}: ...").ok();
    }
    code.push_str("def dispatch(x: object) -> int:\n    match x:\n");
    for i in 0..128 {
        writeln!(code, "        case C{i}(): return {i}").ok();
    }
    code.push_str("        case _: return -1\n");

    benchmark_micro_case(criterion, "ty_micro[class_pattern_fallthrough]", &code);
}

/// Comparing generic class exclusions can retain a cached query for every pair
/// of specializations.
fn benchmark_generic_class_pattern_fallthrough(criterion: &mut Criterion) {
    let mut code = String::new();
    for i in 0..128 {
        writeln!(code, "class C{i}[T]: ...").ok();
    }
    code.push_str("def dispatch(x: object) -> int:\n    match x:\n");
    for i in 0..128 {
        writeln!(code, "        case C{i}(): return {i}").ok();
    }
    code.push_str("        case _: return -1\n");

    benchmark_micro_case(
        criterion,
        "ty_micro[generic_class_pattern_fallthrough]",
        &code,
    );
}

/// Each failed parent check replaces an earlier subclass exclusion. Removing an
/// exclusion flattens the set, so the next branch has fewer shared prefixes.
fn benchmark_replacing_class_exclusions(criterion: &mut Criterion) {
    let mut code = String::new();
    for i in 0..128 {
        writeln!(code, "class Parent{i}: ...\nclass Child{i}(Parent{i}): ...").ok();
    }
    code.push_str("def dispatch(x: object):\n");
    for class in ["Child", "Parent"] {
        for i in 0..128 {
            writeln!(code, "    if isinstance(x, {class}{i}): return").ok();
        }
    }
    code.push_str("    return x\n");
    benchmark_micro_case(criterion, "ty_micro[replacing_class_exclusions]", &code);
}

const NUM_INDEPENDENT_GUARD_PAIRS: usize = 9;

/// At least one attribute is missing from each pair on the fallthrough path.
/// Enumerating which attribute is missing doubles the alternatives at each check.
fn benchmark_independent_attribute_exclusions(criterion: &mut Criterion) {
    let mut code = String::from("def dispatch(x: object):\n");
    for i in 0..NUM_INDEPENDENT_GUARD_PAIRS {
        writeln!(
            code,
            "    if hasattr(x, 'a{i}') and hasattr(x, 'b{i}'): return {i}"
        )
        .unwrap();
    }
    code.push_str("    return x\n");
    benchmark_micro_case(
        criterion,
        "ty_micro[independent_attribute_exclusions]",
        &code,
    );
}

/// Benchmark type checking a sequence of `while hasattr(...): break` loops.
/// Each loop checks a different attribute of `x` and leaves `x` unchanged. If ty
/// retains both outcomes of each check, every loop doubles the number of
/// alternatives in the type of `x` at the return statement.
fn benchmark_while_hasattr_break(criterion: &mut Criterion) {
    let code = "
        def f(x: str):
            while hasattr(x, 'a'): break
            while hasattr(x, 'b'): break
            while hasattr(x, 'c'): break
            while hasattr(x, 'd'): break
            while hasattr(x, 'e'): break
            while hasattr(x, 'f'): break
            while hasattr(x, 'g'): break
            while hasattr(x, 'h'): break
            while hasattr(x, 'i'): break
            while hasattr(x, 'j'): break
            return x
    ";

    benchmark_micro_case(criterion, "ty_micro[while_hasattr_break]", code);
}

const NUM_LITERAL_FALLTHROUGH_ARMS: usize = 40;
const NUM_LITERAL_OR_PATTERN_ALTERNATIVES: usize = 23;

fn is_literal_fallthrough_arm(index: usize) -> bool {
    index.is_multiple_of(8) || index == NUM_LITERAL_FALLTHROUGH_ARMS - 4
}

fn literal_fallthrough_value(index: usize) -> String {
    let prefix = if is_literal_fallthrough_arm(index) {
        'f'
    } else {
        'v'
    };
    format!("{prefix}{index:02}")
}

fn literal_fallthrough_prelude(guarded_any: bool) -> String {
    let mut code = if guarded_any {
        "
        from typing import Any, Literal, TypeGuard"
    } else {
        "
        from typing import Literal"
    }
    .to_string();

    code.push_str(
        "

        Value = Literal[",
    );

    for index in 0..NUM_LITERAL_FALLTHROUGH_ARMS {
        write!(
            &mut code,
            "
            '{}',",
            literal_fallthrough_value(index)
        )
        .ok();
    }

    code.push_str(
        "
        ]",
    );

    if guarded_any {
        code.push_str(
            "

        def keep_value(value: object) -> TypeGuard[Value]:
            return True",
        );
    }

    code
}

fn literal_match_fallthrough_code(guarded_any: bool) -> String {
    let parameter_ty = if guarded_any { "Value | Any" } else { "Value" };

    let mut code = literal_fallthrough_prelude(guarded_any);

    write!(
        &mut code,
        "
        def check_literal_match(value: {parameter_ty}) -> None:
            match value:"
    )
    .ok();

    for index in 0..NUM_LITERAL_FALLTHROUGH_ARMS {
        let guard = if guarded_any && index == 0 {
            " if keep_value(value)"
        } else {
            ""
        };

        write!(
            &mut code,
            "
                case '{}'{guard}:",
            literal_fallthrough_value(index),
        )
        .ok();

        code.push_str(if is_literal_fallthrough_arm(index) {
            "
                    pass"
        } else {
            "
                    return"
        });
    }

    code.push_str(
        "

            repr(value)
        ",
    );

    code
}

fn literal_equality_fallthrough_code() -> String {
    let mut code = literal_fallthrough_prelude(true);
    code.push_str(
        "
        def check_literal_equality(value: Value | Any) -> None:
        ",
    );

    for index in 0..NUM_LITERAL_FALLTHROUGH_ARMS {
        let keyword = if index == 0 { "if" } else { "elif" };

        let guard = if index == 0 {
            " and keep_value(value)"
        } else {
            ""
        };

        writeln!(
            &mut code,
            "
            {keyword} value == '{}'{guard}:",
            literal_fallthrough_value(index)
        )
        .ok();

        code.push_str(if is_literal_fallthrough_arm(index) {
            "
                pass
            "
        } else {
            "
                return
            "
        });
    }

    code.push_str(
        "
            repr(value)
        ",
    );

    code
}

fn literal_or_pattern_reachability_code() -> String {
    let mut code = "
        from typing import Any

        def check(item: Any) -> None:
            x: int
            match item:
                case "
        .to_string();

    for index in 0..NUM_LITERAL_OR_PATTERN_ALTERNATIVES {
        if index > 0 {
            code.push_str(" | ");
        }
        write!(&mut code, "{index}").ok();
    }

    code.push_str(
        ":
                    x = 1
        ",
    );

    code
}

/// Benchmarks `match` fallthrough over a finite `Literal` subject.
///
/// This generates a large version of this Python shape:
/// ```python
/// def check(value: Value) -> None:
///     match value:
///         case "f00":
///             pass
///         case "v01":
///             return
///         case "f08":
///             pass
///
///     repr(value)
/// ```
///
/// Some cases return and some continue after the `match`. This measures how long it takes to infer
/// the type of `value` after many literal match cases when the subject has a finite literal type.
fn benchmark_literal_match_fallthrough(criterion: &mut Criterion) {
    benchmark_micro_case(
        criterion,
        "ty_micro[literal_match_fallthrough]",
        &literal_match_fallthrough_code(false),
    );
}

/// Each failed case adds another literal exclusion to the type of `opcode`.
fn benchmark_int_match_fallthrough(criterion: &mut Criterion) {
    let mut code = String::from("def decode(opcode: int) -> int:\n    match opcode:\n");
    for opcode in 0..128 {
        writeln!(code, "        case {opcode}: return {opcode}").unwrap();
    }
    code.push_str("    return opcode\n");

    benchmark_micro_case(criterion, "ty_micro[int_match_fallthrough]", &code);
}

/// Each returning case introduces a new subscript place. Retaining the flow snapshot
/// from every exit would keep quadratically many place states alive until the merge.
fn benchmark_returning_match_cases(criterion: &mut Criterion) {
    let mut code =
        String::from("def dispatch(op: str, payload: dict[str, int]) -> int:\n    match op:\n");
    for i in 0..1000 {
        writeln!(
            code,
            "        case 'event_{i}': return payload['field_{i}']"
        )
        .unwrap();
    }
    code.push_str("        case _: return 0\n");

    benchmark_micro_case(criterion, "ty_micro[returning_match_cases]", &code);
}

/// Exercise the same growing place table in an `if`/`elif` dispatch chain.
fn benchmark_returning_elif_clauses(criterion: &mut Criterion) {
    let mut code = String::from("def dispatch(op: str, payload: dict[str, int]) -> int:\n");
    for i in 0..1000 {
        let keyword = if i == 0 { "if" } else { "elif" };
        writeln!(
            code,
            "    {keyword} op == 'event_{i}': return payload['field_{i}']"
        )
        .unwrap();
    }
    code.push_str("    else: return 0\n");

    benchmark_micro_case(criterion, "ty_micro[returning_elif_clauses]", &code);
}

/// Benchmarks guarded `match` fallthrough over a gradual literal subject.
///
/// This generates a large version of this Python shape:
/// ```python
/// def keep_value(value: object) -> TypeGuard[Value]:
///     return True
///
/// def check(value: Value | Any) -> None:
///     match value:
///         case "f00" if keep_value(value):
///             pass
///         case "v01":
///             return
///         case "f08":
///             pass
///
///     repr(value)
/// ```
///
/// This is the same match shape, but the subject can also be `Any` and the first continuing case
/// uses a `TypeGuard`. It measures how that guard affects the type of `value` after many match
/// cases.
fn benchmark_literal_match_fallthrough_guarded_any(criterion: &mut Criterion) {
    benchmark_micro_case(
        criterion,
        "ty_micro[literal_match_fallthrough_guarded_any]",
        &literal_match_fallthrough_code(true),
    );
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/5224>.
///
/// Each `elif` reads `value` with all preceding literals excluded. Storing a separate copy
/// of those exclusions for each comparison takes quadratic space even when every branch returns.
fn benchmark_str_equality_fallthrough(criterion: &mut Criterion) {
    let mut code = String::from("def decode(value: str) -> int:\n");
    for i in 0..512 {
        let keyword = if i == 0 { "if" } else { "elif" };
        writeln!(code, "    {keyword} value == 'S{i}': return {i}").ok();
    }
    code.push_str("    return -1\n");

    benchmark_micro_case(criterion, "ty_micro[str_equality_fallthrough]", &code);
}

/// With an unannotated argument, ty simplifies each exclusion against `Unknown`.
fn benchmark_unannotated_equality_fallthrough(criterion: &mut Criterion) {
    let mut code = String::from("def decode(value) -> int:\n");
    for i in 0..512 {
        let keyword = if i == 0 { "if" } else { "elif" };
        writeln!(code, "    {keyword} value == 'S{i}': return {i}").ok();
    }
    code.push_str("    return -1\n");

    benchmark_micro_case(
        criterion,
        "ty_micro[unannotated_equality_fallthrough]",
        &code,
    );
}

/// Benchmarks guarded fallthrough through many equality checks.
///
/// This generates a large version of this Python shape:
/// ```python
/// def check(value: Value | Any) -> None:
///     if value == "f00" and keep_value(value):
///         pass
///     elif value == "v01":
///         return
///     elif value == "f08":
///         pass
///
///     repr(value)
/// ```
///
/// This is the guarded gradual case written with `if`/`elif` equality checks instead of `match`.
/// Some branches return and some continue after the conditional, so the benchmark measures the
/// type of `value` after many comparisons.
fn benchmark_literal_equality_fallthrough_guarded_any(criterion: &mut Criterion) {
    benchmark_micro_case(
        criterion,
        "ty_micro[literal_equality_fallthrough_guarded_any]",
        &literal_equality_fallthrough_code(),
    );
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/4514>.
///
/// Each failed comparison against a union of enum members introduces two disjoint exclusions.
/// Without simplifying their union, successive comparisons double the number of alternatives.
fn benchmark_enum_union_equality(criterion: &mut Criterion) {
    let code = "
        from enum import Enum

        class First(Enum):
            m0 = 0
            m1 = 1
            m2 = 2
            m3 = 3
            m4 = 4
            m5 = 5
            m6 = 6
            m7 = 7
            m8 = 8
            m9 = 9

        class Second(Enum):
            m0 = 0
            m1 = 1
            m2 = 2
            m3 = 3
            m4 = 4
            m5 = 5
            m6 = 6
            m7 = 7
            m8 = 8
            m9 = 9

        def check(value, choice: bool) -> None:
            enum = First if choice else Second
            if isinstance(value, str):
                return
            if value == enum.m0:
                pass
            elif value == enum.m1:
                pass
            elif value == enum.m2:
                pass
            elif value == enum.m3:
                pass
            elif value == enum.m4:
                pass
            elif value == enum.m5:
                pass
            elif value == enum.m6:
                pass
            elif value == enum.m7:
                pass
            elif value == enum.m8:
                pass
            elif value == enum.m9:
                pass
            else:
                repr(value)
    ";

    benchmark_micro_case(criterion, "ty_micro[enum_union_equality]", code);
}

/// Each condition introduces alternatives with several disjoint exclusions, which must be
/// simplified before the next condition to avoid multiplying the number of alternatives.
fn benchmark_disjoint_membership_exclusions(criterion: &mut Criterion) {
    let code = "
        def check(value) -> None:
            if isinstance(value, bytes):
                return
            if value not in (10, 11) or value not in (12, 13):
                pass
            else:
                return
            if value not in (14, 15) or value not in (16, 17):
                pass
            else:
                return
            if value not in (18, 19) or value not in (20, 21):
                pass
            else:
                return
            if value not in (22, 23) or value not in (24, 25):
                pass
            else:
                return
            if value not in (26, 27) or value not in (28, 29):
                pass
            else:
                return
            if value not in (30, 31) or value not in (32, 33):
                pass
            else:
                return
            if value not in (34, 35) or value not in (36, 37):
                pass
            else:
                return
            if value not in (38, 39) or value not in (40, 41):
                pass
            else:
                return
            if value not in (42, 43) or value not in (44, 45):
                pass
            else:
                return
            if value not in (46, 47) or value not in (48, 49):
                pass
            else:
                return
            repr(value)
    ";

    benchmark_micro_case(criterion, "ty_micro[disjoint_membership_exclusions]", code);
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/4256>.
///
/// Excluding rejected gradual string literals must not expand the complement of each intersection
/// into exponentially many equivalent alternatives.
fn benchmark_gradual_literal_union_equality(criterion: &mut Criterion) {
    let mut code = "
        from typing import Any, Literal
        from ty_extensions import Intersection

        def check(value: (
        "
    .to_string();

    for index in 0..20 {
        writeln!(
            &mut code,
            "
            {}Intersection[Any, Literal['{index}']]",
            if index == 0 { "" } else { "| " },
        )
        .ok();
    }

    code.push_str(
        "
        )) -> None:
            assert value == '0'
            repr(value)
        ",
    );

    benchmark_micro_case(criterion, "ty_micro[gradual_literal_union_equality]", &code);
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/4867>.
///
/// Excluding a union of intersections during equality narrowing can expand exponentially.
fn benchmark_gradual_intersection_union_equality(criterion: &mut Criterion) {
    let elements = (1..=20)
        .map(|index| format!("Both[Literal[{index}]]"))
        .join(" | ");
    let code = format!(
        "
        from typing import Any, Literal

        class A[T]: ...
        class B[T]: ...

        type Both[T] = A[T] & B[T]  # ty: ignore[experimental-syntax]
        type Elements = {elements}

        def check(value: Any | Elements) -> None:
            if value == 'example':
                repr(value)
        "
    );

    benchmark_micro_case(
        criterion,
        "ty_micro[gradual_intersection_union_equality]",
        &code,
    );
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/4541>.
///
/// Negating a compound gradual intersection can repeatedly introduce equivalent alternatives.
/// Keeping the expression inline forces immediate evaluation of the negation.
fn benchmark_gradual_intersection_negation(criterion: &mut Criterion) {
    let code = "
        from typing import Any, Callable
        from ty_extensions import Intersection, Not

        class A: ...

        x: Not[
            Intersection[
                Any | type[A] | str,
                Callable[..., object],
                Not[Callable[..., object]],
                Not[Intersection[A, type[str], Any, Not[type[Any]]]],
            ]
        ]
    ";

    benchmark_micro_case(criterion, "ty_micro[gradual_intersection_negation]", code);
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/3880>.
///
/// Reachability analysis for a large literal OR pattern on `Any` used to rebuild the remaining
/// subject from all preceding alternatives. Assigning to an annotation-only local forces the case
/// predicate to be evaluated while resolving the live declaration, exposing the exponential
/// growth.
fn benchmark_literal_or_pattern_reachability(criterion: &mut Criterion) {
    let code = literal_or_pattern_reachability_code();
    benchmark_micro_case(
        criterion,
        "ty_micro[literal_or_pattern_reachability]",
        &code,
    );
}

/// Repeatedly match against the same literal union. The first alternative
/// excludes `False` from `bool`, and the second removes a string.
fn benchmark_repeated_literal_narrowing(criterion: &mut Criterion) {
    let members = (0..256).map(|i| format!("'key{i}'")).join(", ");
    let mut code = format!("from typing import Literal\n\nKey = Literal[{members}]\n");
    for i in 0..128 {
        writeln!(
            code,
            "
def lookup_{i}(key: bool | Key):
    match key:
        case 0 | 'key0':
            return False
        case other:
            return other"
        )
        .unwrap();
    }
    benchmark_micro_case(criterion, "ty_micro[narrow_mixed_literal_union]", &code);
}

/// Every literal alternative misses the fixed tags but can match the final
/// `tuple[str, None]`. Each extra row and alternative adds more intersections
/// that leave the tag unchanged.
fn benchmark_tuple_literal_pattern_fallthrough(criterion: &mut Criterion) {
    const SIZE: usize = 64;
    let rows = (0..SIZE)
        .map(|i| format!("tuple[Literal[Common, 'tag{i}'], Literal[{i}]]"))
        .join(", ");
    let alternatives = (0..SIZE).map(|i| format!("'other{i}'")).join(" | ");
    let code = format!(
        "from typing import Literal, Union

Common = Literal['a', 'b', 'c', 'd', 'e', 'f', 'g']
Row = Union[{rows}, tuple[str, None]]

def lookup(row: Row):
    match row:
        case [{alternatives}, _]:
            return None
        case rest:
            return rest
"
    );
    benchmark_micro_case(
        criterion,
        "ty_micro[tuple_literal_pattern_fallthrough_64]",
        &code,
    );
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/4893>.
///
/// Checking for an implicit return requires proving that the two OR patterns cover every member.
fn benchmark_enum_or_pattern_exhaustiveness(criterion: &mut Criterion) {
    const NUM_MEMBERS: usize = 400;
    let mut code = "from enum import StrEnum\n\nclass Status(StrEnum):\n".to_string();
    for index in 0..NUM_MEMBERS {
        writeln!(code, "    M{index} = \"m{index}\"").ok();
    }

    code.push_str("\n    @property\n    def is_active(self) -> bool:\n        match self:\n");
    let split = NUM_MEMBERS * 3 / 10;
    for (group, result) in [(0..split, "True"), (split..NUM_MEMBERS, "False")] {
        let alternatives = group.map(|index| format!("Status.M{index}")).join(" | ");
        writeln!(
            code,
            "            case {alternatives}:\n                return {result}"
        )
        .ok();
    }

    benchmark_micro_case(
        criterion,
        &format!("ty_micro[enum_or_pattern_exhaustiveness_{NUM_MEMBERS}]"),
        &code,
    );
}

/// Benchmark how ty traverses shared type aliases when narrowing the subject of a
/// non-exhaustive match, reporting missing values, and suggesting a fix.
///
/// Each pair of aliases refers to both aliases at the previous level, so following every path
/// takes exponential time even though the union only has two distinct alternatives.
fn benchmark_non_exhaustive_match_shared_aliases(criterion: &mut Criterion) {
    const DEPTH: usize = 20;
    const RULE: &str = "non-exhaustive-match";

    let mut aliases = String::new();
    for level in 1..=DEPTH {
        let previous = level - 1;
        write!(
            aliases,
            "
        type Left{level} = Left{previous} | Right{previous}
        type Right{level} = Left{previous} | Right{previous}"
        )
        .ok();
    }

    let options = MicroCaseOptions {
        rules: Some(Rules::from_iter([(
            RangedValue::cli(RULE.to_owned()),
            RangedValue::cli(Level::Error),
        )])),
        ..MicroCaseOptions::default()
    };

    setup_rayon();
    let mut benchmark = |name: &str, code: &str, check: fn(&Diagnostic)| {
        criterion.bench_function(name, |b| {
            b.iter_batched_ref(
                || setup_micro_case_with_options(code, &options),
                |case| {
                    let diagnostics = case.db.check();
                    assert_eq!(diagnostics.len(), 1);
                    let diagnostic = &diagnostics[0];
                    assert_eq!(diagnostic.id(), DiagnosticId::lint(RULE));
                    check(diagnostic);
                },
                BatchSize::SmallInput,
            );
        });
    };

    // Enumerating the missing values requires expanding the bound of `T`.
    benchmark(
        "ty_micro[non_exhaustive_match_shared_aliases]",
        &format!(
            "
        from typing import Literal

        type Left0 = Literal[0]
        type Right0 = Literal[1]
        {aliases}

        def f[T: Left{DEPTH}](value: T | None) -> None:
            match value:
                case None:
                    pass"
        ),
        |diagnostic| {
            assert_eq!(
                diagnostic.headline_message(),
                "Match is not exhaustive: values `0` and `1` are not covered"
            );
        },
    );

    // The guarded wildcard leaves both `Color` members uncovered when `enabled` is false.
    // To label their definitions with just `RED` and `BLUE`, ty has to prove that every
    // alternative belongs to `Color`.
    benchmark(
        "ty_micro[non_exhaustive_match_shared_aliases_enum]",
        &format!(
            "
        from enum import Enum
        from typing import Literal

        class Color(Enum):
            RED = 1
            BLUE = 2

        type Left0 = Literal[Color.RED]
        type Right0 = Literal[Color.BLUE]
        {aliases}

        def f(value: Left{DEPTH}, enabled: bool) -> None:
            match value:
                case _ if enabled:
                    pass"
        ),
        |diagnostic| {
            for label in [
                "enum variant `RED` is not covered",
                "enum variant `BLUE` is not covered",
            ] {
                assert!(
                    diagnostic
                        .annotations()
                        .iter()
                        .any(|annotation| annotation.get_message() == Some(label)),
                    "Missing annotation: {label}"
                );
            }
        },
    );

    // The diagnostic lists three missing values, but `case Color.RED` also covers `1`
    // because `Color` is an `IntEnum`. Before omitting `case 1` from the fix, ty checks
    // that the two suggested enum patterns narrow `T | Literal[1]` to `Never`.
    benchmark(
        "ty_micro[non_exhaustive_match_shared_aliases_int_enum]",
        &format!(
            "
        from enum import IntEnum
        from typing import Literal

        class Color(IntEnum):
            RED = 1
            BLUE = 2

        type Left0 = Literal[Color.RED]
        type Right0 = Literal[Color.BLUE]
        {aliases}

        def f[T: Left{DEPTH}](value: T | Literal[1] | None) -> None:
            match value:
                case None:
                    pass"
        ),
        |diagnostic| {
            assert_eq!(
                diagnostic.headline_message(),
                "Match is not exhaustive: values `Color.RED`, `Color.BLUE` and `1` are not covered"
            );
            let fix = diagnostic
                .fix()
                .expect("Expected a fix for the missing cases");
            let cases = fix
                .edits()
                .iter()
                .filter_map(|edit| edit.content())
                .flat_map(str::lines)
                .map(str::trim_start)
                .filter(|line| line.starts_with("case "));
            itertools::assert_equal(cases, ["case Color.RED:", "case Color.BLUE:"]);
        },
    );

    // To narrow the subject to `None` after `case dict()`, ty has to establish
    // that every alternative in the bound of `T` is a `TypedDict`.
    benchmark(
        "ty_micro[non_exhaustive_match_shared_aliases_typed_dict]",
        &format!(
            "
        from typing import TypedDict

        class Left0(TypedDict):
            a: int

        class Right0(TypedDict):
            b: int
        {aliases}

        def f[T: Left{DEPTH}](value: T | None) -> None:
            match value:
                case dict():
                    pass"
        ),
        |diagnostic| {
            assert_eq!(
                diagnostic.headline_message(),
                "Match is not exhaustive: `None` is not covered"
            );
        },
    );
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/4676>.
///
/// Each case matches a pair of class patterns and captures their attributes. Preserving correlations
/// across the cases can produce many tuple alternatives with wide element unions.
/// Generic variants also require relating specializations when narrowing the captured attributes.
/// Eight and ten cases expose the steep growth while keeping instrumented runs short.
fn benchmark_tuple_class_pattern_captures(criterion: &mut Criterion) {
    for (name, num_cases, generic) in [
        ("ty_micro[tuple_class_pattern_captures_8]", 8, false),
        ("ty_micro[tuple_class_pattern_captures_10]", 10, false),
        ("ty_micro[generic_tuple_class_pattern_captures_8]", 8, true),
        (
            "ty_micro[generic_tuple_class_pattern_captures_10]",
            10,
            true,
        ),
    ] {
        let type_parameters = if generic { "[T]" } else { "" };
        let type_arguments = if generic { "[int]" } else { "" };
        let value_type = if generic { "T" } else { "int" };
        let mut code = String::new();

        for prefix in ["A", "B"] {
            for index in 0..num_cases {
                writeln!(
                    &mut code,
                    "
            class {prefix}{index}{type_parameters}:
                value: {value_type} | None = None
            "
                )
                .ok();
            }
        }

        let union = |prefix: &str| {
            (0..num_cases)
                .map(|index| format!("{prefix}{index}{type_arguments}"))
                .join(" | ")
        };

        writeln!(
            &mut code,
            "
            def check(a: {}, b: {}) -> int:
                match a, b:",
            union("A"),
            union("B")
        )
        .ok();

        for index in 0..num_cases {
            writeln!(
                &mut code,
                "
                    case (A{index}(value=v), B{index}() as y):
                        return (v or 0) + (y.value or 0)"
            )
            .ok();
        }

        code.push_str(
            "
                    case _:
                        return -1
            ",
        );

        benchmark_micro_case(criterion, name, &code);
    }
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/4596>.
fn benchmark_nested_class_pattern_capture(criterion: &mut Criterion) {
    let code = "
        from __future__ import annotations
        from typing import TypeAlias, assert_type

        class Wrap:
            inner: Node

        class Leaf0: ...
        class Leaf1: ...
        class Leaf2: ...
        class Leaf3: ...
        class Leaf4: ...
        class Leaf5: ...
        class Leaf6: ...
        class Leaf7: ...
        class Leaf8: ...
        class Leaf9: ...
        class Leaf10: ...
        class Leaf11: ...
        class Leaf12: ...
        class Leaf13: ...
        class Leaf14: ...
        class Leaf15: ...

        Node: TypeAlias = (
            Wrap | Leaf0 | Leaf1 | Leaf2 | Leaf3 | Leaf4 | Leaf5 | Leaf6 | Leaf7
            | Leaf8 | Leaf9 | Leaf10 | Leaf11 | Leaf12 | Leaf13 | Leaf14 | Leaf15
        )

        def visit(node: Node) -> None:
            match node:
                case Wrap(inner=Wrap(inner=Wrap(inner=Wrap(inner=Wrap(inner=captured))))):
                    pass

        def narrow(node: Node) -> None:
            match node:
                case Wrap(inner=Wrap(inner=Wrap(inner=Wrap(inner=Wrap(inner=_))))):
                    assert_type(node, Wrap)
    ";

    benchmark_micro_case(criterion, "ty_micro[nested_class_pattern_capture]", code);
}

/// Regression benchmark for exhaustiveness checks on recursive class patterns.
fn benchmark_nested_class_pattern_exhaustiveness(criterion: &mut Criterion) {
    let code = "
        from __future__ import annotations
        from typing import TypeAlias, assert_type

        class Base:
            child: Node

        class A(Base): ...
        class B(Base): ...
        class C(Base): ...
        class D(Base): ...

        Node: TypeAlias = A | B | C | D | None

        def visit(node: Node) -> None:
            match node:
                case Base(child=Base(child=Base(child=Base(child=Base(child=Base(child=Base(
                    child=Base(child=Base(child=_))
                ))))))):
                    return
            assert_type(node, Node)
    ";

    benchmark_micro_case(
        criterion,
        "ty_micro[nested_class_pattern_exhaustiveness]",
        code,
    );
}

/// Regression benchmark for exhaustiveness checks on recursive mapping patterns.
fn benchmark_nested_mapping_pattern_exhaustiveness(criterion: &mut Criterion) {
    let code = "
        from __future__ import annotations
        from typing import Literal, TypeAlias, TypedDict, assert_type

        class A(TypedDict):
            child: Node
            tag: Literal[0]

        class B(TypedDict):
            child: Node
            tag: Literal[1]

        class C(TypedDict):
            child: Node
            tag: Literal[2]

        class D(TypedDict):
            child: Node
            tag: Literal[3]

        Node: TypeAlias = A | B | C | D | None

        def visit(node: Node) -> None:
            match node:
                case {'child': {'child': {'child': {'child':
                     {'child': {'child': {'child': {'child': {'child': captured}}}}}}}}}:
                    assert_type(captured, Node)
    ";

    benchmark_micro_case(
        criterion,
        "ty_micro[nested_mapping_pattern_exhaustiveness]",
        code,
    );
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/3120>.
///
/// Sequential (`TypeIs`) narrowing on a large `Literal` union, combined with
/// `match`/`assert_never` on another `Literal` union, caused a combinatorial
/// explosion when the `PredicateNode::IsNonTerminalCall` optimization was
/// removed.
fn benchmark_typeis_narrowing(criterion: &mut Criterion) {
    benchmark_micro_case(
        criterion,
        "ty_micro[typeis_narrowing]",
        include_str!("../resources/typeis_narrowing.py"),
    );
}

/// Regression benchmark for <https://github.com/astral-sh/ty/issues/3986>.
///
/// Non-terminal-call predicates must gate later narrowing. Keeping these scope-wide constraints in
/// an append-only tree avoids eagerly rewriting every live place state after each call. Exercise
/// unnarrowed, already-narrowed, and fixed-reachability bindings because each takes a different
/// path through reachability and narrowing evaluation.
fn benchmark_repeated_statement_calls(criterion: &mut Criterion) {
    // Each conditional call rejoins the path that skipped it. Reading the same selector
    // again should reuse the projection of earlier joins.
    let mut code = "def emit(value: int) -> None: ...\ndef run(name: str) -> None:\n".to_string();
    for i in 0..512 {
        writeln!(code, "    if name == '{i}': emit({i})").ok();
    }
    benchmark_micro_case(criterion, "ty_micro[repeated_guarded_calls]", &code);

    let cases = [
        (
            "ty_micro[repeated_statement_calls]",
            "
            def f() -> None:
                value = 'abc'
            ",
            "
                value.upper()
            ",
        ),
        (
            "ty_micro[repeated_statement_calls_pre_narrowed]",
            "
            def f(value: str | None) -> None:
                if value is None:
                    return
            ",
            "
                value.upper()
            ",
        ),
        (
            "ty_micro[repeated_statement_calls_fixed_reachability]",
            "
            def f(value: str, flag: bool) -> None:
                if flag:
            ",
            "
                    value.upper()
            ",
        ),
    ];

    for (name, code, statement) in cases {
        let code = format!("{code}{}", statement.repeat(1_500));

        benchmark_micro_case(criterion, name, &code);
    }

    let cases = [
        (
            "ty_micro[repeated_statement_calls_in_try]",
            "value: str",
            "
                    value.upper()",
        ),
        (
            "ty_micro[repeated_statement_calls_in_try_with_if_branches]",
            "value: str, flag: bool",
            "

                    if flag is True:
                        pass
                    value.upper()",
        ),
    ];

    for (name, parameters, statement) in cases {
        let mut code = format!(
            "
            def f({parameters}) -> None:"
        );

        for index in 0..800 {
            write!(
                &mut code,
                "
                local_{index} = {index}"
            )
            .ok();
        }

        code.push_str(
            "

                try:",
        );

        code.push_str(&statement.repeat(800));

        code.push_str(
            "

                except Exception:
                    pass
            ",
        );

        benchmark_micro_case(criterion, name, &code);
    }
}

/// Each write adds a member and can raise. Copying the entire place table at
/// each exception checkpoint would retain a quadratic number of entries.
fn benchmark_distinct_writes_in_try(criterion: &mut Criterion) {
    let mut code = String::from(
        "def convert(row: dict[str, str]) -> dict[str, int] | None:\n    out: dict[str, int] = {}\n    try:\n",
    );
    for index in 0..1_600 {
        writeln!(
            &mut code,
            "        out['field_{index}'] = int(row['field_{index}'])"
        )
        .ok();
    }
    code.push_str("    except ValueError:\n        return None\n    return out\n");
    benchmark_micro_case(criterion, "ty_micro[distinct_writes_in_try]", &code);
}

/// Each call adds a reachability constraint for the next statement. Passing an extra argument
/// forces a diagnostic at every call, so scanning all ranges for each diagnostic is quadratic.
fn benchmark_diagnostic_range_reachability(criterion: &mut Criterion) {
    const CALLS: usize = 4_000;
    let code = format!(
        "def f(value: str) -> None:\n{}",
        "    value.upper(0)\n".repeat(CALLS)
    );

    setup_rayon();
    criterion.bench_function("ty_micro[diagnostic_range_reachability]", |b| {
        b.iter_batched_ref(
            || setup_micro_case(&code),
            |case| assert_eq!(case.db.check().len(), CALLS),
            BatchSize::SmallInput,
        );
    });
}

/// Exercises repeated control-flow gates with and without interleaved statement-call predicates.
///
/// Each suppressing context manager merges the old binding with a reassigned binding. Repeating
/// this pattern can accumulate unnecessary narrowing gates and repeatedly evaluate the same
/// reachability suffixes, while interleaved calls can make simple checkpoint selection miss every
/// suppression predicate.
fn benchmark_repeated_suppressing_context_managers(criterion: &mut Criterion) {
    let cases = [
        (
            "ty_micro[repeated_suppressing_context_managers]",
            "
            with suppress(ValueError):
                value = may_raise(value)
            ",
            320,
        ),
        (
            "ty_micro[repeated_suppressing_context_managers_interleaved_calls]",
            "
            with suppress(ValueError):
                value = may_raise(value)
            may_raise(value)
            ",
            160,
        ),
    ];

    for (name, statement, repetitions) in cases {
        let mut code = "
        from contextlib import suppress

        def may_raise(value: int) -> int:
            return value

        def f() -> int:
            value = 0
        "
        .to_string();

        code.push_str(&statement.repeat(repetitions));

        code.push_str(
            "
            return value
            ",
        );

        benchmark_micro_case(criterion, name, &code);
    }
}

/// Exercises overlapping narrowing histories for repeated conditional assignments.
///
/// Every `isinstance` check narrows the same place, while each conditional assignment preserves
/// the earlier binding on another path. Suppressing context managers add additional path gates to
/// the same narrowing histories.
fn benchmark_repeated_narrowed_assignments(criterion: &mut Criterion) {
    let cases = [
        (
            "ty_micro[repeated_narrowed_assignments]",
            "
            if isinstance(value, int):
                value = may_raise(value)
            ",
        ),
        (
            "ty_micro[repeated_narrowed_assignments_suppressing_context_managers]",
            "
            with suppress(ValueError):
                if isinstance(value, int):
                    value = may_raise(value)
            ",
        ),
    ];

    for (name, statement) in cases {
        let mut code = "
        from contextlib import suppress

        def may_raise(value: int) -> int:
            return value

        def f(value: int | str) -> int | str:
        "
        .to_string();

        code.push_str(&statement.repeat(320));

        code.push_str(
            "
            return value
            ",
        );

        benchmark_micro_case(criterion, name, &code);
    }
}

/// Benchmarks folding a function with a large dictionary default, as in
/// <https://github.com/psf/black/issues/3627>.
///
/// The signature spans multiple lines so the visitor reaches the default value in both cases.
fn benchmark_folding_ranges_long_dict_default(criterion: &mut Criterion) {
    setup_rayon();

    let cases = [
        // Both dictionaries fit on one line. Only the function folds, and the visitor
        // should skip the entire dictionary without visiting any keys or values.
        (
            "ty_micro[folding_ranges_long_dict_default]",
            "def match_words(\n    ranks={'words': {ENTRIES}},\n): ...\n",
            1,
        ),
        // Both dictionaries span multiple lines, so the visitor must descend into them.
        // Keep all keys on one line to catch quadratic scans back to the start of that line.
        (
            "ty_micro[folding_ranges_long_dict_default_multiline]",
            "def match_words(\n    ranks={'words': {\n        ENTRIES\n    }},\n): ...\n",
            3,
        ),
    ];

    for (name, template, expected_folds) in cases {
        criterion.bench_function(name, |b| {
            let mut entries = String::new();
            for i in 0..4_000 {
                write!(entries, "'word{i}': {i}, ").unwrap();
            }
            let source = template.replace("ENTRIES", &entries);

            let metadata = ProjectMetadata::new("folding-benchmark", SystemPathBuf::from("/"));
            let mut db = ProjectDatabase::fallible(metadata, TestSystem::default()).unwrap();
            db.write_file("/main.py", source).unwrap();
            let file = system_path_to_file(&db, "/main.py").unwrap();
            let file = db.program_file(file).python_file(&db);

            let folds = || ty_ide::folding_ranges(&db, file, None);
            // Warm the parse cache before timing the folding request.
            assert_eq!(folds().len(), expected_folds);
            b.iter(folds);
        });
    }
}

struct PreparedProject<'a> {
    project: InstalledProject<'a>,
    fs: MemoryFileSystem,
}

impl<'a> PreparedProject<'a> {
    fn new(project: RealWorldProject<'a>) -> Self {
        let project = project.setup().expect("Failed to set up project");
        let fs = project
            .copy_to_memory_fs()
            .expect("Failed to copy project to memory fs");
        Self { project, fs }
    }

    fn setup_iteration(&self, variant: ProjectVariant) -> ProjectDatabase {
        let system = TestSystem::new(InMemorySystem::from_memory_fs(self.fs.clone()));

        let src_root = SystemPath::new("/");
        let mut metadata = ProjectMetadata::discover(src_root, &system).unwrap();

        metadata.set_override_options(Options {
            environment: Some(EnvironmentOptions {
                python_version: Some(RangedValue::cli(self.project.config.python_version)),
                python: Some(RelativePathBuf::cli(SystemPath::new(".venv"))),
                ..EnvironmentOptions::default()
            }),
            rules: matches!(variant, ProjectVariant::AllRules).then(|| {
                Rules::from_iter([(
                    RangedValue::cli("all".to_owned()),
                    RangedValue::cli(Level::Error),
                )])
            }),
            ..Options::default()
        });

        let mut db = ProjectDatabase::fallible(metadata, system).unwrap();

        db.project().set_included_paths(
            &mut db,
            self.project
                .check_paths()
                .iter()
                .map(|path| SystemPathBuf::from(*path))
                .collect(),
        );

        if matches!(variant, ProjectVariant::FrozenInputs) {
            db.freeze();
        }

        db
    }
}

#[derive(Clone, Copy)]
enum ProjectVariant {
    Default,
    FrozenInputs,
    AllRules,
}

#[track_caller]
fn bench_project(
    criterion: &mut Criterion,
    project: RealWorldProject<'_>,
    variants: &[ProjectVariant],
) {
    setup_rayon();

    let name = project.name;
    let prepared = LazyCell::new(|| PreparedProject::new(project));
    let mut group = criterion.benchmark_group("project");
    group.sampling_mode(criterion::SamplingMode::Flat);
    for &variant in variants {
        let benchmark_name = match variant {
            ProjectVariant::Default => name.to_owned(),
            ProjectVariant::FrozenInputs => format!("{name} (frozen inputs)"),
            ProjectVariant::AllRules => format!("{name} (all rules)"),
        };
        group.bench_function(&benchmark_name, |b| {
            // Prepare the project once, when its first selected variant runs.
            let project = LazyCell::force(&prepared);
            b.iter_batched_ref(
                || project.setup_iteration(variant),
                |db| check_project(db, &benchmark_name),
                BatchSize::SmallInput,
            );
        });
    }
}

fn hydra(criterion: &mut Criterion) {
    let project = RealWorldProject {
        name: "hydra-zen",
        repository: "https://github.com/mit-ll-responsible-ai/hydra-zen",
        commit: "03a01096ea6a7c574fdf0b9990056506e566df2d",
        paths: &["src", "tests/annotations"],
        dependencies: &["pydantic", "beartype", "hydra-core"],
        max_dep_date: TY_ECOSYSTEM_PIN,
        python_version: SupportedPythonVersion::Py311,
    };

    bench_project(criterion, project, &[ProjectVariant::Default]);
}

fn attrs(criterion: &mut Criterion) {
    let project = RealWorldProject {
        name: "attrs",
        repository: "https://github.com/python-attrs/attrs",
        commit: "89fae8300f484544c1b7678cea5efe58c551fbb9",
        paths: &["src/attrs", "src/attr", "typing-examples"],
        dependencies: &[],
        max_dep_date: TY_ECOSYSTEM_PIN,
        python_version: SupportedPythonVersion::Py311,
    };

    bench_project(
        criterion,
        project,
        &[
            ProjectVariant::Default,
            // Keep one real-world benchmark frozen to catch regressions from newly added inputs.
            ProjectVariant::FrozenInputs,
            ProjectVariant::AllRules,
        ],
    );
}

fn anyio(criterion: &mut Criterion) {
    let project = RealWorldProject {
        name: "anyio",
        repository: "https://github.com/agronholm/anyio",
        commit: "ffe91331adb912c5d150f5d373f7cd28a0e96a62",
        paths: &["src"],
        dependencies: &["exceptiongroup", "idna", "pytest"],
        max_dep_date: TY_ECOSYSTEM_PIN,
        python_version: SupportedPythonVersion::Py311,
    };

    bench_project(criterion, project, &[ProjectVariant::Default]);
}

fn datetype(criterion: &mut Criterion) {
    let project = RealWorldProject {
        name: "DateType",
        repository: "https://github.com/glyph/DateType",
        commit: "a6ebb954cd18302a031a29b2f65e077b8e7776d4",
        paths: &["src"],
        dependencies: &[],
        max_dep_date: TY_ECOSYSTEM_PIN,
        python_version: SupportedPythonVersion::Py311,
    };

    bench_project(criterion, project, &[ProjectVariant::Default]);
}

criterion_group!(check_file, benchmark_cold, benchmark_incremental);
criterion_group!(
    micro,
    benchmark_mutually_recursive_aliases,
    benchmark_dense_recursive_alias_definitions,
    benchmark_many_string_assignments,
    benchmark_many_tuple_assignments,
    benchmark_tuple_implicit_instance_attributes,
    benchmark_recursive_collection_use_constraints,
    benchmark_complex_constrained_attributes_1,
    benchmark_complex_constrained_attributes_2,
    benchmark_complex_constrained_attributes_3,
    benchmark_gradual_vararg_call,
    benchmark_large_enum_membership,
    benchmark_many_enum_members,
    benchmark_str_enum_member_guards,
    benchmark_narrowed_str_enum_comparison,
    benchmark_optional_str_enum_comparison,
    benchmark_str_enum_exclusions,
    benchmark_str_enum_value_comparison,
    benchmark_enum_literal_union_comparison,
    benchmark_repeated_str_enum_comparisons,
    benchmark_cross_str_enum_comparison,
    benchmark_mixed_str_enum_comparison,
    benchmark_string_literal_concatenation,
    benchmark_integer_literal_arithmetic,
    benchmark_string_literal_union_comparison,
    benchmark_many_enum_members_2,
    benchmark_many_protocol_members_mismatch,
    benchmark_typed_dict_copy_with_overrides,
    benchmark_typed_dict_get_many_groups,
    benchmark_typed_dict_nested_get,
    benchmark_inherited_recursive_protocol,
    benchmark_nested_generic_constructor_arguments,
    benchmark_generic_list_arguments,
    benchmark_nested_recursive_protocol_receiver,
    benchmark_materialized_recursive_protocol_overload,
    benchmark_materialized_recursive_protocol_subtyping,
    benchmark_recursive_protocol_materialization_scaling,
    benchmark_nested_generic_materialization,
    benchmark_shared_alias_bounds,
    benchmark_recursive_callable_materialization,
    benchmark_recursive_protocol_growing_specialization,
    benchmark_recursive_protocol_specialized_receiver,
    benchmark_async_context_manager_recursive_protocol,
    benchmark_list_of_generic_callable,
    benchmark_paramspec_bounded_overloads,
    benchmark_vararg_parameter_type_accumulation,
    benchmark_typed_dict_get_large_literal_union,
    benchmark_dict_literal_union_context,
    benchmark_typed_dict_shared_base,
    benchmark_typed_dict_union_assignability,
    benchmark_very_large_tuple,
    benchmark_nested_tuple_comparison,
    benchmark_union_construction,
    benchmark_dict_merge_chain,
    benchmark_literal_union_aliases,
    benchmark_large_union_narrowing,
    benchmark_class_or_pattern_captures,
    benchmark_guarded_class_match,
    benchmark_mapping_class_pattern_fallthrough,
    benchmark_positive_intersection_narrowing,
    benchmark_large_isinstance_narrowing,
    benchmark_isinstance_self_narrowing,
    benchmark_class_pattern_fallthrough,
    benchmark_generic_class_pattern_fallthrough,
    benchmark_replacing_class_exclusions,
    benchmark_independent_attribute_exclusions,
    benchmark_while_hasattr_break,
    benchmark_literal_match_fallthrough,
    benchmark_int_match_fallthrough,
    benchmark_returning_match_cases,
    benchmark_returning_elif_clauses,
    benchmark_literal_match_fallthrough_guarded_any,
    benchmark_str_equality_fallthrough,
    benchmark_unannotated_equality_fallthrough,
    benchmark_literal_equality_fallthrough_guarded_any,
    benchmark_enum_union_equality,
    benchmark_disjoint_membership_exclusions,
    benchmark_gradual_literal_union_equality,
    benchmark_gradual_intersection_union_equality,
    benchmark_gradual_intersection_negation,
    benchmark_literal_or_pattern_reachability,
    benchmark_repeated_literal_narrowing,
    benchmark_tuple_literal_pattern_fallthrough,
    benchmark_enum_or_pattern_exhaustiveness,
    benchmark_non_exhaustive_match_shared_aliases,
    benchmark_tuple_class_pattern_captures,
    benchmark_nested_class_pattern_capture,
    benchmark_nested_class_pattern_exhaustiveness,
    benchmark_nested_mapping_pattern_exhaustiveness,
    benchmark_typeis_narrowing,
    benchmark_repeated_statement_calls,
    benchmark_distinct_writes_in_try,
    benchmark_diagnostic_range_reachability,
    benchmark_repeated_suppressing_context_managers,
    benchmark_repeated_narrowed_assignments,
    benchmark_folding_ranges_long_dict_default,
);
criterion_group!(project, anyio, attrs, hydra, datetype);
criterion_main!(check_file, micro, project);
