//! Effective program settings, taking into account pyproject.toml and
//! command-line options. Structure is optimized for internal usage, as opposed
//! to external visibility or parsing.

use regex::Regex;
use rustc_hash::FxHashSet;
use std::fmt::{Display, Formatter};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use types::CompiledPerFileTargetVersionList;

use ruff_macros::CacheKey;
use ruff_python_ast::PythonVersion;

use crate::line_width::LineLength;
use crate::registry::Rule;
use crate::rules::{
    flake8_annotations, flake8_bandit, flake8_boolean_trap, flake8_bugbear, flake8_builtins,
    flake8_comprehensions, flake8_copyright, flake8_errmsg, flake8_gettext,
    flake8_implicit_str_concat, flake8_import_conventions, flake8_pytest_style, flake8_quotes,
    flake8_self, flake8_tidy_imports, flake8_type_checking, flake8_unused_arguments, isort, mccabe,
    pep8_naming, pycodestyle, pydoclint, pydocstyle, pyflakes, pylint, pyupgrade, ruff,
};
use crate::settings::types::{CompiledPerFileIgnoreList, ExtensionMapping, FilePatternSet};
use crate::{RuleSelector, fs};

use super::line_width::IndentWidth;

use self::fix_safety_table::FixSafetyTable;
use self::rule_table::RuleTable;
use self::types::PreviewMode;
use crate::rule_selector::PreviewOptions;

pub mod fix_safety_table;
pub mod flags;
pub mod rule_table;
pub mod types;

/// `display_settings!` is a macro that can display and format struct fields in a readable,
/// namespaced format. It's particularly useful at generating `Display` implementations
/// for types used in settings.
///
/// # Example
/// ```
/// use std::fmt;
/// use ruff_linter::display_settings;
/// #[derive(Default)]
/// struct Settings {
///     option_a: bool,
///     sub_settings: SubSettings,
///     option_b: String,
/// }
///
/// struct SubSettings {
///     name: String
/// }
///
/// impl Default for SubSettings {
///     fn default() -> Self {
///         Self { name: "Default Name".into() }
///     }
///
/// }
///
/// impl fmt::Display for SubSettings {
///     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
///         display_settings! {
///             formatter = f,
///             namespace = "sub_settings",
///             fields = [
///                 self.name | quoted
///             ]
///         }
///         Ok(())
///     }
///
/// }
///
/// impl fmt::Display for Settings {
///     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
///         display_settings! {
///             formatter = f,
///             fields = [
///                 self.option_a,
///                 self.sub_settings | nested,
///                 self.option_b | quoted,
///             ]
///         }
///         Ok(())
///     }
///
/// }
///
/// const EXPECTED_OUTPUT: &str = r#"option_a = false
/// sub_settings.name = "Default Name"
/// option_b = ""
/// "#;
///
/// fn main() {
///     let settings = Settings::default();
///     assert_eq!(format!("{settings}"), EXPECTED_OUTPUT);
/// }
/// ```
#[macro_export]
macro_rules! display_settings {
    (formatter = $fmt:ident, namespace = $namespace:literal, fields = [$($settings:ident.$field:ident $(| $modifier:tt)?),* $(,)?]) => {
        {
            const _PREFIX: &str = concat!($namespace, ".");
            $(
                display_settings!(@field $fmt, _PREFIX, $settings.$field $(| $modifier)?);
            )*
        }
    };
    (formatter = $fmt:ident, fields = [$($settings:ident.$field:ident $(| $modifier:tt)?),* $(,)?]) => {
        {
            const _PREFIX: &str = "";
            $(
                display_settings!(@field $fmt, _PREFIX, $settings.$field $(| $modifier)?);
            )*
        }
    };
    (@field $fmt:ident, $prefix:ident, $settings:ident.$field:ident | debug) => {
        writeln!($fmt, "{}{} = {:?}", $prefix, stringify!($field), $settings.$field)?;
    };
    (@field $fmt:ident, $prefix:ident, $settings:ident.$field:ident | path) => {
        writeln!($fmt, "{}{} = \"{}\"", $prefix, stringify!($field), $settings.$field.display())?;
    };
    (@field $fmt:ident, $prefix:ident, $settings:ident.$field:ident | quoted) => {
        writeln!($fmt, "{}{} = \"{}\"", $prefix, stringify!($field), $settings.$field)?;
    };
    (@field $fmt:ident, $prefix:ident, $settings:ident.$field:ident | globmatcher) => {
        writeln!($fmt, "{}{} = \"{}\"", $prefix, stringify!($field), $settings.$field.glob())?;
    };
    (@field $fmt:ident, $prefix:ident, $settings:ident.$field:ident | nested) => {
        write!($fmt, "{}", $settings.$field)?;
    };
    (@field $fmt:ident, $prefix:ident, $settings:ident.$field:ident | optional) => {
        {
            write!($fmt, "{}{} = ", $prefix, stringify!($field))?;
            match &$settings.$field {
                Some(value) => writeln!($fmt, "{}", value)?,
                None        => writeln!($fmt, "none")?
            };
        }
    };
    (@field $fmt:ident, $prefix:ident, $settings:ident.$field:ident | array) => {
        {
            write!($fmt, "{}{} = ", $prefix, stringify!($field))?;
            if $settings.$field.is_empty() {
                writeln!($fmt, "[]")?;
            } else {
                writeln!($fmt, "[")?;
                for elem in &$settings.$field {
                    writeln!($fmt, "\t{elem},")?;
                }
                writeln!($fmt, "]")?;
            }
        }
    };
    (@field $fmt:ident, $prefix:ident, $settings:ident.$field:ident | map) => {
        {
            use itertools::Itertools;

            write!($fmt, "{}{} = ", $prefix, stringify!($field))?;
            if $settings.$field.is_empty() {
                writeln!($fmt, "{{}}")?;
            } else {
                writeln!($fmt, "{{")?;
                for (key, value) in $settings.$field.iter().sorted_by(|(left, _), (right, _)| left.cmp(right)) {
                    writeln!($fmt, "\t{key} = {value},")?;
                }
                writeln!($fmt, "}}")?;
            }
        }
    };
    (@field $fmt:ident, $prefix:ident, $settings:ident.$field:ident | set) => {
        {
            use itertools::Itertools;

            write!($fmt, "{}{} = ", $prefix, stringify!($field))?;
            if $settings.$field.is_empty() {
                writeln!($fmt, "[]")?;
            } else {
                writeln!($fmt, "[")?;
                for elem in $settings.$field.iter().sorted_by(|left, right| left.cmp(right)) {
                    writeln!($fmt, "\t{elem},")?;
                }
                writeln!($fmt, "]")?;
            }
        }
    };
    (@field $fmt:ident, $prefix:ident, $settings:ident.$field:ident | paths) => {
        {
            write!($fmt, "{}{} = ", $prefix, stringify!($field))?;
            if $settings.$field.is_empty() {
                writeln!($fmt, "[]")?;
            } else {
                writeln!($fmt, "[")?;
                for elem in &$settings.$field {
                    writeln!($fmt, "\t\"{}\",", elem.display())?;
                }
                writeln!($fmt, "]")?;
            }
        }
    };
    (@field $fmt:ident, $prefix:ident, $settings:ident.$field:ident) => {
        writeln!($fmt, "{}{} = {}", $prefix, stringify!($field), $settings.$field)?;
    };
}

#[derive(Debug, Clone, CacheKey)]
#[expect(clippy::struct_excessive_bools)]
pub struct LinterSettings {
    pub exclude: FilePatternSet,
    pub extension: ExtensionMapping,
    pub project_root: PathBuf,

