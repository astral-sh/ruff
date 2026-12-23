use std::ops::Deref;

#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer};
use thiserror::Error;

/// The normalized name of a package.
///
/// Converts the name to lowercase and collapses runs of `-`, `_`, and `.` down to a single `-`.
/// For example, `---`, `.`, and `__` are all converted to a single `-`.
///
/// See: <https://packaging.python.org/en/latest/specifications/name-normalization/>
#[derive(Debug, Default, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, get_size2::GetSize)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct PackageName(String);

impl PackageName {
    /// Create a validated, normalized package name.
    fn new(name: String) -> Result<Self, InvalidPackageNameError> {
        if name.is_empty() {
            return Err(InvalidPackageNameError::Empty);
        }

        if let Some(c @ ('-' | '_' | '.')) = name.chars().next() {
            return Err(InvalidPackageNameError::NonAlphanumericStart(c));
        }

        if let Some(c @ ('-' | '_' | '.')) = name.chars().next_back() {
            return Err(InvalidPackageNameError::NonAlphanumericEnd(c));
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

    /// Extracts and normalizes the distribution name before any extras, version, URL or marker.
    /// The package manager validates the rest of the requirement.
    pub(super) fn from_requirement(requirement: &str) -> Option<Self> {
        let requirement = requirement.trim_start();
        let end = requirement
            .find(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '-' | '_' | '.'))
            .unwrap_or(requirement.len());
        Self::new(requirement[..end].to_owned()).ok()
    }

    /// Returns the underlying package name.
    pub(super) fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<PackageName> for String {
    fn from(value: PackageName) -> Self {
        value.0
    }
}

#[cfg(feature = "serde")]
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
enum InvalidPackageNameError {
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
    use super::PackageName;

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

    #[test]
    fn requirement_names() {
        assert_eq!(PackageName::from_requirement("foo").as_deref(), Some("foo"));
        assert_eq!(
            PackageName::from_requirement("  Friendly._-Bard[extra]>=1").as_deref(),
            Some("friendly-bard")
        );
        assert_eq!(
            PackageName::from_requirement("foo @ https://example.com/foo.whl").as_deref(),
            Some("foo")
        );
        assert_eq!(
            PackageName::from_requirement("foo; python_version >= '3.12'").as_deref(),
            Some("foo")
        );
    }

    #[test]
    fn invalid_requirement_names() {
        assert!(PackageName::from_requirement("").is_none());
        assert!(PackageName::from_requirement("-foo").is_none());
        assert!(PackageName::from_requirement("foo- >= 1").is_none());
    }
}
