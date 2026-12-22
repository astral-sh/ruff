use crate::metadata::options::{Options, RequiredVersionOnly};
use crate::metadata::python_version::SupportedPythonVersion;
use crate::metadata::required_version::{RequiredVersionError, running_version};
use pep440_rs::{Version, VersionSpecifiers, release_specifiers_to_ranges};
use ruff_python_ast::PythonVersion;
use ruff_ranged_value::{RangedValue, ValueSource, ValueSourceGuard};
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::Bound;
use std::fmt;
use std::ops::Deref;
use strum::IntoEnumIterator;
use thiserror::Error;

/// A `pyproject.toml` as specified in PEP 517.
#[derive(Deserialize, Serialize, Debug, Default, Clone, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub struct PyProject {
    /// PEP 621-compliant project metadata.
    pub project: Option<Project>,
    /// Tool-specific metadata.
    pub tool: Option<Tool>,
}

impl PyProject {
    pub(crate) fn ty(&self) -> Option<&Options> {
        self.tool.as_ref().and_then(|tool| tool.ty.as_ref())
    }
}

#[derive(Error, Debug)]
pub enum PyProjectError {
    #[error(transparent)]
    TomlSyntax(#[from] toml::de::Error),
    /// The file doesn't parse, and its `[tool.ty]` section requires a different version of ty,
    /// which is the likely reason why.
    #[error("{mismatch}")]
    RequiredVersion {
        mismatch: RequiredVersionError,
        #[source]
        source: toml::de::Error,
    },
}

/// The subset of a `pyproject.toml` or a script's inline metadata read when the full parse fails.
/// See [`RequiredVersionOnly`].
#[derive(Deserialize)]
struct PyProjectRequiredVersionOnly {
    tool: Option<ToolRequiredVersionOnly>,
}

#[derive(Deserialize)]
struct ToolRequiredVersionOnly {
    ty: Option<RequiredVersionOnly>,
}

/// Checks `running_version` against `tool.ty.required-version` in a `pyproject.toml` or a script's
/// inline metadata that doesn't parse as a whole.
///
/// Returns `None` if the version matches or if `required-version` is missing or can't be read.
pub(crate) fn required_version_mismatch(
    content: &str,
    running_version: Option<&Version>,
) -> Option<RequiredVersionError> {
    let pyproject: PyProjectRequiredVersionOnly = toml::from_str(content).ok()?;
    let required_version = pyproject.tool?.ty?.required_version?;
    required_version.check(running_version).err()
}

impl PyProject {
    pub(crate) fn from_toml_str(
        content: &str,
        source: ValueSource,
    ) -> Result<Self, PyProjectError> {
        let _guard = ValueSourceGuard::new(source, true);
        Self::deserialize_toml(content, running_version().as_ref())
    }

