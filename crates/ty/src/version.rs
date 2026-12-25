//! Code for representing ty's release version number.
use anyhow::Context;
use ruff_db::system::ProgramVersion;
use serde::Serialize;
use std::fmt;

/// Information about the git repository where ty was built from.
#[derive(Serialize)]
pub(crate) struct CommitInfo {
    short_commit_hash: String,
    commit_hash: String,
    commit_date: String,
    last_tag: Option<String>,
    commits_since_last_tag: u32,
}

/// ty's version.
#[derive(Serialize)]
pub(crate) struct VersionInfo {
    /// ty's version, such as "0.5.1"
    version: String,
    /// Whether `version` came from a Git tag or the "unknown" fallback.
    #[serde(skip)]
    is_fallback: bool,
    /// Information about the git commit we may have been built from.
    ///
    /// `None` if not built from a git repo or if retrieval failed.
    commit_info: Option<CommitInfo>,
}

impl fmt::Display for VersionInfo {
    /// Formatted version information: `<version>[+<commits>] (<commit> <date>)`
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.version)?;

        if let Some(ref ci) = self.commit_info {
            if ci.commits_since_last_tag > 0 {
                write!(f, "+{}", ci.commits_since_last_tag)?;
            }
            write!(f, " ({} {})", ci.short_commit_hash, ci.commit_date)?;
        }

        Ok(())
    }
}

impl TryFrom<VersionInfo> for ProgramVersion {
    type Error = anyhow::Error;

    fn try_from(info: VersionInfo) -> Result<Self, Self::Error> {
        let display = info.to_string();
        match info.version.parse() {
            Ok(version) => Ok(Self::with_display(version, display)),
            // Git tags need not be valid PEP 440 versions.
            Err(_) if info.is_fallback => Ok(Self::display_only(display)),
            Err(error) => {
                Err(error).with_context(|| format!("Invalid ty release version `{}`", info.version))
            }
        }
    }
}

impl From<VersionInfo> for clap::builder::Str {
    fn from(val: VersionInfo) -> Self {
        val.to_string().into()
    }
}

/// Returns information about ty's version.
pub(crate) fn version() -> VersionInfo {
    // Environment variables are only read at compile-time
    macro_rules! option_env_str {
        ($name:expr) => {
            option_env!($name).map(|s| s.to_string())
        };
    }

    // Commit info is pulled from git and set by `build.rs`
    let commit_info = option_env_str!("TY_COMMIT_HASH").map(|commit_hash| CommitInfo {
        short_commit_hash: option_env_str!("TY_COMMIT_SHORT_HASH").unwrap(),
        commit_hash,
        commit_date: option_env_str!("TY_COMMIT_DATE").unwrap(),
        last_tag: option_env_str!("TY_LAST_TAG"),
        commits_since_last_tag: option_env_str!("TY_LAST_TAG_DISTANCE")
            .as_deref()
            .map_or(0, |value| value.parse::<u32>().unwrap_or(0)),
    });

    // The version is pulled from `dist-workspace.toml` and set by `build.rs`
    let release = option_env_str!("TY_VERSION");
    VersionInfo {
        is_fallback: release.is_none(),
        version: release.unwrap_or_else(|| {
            let Some(tag) = commit_info
                .as_ref()
                .and_then(|info| info.last_tag.as_deref())
            else {
                return "unknown".to_owned();
            };
            tag.strip_prefix('v').unwrap_or(tag).to_owned()
        }),
        commit_info,
    }
}

#[cfg(test)]
mod tests {
    use insta::{assert_json_snapshot, assert_snapshot};
    use ruff_db::system::ProgramVersion;

    use super::{CommitInfo, VersionInfo};

    #[test]
    fn version_formatting() {
        let version = VersionInfo {
            version: "0.0.0".to_string(),
            is_fallback: false,
            commit_info: None,
        };
        assert_snapshot!(version, @"0.0.0");
    }

    #[test]
    fn version_formatting_with_commit_info() {
        let version = VersionInfo {
            version: "0.0.0".to_string(),
            is_fallback: false,
            commit_info: Some(CommitInfo {
                short_commit_hash: "53b0f5d92".to_string(),
                commit_hash: "53b0f5d924110e5b26fbf09f6fd3a03d67b475b7".to_string(),
                commit_date: "2023-10-19".to_string(),
                last_tag: None,
                commits_since_last_tag: 0,
            }),
        };
        assert_snapshot!(version, @"0.0.0 (53b0f5d92 2023-10-19)");
    }

    #[test]
    fn version_formatting_with_commits_since_last_tag() {
        let release = "0.0.0";
        let version = VersionInfo {
            version: release.to_string(),
            is_fallback: false,
            commit_info: Some(CommitInfo {
                short_commit_hash: "53b0f5d92".to_string(),
                commit_hash: "53b0f5d924110e5b26fbf09f6fd3a03d67b475b7".to_string(),
                commit_date: "2023-10-19".to_string(),
                last_tag: None,
                commits_since_last_tag: 24,
            }),
        };
        let version = ProgramVersion::try_from(version).unwrap();
        assert_eq!(version.version().unwrap().to_string(), release);
        assert_snapshot!(version, @"0.0.0+24 (53b0f5d92 2023-10-19)");
    }

    #[test]
    fn unknown_release() {
        for label in ["unknown", "ruff/v0.0.0", "nightly"] {
            let version = ProgramVersion::try_from(VersionInfo {
                version: label.to_owned(),
                is_fallback: true,
                commit_info: None,
            })
            .unwrap();
            assert!(version.version().is_none());
            assert_eq!(version.display_str(), label);
        }
    }

    #[test]
    fn invalid_release() {
        let info = VersionInfo {
            version: "nightly".to_owned(),
            is_fallback: false,
            commit_info: None,
        };
        assert!(ProgramVersion::try_from(info).is_err());
    }

    #[test]
    fn version_serializable() {
        let version = VersionInfo {
            version: "0.0.0".to_string(),
            is_fallback: false,
            commit_info: Some(CommitInfo {
                short_commit_hash: "53b0f5d92".to_string(),
                commit_hash: "53b0f5d924110e5b26fbf09f6fd3a03d67b475b7".to_string(),
                commit_date: "2023-10-19".to_string(),
                last_tag: Some("v0.0.1".to_string()),
                commits_since_last_tag: 0,
            }),
        };
        assert_json_snapshot!(version);
    }
}
