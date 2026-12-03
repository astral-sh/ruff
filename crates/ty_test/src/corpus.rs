use anyhow::Context;
use camino::Utf8Path;
use ruff_db::files::system_path_to_file;
use ruff_db::system::{DbWithWritableSystem, SystemPath};
use ty_python_semantic::Db as _;
use ty_python_semantic::pull_types::pull_types;

use crate::db::Db;

/// Pull types from Ruff's embedded Python examples before checking the file, including as stubs.
pub fn run_ruff_pull_types(fixture_path: &Utf8Path, content: &str) -> anyhow::Result<()> {
    let title = fixture_path
        .file_name()
        .context("Missing mdtest file name")?;
    let suite = mdtest::parser::parse::<toml::Table>(title, content, |_| Ok(()))
        .with_context(|| format!("Failed to parse mdtest: {fixture_path}"))?;
    let root = SystemPath::new("/src");
    let mut db = Db::setup();
    db.create_directory_all(root)?;

    for test in suite.tests() {
        for embedded in test
            .files()
            .filter(|e| matches!(e.lang, "py" | "python" | "pyi"))
        {
            let embedded_path = embedded.full_path(root);
            let filename = embedded_path
                .file_name()
                .context("Missing embedded file name")?;
            let description = format!(
                "{fixture_path} ({}: {embedded_path})",
                test.uncontracted_name()
            );
            pull_file(&mut db, &root.join(filename), &embedded.code, &description)?;
            if embedded.lang != "pyi" {
                pull_file(
                    &mut db,
                    &root.join(format!("{filename}i")),
                    &embedded.code,
                    &description,
                )?;
            }
        }
    }
    Ok(())
}

#[expect(clippy::print_stderr)]
fn pull_file(db: &mut Db, path: &SystemPath, code: &str, description: &str) -> anyhow::Result<()> {
    db.write_file(path, code)?;
    let file = system_path_to_file(db, path)?;
    if let Err(payload) = std::panic::catch_unwind(|| pull_types(db, db.program_file(file))) {
        eprintln!("Pulling types failed for {description} as {path}");
        std::panic::resume_unwind(payload);
    }
    db.remove_file(path)?;
    Ok(())
}