    /// Parses `content`.
    ///
    /// If it doesn't parse, a mismatch with `tool.ty.required-version` is reported alongside
    /// the parse error. See [`Options::parse_toml`] for why.
    fn deserialize_toml(
        content: &str,
        running_version: Option<&Version>,
    ) -> Result<Self, PyProjectError> {
        let mut pyproject: Self = toml::from_str(content).map_err(|source| {
            if let Some(mismatch) = required_version_mismatch(content, running_version) {
                PyProjectError::RequiredVersion { mismatch, source }
            } else {
                PyProjectError::TomlSyntax(source)
            }
        })?;
        if let Some(tool) = &mut pyproject.tool
            && let Some(ty) = &mut tool.ty
        {
            ty.order_rule_selectors(ty_python_semantic::default_lint_registry());
        }
        Ok(pyproject)
    }
}

/// PEP 621 project metadata (`project`).
///
/// See <https://packaging.python.org/en/latest/specifications/pyproject-toml>.
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub struct Project {
    /// The name of the project
    ///
    /// Note: Intentionally option to be more permissive during deserialization.
    /// `PackageMetadata::from_pyproject` reports missing names.
    pub(crate) name: Option<RangedValue<PackageName>>,
    /// The version of the project
    pub(crate) version: Option<RangedValue<Version>>,
    /// The Python versions this project is compatible with.
    pub(crate) requires_python: Option<RangedValue<VersionSpecifiers>>,
}

pub(super) fn resolve_requires_python_lower_bound(
    requires_python: &RangedValue<VersionSpecifiers>,
) -> Result<Option<RangedValue<SupportedPythonVersion>>, ResolveRequiresPythonError> {
    tracing::debug!("Resolving requires-python constraint: `{requires_python}`");

    let ranges = release_specifiers_to_ranges((**requires_python).clone());
    let Some((lower, _)) = ranges.bounding_range() else {
        return Ok(None);
    };

    let version = match lower {
        // Ex) `>=3.10.1` -> `>=3.10`
        Bound::Included(version) => version,

        // Ex) `>3.10.1` -> `>=3.10` or `>3.10` -> `>=3.10`
        // The second example looks obscure at first but it is required because
        // `3.10.1 > 3.10` is true but we only have two digits here. So including 3.10 is the
        // right move. Overall, using `>` without a patch release is most likely bogus.
        Bound::Excluded(version) => version,

        // Ex) `<3.10` or ``
        Bound::Unbounded => {
            return Err(ResolveRequiresPythonError::NoLowerBound(
                requires_python.to_string(),
            ));
        }
    };

    // Take the major and minor version
    let mut versions = version.release().iter().take(2);

    let Some(major) = versions.next().copied() else {
        return Ok(None);
    };

    let minor = versions.next().copied().unwrap_or_default();

    tracing::debug!("Resolved requires-python constraint to: {major}.{minor}");

    let major =
        u8::try_from(major).map_err(|_| ResolveRequiresPythonError::TooLargeMajor(major))?;
    let minor =
        u8::try_from(minor).map_err(|_| ResolveRequiresPythonError::TooLargeMinor(minor))?;

    let lower_bound = PythonVersion::from((major, minor));
    let supported_version = SupportedPythonVersion::iter()
        .find(|supported_version| supported_version.to_python_version() >= lower_bound);

    let Some(supported_version) = supported_version else {
        return Err(ResolveRequiresPythonError::NoSupportedVersion(
            requires_python.to_string(),
        ));
    };

    Ok(Some(
        requires_python.clone().map_value(|_| supported_version),
    ))
}

#[derive(Debug)]
pub enum ResolveRequiresPythonError {
    TooLargeMajor(u64),
    TooLargeMinor(u64),
    NoLowerBound(String),
    NoSupportedVersion(String),
}

impl ResolveRequiresPythonError {
    /// Returns the error without its optional recovery guidance.
    pub(crate) fn message(&self) -> String {
        match self {
            Self::TooLargeMajor(version) => {
                format!(
                    "The major version `{version}` is larger than the maximum supported value 255"
                )
            }
            Self::TooLargeMinor(version) => {
                format!(
                    "The minor version `{version}` is larger than the maximum supported value 255"
                )
            }
            Self::NoLowerBound(version) => {
                format!("value `{version}` does not contain a lower bound")
            }
            Self::NoSupportedVersion(version) => {
                format!("value `{version}` does not include any Python version supported by ty")
            }
        }
    }

    /// Returns guidance for fixing the invalid Python requirement, when available.
    pub(crate) fn hint(&self) -> Option<&'static str> {
        match self {
            Self::NoLowerBound(_) => Some(
                "Add a lower bound to indicate the minimum compatible Python version (e.g., `>=3.13`) or specify a version in `environment.python-version`.",
            ),
            Self::NoSupportedVersion(_) => Some(
                "Adjust `requires-python` to include a supported Python 3 version or specify `environment.python-version` explicitly.",
            ),
            Self::TooLargeMajor(_) | Self::TooLargeMinor(_) => None,
        }
    }
}

impl fmt::Display for ResolveRequiresPythonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message())?;
        if let Some(hint) = self.hint() {
            write!(f, ". {hint}")?;
        }
        Ok(())
    }
}

impl std::error::Error for ResolveRequiresPythonError {}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Eq, get_size2::GetSize)]
#[serde(rename_all = "kebab-case")]
pub struct Tool {
    pub ty: Option<Options>,
}

/// The normalized name of a package.
///
/// Converts the name to lowercase and collapses runs of `-`, `_`, and `.` down to a single `-`.
/// For example, `---`, `.`, and `__` are all converted to a single `-`.
///
/// See: <https://packaging.python.org/en/latest/specifications/name-normalization/>
#[derive(Debug, Default, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct PackageName(String);

