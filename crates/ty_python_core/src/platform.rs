use std::fmt::{Display, Formatter};
use ty_combine::Combine;

/// The target platform to assume when resolving types.
#[derive(Debug, Clone, PartialEq, Eq, Hash, get_size2::GetSize)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize, ruff_macros::RustDoc),
    serde(rename_all = "kebab-case")
)]
pub enum PythonPlatform {
    /// Do not make any assumptions about the target platform.
    All,

    /// Assume a specific target platform like `linux`, `darwin` or `win32`.
    ///
    /// We use a string (instead of individual enum variants), as the set of possible platforms
    /// may change over time. See <https://docs.python.org/3/library/sys.html#sys.platform> for
    /// some known platform identifiers.
    #[cfg_attr(feature = "serde", serde(untagged))]
    Identifier(String),
}

impl From<String> for PythonPlatform {
    fn from(platform: String) -> Self {
        match platform.as_str() {
            "all" => PythonPlatform::All,
            _ => PythonPlatform::Identifier(platform.clone()),
        }
    }
}

/// Well-known values of [`sys.platform`], plus ty's own `all`.
///
/// See <https://docs.python.org/3/library/sys.html#sys.platform>.
const KNOWN_PLATFORMS: &[&str] = &[
    "all",
    "aix",
    "android",
    "cygwin",
    "darwin",
    "emscripten",
    "ios",
    "linux",
    "wasi",
    "win32",
];

impl PythonPlatform {
    /// Returns the expected spelling if this platform is very likely a misspelling of a
    /// well-known platform, e.g. `Linux` instead of `linux` or `windows` instead of `win32`.
    ///
    /// Returns `None` for well-known platforms and for any other value, because there's no
    /// complete list of valid `sys.platform` values.
    pub fn suggested_spelling(&self) -> Option<&'static str> {
        let PythonPlatform::Identifier(name) = self else {
            return None;
        };

        if KNOWN_PLATFORMS.contains(&name.as_str()) {
            return None;
        }

        let lowercase = name.to_ascii_lowercase();
        match lowercase.as_str() {
            "windows" => Some("win32"),
            "macos" => Some("darwin"),
            _ => KNOWN_PLATFORMS
                .iter()
                .copied()
                .find(|known| *known == lowercase),
        }
    }
}

impl Display for PythonPlatform {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            PythonPlatform::All => f.write_str("all"),
            PythonPlatform::Identifier(name) => f.write_str(name),
        }
    }
}

impl Default for PythonPlatform {
    fn default() -> Self {
        if cfg!(target_os = "windows") {
            PythonPlatform::Identifier("win32".to_string())
        } else if cfg!(target_os = "macos") {
            PythonPlatform::Identifier("darwin".to_string())
        } else if cfg!(target_os = "android") {
            PythonPlatform::Identifier("android".to_string())
        } else if cfg!(target_os = "ios") {
            PythonPlatform::Identifier("ios".to_string())
        } else {
            PythonPlatform::Identifier("linux".to_string())
        }
    }
}

impl Combine for PythonPlatform {
    fn combine_with(&mut self, _other: Self) {}
}

#[cfg(feature = "schemars")]
mod schema {
    use super::PythonPlatform;
    use ruff_db::RustDoc;
    use schemars::{JsonSchema, Schema, SchemaGenerator};
    use serde_json::Value;

    impl JsonSchema for PythonPlatform {
        fn schema_name() -> std::borrow::Cow<'static, str> {
            std::borrow::Cow::Borrowed("PythonPlatform")
        }

        fn json_schema(_gen: &mut SchemaGenerator) -> Schema {
            fn constant(value: &str, description: &str) -> Value {
                let mut schema = schemars::json_schema!({ "const": value });
                schema.ensure_object().insert(
                    "description".to_string(),
                    Value::String(description.to_string()),
                );
                schema.into()
            }

            // Hard code some well known values, but allow any other string as well.
            let mut any_of = vec![schemars::json_schema!({ "type": "string" }).into()];
            // Promote well-known values for better auto-completion.
            // Using `const` over `enumValues` as recommended [here](https://github.com/SchemaStore/schemastore/blob/master/CONTRIBUTING.md#documenting-enums).
            any_of.push(constant(
                "all",
                "Do not make any assumptions about the target platform.",
            ));
            any_of.push(constant("darwin", "Darwin"));
            any_of.push(constant("linux", "Linux"));
            any_of.push(constant("win32", "Windows"));

            let mut schema = Schema::default();
            let object = schema.ensure_object();
            object.insert("anyOf".to_string(), Value::Array(any_of));
            object.insert(
                "description".to_string(),
                Value::String(<PythonPlatform as RustDoc>::rust_doc().to_string()),
            );

            schema
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PythonPlatform;

    fn suggestion(platform: &str) -> Option<&'static str> {
        PythonPlatform::from(platform.to_string()).suggested_spelling()
    }

    #[test]
    fn well_known_platforms_have_no_suggestion() {
        for platform in ["all", "linux", "darwin", "win32", "ios", "android"] {
            assert_eq!(suggestion(platform), None, "{platform}");
        }
    }

    #[test]
    fn unknown_platforms_have_no_suggestion() {
        for platform in ["freebsd14", "sunos5", "my-platform"] {
            assert_eq!(suggestion(platform), None, "{platform}");
        }
    }

    #[test]
    fn wrong_casing_suggests_canonical_spelling() {
        assert_eq!(suggestion("Linux"), Some("linux"));
        assert_eq!(suggestion("Darwin"), Some("darwin"));
        assert_eq!(suggestion("WIN32"), Some("win32"));
        assert_eq!(suggestion("All"), Some("all"));
    }

    #[test]
    fn common_aliases_suggest_canonical_spelling() {
        assert_eq!(suggestion("windows"), Some("win32"));
        assert_eq!(suggestion("Windows"), Some("win32"));
        assert_eq!(suggestion("macos"), Some("darwin"));
        assert_eq!(suggestion("macOS"), Some("darwin"));
    }
}
