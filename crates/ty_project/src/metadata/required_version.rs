use std::fmt;
use std::str::FromStr;

use pep440_rs::{Version, VersionSpecifier, VersionSpecifiers, VersionSpecifiersParseError};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use ty_combine::Combine;

/// The ty versions a project supports, as a PEP 440 version specifier (e.g. `>=0.0.1`).
///
/// A bare version such as `0.0.1` is treated as `==0.0.1`.
// The type definition and its `TryFrom` and `FromStr` impls are copied from Ruff's
// `RequiredVersion` in `crates/ruff_linter/src/settings/types.rs`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct RequiredVersion(VersionSpecifiers);

impl RequiredVersion {
    /// Returns an error if `running` doesn't satisfy this requirement.
    ///
    /// Does nothing if the running version is unknown: in the playground, in unit tests, and in
    /// builds that report their version as `unknown`, such as builds from a Ruff checkout outside
    /// the ty repository.
    pub(crate) fn check(&self, running: Option<&Version>) -> Result<(), RequiredVersionError> {
        match running {
            Some(running) if !self.0.contains(running) => Err(RequiredVersionError {
                required: self.clone(),
                running: running.clone(),
            }),
            _ => Ok(()),
        }
    }
}

impl TryFrom<String> for RequiredVersion {
    type Error = VersionSpecifiersParseError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl FromStr for RequiredVersion {
    type Err = VersionSpecifiersParseError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        // Treat `0.0.1` as `==0.0.1`, as Ruff and uv do.
        if let Ok(version) = Version::from_str(value) {
            Ok(Self(VersionSpecifiers::from(
                VersionSpecifier::equals_version(version),
            )))
        } else {
            Ok(Self(VersionSpecifiers::from_str(value)?))
        }
    }
}

impl fmt::Display for RequiredVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl Combine for RequiredVersion {
    fn combine_with(&mut self, _other: Self) {}
}

// `VersionSpecifiers` doesn't implement `GetSize`. A required version is a handful of
// specifiers per configuration file, so leaving it out of memory reports doesn't matter.
impl get_size2::GetSize for RequiredVersion {}

#[cfg(feature = "schemars")]
impl schemars::JsonSchema for RequiredVersion {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        std::borrow::Cow::Borrowed("RequiredVersion")
    }

    fn json_schema(_generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "description": "A PEP 440 version specifier, e.g. `>=0.0.1` or `==0.0.1`."
        })
    }
}

/// The running version of ty doesn't satisfy the project's `required-version`.
// The message matches the one from Ruff's `validate_required_version` in
// `crates/ruff_workspace/src/options.rs`, with "ty" added.
#[derive(Debug, Error)]
#[error("Required ty version `{required}` does not match the running version `{running}`")]
pub struct RequiredVersionError {
    required: RequiredVersion,
    running: Version,
}

/// The version of the running ty binary, if known.
///
/// Development builds append the number of commits since the release and the commit, e.g.
/// `0.0.1+3 (abc1234 2026-01-01)`. Only the release part, `0.0.1`, is compared, so that a
/// development build satisfies the same requirements as the release it's based on.
pub(crate) fn running_version() -> Option<Version> {
    let version = ruff_db::program_version()?;
    let release = version.split([' ', '+']).next()?;
    Version::from_str(release).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(value: &str) -> Version {
        Version::from_str(value).unwrap()
    }

    #[test]
    fn bare_version_means_equals() {
        let required = RequiredVersion::from_str("0.0.5").unwrap();
        assert!(required.check(Some(&version("0.0.5"))).is_ok());
        assert!(required.check(Some(&version("0.0.6"))).is_err());
    }

    #[test]
    fn specifiers() {
        let required = RequiredVersion::from_str(">=0.0.5,<0.1").unwrap();
        assert!(required.check(Some(&version("0.0.5"))).is_ok());
        assert!(required.check(Some(&version("0.0.4"))).is_err());
        assert!(required.check(Some(&version("0.1.0"))).is_err());
    }

    #[test]
    fn unknown_running_version_passes() {
        let required = RequiredVersion::from_str("==0.0.5").unwrap();
        assert!(required.check(None).is_ok());
    }

    #[test]
    fn error_message() {
        let required = RequiredVersion::from_str(">=0.1").unwrap();
        let error = required.check(Some(&version("0.0.5"))).unwrap_err();
        assert_eq!(
            error.to_string(),
            "Required ty version `>=0.1` does not match the running version `0.0.5`"
        );
    }
}
