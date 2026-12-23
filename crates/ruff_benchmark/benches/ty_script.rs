use std::num::NonZeroUsize;
use std::process::Command;
use std::time::Duration;

use divan::{Bencher, bench};
use rayon::ThreadPoolBuilder;
use ruff_db::system::{OsSystem, System, SystemPath, TestSystem};
use ruff_ranged_value::RangedValue;
use ty_project::metadata::options::{Options, ProjectManagerOptions, ScriptProjectManager};
use ty_project::{
    Db, ProjectDatabase, ProjectMetadata, ScriptEnvironmentAvailability, uv_test_env_vars,
};
use ty_static::EnvVars;

fn setup_iteration(root: &SystemPath, uv: &SystemPath) -> ProjectDatabase {
    let system = TestSystem::new(OsSystem::new(root, None));
    system.clear_env_vars();
    system.set_env_vars(uv_test_env_vars());
    system.set_env_var(EnvVars::UV, uv.as_str());

    let mut metadata = ProjectMetadata::discover(root, &system).unwrap();
    metadata.set_override_options(Options {
        project_manager: Some(ProjectManagerOptions {
            script: Some(RangedValue::cli(ScriptProjectManager::Uv)),
            ..ProjectManagerOptions::default()
        }),
        ..Options::default()
    });
    ProjectDatabase::fallible(metadata, system).unwrap()
}

#[bench(sample_size = 2, sample_count = 3)]
fn simple_script(bencher: Bencher) {
    let directory = tempfile::tempdir().unwrap();
    let root = SystemPath::from_std_path(directory.path()).unwrap();
    let uv = OsSystem::default().which("uv").unwrap();
    std::fs::write(
        root.join("script.py"),
        r#"# /// script
# requires-python = ">=3.12"
# dependencies = ["attrs==25.4.0"]
# ///

from attrs import define

@define
class User:
    name: str


def greet(user: User) -> str:
    return f"Hello, {user.name}!"
"#,
    )
    .unwrap();

    let mut sync = Command::new(uv.as_std_path());
    sync.args(["workspace", "metadata", "--sync", "--script"])
        .arg(root.join("script.py").as_std_path())
        .current_dir(root.as_std_path());

    // The first sync creates the script environment. The second lets uv query and cache
    // the new interpreter's metadata so the first timed check doesn't have to start Python.
    // One sync will suffice once uv caches the metadata when creating the environment
    // (https://github.com/astral-sh/uv/pull/22524).
    for _ in 0..2 {
        let output = sync.output().unwrap();
        assert!(
            output.status.success(),
            "failed to prepare script environment: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    bencher
        .with_inputs(|| setup_iteration(root, &uv))
        .bench_local_refs(|db| {
            // Include environment initialization in the measurement, as in the CLI.
            let environments = db.uv_environments().clone();
            let scripts: Vec<_> = db.project().script_files(db).iter().collect();
            for script in scripts {
                environments.request_sync(
                    db,
                    script,
                    ScriptEnvironmentAvailability::Pending,
                    &|_, _| None,
                );
            }
            let wakeups = environments.sync_wakeups();
            while environments.has_pending_synchronizations() {
                wakeups.recv_timeout(Duration::from_secs(30)).unwrap();
                environments.poll_sync(db);
            }
            let diagnostics = db.check();
            assert!(diagnostics.is_empty(), "{diagnostics:?}");
        });
}

fn main() {
    // File discovery and uv synchronization use their own workers outside Rayon's pool.
    ruff_db::set_max_parallelism(NonZeroUsize::MIN).expect("parallelism already initialized");
    ThreadPoolBuilder::new()
        .num_threads(ruff_db::max_parallelism().get())
        .use_current_thread()
        .build_global()
        .expect("Initialize benchmark worker pool");

    divan::main();
}
