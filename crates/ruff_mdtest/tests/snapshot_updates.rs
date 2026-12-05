use std::fs::{File, FileTimes};
use std::path::Path;
use std::process::{Command, Output};
use std::time::{Duration, SystemTime};

use anyhow::{Context, anyhow};
use camino::{Utf8Path, Utf8PathBuf};

const FIXTURE_PATH_ENV: &str = "RUFF_MDTEST_SNAPSHOT_UPDATE_FIXTURE";

const SHARED_SNAPSHOT: &str = r#"# Conflicting shared snapshot

```toml
lint.select = ["PTH211"]
```

```py
import os
# snapshot: os-symlink
os.symlink("x", "y")
```

```snapshot
error[PTH211]: `os.symlink` should be replaced by `Path.symlink_to`
 --> src/mdtest_snippet.py:3:1
  |
3 | os.symlink("x", "y")
  | ^^^^^^^^^^
help: Replace with `Path(...).symlink_to(...)`
```
"#;

const PREVIEW_FIX: &str = r#"  |
1 | import os
2 + import pathlib
3 | # snapshot: os-symlink
  - os.symlink("x", "y")
4 + pathlib.Path("y").symlink_to("x")
  |
"#;

fn update(path: &Path) -> anyhow::Result<Output> {
    // Run updates in a fresh process: the harness reads its update setting once.
    Ok(Command::new(std::env::current_exe()?)
        .args([
            "--exact",
            "rejects_conflicting_shared_snapshot_updates",
            "--nocapture",
        ])
        .env("MDTEST_UPDATE_SNAPSHOTS", "1")
        .env(FIXTURE_PATH_ENV, path)
        .output()?)
}

fn write_fixture(path: &Path, source: &str) -> anyhow::Result<SystemTime> {
    std::fs::write(path, source)?;
    let old_time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    File::options()
        .write(true)
        .open(path)?
        .set_times(FileTimes::new().set_modified(old_time))?;
    Ok(std::fs::metadata(path)?.modified()?)
}

#[test]
fn rejects_conflicting_shared_snapshot_updates() -> anyhow::Result<()> {
    if let Some(path) = std::env::var_os(FIXTURE_PATH_ENV) {
        let path = Utf8PathBuf::from_path_buf(path.into())
            .map_err(|path| anyhow!("Invalid fixture path: {}", path.display()))?;
        let source = std::fs::read_to_string(&path)?;
        return ruff_mdtest::run(
            &path,
            Utf8Path::new("snapshot_updates.md"),
            &source,
            path.parent().context("Missing fixture directory")?,
            "snapshot_updates.md",
            "snapshot_updates.md",
            "ruff_mdtest",
        );
    }

    let temp = tempfile::tempdir()?;
    let path = temp.path().join("snapshot_updates.md");
    let stable = SHARED_SNAPSHOT;
    let preview = format!(
        "{}{PREVIEW_FIX}```\n",
        SHARED_SNAPSHOT
            .strip_suffix("```\n")
            .context("Missing snapshot fence")?
    );

    // Each existing rendering must conflict with the other mode, regardless of
    // whether the matching run comes before or after the changed run.
    for source in [stable, preview.as_str()] {
        let modified = write_fixture(&path, source)?;
        let output = update(&path)?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{stdout}\n{stderr}");
        assert!(
            stderr.contains("Test runs proposed different updates for this snapshot"),
            "{stdout}\n{stderr}"
        );
        assert_eq!(std::fs::read_to_string(&path)?, source);
        assert_eq!(std::fs::metadata(&path)?.modified()?, modified);
    }

    for (source, preview) in [(stable, false), (preview.as_str(), true)] {
        let source = source
            .replace(
                "lint.select = [\"PTH211\"]",
                &format!("lint.select = [\"PTH211\"]\nlint.preview = {preview}"),
            )
            .replace("\n```snapshot\n", "\n``` snapshot\n");
        let modified = write_fixture(&path, &source)?;
        let output = update(&path)?;
        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(std::fs::read_to_string(&path)?, source);
        assert_eq!(std::fs::metadata(&path)?.modified()?, modified);
    }

    Ok(())
}