    pub rules: RuleTable,
    pub per_file_ignores: CompiledPerFileIgnoreList,
    pub fix_safety: FixSafetyTable,

    /// The non-path-resolved Python version specified by the `target-version` input option.
    ///
    /// If you have a `Checker` available, see its `target_version` method instead.
    ///
    /// Otherwise, see [`LinterSettings::resolve_target_version`] for a way to obtain the Python
    /// version for a given file, while respecting the overrides in `per_file_target_version`.
    pub unresolved_target_version: TargetVersion,
    /// Path-specific overrides to `unresolved_target_version`.
    ///
    /// If you have a `Checker` available, see its `target_version` method instead.
    ///
    /// Otherwise, see [`LinterSettings::resolve_target_version`] for a way to check a given
    /// [`Path`] against these patterns, while falling back to `unresolved_target_version` if none
    /// of them match.
    pub per_file_target_version: CompiledPerFileTargetVersionList,
    pub preview: PreviewMode,
    pub explicit_preview_rules: bool,

    // Rule-specific settings
    pub allowed_confusables: FxHashSet<char>,
    pub builtins: Vec<String>,
    pub dummy_variable_rgx: Regex,
    pub external: Vec<String>,
    pub ignore_init_module_imports: bool,
    pub logger_objects: Vec<String>,
    pub namespace_packages: Vec<PathBuf>,
    pub src: Vec<PathBuf>,
    pub tab_size: IndentWidth,
    pub line_length: LineLength,
    pub task_tags: Vec<String>,
    pub typing_modules: Vec<String>,
    pub typing_extensions: bool,
    pub future_annotations: bool,

    // Plugins
    pub flake8_annotations: flake8_annotations::settings::Settings,
    pub flake8_bandit: flake8_bandit::settings::Settings,
    pub flake8_boolean_trap: flake8_boolean_trap::settings::Settings,
    pub flake8_bugbear: flake8_bugbear::settings::Settings,
    pub flake8_builtins: flake8_builtins::settings::Settings,
    pub flake8_comprehensions: flake8_comprehensions::settings::Settings,
    pub flake8_copyright: flake8_copyright::settings::Settings,
    pub flake8_errmsg: flake8_errmsg::settings::Settings,
    pub flake8_gettext: flake8_gettext::settings::Settings,
    pub flake8_implicit_str_concat: flake8_implicit_str_concat::settings::Settings,
    pub flake8_import_conventions: flake8_import_conventions::settings::Settings,
    pub flake8_pytest_style: flake8_pytest_style::settings::Settings,
    pub flake8_quotes: flake8_quotes::settings::Settings,
    pub flake8_self: flake8_self::settings::Settings,
    pub flake8_tidy_imports: flake8_tidy_imports::settings::Settings,
    pub flake8_type_checking: flake8_type_checking::settings::Settings,
    pub flake8_unused_arguments: flake8_unused_arguments::settings::Settings,
    pub isort: isort::settings::Settings,
    pub mccabe: mccabe::settings::Settings,
    pub pep8_naming: pep8_naming::settings::Settings,
    pub pycodestyle: pycodestyle::settings::Settings,
    pub pydoclint: pydoclint::settings::Settings,
    pub pydocstyle: pydocstyle::settings::Settings,
    pub pyflakes: pyflakes::settings::Settings,
    pub pylint: pylint::settings::Settings,
    pub pyupgrade: pyupgrade::settings::Settings,
    pub ruff: ruff::settings::Settings,
}

impl Display for LinterSettings {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "\n# Linter Settings")?;
        display_settings! {
            formatter = f,
            namespace = "linter",
            fields = [
                self.exclude,
                self.project_root | path,

                self.rules | nested,
                self.per_file_ignores,
                self.fix_safety | nested,

                self.unresolved_target_version,
                self.per_file_target_version,
                self.preview,
                self.explicit_preview_rules,
                self.extension | debug,

                self.allowed_confusables | array,
                self.builtins | array,
                self.dummy_variable_rgx,
                self.external | array,
                self.ignore_init_module_imports,
                self.logger_objects | array,
                self.namespace_packages | debug,
                self.src | paths,
                self.tab_size,
                self.line_length,
                self.task_tags | array,
                self.typing_modules | array,
                self.typing_extensions,
            ]
        }
        writeln!(f, "\n# Linter Plugins")?;
        display_settings! {
            formatter = f,
            namespace = "linter",
            fields = [
                self.flake8_annotations | nested,
                self.flake8_bandit | nested,
                self.flake8_bugbear | nested,
                self.flake8_builtins | nested,
                self.flake8_comprehensions | nested,
                self.flake8_copyright | nested,
                self.flake8_errmsg | nested,
                self.flake8_gettext | nested,
                self.flake8_implicit_str_concat | nested,
                self.flake8_import_conventions | nested,
                self.flake8_pytest_style | nested,
                self.flake8_quotes | nested,
                self.flake8_self | nested,
                self.flake8_tidy_imports | nested,
                self.flake8_type_checking | nested,
                self.flake8_unused_arguments | nested,
                self.isort | nested,
                self.mccabe | nested,
                self.pep8_naming | nested,
                self.pycodestyle | nested,
                self.pyflakes | nested,
                self.pylint | nested,
                self.pyupgrade | nested,
                self.ruff | nested,
            ]
        }
        Ok(())
    }
}

