use std::fmt::Write;

use anyhow::Context;
use camino::Utf8Path;
use mdtest::parser::MarkdownTest;
use mdtest::{Failures, FileFailures, MarkdownEdits, TestFile, TestOutcome, attempt_test};
use ruff_db::files::system_path_to_file;
use ruff_db::system::{DbWithWritableSystem, SystemPath};
use ty_python_semantic::Db as _;
use ty_python_semantic::pull_types::pull_types;

use crate::db::Db;

/// Pull types from Ruff's embedded Python examples before checking the file, including as stubs.
pub fn run_ruff_pull_types(
    absolute_path: &Utf8Path,
    relative_path: &Utf8Path,
    content: &str,
    test_name: &str,
) -> anyhow::Result<()> {
    let title = absolute_path
        .file_name()
        .context("Missing mdtest file name")?;
    let suite = mdtest::parser::parse::<toml::Table>(title, content, |_| Ok(()))
        .with_context(|| format!("Failed to parse mdtest: {relative_path}"))?;
    let root = SystemPath::new("/src");
    let mut db = Db::setup();
    db.create_directory_all(root)?;

    mdtest::run(
        absolute_path,
        relative_path,
        content,
        test_name,
        "ty_python_semantic",
        &suite,
        |test, assertion, _| match run_test(&mut db, root, test) {
            Ok(failures) if !failures.is_empty() => Err(Failures::Files(failures)),
            Ok(_) => Ok((TestOutcome::Success, MarkdownEdits::default())),
            Err(error) => {
                let _ = writeln!(assertion, "{error:#}");
                Err(Failures::Files(vec![]))
            }
        },
    )
}

fn run_test(
    db: &mut Db,
    root: &SystemPath,
    test: &MarkdownTest<'_, '_, toml::Table>,
) -> anyhow::Result<Vec<FileFailures>> {
    let mut failures = vec![];
    for embedded in test
        .files()
        .filter(|e| matches!(e.lang, "py" | "python" | "pyi"))
    {
        let embedded_path = embedded.full_path(root);
        let filename = embedded_path
            .file_name()
            .context("Missing embedded file name")?;
        let paths = [
            Some(root.join(filename)),
            (embedded.lang != "pyi").then(|| root.join(format!("{filename}i"))),
        ];
        for path in paths.into_iter().flatten() {
            db.write_file(&path, &embedded.code)?;
            let test_file = TestFile {
                file: system_path_to_file(db, &path)?,
                code_blocks: embedded.code_blocks.clone(),
            };
            if let Err(error) =
                attempt_test(|file| pull_types(db, db.program_file(file)), &test_file)
            {
                failures.push(error.into_file_failures(
                    db,
                    "\"pull types\"",
                    Some(&format!("Note: pulling types as {path}")),
                    None,
                ));
            }
            db.remove_file(&path)?;
        }
    }
    Ok(failures)
}