impl PackageName {
    /// Create a validated, normalized package name.
    fn new(name: String) -> Result<Self, InvalidPackageNameError> {
        if name.is_empty() {
            return Err(InvalidPackageNameError::Empty);
        }

        if name.starts_with(['-', '_', '.']) {
            return Err(InvalidPackageNameError::NonAlphanumericStart(
                name.chars().next().unwrap(),
            ));
        }

        if name.ends_with(['-', '_', '.']) {
            return Err(InvalidPackageNameError::NonAlphanumericEnd(
                name.chars().last().unwrap(),
            ));
        }

        let Some(start) = name.find(|c: char| {
            !c.is_ascii() || c.is_ascii_uppercase() || matches!(c, '-' | '_' | '.')
        }) else {
            return Ok(Self(name));
        };

        let (already_normalized, maybe_normalized) = name.split_at(start);

        let mut normalized = String::with_capacity(name.len());
        normalized.push_str(already_normalized);
        let mut last = None;

        for c in maybe_normalized.chars() {
            if !c.is_ascii() {
                return Err(InvalidPackageNameError::InvalidCharacter(c));
            }

            if c.is_ascii_uppercase() {
                normalized.push(c.to_ascii_lowercase());
            } else if matches!(c, '-' | '_' | '.') {
                if matches!(last, Some('-' | '_' | '.')) {
                    // Only keep a single instance of `-`, `_` and `.`
                } else {
                    normalized.push('-');
                }
            } else {
                normalized.push(c);
            }

            last = Some(c);
        }

        Ok(Self(normalized))
    }

    /// Returns the underlying package name.
    fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<PackageName> for String {
    fn from(value: PackageName) -> Self {
        value.0
    }
}

impl<'de> Deserialize<'de> for PackageName {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Self::new(s).map_err(serde::de::Error::custom)
    }
}

impl std::fmt::Display for PackageName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl Deref for PackageName {
    type Target = str;
    fn deref(&self) -> &Self::Target {
        self.as_str()
    }
}

#[derive(Error, Debug)]
pub(crate) enum InvalidPackageNameError {
    #[error("name must start with letter or number but it starts with '{0}'")]
    NonAlphanumericStart(char),
    #[error("name must end with letter or number but it ends with '{0}'")]
    NonAlphanumericEnd(char),
    #[error(
        "valid name consists only of ASCII letters and numbers, period, underscore and hyphen but name contains '{0}'"
    )]
    InvalidCharacter(char),
    #[error("name must not be empty")]
    Empty,
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use pep440_rs::Version;
    use ruff_ranged_value::{ValueSource, ValueSourceGuard};

    use super::{PackageName, PyProject, PyProjectError};

    fn parse(content: &str, running: &str) -> Result<PyProject, PyProjectError> {
        let _guard = ValueSourceGuard::new(ValueSource::Cli, true);
        PyProject::deserialize_toml(content, Some(&Version::from_str(running).unwrap()))
    }

    /// A mismatch doesn't stop ty from loading a configuration it understands.
    #[test]
    fn required_version_mismatch_still_parses() {
        let content = "[tool.ty]\nrequired-version = \">=0.0.5\"\n";
        assert!(parse(content, "0.0.4").is_ok());
    }

    #[test]
    fn required_version_mismatch_reported_with_parse_error() {
        let content = "[tool.ty]\nrequired-version = \">=0.0.5\"\nnew-option = true\n";
        assert!(matches!(
            parse(content, "0.0.4"),
            Err(PyProjectError::RequiredVersion { .. })
        ));
    }

    #[test]
    fn parse_error_without_required_version_mismatch() {
        let content = "[tool.ty]\nrequired-version = \">=0.0.5\"\nnew-option = true\n";
        assert!(matches!(
            parse(content, "0.0.5"),
            Err(PyProjectError::TomlSyntax(_))
        ));
    }

    #[test]
    fn normalize() {
        let inputs = [
            "friendly-bard",
            "Friendly-Bard",
            "FRIENDLY-BARD",
            "friendly.bard",
            "friendly_bard",
            "friendly--bard",
            "friendly-.bard",
            "FrIeNdLy-._.-bArD",
        ];

        for input in inputs {
            assert_eq!(
                PackageName::new(input.to_string()).unwrap(),
                PackageName::new("friendly-bard".to_string()).unwrap(),
            );
        }
    }
}