#[rustfmt::skip]
pub const DEFAULT_SELECTORS: &[RuleSelector] = &[
    RuleSelector::rule(Rule::CancelScopeNoCheckpoint), // ASYNC100
    RuleSelector::rule(Rule::TrioCallNotAwaited), // ASYNC105
    RuleSelector::rule(Rule::AsyncZeroSleep), // ASYNC115
    RuleSelector::rule(Rule::LongSleepNotForever), // ASYNC116
    RuleSelector::rule(Rule::BlockingHttpCallInAsyncFunction), // ASYNC210
    RuleSelector::rule(Rule::CreateSubprocessInAsyncFunction), // ASYNC220
    RuleSelector::rule(Rule::RunProcessInAsyncFunction), // ASYNC221
    RuleSelector::rule(Rule::WaitForProcessInAsyncFunction), // ASYNC222
    RuleSelector::rule(Rule::BlockingOpenCallInAsyncFunction), // ASYNC230
    RuleSelector::rule(Rule::BlockingSleepInAsyncFunction), // ASYNC251
    RuleSelector::rule(Rule::UnaryPrefixIncrementDecrement), // B002
    RuleSelector::rule(Rule::AssignmentToOsEnviron), // B003
    RuleSelector::rule(Rule::UnreliableCallableCheck), // B004
    RuleSelector::rule(Rule::StripWithDuplicateCharacters), // B005
    RuleSelector::rule(Rule::MutableParameterDefault), // B006
    RuleSelector::rule(Rule::FunctionCallInParameterDefault), // B008
    RuleSelector::rule(Rule::GetattrWithConstant), // B009
    RuleSelector::rule(Rule::SetattrWithConstant), // B010
    RuleSelector::rule(Rule::JumpStatementInFinally), // B012
    RuleSelector::rule(Rule::RedundantTupleInExceptionHandler), // B013
    RuleSelector::rule(Rule::DuplicateHandlerException), // B014
    RuleSelector::rule(Rule::UselessComparison), // B015
    RuleSelector::rule(Rule::RaiseLiteral), // B016
    RuleSelector::rule(Rule::AssertRaisesExceptionOrBaseException), // B017
    RuleSelector::rule(Rule::UselessExpression), // B018
    RuleSelector::rule(Rule::CachedInstanceMethod), // B019
    RuleSelector::rule(Rule::LoopVariableOverridesIterator), // B020
    RuleSelector::rule(Rule::FStringDocstring), // B021
    RuleSelector::rule(Rule::UselessContextlibSuppress), // B022
    RuleSelector::rule(Rule::FunctionUsesLoopVariable), // B023
    RuleSelector::rule(Rule::DuplicateTryBlockException), // B025
    RuleSelector::rule(Rule::StarArgAfterKeyword), // B026
    RuleSelector::rule(Rule::ExceptWithEmptyTuple), // B029
    RuleSelector::rule(Rule::ExceptWithNonExceptionClasses), // B030
    RuleSelector::rule(Rule::ReuseOfGroupbyGenerator), // B031
    RuleSelector::rule(Rule::UnintentionalTypeAnnotation), // B032
    RuleSelector::rule(Rule::DuplicateValue), // B033
    RuleSelector::rule(Rule::StaticKeyDictComprehension), // B035
    RuleSelector::rule(Rule::MutableContextvarDefault), // B039
    RuleSelector::rule(Rule::CatchExceptionOrBaseException), // BLE001
    RuleSelector::rule(Rule::UnnecessaryGeneratorList), // C400
    RuleSelector::rule(Rule::UnnecessaryGeneratorSet), // C401
    RuleSelector::rule(Rule::UnnecessaryGeneratorDict), // C402
    RuleSelector::rule(Rule::UnnecessaryListComprehensionSet), // C403
    RuleSelector::rule(Rule::UnnecessaryListComprehensionDict), // C404
    RuleSelector::rule(Rule::UnnecessaryLiteralSet), // C405
    RuleSelector::rule(Rule::UnnecessaryLiteralDict), // C406
    RuleSelector::rule(Rule::UnnecessaryCollectionCall), // C408
    RuleSelector::rule(Rule::UnnecessaryLiteralWithinTupleCall), // C409
    RuleSelector::rule(Rule::UnnecessaryLiteralWithinListCall), // C410
    RuleSelector::rule(Rule::UnnecessaryListCall), // C411
    RuleSelector::rule(Rule::UnnecessaryListCallAroundSorted), // C413
    RuleSelector::rule(Rule::UnnecessaryDoubleCastOrProcess), // C414
    RuleSelector::rule(Rule::UnnecessarySubscriptReversal), // C415
    RuleSelector::rule(Rule::UnnecessaryMap), // C417
    RuleSelector::rule(Rule::UnnecessaryLiteralWithinDictCall), // C418
    RuleSelector::rule(Rule::UnnecessaryComprehensionInAnyOrAll), // C419
    RuleSelector::rule(Rule::EmptyDocstring), // D419
    RuleSelector::rule(Rule::CallDatetimeToday), // DTZ002
    RuleSelector::rule(Rule::CallDatetimeUtcnow), // DTZ003
    RuleSelector::rule(Rule::CallDatetimeUtcfromtimestamp), // DTZ004
    RuleSelector::rule(Rule::BareExcept), // E722
    RuleSelector::rule(Rule::IOError), // E902
    RuleSelector::rule(Rule::NonExecutableFileWithShebang), // EXE001
    RuleSelector::rule(Rule::ExecutableFileWithoutShebang), // EXE002
    RuleSelector::rule(Rule::ShebangLeadingWhitespace), // EXE004
    RuleSelector::rule(Rule::ShebangNotFirstLine), // EXE005
    RuleSelector::rule(Rule::UnusedImport), // F401
    RuleSelector::rule(Rule::ImportShadowedByLoopVar), // F402
    RuleSelector::rule(Rule::LateFutureImport), // F404
    RuleSelector::rule(Rule::NonModuleLevelStarImport), // F406
    RuleSelector::rule(Rule::FutureFeatureNotDefined), // F407
    RuleSelector::rule(Rule::PercentFormatInvalidSyntax), // F501
    RuleSelector::rule(Rule::PercentFormatExpectedMapping), // F502
    RuleSelector::rule(Rule::PercentFormatExpectedSequence), // F503
    RuleSelector::rule(Rule::PercentFormatUnusedNamedArguments), // F504
    RuleSelector::rule(Rule::PercentFormatMissingArgument), // F505
    RuleSelector::rule(Rule::PercentFormatMixedPositionalAndNamed), // F506
    RuleSelector::rule(Rule::PercentFormatPositionalCountMismatch), // F507
    RuleSelector::rule(Rule::PercentFormatStarRequiresSequence), // F508
    RuleSelector::rule(Rule::PercentFormatUnsupportedFormatCharacter), // F509
    RuleSelector::rule(Rule::StrFormatInvalidSyntax), // F521
    RuleSelector::rule(Rule::StrFormatUnusedKeywordArguments), // F522
    RuleSelector::rule(Rule::StrFormatUnusedPositionalArguments), // F523
    RuleSelector::rule(Rule::StrFormatMissingArguments), // F524
    RuleSelector::rule(Rule::StrFormatMixedPlaceholderNumbering), // F525
    RuleSelector::rule(Rule::FStringMissingPlaceholders), // F541
    RuleSelector::rule(Rule::MultiValueRepeatedKeyLiteral), // F601
    RuleSelector::rule(Rule::MultiValueRepeatedKeyVariable), // F602
    RuleSelector::rule(Rule::ExpressionsInStarAssignment), // F621
    RuleSelector::rule(Rule::MultipleStarredExpressions), // F622
    RuleSelector::rule(Rule::AssertTuple), // F631
    RuleSelector::rule(Rule::IsLiteral), // F632
    RuleSelector::rule(Rule::InvalidPrintSyntax), // F633
    RuleSelector::rule(Rule::IfTuple), // F634
    RuleSelector::rule(Rule::BreakOutsideLoop), // F701
    RuleSelector::rule(Rule::ContinueOutsideLoop), // F702
    RuleSelector::rule(Rule::YieldOutsideFunction), // F704
    RuleSelector::rule(Rule::ReturnOutsideFunction), // F706
    RuleSelector::rule(Rule::DefaultExceptNotLast), // F707
    RuleSelector::rule(Rule::RedefinedWhileUnused), // F811
    RuleSelector::rule(Rule::UndefinedName), // F821
    RuleSelector::rule(Rule::UndefinedExport), // F822
    RuleSelector::rule(Rule::UndefinedLocal), // F823
    RuleSelector::rule(Rule::UnusedVariable), // F841
    RuleSelector::rule(Rule::UnusedAnnotation), // F842
    RuleSelector::rule(Rule::RaiseNotImplemented), // F901
    RuleSelector::rule(Rule::FutureRewritableTypeAnnotation), // FA100
    RuleSelector::rule(Rule::FutureRequiredTypeAnnotation), // FA102
    RuleSelector::rule(Rule::UnnecessaryStrJoin), // FLY002
    RuleSelector::rule(Rule::PrintEmptyString), // FURB105
    RuleSelector::rule(Rule::ForLoopWrites), // FURB122
    RuleSelector::rule(Rule::ReadlinesInFor), // FURB129
    RuleSelector::rule(Rule::CheckAndRemoveFromSet), // FURB132
    RuleSelector::rule(Rule::IfExprMinMax), // FURB136
    RuleSelector::rule(Rule::VerboseDecimalConstructor), // FURB157
    RuleSelector::rule(Rule::BitCount), // FURB161
    RuleSelector::rule(Rule::FromisoformatReplaceZ), // FURB162
    RuleSelector::rule(Rule::RedundantLogBase), // FURB163
    RuleSelector::rule(Rule::IntOnSlicedStr), // FURB166
    RuleSelector::rule(Rule::RegexFlagAlias), // FURB167
    RuleSelector::rule(Rule::IsinstanceTypeNone), // FURB168
    RuleSelector::rule(Rule::TypeNoneComparison), // FURB169
    RuleSelector::rule(Rule::ImplicitCwd), // FURB177
    RuleSelector::rule(Rule::HashlibDigestHex), // FURB181
    RuleSelector::rule(Rule::SliceToRemovePrefixOrSuffix), // FURB188
    RuleSelector::rule(Rule::SortedMinMax), // FURB192
    RuleSelector::rule(Rule::LoggingWarn), // G010
    RuleSelector::rule(Rule::LoggingExtraAttrClash), // G101
    RuleSelector::rule(Rule::LoggingErrorWithExcInfo), // G201
    RuleSelector::rule(Rule::LoggingRedundantExcInfo), // G202
    RuleSelector::rule(Rule::UnsortedImports), // I001
    RuleSelector::rule(Rule::FStringInGettextCall), // INT001
    RuleSelector::rule(Rule::StrFormatInGettextCall), // INT002
    RuleSelector::rule(Rule::PrintfInGettextCall), // INT003
    RuleSelector::rule(Rule::ImplicitStringConcatenationInCollectionLiteral), // ISC004
    RuleSelector::rule(Rule::DirectLoggerInstantiation), // LOG001
    RuleSelector::rule(Rule::FilePathAsLoggerName), // LOG002
    RuleSelector::rule(Rule::LoggingWarnConstant), // LOG009
    RuleSelector::rule(Rule::LoggingExcInfoOutsideExceptHandler), // LOG014
    RuleSelector::rule(Rule::RootLoggerCall), // LOG015
    RuleSelector::rule(Rule::InvalidModuleName), // N999
    RuleSelector::rule(Rule::UnnecessaryListCast), // PERF101
    RuleSelector::rule(Rule::IncorrectDictIterator), // PERF102
    RuleSelector::rule(Rule::ManualListCopy), // PERF402
    RuleSelector::rule(Rule::InvalidMockAccess), // PGH005
    RuleSelector::rule(Rule::UnnecessaryPlaceholder), // PIE790
    RuleSelector::rule(Rule::DuplicateClassFieldDefinition), // PIE794
    RuleSelector::rule(Rule::NonUniqueEnums), // PIE796
    RuleSelector::rule(Rule::UnnecessarySpread), // PIE800
    RuleSelector::rule(Rule::UnnecessaryDictKwargs), // PIE804
    RuleSelector::rule(Rule::ReimplementedContainerBuiltin), // PIE807
    RuleSelector::rule(Rule::UnnecessaryRangeStart), // PIE808
    RuleSelector::rule(Rule::MultipleStartsEndsWith), // PIE810
    RuleSelector::rule(Rule::TypeNameIncorrectVariance), // PLC0105
    RuleSelector::rule(Rule::TypeBivariance), // PLC0131
    RuleSelector::rule(Rule::TypeParamNameMismatch), // PLC0132
    RuleSelector::rule(Rule::SingleStringSlots), // PLC0205
    RuleSelector::rule(Rule::DictIndexMissingItems), // PLC0206
    RuleSelector::rule(Rule::IterationOverSet), // PLC0208
    RuleSelector::rule(Rule::UselessImportAlias), // PLC0414
    RuleSelector::rule(Rule::UnnecessaryDirectLambdaCall), // PLC3002
    RuleSelector::rule(Rule::YieldInInit), // PLE0100
    RuleSelector::rule(Rule::ReturnInInit), // PLE0101
    RuleSelector::rule(Rule::NonlocalAndGlobal), // PLE0115
    RuleSelector::rule(Rule::ContinueInFinally), // PLE0116
    RuleSelector::rule(Rule::NonlocalWithoutBinding), // PLE0117
    RuleSelector::rule(Rule::LoadBeforeGlobalDeclaration), // PLE0118
    RuleSelector::rule(Rule::InvalidLengthReturnType), // PLE0303
    RuleSelector::rule(Rule::InvalidBoolReturnType), // PLE0304
    RuleSelector::rule(Rule::InvalidIndexReturnType), // PLE0305
    RuleSelector::rule(Rule::InvalidStrReturnType), // PLE0307
    RuleSelector::rule(Rule::InvalidBytesReturnType), // PLE0308
    RuleSelector::rule(Rule::InvalidHashReturnType), // PLE0309
    RuleSelector::rule(Rule::InvalidAllObject), // PLE0604
    RuleSelector::rule(Rule::InvalidAllFormat), // PLE0605
    RuleSelector::rule(Rule::PotentialIndexError), // PLE0643
    RuleSelector::rule(Rule::MisplacedBareRaise), // PLE0704
    RuleSelector::rule(Rule::RepeatedKeywordArgument), // PLE1132
    RuleSelector::rule(Rule::AwaitOutsideAsync), // PLE1142
    RuleSelector::rule(Rule::LoggingTooManyArguments), // PLE1205
    RuleSelector::rule(Rule::LoggingTooFewArguments), // PLE1206
    RuleSelector::rule(Rule::BadStringFormatCharacter), // PLE1300
    RuleSelector::rule(Rule::BadStringFormatType), // PLE1307
    RuleSelector::rule(Rule::BadStrStripCall), // PLE1310
    RuleSelector::rule(Rule::InvalidGetenvKey), // PLE1507
    RuleSelector::rule(Rule::SingledispatchMethod), // PLE1519
    RuleSelector::rule(Rule::SingledispatchmethodFunction), // PLE1520
    RuleSelector::rule(Rule::YieldFromInAsyncFunction), // PLE1700
    RuleSelector::rule(Rule::BidirectionalUnicode), // PLE2502
    RuleSelector::rule(Rule::UnescapedBackspaceCharacter), // PLE2510
    RuleSelector::rule(Rule::UnescapedSubstituteCharacter), // PLE2512
    RuleSelector::rule(Rule::UnescapedEscapeCharacter), // PLE2513
    RuleSelector::rule(Rule::UnescapedNullCharacter), // PLE2514
    RuleSelector::rule(Rule::UnescapedZeroWidthSpaceCharacter), // PLE2515
    RuleSelector::rule(Rule::ComparisonWithItself), // PLR0124
    RuleSelector::rule(Rule::ComparisonOfConstant), // PLR0133
    RuleSelector::rule(Rule::PropertyWithParameters), // PLR0206
    RuleSelector::rule(Rule::ManualFromImport), // PLR0402
    RuleSelector::rule(Rule::RedefinedParameterFromLocal), // PLR1704
    RuleSelector::rule(Rule::RaiseStopIterationInGenerator), // PLR1708
    RuleSelector::rule(Rule::UselessReturn), // PLR1711
    RuleSelector::rule(Rule::BooleanChainedComparison), // PLR1716
    RuleSelector::rule(Rule::SysExitAlias), // PLR1722
    RuleSelector::rule(Rule::IfStmtMinMax), // PLR1730
    RuleSelector::rule(Rule::UnnecessaryDictIndexLookup), // PLR1733
    RuleSelector::rule(Rule::UnnecessaryListIndexLookup), // PLR1736
    RuleSelector::rule(Rule::EmptyComment), // PLR2044
    RuleSelector::rule(Rule::UselessElseOnLoop), // PLW0120
    RuleSelector::rule(Rule::SelfAssigningVariable), // PLW0127
    RuleSelector::rule(Rule::RedeclaredAssignedName), // PLW0128
    RuleSelector::rule(Rule::AssertStringLiteral), // PLW0129
    RuleSelector::rule(Rule::NamedExprWithoutContext), // PLW0131
    RuleSelector::rule(Rule::UselessExceptionStatement), // PLW0133
    RuleSelector::rule(Rule::NanComparison), // PLW0177
    RuleSelector::rule(Rule::BadStaticmethodParameter), // PLW0211
    RuleSelector::rule(Rule::SuperWithoutBrackets), // PLW0245
    RuleSelector::rule(Rule::ImportSelf), // PLW0406
    RuleSelector::rule(Rule::GlobalVariableNotAssigned), // PLW0602
    RuleSelector::rule(Rule::GlobalAtModuleLevel), // PLW0604
    RuleSelector::rule(Rule::SelfOrClsAssignment), // PLW0642
    RuleSelector::rule(Rule::BinaryOpException), // PLW0711
    RuleSelector::rule(Rule::BadOpenMode), // PLW1501
    RuleSelector::rule(Rule::ShallowCopyEnviron), // PLW1507
    RuleSelector::rule(Rule::InvalidEnvvarDefault), // PLW1508
    RuleSelector::rule(Rule::SubprocessPopenPreexecFn), // PLW1509
    RuleSelector::rule(Rule::SubprocessRunWithoutCheck), // PLW1510
    RuleSelector::rule(Rule::UselessWithLock), // PLW2101
    RuleSelector::rule(Rule::PytestRaisesWithoutException), // PT010
    RuleSelector::rule(Rule::PytestDuplicateParametrizeTestCases), // PT014
    RuleSelector::rule(Rule::PytestDeprecatedYieldFixture), // PT020
    RuleSelector::rule(Rule::PytestErroneousUseFixturesOnFixture), // PT025
    RuleSelector::rule(Rule::PytestUseFixturesWithoutArguments), // PT026
    RuleSelector::rule(Rule::PytestWarnsWithMultipleStatements), // PT031
    RuleSelector::rule(Rule::PyPath), // PTH124
    RuleSelector::rule(Rule::InvalidPathlibWithSuffix), // PTH210
    RuleSelector::rule(Rule::PublicTypeVarInStub), // PYI001
    RuleSelector::rule(Rule::ComplexIfStatementInStub), // PYI002
    RuleSelector::rule(Rule::UnrecognizedVersionInfoCheckInStub), // PYI003
    RuleSelector::rule(Rule::PatchVersionComparisonInStub), // PYI004
    RuleSelector::rule(Rule::WrongTupleLengthVersionComparisonInStub), // PYI005
    RuleSelector::rule(Rule::BadVersionInfoComparison), // PYI006
    RuleSelector::rule(Rule::UnrecognizedPlatformCheckInStub), // PYI007
    RuleSelector::rule(Rule::UnrecognizedPlatformNameInStub), // PYI008
    RuleSelector::rule(Rule::PassStatementStubBody), // PYI009
    RuleSelector::rule(Rule::NonEmptyStubBody), // PYI010
    RuleSelector::rule(Rule::PassInStubClassBody), // PYI012
    RuleSelector::rule(Rule::EllipsisInNonEmptyClassBody), // PYI013
    RuleSelector::rule(Rule::AssignmentDefaultInStub), // PYI015
    RuleSelector::rule(Rule::DuplicateUnionMember), // PYI016
    RuleSelector::rule(Rule::ComplexAssignmentInStub), // PYI017
    RuleSelector::rule(Rule::UnusedPrivateTypeVar), // PYI018
    RuleSelector::rule(Rule::CustomTypeVarForSelf), // PYI019
    RuleSelector::rule(Rule::QuotedAnnotationInStub), // PYI020
    RuleSelector::rule(Rule::UnaliasedCollectionsAbcSetImport), // PYI025
    RuleSelector::rule(Rule::UnannotatedTypeAliasInStub), // PYI026
    RuleSelector::rule(Rule::StrOrReprDefinedInStub), // PYI029
    RuleSelector::rule(Rule::UnnecessaryLiteralUnion), // PYI030
    RuleSelector::rule(Rule::AnyEqNeAnnotation), // PYI032
    RuleSelector::rule(Rule::LegacyTypeComment), // PYI033
    RuleSelector::rule(Rule::NonSelfReturnType), // PYI034
    RuleSelector::rule(Rule::UnassignedSpecialVariableInStub), // PYI035
    RuleSelector::rule(Rule::BadExitAnnotation), // PYI036
    RuleSelector::rule(Rule::RedundantNumericUnion), // PYI041
    RuleSelector::rule(Rule::SnakeCaseTypeAlias), // PYI042
    RuleSelector::rule(Rule::TSuffixedTypeAlias), // PYI043
    RuleSelector::rule(Rule::FutureAnnotationsInStub), // PYI044
    RuleSelector::rule(Rule::IterMethodReturnIterable), // PYI045
    RuleSelector::rule(Rule::UnusedPrivateProtocol), // PYI046
    RuleSelector::rule(Rule::UnusedPrivateTypeAlias), // PYI047
    RuleSelector::rule(Rule::StubBodyMultipleStatements), // PYI048
    RuleSelector::rule(Rule::UnusedPrivateTypedDict), // PYI049
    RuleSelector::rule(Rule::ParameterAnnotatedWithNoReturn), // PYI050
    RuleSelector::rule(Rule::UnannotatedAssignmentInStub), // PYI052
    RuleSelector::rule(Rule::UnnecessaryTypeUnion), // PYI055
    RuleSelector::rule(Rule::DeprecatedByteStringType), // PYI057
    RuleSelector::rule(Rule::IterMethodWithGeneratorReturnAnnotation), // PYI058
    RuleSelector::rule(Rule::GenericNotLastBaseClass), // PYI059
    RuleSelector::rule(Rule::RedundantNoneLiteral), // PYI061
    RuleSelector::rule(Rule::DuplicateLiteralMember), // PYI062
    RuleSelector::rule(Rule::Pep484StylePositionalOnlyParameter), // PYI063
    RuleSelector::rule(Rule::RedundantFinalLiteral), // PYI064
    RuleSelector::rule(Rule::BadVersionInfoOrder), // PYI066
    RuleSelector::rule(Rule::UnnecessaryReturnNone), // RET501
    RuleSelector::rule(Rule::ZipInsteadOfPairwise), // RUF007
    RuleSelector::rule(Rule::MutableDataclassFieldDefault), // RUF008
    RuleSelector::rule(Rule::FunctionCallInDataclassFieldDefault), // RUF009
    RuleSelector::rule(Rule::ExplicitFStringTypeConversion), // RUF010
    RuleSelector::rule(Rule::MutableClassDefault), // RUF012
    RuleSelector::rule(Rule::ImplicitOptional), // RUF013
    RuleSelector::rule(Rule::UnnecessaryIterableAllocationForFirstElement), // RUF015
    RuleSelector::rule(Rule::InvalidIndexType), // RUF016
    RuleSelector::rule(Rule::QuadraticListSummation), // RUF017
    RuleSelector::rule(Rule::AssignmentInAssert), // RUF018
    RuleSelector::rule(Rule::UnnecessaryKeyCheck), // RUF019
    RuleSelector::rule(Rule::NeverUnion), // RUF020
    RuleSelector::rule(Rule::UnsortedDunderAll), // RUF022
    RuleSelector::rule(Rule::UnsortedDunderSlots), // RUF023
    RuleSelector::rule(Rule::MutableFromkeysValue), // RUF024
    RuleSelector::rule(Rule::DefaultFactoryKwarg), // RUF026
    RuleSelector::rule(Rule::InvalidFormatterSuppressionComment), // RUF028
    RuleSelector::rule(Rule::AssertWithPrintMessage), // RUF030
    RuleSelector::rule(Rule::DecimalFromFloatLiteral), // RUF032
    RuleSelector::rule(Rule::PostInitDefault), // RUF033
    RuleSelector::rule(Rule::IfExprWithIdenticalBranches), // RUF034
    RuleSelector::rule(Rule::NonStringLiteralAsAssertMessage), // RUF040
    RuleSelector::rule(Rule::UnnecessaryNestedLiteral), // RUF041
    RuleSelector::rule(Rule::UnnecessaryCastToInt), // RUF046
    RuleSelector::rule(Rule::MapIntVersionParsing), // RUF048
    RuleSelector::rule(Rule::DataclassEnum), // RUF049
    RuleSelector::rule(Rule::IfKeyInDictDel), // RUF051
    RuleSelector::rule(Rule::ClassWithMixedTypeVars), // RUF053
    RuleSelector::rule(Rule::UnnecessaryRound), // RUF057
    RuleSelector::rule(Rule::StarmapZip), // RUF058
    RuleSelector::rule(Rule::UnusedUnpackedVariable), // RUF059
    RuleSelector::rule(Rule::AccessAnnotationsFromClassDict), // RUF063
    RuleSelector::rule(Rule::DuplicateEntryInDunderAll), // RUF068
    RuleSelector::rule(Rule::UnusedSuppressionComment), // RUF100
    RuleSelector::rule(Rule::RenamedRuleInSuppressionComment), // RUF101
    RuleSelector::rule(Rule::InvalidPyprojectToml), // RUF200
    RuleSelector::rule(Rule::Exec), // S102
    RuleSelector::rule(Rule::TryExceptPass), // S110
    RuleSelector::rule(Rule::TryExceptContinue), // S112
    RuleSelector::rule(Rule::DuplicateIsinstanceCall), // SIM101
    RuleSelector::rule(Rule::CollapsibleIf), // SIM102
    RuleSelector::rule(Rule::NeedlessBool), // SIM103
    RuleSelector::rule(Rule::ReturnInTryExceptFinally), // SIM107
    RuleSelector::rule(Rule::ManualLoopCounter), // SIM113
    RuleSelector::rule(Rule::IfWithIdenticalBranches), // SIM114
    RuleSelector::rule(Rule::OpenFileWithoutContextManager), // SIM115
    RuleSelector::rule(Rule::MultipleWithStatements), // SIM117
    RuleSelector::rule(Rule::InDictKeys), // SIM118
    RuleSelector::rule(Rule::NegateEqualOp), // SIM201
    RuleSelector::rule(Rule::NegateNotEqualOp), // SIM202
    RuleSelector::rule(Rule::DoubleNegation), // SIM208
    RuleSelector::rule(Rule::IfExprWithTrueFalse), // SIM210
    RuleSelector::rule(Rule::IfExprWithFalseTrue), // SIM211
    RuleSelector::rule(Rule::ExprAndNotExpr), // SIM220
    RuleSelector::rule(Rule::ExprOrNotExpr), // SIM221
    RuleSelector::rule(Rule::ExprOrTrue), // SIM222
    RuleSelector::rule(Rule::ExprAndFalse), // SIM223
    RuleSelector::rule(Rule::IfElseBlockInsteadOfDictGet), // SIM401
    RuleSelector::rule(Rule::SplitStaticString), // SIM905
    RuleSelector::rule(Rule::ZipDictKeysAndValues), // SIM911
    RuleSelector::rule(Rule::Debugger), // T100
    RuleSelector::rule(Rule::RuntimeImportInTypeCheckingBlock), // TC004
    RuleSelector::rule(Rule::EmptyTypeCheckingBlock), // TC005
    RuleSelector::rule(Rule::UnquotedTypeAlias), // TC007
    RuleSelector::rule(Rule::RuntimeStringUnion), // TC010
    RuleSelector::rule(Rule::RaiseExceptionOrBaseException), // TRY002
    RuleSelector::rule(Rule::TypeCheckWithoutTypeError), // TRY004
    RuleSelector::rule(Rule::VerboseRaise), // TRY201
    RuleSelector::rule(Rule::UselessTryExcept), // TRY203
    RuleSelector::rule(Rule::RedundantExceptionInLoggingMessage), // TRY401
    RuleSelector::rule(Rule::UselessMetaclassType), // UP001
    RuleSelector::rule(Rule::TypeOfPrimitive), // UP003
    RuleSelector::rule(Rule::UselessObjectInheritance), // UP004
    RuleSelector::rule(Rule::DeprecatedUnittestAlias), // UP005
    RuleSelector::rule(Rule::NonPEP585Annotation), // UP006
    RuleSelector::rule(Rule::NonPEP604AnnotationUnion), // UP007
    RuleSelector::rule(Rule::RedundantSuperArguments), // UP008
    RuleSelector::rule(Rule::UTF8EncodingDeclaration), // UP009
    RuleSelector::rule(Rule::UnnecessaryFutureImport), // UP010
    RuleSelector::rule(Rule::LRUCacheCallWithoutArguments), // UP011
    RuleSelector::rule(Rule::UnnecessaryEncodeUTF8), // UP012
    RuleSelector::rule(Rule::FunctionalNamedTuple), // UP014
    RuleSelector::rule(Rule::DatetimeTimezoneUTC), // UP017
    RuleSelector::rule(Rule::UnnecessaryLiteralConstructor), // UP018
    RuleSelector::rule(Rule::TypingTextStrAlias), // UP019
    RuleSelector::rule(Rule::OpenAlias), // UP020
    RuleSelector::rule(Rule::SubprocessRunWithUniversalNewlines), // UP021
    RuleSelector::rule(Rule::SubprocessRunWithPipedStdoutAndStderr), // UP022
    RuleSelector::rule(Rule::DeprecatedCElementTree), // UP023
    RuleSelector::rule(Rule::OSErrorAlias), // UP024
    RuleSelector::rule(Rule::UnicodeKindPrefix), // UP025
    RuleSelector::rule(Rule::DeprecatedMockImport), // UP026
    RuleSelector::rule(Rule::YieldInForLoop), // UP028
    RuleSelector::rule(Rule::UnnecessaryBuiltinImport), // UP029
    RuleSelector::rule(Rule::UnnecessaryPositionalStrFormatIndices), // UP030
    RuleSelector::rule(Rule::PrintfStringFormatting), // UP031
    RuleSelector::rule(Rule::StrFormat), // UP032
    RuleSelector::rule(Rule::LRUCacheWithMaxsizeNone), // UP033
    RuleSelector::rule(Rule::ExtraneousParentheses), // UP034
    RuleSelector::rule(Rule::DeprecatedImport), // UP035
    RuleSelector::rule(Rule::OutdatedVersionBlock), // UP036
    RuleSelector::rule(Rule::QuotedAnnotation), // UP037
    RuleSelector::rule(Rule::UnnecessaryClassParentheses), // UP039
    RuleSelector::rule(Rule::NonPEP695TypeAlias), // UP040
    RuleSelector::rule(Rule::TimeoutErrorAlias), // UP041
    RuleSelector::rule(Rule::UnnecessaryDefaultTypeArguments), // UP043
    RuleSelector::rule(Rule::NonPEP646Unpack), // UP044
    RuleSelector::rule(Rule::NonPEP604AnnotationOptional), // UP045
    RuleSelector::rule(Rule::NonPEP695GenericClass), // UP046
    RuleSelector::rule(Rule::NonPEP695GenericFunction), // UP047
    RuleSelector::rule(Rule::PrivateTypeParameter), // UP049
    RuleSelector::rule(Rule::UselessClassMetaclassType), // UP050
    RuleSelector::rule(Rule::InvalidEscapeSequence), // W605
    RuleSelector::rule(Rule::SysVersionSlice3), // YTT101
    RuleSelector::rule(Rule::SysVersion2), // YTT102
    RuleSelector::rule(Rule::SysVersionCmpStr3), // YTT103
    RuleSelector::rule(Rule::SysVersionInfo0Eq3), // YTT201
    RuleSelector::rule(Rule::SixPY3), // YTT202
    RuleSelector::rule(Rule::SysVersionInfo1CmpInt), // YTT203
    RuleSelector::rule(Rule::SysVersionInfoMinorCmpInt), // YTT204
    RuleSelector::rule(Rule::SysVersion0), // YTT301
    RuleSelector::rule(Rule::SysVersionCmpStr10), // YTT302
    RuleSelector::rule(Rule::SysVersionSlice1), // YTT303
];

