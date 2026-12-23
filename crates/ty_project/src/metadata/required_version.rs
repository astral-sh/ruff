use std::fmt;
use std::str::FromStr;

use pep440_rs::{Version, VersionSpecifier, VersionSpecifiers, VersionSpecifiersParseError};
use ruff_db::system::ProgramVersion;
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
    /// Checks the release version, ignoring build metadata and display-only identifiers.
    pub(crate) fn check(
        &self,
        running: Option<&ProgramVersion>,
    ) -> Result<(), RequiredVersionError> {
        if let Some(version) = running.and_then(ProgramVersion::version)
            && !self.0.contains(version)
        {
            return Err(RequiredVersionError {
                required: self.clone(),
                running: version.clone(),
            });
        }
        Ok(())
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

#[cfg(test)]
mod tests {
    use insta::assert_snapshot;

    use super::*;
    use crate::test::ProjectTest;

    #[test]
    fn bare_version_means_equals() {
        let required = RequiredVersion::from_str("0.0.5").unwrap();
        let matching = ProgramVersion::new(Version::new([0, 0, 5]));
        let newer = ProgramVersion::new(Version::new([0, 0, 6]));
        assert!(required.check(Some(&matching)).is_ok());
        assert!(required.check(Some(&newer)).is_err());
    }

    #[test]
    fn specifiers() {
        let required = RequiredVersion::from_str(">=0.0.5,<0.1").unwrap();
        let first = ProgramVersion::new(Version::new([0, 0, 5]));
        let older = ProgramVersion::new(Version::new([0, 0, 4]));
        let excluded = ProgramVersion::new(Version::new([0, 1, 0]));
        assert!(required.check(Some(&first)).is_ok());
        assert!(required.check(Some(&older)).is_err());
        assert!(required.check(Some(&excluded)).is_err());
    }

    #[test]
    fn development_build_uses_release_version() {
        let required = RequiredVersion::from_str("0.0.5").unwrap();
        let build = ProgramVersion::with_display(
            Version::new([0, 0, 4]),
            "0.0.4+3 (abc1234 2026-01-01)".to_owned(),
        );
        let mismatch = required.check(Some(&build)).unwrap_err();
        assert_eq!(mismatch.running, Version::new([0, 0, 4]));
    }

    #[test]
    fn unknown_running_version_passes() {
        let required = RequiredVersion::from_str("==0.0.5").unwrap();
        // A numeric commit hash must never be treated as a release.
        let build = ProgramVersion::DisplayOnly("123456789".to_owned());
        assert!(required.check(None).is_ok());
        assert!(required.check(Some(&build)).is_ok());
    }

    #[test]
    fn matching_version() {
        let test = ProjectTest::builder()
            .ty_version("0.0.5")
            .source("ty.toml", r#"required-version = "0.0.5""#)
            .source("main.py", "")
            .build();

        assert_snapshot!(test.render_diagnostics(), @"");
    }

    /// A mismatch is reported in addition to the diagnostics from checking the project with the
    /// configured settings.
    #[test]
    fn mismatch_still_checks_project() {
        let test = ProjectTest::builder()
            .ty_version("0.0.4")
            .source(
                "pyproject.toml",
                r#"
                [tool.ty]
                required-version = ">=0.0.5"

                [tool.ty.rules]
                division-by-zero = "warn"
                "#,
            )
            .source("main.py", "1 / 0")
            .build();

        assert_snapshot!(test.render_diagnostics(), @r#"
        warning[division-by-zero]: Cannot divide object of type `Literal[1]` by zero
         --> main.py:1:1
          |
        1 | 1 / 0
          | ^^^^^

        error[required-version-mismatch]: Required ty version `>=0.0.5` does not match the running version `0.0.4`
         --> pyproject.toml:3:20
          |
        3 | required-version = ">=0.0.5"
          |                    ^^^^^^^^^
        info: Results may differ from a run with a matching version of ty.
        "#);
    }

    #[test]
    fn cli_overrides_project() {
        let mut builder = ProjectTest::builder();
        builder
            .ty_version("0.0.4")
            .source("ty.toml", r#"required-version = ">=0.0.5""#)
            .source("main.py", "");

        assert_snapshot!(builder.build().render_diagnostics(), @r#"
        error[required-version-mismatch]: Required ty version `>=0.0.5` does not match the running version `0.0.4`
         --> ty.toml:1:20
          |
        1 | required-version = ">=0.0.5"
          |                    ^^^^^^^^^
        info: Results may differ from a run with a matching version of ty.
        "#);

        builder.config(r#"required-version = ">=0""#);

        assert_snapshot!(builder.build().render_diagnostics(), @"");
    }

    #[test]
    fn project_overrides_user() {
        let mut builder = ProjectTest::builder();
        builder
            .ty_version("0.0.4")
            .source("/config/ty/ty.toml", r#"required-version = ">=999""#)
            .source("main.py", "");

        // Without a project requirement, the user-level one applies.
        assert_snapshot!(builder.build().render_diagnostics(), @r#"
        error[required-version-mismatch]: Required ty version `>=999` does not match the running version `0.0.4`
         --> /config/ty/ty.toml:1:20
          |
        1 | required-version = ">=999"
          |                    ^^^^^^^
        info: Results may differ from a run with a matching version of ty.
        "#);

        builder.source("ty.toml", r#"required-version = "0.0.4""#);

        assert_snapshot!(builder.build().render_diagnostics(), @"");
    }

    #[test]
    fn cli_overrides_script() {
        let mut builder = ProjectTest::builder();
        builder.ty_version("0.0.4").source(
            "script.py",
            r#"
            # /// script
            # dependencies = []
            #
            # [tool.ty]
            # required-version = ">=0.0.5"
            # ///
            "#,
        );

        assert_snapshot!(builder.build().render_diagnostics(), @r#"
        error[required-version-mismatch]: Required ty version `>=0.0.5` does not match the running version `0.0.4`
         --> script.py:6:22
          |
        6 | # required-version = ">=0.0.5"
          |                      ^^^^^^^^^
        info: Results may differ from a run with a matching version of ty.
        "#);

        builder.config(r#"required-version = ">=0""#);

        assert_snapshot!(builder.build().render_diagnostics(), @"");
    }

    /// The project reports a mismatch with its own requirement. Scripts that inherit the
    /// requirement don't report it again.
    #[test]
    fn script_inherits_project_requirement() {
        let test = ProjectTest::builder()
            .ty_version("0.0.4")
            .source("ty.toml", r#"required-version = ">=0.0.5""#)
            .source(
                "script.py",
                r#"
                # /// script
                # dependencies = []
                #
                # [tool.ty.rules]
                # division-by-zero = "warn"
                # ///
                "#,
            )
            .build();

        assert_snapshot!(test.render_diagnostics(), @r#"
        error[required-version-mismatch]: Required ty version `>=0.0.5` does not match the running version `0.0.4`
         --> ty.toml:1:20
          |
        1 | required-version = ">=0.0.5"
          |                    ^^^^^^^^^
        info: Results may differ from a run with a matching version of ty.
        "#);
    }

    /// A script with its own `tool.ty` table doesn't use the project's configuration file, so the
    /// project's requirement doesn't override the user-level one for the script.
    #[test]
    fn script_uses_user_requirement() {
        let test = ProjectTest::builder()
            .ty_version("0.0.4")
            .source("/config/ty/ty.toml", r#"required-version = ">=999""#)
            .source("ty.toml", r#"required-version = "0.0.4""#)
            .source(
                "script.py",
                r#"
                # /// script
                # dependencies = []
                #
                # [tool.ty.rules]
                # division-by-zero = "warn"
                # ///
                "#,
            )
            .build();

        assert_snapshot!(test.render_diagnostics(), @r#"
        error[required-version-mismatch]: Required ty version `>=999` does not match the running version `0.0.4`
         --> /config/ty/ty.toml:1:20
          |
        1 | required-version = ">=999"
          |                    ^^^^^^^
        info: Results may differ from a run with a matching version of ty.
        "#);
    }

    #[test]
    fn mismatch_reported_with_script_parse_error() {
        let test = ProjectTest::builder()
            .ty_version("0.0.4")
            .source(
                "script.py",
                r#"
                # /// script
                # dependencies = []
                #
                # [tool.ty]
                # required-version = ">=0.0.5"
                # new-option = true
                # ///
                "#,
            )
            .build();

        assert_snapshot!(test.render_diagnostics(), @"
        error[invalid-script-metadata]: unknown field `new-option`, expected one of `baseline`, `project-manager`, `environment`, `src`, `rules`, `terminal`, `analysis`, `overrides`, `required-version`
         --> script.py:7:3
          |
        7 | # new-option = true
          |   ^^^^^^^^^^
        info: Required ty version `>=0.0.5` does not match the running version `0.0.4`
        ");
    }
}
