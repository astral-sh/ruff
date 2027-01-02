//! Rules from [flake8-type-checking](https://pypi.org/project/flake8-type-checking/).
pub(crate) mod helpers;
mod imports;
pub(crate) mod rules;
pub mod settings;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use itertools::Itertools;
    use ruff_python_ast::PythonVersion;
    use rustc_hash::FxHashMap;
    use test_case::test_case;

    use crate::registry::{Linter, Rule};
    use crate::rules::flake8_type_checking::settings::RuntimeSemantics;
    use crate::test::{test_path, test_snippet};
    use crate::{assert_diagnostics, assert_diagnostics_diff, settings};

    #[test_case(Rule::RuntimeImportInTypeCheckingBlock, Path::new("quote.py"))]
    #[test_case(Rule::TypingOnlyFirstPartyImport, Path::new("TC001.py"))]
    #[test_case(Rule::TypingOnlyStandardLibraryImport, Path::new("TC003.py"))]
    #[test_case(Rule::TypingOnlyStandardLibraryImport, Path::new("init_var.py"))]
    #[test_case(Rule::TypingOnlyStandardLibraryImport, Path::new("kw_only.py"))]
    #[test_case(Rule::TypingOnlyThirdPartyImport, Path::new("TC002.py"))]
    #[test_case(Rule::TypingOnlyThirdPartyImport, Path::new("quote.py"))]
    #[test_case(Rule::TypingOnlyThirdPartyImport, Path::new("strict.py"))]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_type_checking").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(&[Rule::TypingOnlyFirstPartyImport], Path::new("TC001.py"))]
    #[test_case(&[Rule::TypingOnlyThirdPartyImport], Path::new("TC002.py"))]
    #[test_case(&[Rule::TypingOnlyStandardLibraryImport], Path::new("TC003.py"))]
    fn add_future_import(rules: &[Rule], path: &Path) -> Result<()> {
        let name = rules
            .iter()
            .map(|rule| rule.name().as_str().strip_prefix("typing-only-").unwrap())
            .join("-");
        let snapshot = format!("add_future_import__{}_{}", name, path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_type_checking").join(path).as_path(),
            &settings::LinterSettings {
                future_annotations: true,
                // also enable quoting annotations to check the interaction. the future import
                // should take precedence.
                flake8_type_checking: super::settings::Settings {
                    quote_annotations: true,
                    ..Default::default()
                },
                ..settings::LinterSettings::for_rules(rules.iter().copied())
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::TypingOnlyStandardLibraryImport, Path::new("TC003.py"))]
    fn add_future_import_dataclass_kw_only_py313(rule: Rule, path: &Path) -> Result<()> {
        let snapshot = format!(
            "add_future_import_kw_only__{}_{}",
            rule.name(),
            path.to_string_lossy()
        );
        let diagnostics = test_path(
            Path::new("flake8_type_checking").join(path).as_path(),
            &settings::LinterSettings {
                future_annotations: true,
                // The issue in #21121 also didn't trigger on Python 3.14
                unresolved_target_version: PythonVersion::PY313.into(),
                ..settings::LinterSettings::for_rule(rule)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Path::new("TC010_1.py"), PythonVersion::PY313)]
    #[test_case(Path::new("TC010_2.py"), PythonVersion::PY313)]
    #[test_case(Path::new("TC010_3.py"), PythonVersion::PY313)]
    #[test_case(Path::new("TC010_1.py"), PythonVersion::PY314)]
    #[test_case(Path::new("TC010_2.py"), PythonVersion::PY314)]
    #[test_case(Path::new("TC010_3.py"), PythonVersion::PY314)]
    fn runtime_string_union(path: &Path, target_version: PythonVersion) -> Result<()> {
        let settings = settings::LinterSettings::for_rule(Rule::RuntimeStringUnion)
            .with_target_version(target_version);
        let snapshot = format!(
            "runtime-string-union_{target_version}_{}",
            path.to_string_lossy()
        );

        assert_diagnostics_diff!(
            snapshot,
            Path::new("flake8_type_checking").join(path),
            &settings,
            &settings.clone().with_preview_mode(),
        );
        Ok(())
    }

    #[test_case(Rule::RuntimeImportInTypeCheckingBlock, Path::new("quote.py"))]
    #[test_case(Rule::TypingOnlyThirdPartyImport, Path::new("quote.py"))]
    fn quote(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("quote_{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_type_checking").join(path).as_path(),
            &settings::LinterSettings {
                flake8_type_checking: super::settings::Settings {
                    quote_annotations: true,
                    ..Default::default()
                },
                ..settings::LinterSettings::for_rule(rule_code)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::TypingOnlyThirdPartyImport, Path::new("strict.py"))]
    #[test_case(Rule::TypingOnlyStandardLibraryImport, Path::new("init_var.py"))]
    #[test_case(Rule::TypingOnlyStandardLibraryImport, Path::new("kw_only.py"))]
    fn strict(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("strict_{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_type_checking").join(path).as_path(),
            &settings::LinterSettings {
                flake8_type_checking: super::settings::Settings {
                    strict: true,
                    ..Default::default()
                },
                ..settings::LinterSettings::for_rule(rule_code)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(
        Rule::TypingOnlyStandardLibraryImport,
        Path::new("runtime_evaluated_base_classes_4.py")
    )]
    #[test_case(
        Rule::RuntimeImportInTypeCheckingBlock,
        Path::new("runtime_evaluated_base_classes_4.py")
    )]
    fn runtime_evaluated_base_classes(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_type_checking").join(path).as_path(),
            &settings::LinterSettings {
                flake8_type_checking: super::settings::Settings {
                    runtime_evaluated_base_classes: FxHashMap::from_iter([
                        ("pydantic.BaseModel".to_string(), RuntimeSemantics::Required),
                        (
                            "sqlalchemy.orm.DeclarativeBase".to_string(),
                            RuntimeSemantics::Ambiguous,
                        ),
                    ]),
                    ..Default::default()
                },
                ..settings::LinterSettings::for_rule(rule_code)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(
        Rule::TypingOnlyStandardLibraryImport,
        Path::new("runtime_evaluated_decorators_4.py")
    )]
    #[test_case(
        Rule::RuntimeImportInTypeCheckingBlock,
        Path::new("runtime_evaluated_decorators_4.py")
    )]
    fn runtime_evaluated_decorators(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_type_checking").join(path).as_path(),
            &settings::LinterSettings {
                flake8_type_checking: super::settings::Settings {
                    runtime_evaluated_decorators: FxHashMap::from_iter([
                        ("attrs.define".to_string(), RuntimeSemantics::Required),
                        ("attrs.frozen".to_string(), RuntimeSemantics::Required),
                        (
                            "pydantic.validate_call".to_string(),
                            RuntimeSemantics::Required,
                        ),
                        (
                            "sqlalchemy.orm.declared_attr".to_string(),
                            RuntimeSemantics::Ambiguous,
                        ),
                    ]),
                    ..Default::default()
                },
                ..settings::LinterSettings::for_rule(rule_code)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::TypingOnlyStandardLibraryImport, Path::new("module/direct.py"))]
    #[test_case(Rule::TypingOnlyStandardLibraryImport, Path::new("module/import.py"))]
    #[test_case(
        Rule::TypingOnlyStandardLibraryImport,
        Path::new("module/undefined.py")
    )]
    fn base_class_same_file(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_type_checking").join(path).as_path(),
            &settings::LinterSettings {
                flake8_type_checking: super::settings::Settings {
                    runtime_evaluated_base_classes: FxHashMap::from_iter([(
                        "module.direct.MyBaseClass".to_string(),
                        RuntimeSemantics::Required,
                    )]),
                    ..Default::default()
                },
                ..settings::LinterSettings::for_rule(rule_code)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::RuntimeImportInTypeCheckingBlock, Path::new("module/app.py"))]
    #[test_case(Rule::TypingOnlyStandardLibraryImport, Path::new("module/routes.py"))]
    fn decorator_same_file(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_type_checking").join(path).as_path(),
            &settings::LinterSettings {
                flake8_type_checking: super::settings::Settings {
                    runtime_evaluated_decorators: FxHashMap::from_iter([
                        (
                            "fastapi.FastAPI.get".to_string(),
                            RuntimeSemantics::Required,
                        ),
                        (
                            "fastapi.FastAPI.put".to_string(),
                            RuntimeSemantics::Required,
                        ),
                        (
                            "module.app.AppContainer.app.get".to_string(),
                            RuntimeSemantics::Required,
                        ),
                        (
                            "module.app.AppContainer.app.put".to_string(),
                            RuntimeSemantics::Required,
                        ),
                        ("module.app.app.get".to_string(), RuntimeSemantics::Required),
                        ("module.app.app.put".to_string(), RuntimeSemantics::Required),
                        (
                            "module.app.app_container.app.get".to_string(),
                            RuntimeSemantics::Required,
                        ),
                        (
                            "module.app.app_container.app.put".to_string(),
                            RuntimeSemantics::Required,
                        ),
                    ]),
                    ..Default::default()
                },
                ..settings::LinterSettings::for_rule(rule_code)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(
        r"
        from __future__ import annotations

        import pandas as pd

        def f(x: pd.DataFrame):
            pass
    ",
        "no_typing_import"
    )]
    #[test_case(
        r"
        from __future__ import annotations

        from typing import TYPE_CHECKING

        import pandas as pd

        def f(x: pd.DataFrame):
            pass
    ",
        "typing_import_before_package_import"
    )]
    #[test_case(
        r"
        from __future__ import annotations

        import pandas as pd

        from typing import TYPE_CHECKING

        def f(x: pd.DataFrame):
            pass
    ",
        "typing_import_after_package_import"
    )]
    #[test_case(
        r"
        from __future__ import annotations

        import pandas as pd

        def f(x: pd.DataFrame):
            pass

        from typing import TYPE_CHECKING
    ",
        "typing_import_after_usage"
    )]
    #[test_case(
        r"
        from __future__ import annotations

        from typing import TYPE_CHECKING

        import pandas as pd

        if TYPE_CHECKING:
            import os

        def f(x: pd.DataFrame):
            pass
    ",
        "type_checking_block_own_line"
    )]
    #[test_case(
        r"
        from __future__ import annotations

        from typing import TYPE_CHECKING

        import pandas as pd

        if TYPE_CHECKING: import os

        def f(x: pd.DataFrame):
            pass
    ",
        "type_checking_block_inline"
    )]
    #[test_case(
        r"
        from __future__ import annotations

        from typing import TYPE_CHECKING

        import pandas as pd

        if TYPE_CHECKING:
            # This is a comment.
            import os

        def f(x: pd.DataFrame):
            pass
    ",
        "type_checking_block_comment"
    )]
    #[test_case(
        r"
        from __future__ import annotations

        from typing import TYPE_CHECKING

        import pandas as pd

        def f(x: pd.DataFrame):
            pass

        if TYPE_CHECKING:
            import os
    ",
        "type_checking_block_after_usage"
    )]
    #[test_case(
        r"
        from __future__ import annotations

        from pandas import (
            DataFrame,  # DataFrame
            Series,  # Series
        )

        def f(x: DataFrame):
            pass
    ",
        "import_from"
    )]
    #[test_case(
        r"
        from __future__ import annotations

        from typing import TYPE_CHECKING

        from pandas import (
            DataFrame,  # DataFrame
            Series,  # Series
        )

        if TYPE_CHECKING:
            import os

        def f(x: DataFrame):
            pass
    ",
        "import_from_type_checking_block"
    )]
    #[test_case(
        r"
        from __future__ import annotations

        from typing import TYPE_CHECKING

        from pandas import (
            DataFrame,  # DataFrame
            Series,  # Series
        )

        def f(x: DataFrame, y: Series):
            pass
    ",
        "multiple_members"
    )]
    #[test_case(
        r"
        from __future__ import annotations

        from typing import TYPE_CHECKING

        import os, sys

        def f(x: os, y: sys):
            pass
    ",
        "multiple_modules_same_type"
    )]
    #[test_case(
        r"
        from __future__ import annotations

        from typing import TYPE_CHECKING

        import os, pandas

        def f(x: os, y: pandas):
            pass
    ",
        "multiple_modules_different_types"
    )]
    #[test_case(
        r"
        from __future__ import annotations

        from typing import TYPE_CHECKING, TypeAlias
        if TYPE_CHECKING:
            from foo import Foo  # TC004

        a: TypeAlias = Foo | None  # OK
    ",
        "tc004_precedence_over_tc007"
    )]
    #[test_case(
        r"
        from __future__ import annotations

        from typing import TypeAlias

        a: TypeAlias = 'int | None'  # TC008
        b: TypeAlias = 'int' | None  # TC010
    ",
        "tc010_precedence_over_tc008"
    )]
    fn contents(contents: &str, snapshot: &str) {
        let diagnostics = test_snippet(
            contents,
            &settings::LinterSettings::for_rules(Linter::Flake8TypeChecking.rules()),
        );
        assert_diagnostics!(snapshot, diagnostics);
    }

    #[test_case(
        Rule::RuntimeStringUnion,
        "x: \"int # comment\" | None = 1\n",
        "x: (int # comment\n) | None = 1\n";
        "tc010_trailing_comment"
    )]
    #[test_case(
        Rule::RuntimeStringUnion,
        "x: (\"int # comment\") | None = 1\n",
        "x: (int # comment\n) | None = 1\n";
        "tc010_parenthesized_trailing_comment"
    )]
    #[test_case(
        Rule::RuntimeStringUnion,
        "x: \"\"\"int |\nstr # comment\"\"\" | None = 1\n",
        "x: (int |\nstr # comment\n) | None = 1\n";
        "tc010_multiline_trailing_comment"
    )]
    #[test_case(
        Rule::QuotedTypeAlias,
        "from typing import Literal\ntype X = \"Literal['#foo']\" | None\n",
        "from typing import Literal\ntype X = Literal['#foo'] | None\n";
        "tc008_hash_inside_nested_string"
    )]
    #[test_case(
        Rule::QuotedTypeAlias,
        "type X = \"int # comment\" | None\n",
        "type X = (int # comment\n) | None\n";
        "tc008_trailing_comment"
    )]
    fn unquote_comment_preserves_trailing_code(rule: Rule, source: &str, expected: &str) {
        use ruff_diagnostics::Applicability;
        use ruff_python_parser::parse_module;
        use ruff_text_size::Ranged;

        let settings = settings::LinterSettings::for_rule(rule)
            .with_target_version(PythonVersion::PY313)
            .with_preview_mode();
        let diagnostics = test_snippet(source, &settings);
        assert_eq!(diagnostics.len(), 1);

        let fix = diagnostics[0].fix().expect("Expected autofix");
        assert_eq!(fix.applicability(), Applicability::Safe);

        let edits = fix.edits();
        assert_eq!(edits.len(), 1);
        let edit = &edits[0];

        let mut fixed =
            String::with_capacity(source.len() + edit.content().unwrap_or_default().len());
        fixed.push_str(&source[..usize::from(edit.start())]);
        fixed.push_str(edit.content().unwrap_or_default());
        fixed.push_str(&source[usize::from(edit.end())..]);

        assert_eq!(fixed, expected);
        assert!(
            parse_module(&fixed).is_ok(),
            "Fixed code must be valid Python:\n{fixed}"
        );
    }
}