pub const TASK_TAGS: &[&str] = &["TODO", "FIXME", "XXX"];

pub static DUMMY_VARIABLE_RGX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(_+|(_+[\p{XID_Continue}]*[\p{XID_Continue}--_]+?))$").unwrap());

impl LinterSettings {
    #[cfg(test)]
    pub(crate) fn for_rule(rule_code: Rule) -> Self {
        Self {
            rules: RuleTable::from_iter([rule_code]),
            unresolved_target_version: PythonVersion::latest().into(),
            ..Self::default()
        }
    }

    #[cfg(test)]
    pub(crate) fn for_rules(rules: impl IntoIterator<Item = Rule>) -> Self {
        Self {
            rules: RuleTable::from_iter(rules),
            unresolved_target_version: PythonVersion::latest().into(),
            ..Self::default()
        }
    }

    pub fn new(project_root: &Path) -> Self {
        Self {
            exclude: FilePatternSet::default(),
            unresolved_target_version: TargetVersion(None),
            per_file_target_version: CompiledPerFileTargetVersionList::default(),
            project_root: project_root.to_path_buf(),
            rules: DEFAULT_SELECTORS
                .iter()
                .flat_map(|selector| selector.rules(&PreviewOptions::default()))
                .collect(),
            allowed_confusables: FxHashSet::from_iter([]),

            // Needs duplicating
            builtins: vec![],
            dummy_variable_rgx: DUMMY_VARIABLE_RGX.clone(),

            external: vec![],
            ignore_init_module_imports: true,
            logger_objects: vec![],
            namespace_packages: vec![],

            per_file_ignores: CompiledPerFileIgnoreList::default(),
            fix_safety: FixSafetyTable::default(),

            src: vec![fs::get_cwd().to_path_buf(), fs::get_cwd().join("src")],
            // Needs duplicating
            tab_size: IndentWidth::default(),
            line_length: LineLength::default(),

            task_tags: TASK_TAGS.iter().map(ToString::to_string).collect(),
            typing_modules: vec![],
            flake8_annotations: flake8_annotations::settings::Settings::default(),
            flake8_bandit: flake8_bandit::settings::Settings::default(),
            flake8_boolean_trap: flake8_boolean_trap::settings::Settings::default(),
            flake8_bugbear: flake8_bugbear::settings::Settings::default(),
            flake8_builtins: flake8_builtins::settings::Settings::default(),
            flake8_comprehensions: flake8_comprehensions::settings::Settings::default(),
            flake8_copyright: flake8_copyright::settings::Settings::default(),
            flake8_errmsg: flake8_errmsg::settings::Settings::default(),
            flake8_gettext: flake8_gettext::settings::Settings::default(),
            flake8_implicit_str_concat: flake8_implicit_str_concat::settings::Settings::default(),
            flake8_import_conventions: flake8_import_conventions::settings::Settings::default(),
            flake8_pytest_style: flake8_pytest_style::settings::Settings::default(),
            flake8_quotes: flake8_quotes::settings::Settings::default(),
            flake8_self: flake8_self::settings::Settings::default(),
            flake8_tidy_imports: flake8_tidy_imports::settings::Settings::default(),
            flake8_type_checking: flake8_type_checking::settings::Settings::default(),
            flake8_unused_arguments: flake8_unused_arguments::settings::Settings::default(),
            isort: isort::settings::Settings::default(),
            mccabe: mccabe::settings::Settings::default(),
            pep8_naming: pep8_naming::settings::Settings::default(),
            pycodestyle: pycodestyle::settings::Settings::default(),
            pydoclint: pydoclint::settings::Settings::default(),
            pydocstyle: pydocstyle::settings::Settings::default(),
            pyflakes: pyflakes::settings::Settings::default(),
            pylint: pylint::settings::Settings::default(),
            pyupgrade: pyupgrade::settings::Settings::default(),
            ruff: ruff::settings::Settings::default(),
            preview: PreviewMode::default(),
            explicit_preview_rules: false,
            extension: ExtensionMapping::default(),
            typing_extensions: true,
            future_annotations: false,
        }
    }

