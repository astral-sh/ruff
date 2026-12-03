/// Returns `true` if a comment appears to be a pragma comment.
///
/// ```
/// assert!(ruff_python_trivia::is_pragma_comment("# type: ignore"));
/// assert!(ruff_python_trivia::is_pragma_comment("# noqa: F401"));
/// assert!(ruff_python_trivia::is_pragma_comment("# noqa"));
/// assert!(ruff_python_trivia::is_pragma_comment("# NoQA"));
/// assert!(ruff_python_trivia::is_pragma_comment("# nosec"));
/// assert!(ruff_python_trivia::is_pragma_comment("# nosec B602, B607"));
/// assert!(ruff_python_trivia::is_pragma_comment("# isort: off"));
/// assert!(ruff_python_trivia::is_pragma_comment("# isort: skip"));
/// assert!(ruff_python_trivia::is_pragma_comment("# pyrefly: ignore[missing-attribute]"));
/// ```
pub fn is_pragma_comment(comment: &str) -> bool {
    PragmaComment::from_comment(comment).is_some()
}

/// A known pragma comment, like `# noqa: F401` or `# type: ignore`.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum PragmaComment {
    Flake8,
    Isort,
    Noqa,
    Nosec,
    Pylint,
    Pyrefly,
    Pyright,
    Ruff,
    Ty,
    Type,
}

impl PragmaComment {
    /// Returns the pragma a comment starts with, or `None` if it isn't a known pragma comment.
    ///
    /// ```
    /// use ruff_python_trivia::PragmaComment;
    ///
    /// assert_eq!(PragmaComment::from_comment("# NoQA: F401"), Some(PragmaComment::Noqa));
    /// assert_eq!(PragmaComment::from_comment("# ruff: noqa"), Some(PragmaComment::Ruff));
    /// assert_eq!(PragmaComment::from_comment("# nosec B602"), Some(PragmaComment::Nosec));
    /// assert_eq!(PragmaComment::from_comment("# mypy: ignore"), None);
    /// assert_eq!(PragmaComment::from_comment("noqa"), None);
    /// ```
    pub fn from_comment(comment: &str) -> Option<Self> {
        let trimmed = comment.strip_prefix('#')?.trim_start();

        // Case-insensitive match against `noqa` (which doesn't require a trailing colon).
        if matches!(
            trimmed.as_bytes(),
            [b'n' | b'N', b'o' | b'O', b'q' | b'Q', b'a' | b'A', ..]
        ) {
            return Some(Self::Noqa);
        }

        // Match against pragmas that don't require a trailing colon.
        if trimmed.starts_with("nosec") {
            return Some(Self::Nosec);
        }

        // Case-sensitive match against a variety of pragmas that _do_ require a trailing colon.
        let (name, _) = trimmed.split_once(':')?;
        match name {
            "flake8" => Some(Self::Flake8),
            "isort" => Some(Self::Isort),
            "pylint" => Some(Self::Pylint),
            "pyrefly" => Some(Self::Pyrefly),
            "pyright" => Some(Self::Pyright),
            "ruff" => Some(Self::Ruff),
            "ty" => Some(Self::Ty),
            "type" => Some(Self::Type),
            _ => None,
        }
    }
}

/// Returns the byte offset within `comment` where a trailing pragma comment starts,
/// or `None` if no pragma is found.
///
/// For a plain pragma like `# noqa: F401`, returns `Some(0)`.
/// For a nested pragma like `# some text # noqa: F401`, returns the offset of the
/// trailing `#` that begins the pragma (i.e., the start of `# noqa: F401`).
///
/// ```
/// assert_eq!(ruff_python_trivia::find_trailing_pragma_offset("# noqa: F401"), Some(0));
/// assert_eq!(ruff_python_trivia::find_trailing_pragma_offset("# type: ignore"), Some(0));
/// assert_eq!(ruff_python_trivia::find_trailing_pragma_offset("# some comment # noqa: F401"), Some(15));
/// assert_eq!(ruff_python_trivia::find_trailing_pragma_offset("## noqa: F401"), Some(1));
/// assert_eq!(ruff_python_trivia::find_trailing_pragma_offset("# just a comment"), None);
/// ```
pub fn find_trailing_pragma_offset(comment: &str) -> Option<usize> {
    comment.match_indices('#').find_map(|(offset, _)| {
        let sub_comment = &comment[offset..];
        if is_pragma_comment(sub_comment) {
            Some(offset)
        } else {
            None
        }
    })
}
