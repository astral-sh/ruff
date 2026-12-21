use std::path::Path;

use ruff_benchmark::criterion::{
    BenchmarkId, Criterion, Throughput, criterion_group, criterion_main,
};

use ruff_benchmark::{
    LARGE_DATASET, NUMPY_CTYPESLIB, NUMPY_GLOBALS, PYDANTIC_TYPES, TestFile, UNICODE_PYPINYIN,
};
use ruff_python_formatter::{PreviewMode, PyFormatOptions, format_module_ast};
use ruff_python_parser::{Mode, ParseOptions, parse};
use ruff_python_trivia::TriviaRanges;

#[cfg(target_os = "windows")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[cfg(all(
    not(target_os = "windows"),
    not(target_os = "openbsd"),
    any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        target_arch = "powerpc64",
        target_arch = "riscv64"
    )
))]
#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

fn create_test_cases() -> Vec<TestFile> {
    vec![
        NUMPY_GLOBALS.clone(),
        UNICODE_PYPINYIN.clone(),
        PYDANTIC_TYPES.clone(),
        NUMPY_CTYPESLIB.clone(),
        LARGE_DATASET.clone(),
    ]
}

fn benchmark_formatter(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("formatter");

    for case in create_test_cases() {
        group.throughput(Throughput::Bytes(case.code().len() as u64));

        group.bench_with_input(
            BenchmarkId::from_parameter(case.name()),
            &case,
            |b, case| {
                // Parse the source.
                let parsed = parse(case.code(), ParseOptions::from(Mode::Module))
                    .expect("Input should be a valid Python code");

                b.iter(|| {
                    let trivia_ranges = TriviaRanges::from(parsed.tokens());
                    let options = PyFormatOptions::from_extension(Path::new(case.name()))
                        .with_preview(PreviewMode::Enabled);
                    let formatted =
                        format_module_ast(&parsed, &trivia_ranges, case.code(), options)
                            .expect("Formatting to succeed");

                    formatted.print().expect("Printing to succeed")
                });
            },
        );
    }

    for (name, source) in [
        // Repeatedly scanning from either statement to each comment makes placement quadratic.
        // https://github.com/astral-sh/ruff/issues/17191
        (
            "comments_between_statements",
            format!(
                "apply(x)\n{}apply(x)\n",
                "# comment comment comment\n".repeat(1_000)
            ),
        ),
        // Recomputing the layout for every prefix makes formatting an attribute chain quadratic.
        (
            "attribute_chain",
            format!("value = root{}\n", ".attr".repeat(128)),
        ),
    ] {
        let parsed = parse(&source, ParseOptions::from(Mode::Module)).expect("Valid Python");
        let trivia = TriviaRanges::from(parsed.tokens());
        group.throughput(Throughput::Bytes(source.len() as u64));
        group.bench_function(name, |b| {
            b.iter(|| {
                format_module_ast(&parsed, &trivia, &source, PyFormatOptions::default())
                    .expect("Formatting to succeed")
                    .print()
                    .expect("Printing to succeed")
            });
        });
    }

    group.finish();
}

criterion_group!(formatter, benchmark_formatter);
criterion_main!(formatter);