    #[must_use]
    pub fn with_target_version(mut self, target_version: PythonVersion) -> Self {
        self.unresolved_target_version = target_version.into();
        self
    }

    #[must_use]
    pub fn with_preview_mode(mut self) -> Self {
        self.preview = PreviewMode::Enabled;
        self
    }

    #[must_use]
    pub fn with_external_rules(mut self, rules: &[&str]) -> Self {
        self.external
            .extend(rules.iter().map(std::string::ToString::to_string));
        self
    }

    /// Resolve the [`TargetVersion`] to use for linting.
    ///
    /// This method respects the per-file version overrides in
    /// [`LinterSettings::per_file_target_version`] and falls back on
    /// [`LinterSettings::unresolved_target_version`] if none of the override patterns match.
    pub fn resolve_target_version(&self, path: &Path) -> TargetVersion {
        self.per_file_target_version
            .is_match(path)
            .map_or(self.unresolved_target_version, TargetVersion::from)
    }
}

impl Default for LinterSettings {
    fn default() -> Self {
        Self::new(fs::get_cwd())
    }
}

/// A thin wrapper around `Option<PythonVersion>` to clarify the reason for different `unwrap`
/// calls in various places.
///
/// For example, we want to default to `PythonVersion::latest()` for parsing and detecting semantic
/// syntax errors because this will minimize version-related diagnostics when the Python version is
/// unset. In contrast, we want to default to `PythonVersion::default()` for lint rules. These
/// correspond to the [`TargetVersion::parser_version`] and [`TargetVersion::linter_version`]
/// methods, respectively.
#[derive(Debug, Clone, Copy, CacheKey, PartialEq, Eq)]
pub struct TargetVersion(pub Option<PythonVersion>);

