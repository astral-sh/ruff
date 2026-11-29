#![warn(
    clippy::disallowed_methods,
    reason = "Prefer System trait methods over std methods in ty crates"
)]
use std::sync::LazyLock;

use ruff_db::vendored::{VendoredFileSystem, VendoredPath};
use ruff_python_ast::{ModModule, PythonVersion};
use ruff_python_parser::Parsed;

#[expect(
    dead_code,
    reason = "Shared with build.rs, which uses both halves of the codec"
)]
mod recipe;

/// Serves only the paths and Python versions verified against the bundled source.
/// Python 3.7 needs the parser's errors for positional-only parameters.
fn preparsed(path: &VendoredPath, version: PythonVersion) -> Option<Parsed<ModModule>> {
    const RECIPES: [&[u8]; 3] = [
        include_bytes!(concat!(env!("OUT_DIR"), "/syntax0.bin")),
        include_bytes!(concat!(env!("OUT_DIR"), "/syntax1.bin")),
        include_bytes!(concat!(env!("OUT_DIR"), "/syntax2.bin")),
    ];
    let index = recipe::STUBS
        .iter()
        .position(|&name| name == path.as_str())?;
    (version >= PythonVersion::PY38 && PythonVersion::iter().any(|v| v == version))
        .then(|| recipe::decode(RECIPES[index]))
}

/// The source commit of the vendored typeshed.
pub const SOURCE_COMMIT: &str =
    include_str!("../vendor/typeshed/source_commit.txt").trim_ascii_end();

static_assertions::const_assert_eq!(SOURCE_COMMIT.len(), 40);

// The file path here is hardcoded in this crate's `build.rs` script.
// Luckily this crate will fail to build if this file isn't available at build time.
static TYPESHED_ZIP_BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/zipped_typeshed.zip"));

pub fn file_system() -> &'static VendoredFileSystem {
    static VENDORED_TYPESHED_STUBS: LazyLock<VendoredFileSystem> = LazyLock::new(|| {
        VendoredFileSystem::new_static(TYPESHED_ZIP_BYTES)
            .unwrap()
            .with_preparsed(preparsed)
    });
    &VENDORED_TYPESHED_STUBS
}

#[cfg(test)]
mod tests {
    use std::io::{self, Read};
    use std::path::Path;

    use ruff_db::vendored::VendoredPath;

    use super::*;

    #[test]
    fn bundled_syntax_roundtrip() {
        let fs = file_system();
        for name in recipe::STUBS {
            let path = VendoredPath::new(name);
            let source = fs.read_to_string(path).unwrap();
            for version in PythonVersion::iter().filter(|v| *v >= PythonVersion::PY38) {
                let options =
                    ruff_python_parser::ParseOptions::from(ruff_python_ast::PySourceType::Stub)
                        .with_target_version(version);
                let ordinary = ruff_python_parser::parse_unchecked(&source, options)
                    .try_into_module()
                    .unwrap();
                let reconstructed = fs.preparsed(path, version).unwrap();
                assert_eq!(reconstructed, ordinary);
                assert_eq!(format!("{reconstructed:?}"), format!("{ordinary:?}"));
            }
            assert!(fs.preparsed(path, PythonVersion::PY37).is_none());
            assert!(
                fs.preparsed(
                    path,
                    PythonVersion {
                        major: 3,
                        minor: 99
                    }
                )
                .is_none()
            );
            let custom = VendoredFileSystem::new_static(TYPESHED_ZIP_BYTES).unwrap();
            assert!(custom.preparsed(path, PythonVersion::latest_ty()).is_none());
        }
        assert!(
            fs.preparsed(
                VendoredPath::new("stdlib/sys.pyi"),
                PythonVersion::latest_ty()
            )
            .is_none()
        );
    }

    #[test]
    fn typeshed_zip_created_at_build_time() {
        let mut typeshed_zip_archive =
            zip::ZipArchive::new(io::Cursor::new(TYPESHED_ZIP_BYTES)).unwrap();

        let mut functools_module_stub = typeshed_zip_archive
            .by_name("stdlib/functools.pyi")
            .unwrap();
        assert!(functools_module_stub.is_file());

        let mut functools_module_stub_source = String::new();
        functools_module_stub
            .read_to_string(&mut functools_module_stub_source)
            .unwrap();

        assert!(functools_module_stub_source.contains("def update_wrapper("));
    }

    #[test]
    fn typeshed_vfs_consistent_with_vendored_stubs() {
        let vendored_typeshed_dir = Path::new("vendor/typeshed").canonicalize().unwrap();
        let vendored_typeshed_stubs = file_system();

        let mut empty_iterator = true;
        for entry in walkdir::WalkDir::new(&vendored_typeshed_dir).min_depth(1) {
            empty_iterator = false;
            let entry = entry.unwrap();
            let absolute_path = entry.path();
            let file_type = entry.file_type();

            let relative_path = absolute_path
                .strip_prefix(&vendored_typeshed_dir)
                .unwrap_or_else(|_| {
                    panic!("Expected {absolute_path:?} to be a child of {vendored_typeshed_dir:?}")
                });

            let vendored_path = <&VendoredPath>::try_from(relative_path)
                .unwrap_or_else(|_| panic!("Expected {relative_path:?} to be valid UTF-8"));

            assert!(
                vendored_typeshed_stubs.exists(vendored_path),
                "Expected {vendored_path:?} to exist in the `VendoredFileSystem`!

                Vendored file system:

                {vendored_typeshed_stubs:#?}
                "
            );

            let vendored_path_kind = vendored_typeshed_stubs
                .metadata(vendored_path)
                .unwrap_or_else(|_| {
                    panic!(
                        "Expected metadata for {vendored_path:?} to be retrievable from the `VendoredFileSystem!

                        Vendored file system:

                        {vendored_typeshed_stubs:#?}
                        "
                    )
                })
                .kind();

            assert_eq!(
                vendored_path_kind.is_directory(),
                file_type.is_dir(),
                "{vendored_path:?} had type {vendored_path_kind:?}, inconsistent with fs path {relative_path:?}: {file_type:?}"
            );
        }

        assert!(
            !empty_iterator,
            "Expected there to be at least one file or directory in the vendored typeshed stubs!"
        );
    }
}