impl TargetVersion {
    /// Return the [`PythonVersion`] to use for parsing.
    ///
    /// This will be either the Python version specified by the user or the latest supported
    /// version if unset.
    pub fn parser_version(&self) -> PythonVersion {
        self.0.unwrap_or_else(PythonVersion::latest)
    }

    /// Return the [`PythonVersion`] to use for version-dependent lint rules.
    ///
    /// This will either be the Python version specified by the user or the default Python version
    /// if unset.
    pub fn linter_version(&self) -> PythonVersion {
        self.0.unwrap_or_default()
    }
}

impl From<PythonVersion> for TargetVersion {
    fn from(value: PythonVersion) -> Self {
        Self(Some(value))
    }
}

impl Display for TargetVersion {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        // manual inlining of display_settings!
        match self.0 {
            Some(value) => write!(f, "{value}"),
            None => f.write_str("none"),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::RuleSelector;
    use crate::codes::Category;
    use crate::registry::RuleSet;
    use crate::rule_selector::PreviewOptions;
    use crate::settings::types::PreviewMode;

    use super::DEFAULT_SELECTORS;

    #[test]
    fn preview_default_rules() {
        let stable_defaults = DEFAULT_SELECTORS
            .iter()
            .flat_map(|selector| selector.rules(&PreviewOptions::default()))
            .collect::<RuleSet>();

        let preview_options = PreviewOptions {
            mode: PreviewMode::Enabled,
            require_explicit: false,
            ..PreviewOptions::default()
        };
        let preview_defaults = Category::default_categories()
            .map(RuleSelector::Category)
            .iter()
            .flat_map(|selector| selector.rules(&preview_options))
            .collect::<RuleSet>();

        let added = preview_defaults.clone().subtract(&stable_defaults);
        let removed = stable_defaults.subtract(&preview_defaults);

        let snapshot = format!("Added in preview:\n{added}\n\nRemoved in preview:\n{removed}");

        insta::assert_snapshot!(snapshot, @"
        Added in preview:
        [
        	airflow-variable-name-task-id-mismatch (AIR001),
        	airflow-dag-no-schedule-argument (AIR002),
        	airflow-variable-get-outside-task (AIR003),
        	airflow-task-branch-as-short-circuit (AIR004),
        	airflow-xcom-pull-in-template-string (AIR201),
        	airflow-task-implicit-multiple-outputs (AIR202),
        	airflow3-dag-dynamic-value (AIR304),
        	fast-api-redundant-response-model (FAST001),
        	fast-api-non-annotated-dependency (FAST002),
        	fast-api-unused-path-parameter (FAST003),
        	blocking-http-call-httpx-in-async-function (ASYNC212),
        	blocking-path-call-in-async-function (ASYNC240),
        	blocking-input-in-async-function (ASYNC250),
        	suspicious-mktemp-usage (S306),
        	suspicious-unverified-context-usage (S323),
        	suspicious-telnetlib-import (S401),
        	request-with-no-cert-validation (S501),
        	ssl-insecure-version (S502),
        	ssl-with-bad-defaults (S503),
        	ssl-with-no-version (S504),
        	weak-cryptographic-key (S505),
        	unsafe-yaml-load (S506),
        	ssh-no-host-key-verification (S507),
        	snmp-insecure-version (S508),
        	snmp-weak-cryptography (S509),
        	abstract-base-class-without-abstract-method (B024),
        	empty-method-without-abstract-decorator (B027),
        	delattr-with-constant (B043),
        	return-in-generator (B901),
        	loop-iterator-mutation (B909),
        	trailing-comma-on-bare-tuple (COM818),
        	unnecessary-dict-comprehension-for-iterable (C420),
        	django-unordered-body-content-in-model (DJ012),
        	django-non-leading-receiver-decorator (DJ013),
        	pytest-fixture-incorrect-parentheses-style (PT001),
        	pytest-extraneous-scope-function (PT003),
        	pytest-patch-with-lambda (PT008),
        	pytest-raises-with-multiple-statements (PT012),
        	pytest-incorrect-mark-parentheses-style (PT023),
        	pytest-unnecessary-asyncio-mark-on-fixture (PT024),
        	unnecessary-paren-on-raise-exception (RSE102),
        	reimplemented-builtin (SIM110),
        	dict-get-with-none-default (SIM910),
        	lazy-import-immediately-resolved (TID255),
        	path-constructor-current-directory (PTH201),
        	numpy-deprecated-type-alias (NPY001),
        	numpy-legacy-random (NPY002),
        	numpy-deprecated-function (NPY003),
        	numpy2-deprecation (NPY201),
        	pandas-use-of-dot-read-table (PD012),
        	pandas-use-of-pd-merge (PD015),
        	not-in-test (E713),
        	not-is-test (E714),
        	escape-sequence-in-docstring (D301),
        	missing-maxsplit-arg (PLC0207),
        	unnecessary-dunder-call (PLC2801),
        	method-without-parameters (PLE0211),
        	duplicate-bases (PLE0241),
        	unexpected-special-method-signature (PLE0302),
        	dict-iter-missing-items (PLE1141),
        	modified-iterating-set (PLE4703),
        	non-decorator-classmethod (PLR0202),
        	non-decorator-staticmethod (PLR0203),
        	swap-with-temporary-variable (PLR1712),
        	unnecessary-lambda (PLW0108),
        	redefined-slots-in-subclass (PLW0244),
        	unspecified-encoding (PLW1514),
        	functional-typed-dict (UP013),
        	redundant-open-modes (UP015),
        	manual-str-enum (UP042),
        	while-one (UP048),
        	deprecated-abc-decorator (UP051),
        	context-manager-iterator (UP052),
        	if-expr-with-body-as-condition (FURB110),
        	repeated-append (FURB113),
        	delete-full-slice (FURB131),
        	for-loop-set-mutations (FURB142),
        	slice-copy (FURB145),
        	unnecessary-enumerate (FURB148),
        	hardcoded-math-constant (FURB152),
        	hardcoded-string-charset (FURB156),
        	single-item-membership-test (FURB171),
        	meta-class-abc-meta (FURB180),
        	subclass-builtin (FURB189),
        	unclear-boolean-precedence (RUF021),
        	possibly-missing-f-string-prefix (RUF027),
        	incorrectly-parenthesized-tuple-in-subscript (RUF031),
        	none-not-at-end-of-union (RUF036),
        	unnecessary-empty-iterable-within-deque-call (RUF037),
        	redundant-bool-literal (RUF038),
        	pytest-raises-ambiguous-pattern (RUF043),
        	implicit-class-var-in-dataclass (RUF045),
        	needless-else (RUF047),
        	unnecessary-if (RUF050),
        	indented-form-feed (RUF054),
        	unnecessary-regular-expression (RUF055),
        	falsy-dict-get-fallback (RUF056),
        	in-empty-collection (RUF060),
        	pytest-legacy-callable-form (RUF061),
        	non-octal-permissions (RUF064),
        	logging-eager-conversion (RUF065),
        	property-without-return (RUF066),
        	os-path-commonprefix (RUF071),
        	useless-finally (RUF072),
        	f-string-percent-format (RUF073),
        	incorrect-decorator-order (RUF074),
        	fallible-context-manager (RUF075),
        	method-receiver-default (RUF077),
        	unknown-rule-in-suppression-comment (RUF102),
        	invalid-suppression-comment (RUF103),
        	unmatched-suppression-comment (RUF104),
        	noqa-comments (RUF105),
        	rule-codes-in-suppression-comments (RUF106),
        	rule-codes-in-selectors (RUF201),
        	renamed-rule (RUF202),
        	shared-clock-mock,
        	unnecessary-regular-expression-compile,
        	unnecessary-reversed-call-around-sorted,
        ]

        Removed in preview:
        [
        	exec (S102),
        	in-dict-keys (SIM118),
        	useless-import-alias (PLC0414),
        	unnecessary-class-parentheses (UP039),
        ]
        ");
    }
}
