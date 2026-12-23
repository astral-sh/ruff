use std::{
    borrow::Cow,
    fmt::{Formatter, LowerHex, Write},
    hash::Hash,
};

use anyhow::{Context, bail};
use ruff_db::system::{SystemPath, SystemPathBuf};
use rustc_hash::FxHashMap;

use ruff_index::{IndexVec, newtype_index};
use ruff_python_ast::PySourceType;
use ruff_python_trivia::Cursor;
use ruff_source_file::{LineIndex, LineRanges, OneIndexed, UniversalNewlines};
use ruff_text_size::{Ranged, TextLen, TextRange, TextSize};
use rustc_stable_hash::{FromStableHash, SipHasher128Hash, StableSipHasher128};
use serde::Deserialize;

pub(super) const TRAILING_NEWLINE: &str = "data-mdtest-trailing-newline";

/// Parses a Markdown test suite, concatenating snippets for the same file in each section.
///
/// `validate_config` is invoked once for every literally-declared `toml` config block
/// (after deserialization, before it replaces the section's inherited config) so callers
/// can enforce invariants that mdtest itself shouldn't know about.
pub fn parse<'s, C>(
    title: &'s str,
    source: &'s str,
    validate_config: impl FnMut(&C) -> anyhow::Result<()>,
) -> anyhow::Result<MarkdownTestSuite<'s, C>>
where
    C: Clone + Default + for<'de> Deserialize<'de>,
{
    Parser::new(
        title,
        source,
        FileGrouping::ByPath(FxHashMap::default()),
        validate_config,
    )
    .parse()
}

/// Parses each example as a separate file in Markdown order, even when several
/// examples in a section use the same language or path. Section configuration
/// and inline snapshots work as in [`parse`].
pub fn parse_standalone<'s, C>(
    title: &'s str,
    source: &'s str,
) -> anyhow::Result<MarkdownTestSuite<'s, C>>
where
    C: Clone + Default + for<'de> Deserialize<'de>,
{
    Parser::new(title, source, FileGrouping::Standalone, |_| Ok(())).parse()
}

/// A parsed markdown file containing tests.
///
/// Borrows from the source string and filepath it was created from.
#[derive(Debug)]
pub struct MarkdownTestSuite<'s, C> {
    pub(crate) source: &'s str,

    /// Offset of the first CRLF outside a fenced block's contents.
    pub(super) markdown_crlf: Option<TextSize>,

    /// Header sections.
    sections: IndexVec<SectionId, Section<'s, C>>,

    /// Test files embedded within the Markdown file.
    files: IndexVec<EmbeddedFileId, EmbeddedFile<'s>>,
}

impl<'s, C> MarkdownTestSuite<'s, C> {
    pub(crate) fn tests(&self) -> MarkdownTestIterator<'_, 's, C> {
        MarkdownTestIterator {
            suite: self,
            current_file_index: 0,
        }
    }
}

struct Hash128([u64; 2]);

impl FromStableHash for Hash128 {
    type Hash = SipHasher128Hash;

    fn from(SipHasher128Hash(hash): SipHasher128Hash) -> Hash128 {
        Hash128(hash)
    }
}

impl LowerHex for Hash128 {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let Self(hash) = self;

        // Only write the first half for concision
        write!(f, "{:x}", hash[0])
    }
}

/// A single test inside a [`MarkdownTestSuite`].
///
/// A test is a single header section (or the implicit root section, if there are no Markdown
/// headers in the file), containing one or more embedded Python files as fenced code blocks, and
/// containing no nested header subsections.
#[derive(Debug)]
pub struct MarkdownTest<'m, 's, C> {
    suite: &'m MarkdownTestSuite<'s, C>,
    section: &'m Section<'s, C>,
    files: &'m [EmbeddedFile<'s>],
}

impl<'m, 's, C> MarkdownTest<'m, 's, C> {
    const MAX_TITLE_LENGTH: usize = 20;
    const ELLIPSIS: char = '\u{2026}';

    fn contracted_title(title: &str) -> String {
        if title.len() <= Self::MAX_TITLE_LENGTH {
            return (*title).to_string();
        }

        format!(
            "{}{}",
            title
                .chars()
                .take(Self::MAX_TITLE_LENGTH)
                .collect::<String>(),
            Self::ELLIPSIS
        )
    }

    fn joined_name(&self, contracted: bool) -> String {
        let mut name_fragments = vec![];
        let mut parent_id = self.section.parent_id;

        while let Some(next_id) = parent_id {
            let parent = &self.suite.sections[next_id];
            name_fragments.insert(0, parent.title);
            parent_id = parent.parent_id;
        }

        name_fragments.push(self.section.title);

        let full_name = name_fragments.join(" - ");

        if !contracted {
            return full_name;
        }

        let mut contracted_name = name_fragments
            .iter()
            .map(|fragment| Self::contracted_title(fragment))
            .collect::<Vec<_>>()
            .join(" - ");

        let mut hasher = StableSipHasher128::new();
        full_name.hash(&mut hasher);
        let _ = write!(contracted_name, " ({:x})", hasher.finish::<Hash128>());

        contracted_name
    }

    pub(crate) fn uncontracted_name(&self) -> String {
        self.joined_name(false)
    }

    pub(crate) fn name(&self) -> String {
        self.joined_name(true)
    }

    pub fn files(&self) -> impl Iterator<Item = &'m EmbeddedFile<'s>> {
        self.files.iter()
    }

    pub fn configuration(&self) -> &C {
        &self.section.config
    }

    #[expect(clippy::result_unit_err)]
    pub fn should_expect_panic(&self) -> Result<Option<&str>, ()> {
        self.section
            .directives
            .get(&MdtestDirective::ExpectPanic)
            .map(Option::as_deref)
            .ok_or(())
    }

    pub fn should_skip_pulling_types(&self) -> bool {
        self.section
            .directives
            .contains_key(&MdtestDirective::PullTypesSkip)
    }
}

/// Iterator yielding all [`MarkdownTest`]s in a [`MarkdownTestSuite`].
#[derive(Debug)]
pub(crate) struct MarkdownTestIterator<'m, 's, C> {
    suite: &'m MarkdownTestSuite<'s, C>,
    current_file_index: usize,
}

impl<'m, 's, C> Iterator for MarkdownTestIterator<'m, 's, C> {
    type Item = MarkdownTest<'m, 's, C>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut current_file_index = self.current_file_index;
        let mut file = self.suite.files.get(current_file_index.into());
        let section_id = file?.section;
        while file.is_some_and(|file| file.section == section_id) {
            current_file_index += 1;
            file = self.suite.files.get(current_file_index.into());
        }
        let files = &self.suite.files[EmbeddedFileId::from_usize(self.current_file_index)
            ..EmbeddedFileId::from_usize(current_file_index)];
        self.current_file_index = current_file_index;
        Some(MarkdownTest {
            suite: self.suite,
            section: &self.suite.sections[section_id],
            files,
        })
    }
}

#[newtype_index]
struct SectionId;

/// A single header section of a [`MarkdownTestSuite`], or the implicit root "section".
///
/// A header section is the part of a Markdown file beginning with a `#`-prefixed header line, and
/// extending until the next header line at the same or higher outline level (that is, with the
/// same number or fewer `#` characters).
///
/// A header section may either contain one or more embedded Python files (making it a
/// [`MarkdownTest`]), or it may contain nested sections (headers with more `#` characters), but
/// not both.
#[derive(Debug)]
struct Section<'s, C> {
    title: &'s str,
    level: u8,
    parent_id: Option<SectionId>,
    config: C,
    directives: FxHashMap<MdtestDirective, Option<String>>,
}

#[newtype_index]
struct EmbeddedFileId;

/// Holds information about the start and the end of a code block in a Markdown file.
///
/// The range starts at the first opening backtick and ends after the closing
/// fence, excluding its newline.
#[derive(Debug, Copy, Clone)]
pub(crate) struct BacktickOffsets(TextRange);

impl Ranged for BacktickOffsets {
    fn range(&self) -> TextRange {
        self.0
    }
}

#[derive(Debug, Clone)]
pub(crate) struct InlineSnapshotBlock<'s> {
    /// The expected snapshot content.
    pub(crate) expected: &'s str,

    /// The language used for highlighting, or `None` for a plain `snapshot` fence.
    pub(crate) language: Option<&'s str>,

    /// The range of the inline snapshot block, including both fences.
    range: BacktickOffsets,
}

impl Ranged for InlineSnapshotBlock<'_> {
    fn range(&self) -> TextRange {
        self.range.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum EmbeddedFilePath<'s> {
    Autogenerated(PySourceType),
    Explicit(&'s str),
}

impl EmbeddedFilePath<'_> {
    fn as_str(&self) -> &str {
        match self {
            EmbeddedFilePath::Autogenerated(PySourceType::Python) => "mdtest_snippet.py",
            EmbeddedFilePath::Autogenerated(PySourceType::Stub) => "mdtest_snippet.pyi",
            EmbeddedFilePath::Autogenerated(PySourceType::Ipynb) => "mdtest_snippet.ipynb",
            EmbeddedFilePath::Explicit(path) => path,
        }
    }

    fn is_explicit(&self) -> bool {
        matches!(self, EmbeddedFilePath::Explicit(_))
    }

    fn is_allowed_explicit_path(path: &str) -> bool {
        [
            PySourceType::Python,
            PySourceType::Stub,
            PySourceType::Ipynb,
        ]
        .iter()
        .all(|source_type| path != EmbeddedFilePath::Autogenerated(*source_type).as_str())
    }
}

/// A file embedded in a Markdown section as one or more fenced code blocks.
///
/// Currently must be a Python file (`py` language), a type stub (`pyi`), a Jupyter notebook
/// (`ipynb`), an explicitly named TOML file, or a [typeshed `VERSIONS`] file.
///
/// Unnamed TOML blocks configure the test and are not stored as `EmbeddedFile`s. In the future we
/// plan to support `pth` files as well.
///
/// A checkable embedded file makes its containing section into a [`MarkdownTest`] and is
/// searched for inline-comment assertions to match against diagnostics.
///
/// [typeshed `VERSIONS`]: https://github.com/python/typeshed/blob/c546278aae47de0b2b664973da4edb613400f6ce/stdlib/VERSIONS#L1-L18
#[derive(Debug)]
pub struct EmbeddedFile<'s> {
    section: SectionId,
    path: EmbeddedFilePath<'s>,
    pub lang: &'s str,
    /// The concatenated block contents. Each block keeps the newline before its closing
    /// fence unless it opts out with `data-mdtest-trailing-newline="false"`.
    pub code: Cow<'s, str>,
    /// The checkable code blocks
    pub(crate) code_blocks: Vec<CodeBlock<'s>>,
}

impl EmbeddedFile<'_> {
    /// Returns each code block with its contents in Markdown order.
    pub fn blocks(&self) -> impl Iterator<Item = (&CodeBlock<'_>, &str)> {
        self.code_blocks.iter().enumerate().map(|(index, block)| {
            let start = block.embedded_start_offset().to_usize();
            let end = self
                .code_blocks
                .get(index + 1)
                .map_or(self.code.len(), |next| {
                    next.embedded_start_offset().to_usize()
                });
            (block, &self.code[start..end])
        })
    }

    /// Maps a line in the concatenated file to its line in the Markdown source.
    /// Lines past the end of the file map to the line before the final closing fence.
    ///
    /// For example, if the first block contains two lines of code, line 3 is the
    /// first line of the second block. If its opening fence is on Markdown line 12,
    /// the code is on line 13 (`12 + (3 - 2)`).
    pub(crate) fn markdown_line(&self, index: &LineIndex, line: OneIndexed) -> OneIndexed {
        let mut remaining = line.get();
        let mut last_line = OneIndexed::MIN;
        for block in &self.code_blocks {
            let opening = index.line_index(block.backticks.start());
            last_line = index.line_index(block.backticks.end()).saturating_sub(1);
            let code_lines = last_line.get() - opening.get();
            if remaining <= code_lines {
                return opening.saturating_add(remaining);
            }
            remaining -= code_lines;
        }
        last_line
    }

    fn append_code(&mut self, backtick_offsets: BacktickOffsets, new_code: &str) {
        let existing_code = self.code.to_mut();
        let start_offset = existing_code.text_len();
        existing_code.push_str(new_code);

        self.code_blocks.push(CodeBlock {
            backticks: backtick_offsets,
            embedded_start_offset: start_offset,
            inline_snapshot_block: None,
        });
    }

    fn relative_path(&self) -> &str {
        self.path.as_str()
    }

    /// Returns the full path using unix file-path convention.
    pub fn full_path(&self, project_root: &SystemPath) -> SystemPathBuf {
        // Don't use `SystemPath::absolute` here because it's platform dependent
        // and we want to use unix file-path convention.
        let relative_path = self.relative_path();
        if relative_path.starts_with('/') {
            SystemPathBuf::from(relative_path)
        } else {
            project_root.join(relative_path)
        }
    }

    fn is_checkable(&self) -> bool {
        matches!(self.lang, "py" | "python" | "pyi" | "ipynb" | "toml")
    }
}

#[derive(Debug, Clone)]
pub struct CodeBlock<'s> {
    /// The offsets of the code block's code fences in the markdown source.
    backticks: BacktickOffsets,
    /// The offset in the concatenated file source at which this code block starts.
    embedded_start_offset: TextSize,
    /// The expected output associated with this code block, if any.
    inline_snapshot_block: Option<InlineSnapshotBlock<'s>>,
}

impl<'s> CodeBlock<'s> {
    pub(crate) fn backtick_offsets(&self) -> BacktickOffsets {
        self.backticks
    }

    pub(crate) fn embedded_start_offset(&self) -> TextSize {
        self.embedded_start_offset
    }

    pub(crate) fn inline_snapshot_block(&self) -> Option<&InlineSnapshotBlock<'s>> {
        self.inline_snapshot_block.as_ref()
    }
}

#[derive(Debug)]
struct SectionStack(Vec<SectionId>);

impl SectionStack {
    fn new(root_section_id: SectionId) -> Self {
        Self(vec![root_section_id])
    }

    fn push(&mut self, section_id: SectionId) {
        self.0.push(section_id);
    }

    fn pop(&mut self) -> Option<SectionId> {
        let popped = self.0.pop();
        debug_assert_ne!(popped, None, "Should never pop the implicit root section");
        debug_assert!(
            !self.0.is_empty(),
            "Should never pop the implicit root section"
        );
        popped
    }

    fn top(&self) -> SectionId {
        *self
            .0
            .last()
            .expect("Should never pop the implicit root section")
    }
}

/// How code blocks in the current section map to embedded files.
enum FileGrouping<'s> {
    ByPath(FxHashMap<EmbeddedFilePath<'s>, EmbeddedFileId>),
    Standalone,
}

/// Parse the source of a Markdown file into a [`MarkdownTestSuite`].
struct Parser<'s, C, F> {
    /// [`Section`]s of the final [`MarkdownTestSuite`].
    sections: IndexVec<SectionId, Section<'s, C>>,

    /// [`EmbeddedFile`]s of the final [`MarkdownTestSuite`].
    files: IndexVec<EmbeddedFileId, EmbeddedFile<'s>>,

    /// The unparsed remainder of the Markdown source.
    cursor: Cursor<'s>,

    /// The first CRLF in the Markdown parsed so far.
    markdown_crlf: Option<TextSize>,

    // Number of consecutive empty lines.
    preceding_blank_lines: usize,

    // Explicitly specified path for the upcoming code block.
    explicit_path: Option<&'s str>,

    source: &'s str,

    /// Stack of ancestor sections.
    stack: SectionStack,

    grouping: FileGrouping<'s>,

    /// The file containing the preceding snippet in this section. An ignored
    /// block or a configuration block breaks the link to that snippet.
    snapshot_target: Option<EmbeddedFileId>,

    /// Whether or not the current section has a config block.
    current_section_has_config: bool,

    /// Callback to validate config blocks
    validate_config: F,
}

impl<'s, C, F> Parser<'s, C, F>
where
    C: Clone + Default + for<'de> Deserialize<'de>,
    F: FnMut(&C) -> anyhow::Result<()>,
{
    fn new(
        title: &'s str,
        source: &'s str,
        grouping: FileGrouping<'s>,
        validate_config: F,
    ) -> Self {
        let mut sections = IndexVec::default();
        let root_section_id = sections.push(Section {
            title,
            level: 0,
            parent_id: None,
            config: C::default(),
            directives: FxHashMap::default(),
        });
        Self {
            sections,
            source,
            files: IndexVec::default(),
            cursor: Cursor::new(source),
            markdown_crlf: None,
            preceding_blank_lines: 0,
            explicit_path: None,
            stack: SectionStack::new(root_section_id),
            grouping,
            snapshot_target: None,
            current_section_has_config: false,
            validate_config,
        }
    }

    fn parse(mut self) -> anyhow::Result<MarkdownTestSuite<'s, C>> {
        self.parse_impl()?;
        Ok(self.finish())
    }

    fn finish(mut self) -> MarkdownTestSuite<'s, C> {
        self.sections.shrink_to_fit();
        self.files.shrink_to_fit();

        MarkdownTestSuite {
            source: self.source,
            markdown_crlf: self.markdown_crlf,
            sections: self.sections,
            files: self.files,
        }
    }

    fn skip_non_newline_whitespace(&mut self) {
        self.cursor.eat_while(|c| c.is_whitespace() && c != '\n');
    }

    /// Consumes the rest of a Markdown line, including its newline.
    fn consume_markdown_line(&mut self) -> Option<&'s str> {
        let source = self.cursor.as_str();
        let end = memchr::memchr(b'\n', source.as_bytes())?;
        // The caller may already have consumed the carriage return.
        let newline = self.cursor.offset().to_usize() + end;
        if self.markdown_crlf.is_none()
            && let Some(before_crlf) = self.source[..newline].strip_suffix('\r')
        {
            self.markdown_crlf = Some(before_crlf.text_len());
        }
        self.cursor.skip_bytes(end + 1);
        Some(&source[..end])
    }

    fn consume_until(&mut self, mut end_predicate: impl FnMut(char) -> bool) -> Option<&'s str> {
        let start = self.cursor.offset().to_usize();

        while !self.cursor.is_eof() {
            if end_predicate(self.cursor.first()) {
                return Some(&self.source[start..self.cursor.offset().to_usize()]);
            }
            self.cursor.bump();
        }

        None
    }

    fn parse_impl(&mut self) -> anyhow::Result<()> {
        const SECTION_CONFIG_PULLTYPES: &str = "pull-types:skip";
        const SECTION_CONFIG_EXPECT_PANIC: &str = "expect-panic";
        const HTML_COMMENT_ALLOWLIST: &[&str] = &["fmt:on", "fmt:off"];
        const HTML_COMMENT_END: &[u8] = b"-->";

        while let Some(first) = self.cursor.bump() {
            match first {
                '<' if self.cursor.eat_char3('!', '-', '-') => {
                    if let Some(position) =
                        memchr::memmem::find(self.cursor.as_bytes(), HTML_COMMENT_END)
                    {
                        // An HTML comment can span multiple Markdown lines.
                        let comment = &self.cursor.as_str()[..position];
                        if self.markdown_crlf.is_none()
                            && let Some((before_crlf, _)) = comment.split_once("\r\n")
                        {
                            self.markdown_crlf =
                                Some(self.cursor.offset() + before_crlf.text_len());
                        }
                        let html_comment = comment.trim();
                        let (directive, value) = match html_comment.split_once(':') {
                            Some((directive, value)) => {
                                (directive.trim(), Some(value.trim().to_string()))
                            }
                            None => (html_comment, None),
                        };

                        match directive {
                            SECTION_CONFIG_PULLTYPES => {
                                anyhow::ensure!(
                                    value.is_none(),
                                    "The `{SECTION_CONFIG_PULLTYPES}` directive \
                                    does not take a value."
                                );
                                self.process_mdtest_directive(
                                    MdtestDirective::PullTypesSkip,
                                    None,
                                )?;
                            }
                            SECTION_CONFIG_EXPECT_PANIC => {
                                self.process_mdtest_directive(MdtestDirective::ExpectPanic, value)?;
                            }
                            _ => {
                                let is_markdownlint_directive = matches!(
                                    html_comment.split_whitespace().next(),
                                    Some("markdownlint-disable" | "markdownlint-enable")
                                );
                                if !HTML_COMMENT_ALLOWLIST.contains(&html_comment)
                                    && !is_markdownlint_directive
                                {
                                    bail!(
                                        "Unknown HTML comment `{html_comment}` -- \
                                        possibly a typo? (Add to `HTML_COMMENT_ALLOWLIST` \
                                        if this is a false positive)"
                                    );
                                }
                            }
                        }

                        self.cursor.skip_bytes(position + HTML_COMMENT_END.len());
                    } else {
                        bail!("Unterminated HTML comment.");
                    }
                }

                '#' => {
                    self.explicit_path = None;
                    self.preceding_blank_lines = 0;

                    // Determine header level (number of '#' characters)
                    let mut header_level = 1;
                    while self.cursor.eat_char('#') {
                        header_level += 1;
                    }

                    // Parse header title
                    if let Some(title) = self.consume_until(|c| c == '\n') {
                        let title = title.trim();

                        if !title.is_empty() {
                            self.process_header(header_level, title)?;
                        }
                    }
                }
                '`' => {
                    if self.cursor.eat_char2('`', '`') {
                        let backtick_offset_start = self.cursor.offset() - "```".text_len();
                        self.cursor.eat_while(|c| c == '`');
                        let fence_len = (self.cursor.offset() - backtick_offset_start).to_usize();

                        if self.preceding_blank_lines < 1 && self.explicit_path.is_none() {
                            bail!(
                                "Code blocks must start on a new line \
                                and be preceded by at least one blank line."
                            );
                        }

                        self.skip_non_newline_whitespace();

                        // Parse the code block language specifier
                        let lang = self
                            .consume_until(|c| matches!(c, ' ' | '\r' | '\n'))
                            .unwrap_or_default();

                        self.skip_non_newline_whitespace();

                        let Some(metadata) = self.consume_markdown_line() else {
                            bail!(
                                "Trailing code-block metadata is not supported. \
                                Only the code block language can be specified."
                            );
                        };

                        let Some(code) = self.consume_code_block(fence_len) else {
                            let line = self.line_number(backtick_offset_start);
                            bail!("Unterminated code block on line {line}.");
                        };
                        self.process_code_block(
                            lang,
                            code,
                            metadata.trim(),
                            BacktickOffsets(TextRange::new(
                                backtick_offset_start,
                                self.cursor.offset(),
                            )),
                        )?;

                        self.explicit_path = None;
                    } else if self.preceding_blank_lines > 0 {
                        // This could be a line that specifies an explicit path for a Markdown code block (`module.py`:)
                        self.explicit_path = None;

                        if let Some(path) = self.consume_until(|c| matches!(c, '`' | '\n')) {
                            if self.cursor.eat_char('`') {
                                self.skip_non_newline_whitespace();
                                if self.cursor.eat_char(':') {
                                    self.explicit_path = Some(path);
                                }
                            }
                        }
                    }

                    self.preceding_blank_lines = 0;
                }
                '\r' if self.cursor.first() == '\n' => self.preceding_blank_lines += 1,
                '\n' => {
                    self.preceding_blank_lines += 1;
                    continue;
                }
                c => {
                    self.preceding_blank_lines = 0;
                    self.explicit_path = None;

                    if c.is_whitespace() {
                        self.skip_non_newline_whitespace();
                        if self.cursor.eat_char('`')
                            && self.cursor.eat_char('`')
                            && self.cursor.eat_char('`')
                        {
                            bail!("Indented code blocks are not supported.");
                        }
                    }
                }
            }

            if self.consume_markdown_line().is_none() {
                break;
            }
        }

        Ok(())
    }

    /// Returns the block contents and advances past the closing fence.
    fn consume_code_block(&mut self, fence_len: usize) -> Option<&'s str> {
        const CODE_BLOCK_END: &[u8] = b"```";

        let source = self.cursor.as_str();
        let position = memchr::memmem::find(self.cursor.as_bytes(), CODE_BLOCK_END)?;
        let end = position + CODE_BLOCK_END.len();

        // Most blocks end with exactly three backticks on their own line.
        // Only scan line by line for embedded backticks or nonstandard fences.
        let (start, end) = if fence_len == CODE_BLOCK_END.len()
            && (position == 0 || source[..position].ends_with('\n'))
            && matches!(source.as_bytes().get(end), None | Some(b'\n' | b'\r'))
        {
            (position, end)
        } else {
            let closing = source
                .universal_newlines()
                .find(|line| closing_fence_len(line) >= fence_len)?;
            (closing.start().to_usize(), closing.end().to_usize())
        };

        self.cursor.skip_bytes(end);
        Some(&source[..start])
    }

    fn process_header(&mut self, header_level: usize, title: &'s str) -> anyhow::Result<()> {
        self.pop_sections_to_level(header_level);

        let parent = self.stack.top();

        let section = Section {
            title,
            level: header_level.try_into()?,
            parent_id: Some(parent),
            config: self.sections[parent].config.clone(),
            directives: self.sections[parent].directives.clone(),
        };

        if self.current_section_has_files() {
            bail!(
                "Header '{}' not valid inside a test case; parent '{}' has code files.",
                section.title,
                self.sections[parent].title,
            );
        }

        let section_id = self.sections.push(section);
        self.stack.push(section_id);

        self.snapshot_target = None;
        self.current_section_has_config = false;

        Ok(())
    }

    fn process_code_block(
        &mut self,
        lang: &'s str,
        mut code: &'s str,
        metadata: &str,
        backtick_offsets: BacktickOffsets,
    ) -> anyhow::Result<()> {
        // We never pop the implicit root section.
        let section = self.stack.top();
        let test_name = self.sections[section].title;

        let mut snapshot_language = None;
        if !metadata.is_empty() {
            let attributes = metadata.strip_circumfix('{', '}').context(
                "Trailing code-block metadata must use the `{...}` attribute-list syntax.",
            )?;
            let mut trailing_newline = true;
            for attribute in split_attributes(attributes) {
                let (name, value) = attribute.split_once('=').unwrap_or((attribute, ""));
                match (name, value) {
                    ("data-mdtest", "\"ignore\"") => {
                        self.snapshot_target = None;
                        return Ok(());
                    }
                    ("data-mdtest", "\"snapshot\"") => snapshot_language = Some(lang),
                    (TRAILING_NEWLINE, "\"true\"") => trailing_newline = true,
                    (TRAILING_NEWLINE, "\"false\"") => trailing_newline = false,
                    (TRAILING_NEWLINE, _) => {
                        let line = self.line_number(backtick_offsets.start());
                        bail!(
                            r#"Expected `{TRAILING_NEWLINE}="true"` or `{TRAILING_NEWLINE}="false"` on line {line}."#
                        );
                    }
                    _ => {}
                }
            }
            if !trailing_newline {
                // Removing an empty line would leave the preceding newline in place
                // and throw off the Markdown line numbers of subsequent snippets.
                let Some(last_line) = code
                    .universal_newlines()
                    .next_back()
                    .filter(|line| !line.is_empty())
                else {
                    let line = self.line_number(backtick_offsets.start());
                    bail!(
                        r#"`{TRAILING_NEWLINE}="false"` on line {line} requires a nonempty last line."#
                    );
                };
                code = &code[..last_line.end().to_usize()];
            }
        }

        if lang == "snapshot" || snapshot_language.is_some() {
            return self.process_inline_snapshot(code, backtick_offsets, snapshot_language);
        }

        if lang == "toml" && self.explicit_path.is_none() {
            self.snapshot_target = None;
            return self.process_config_block(code);
        }

        if matches!(lang, "ignore" | "pycon") {
            self.snapshot_target = None;
            return Ok(());
        }

        if let Some(explicit_path) = self.explicit_path {
            let expected_extension = if lang == "python" { "py" } else { lang };

            if !expected_extension.is_empty()
                && lang != "text"
                && !SystemPath::new(explicit_path)
                    .extension()
                    .is_none_or(|extension| extension.eq_ignore_ascii_case(expected_extension))
            {
                let backtick_start = self.line_number(backtick_offsets.start());
                bail!(
                    "File extension of test file path `{explicit_path}` \
                    in test `{test_name}` does not match language specified `{lang}` \
                    of code block on line `{backtick_start}`"
                );
            }
        }

        let path = match self.explicit_path {
            Some(path) => {
                if !EmbeddedFilePath::is_allowed_explicit_path(path) {
                    bail!(
                        "The file name `{path}` in test `{test_name}` must not be used explicitly.",
                    );
                }

                EmbeddedFilePath::Explicit(path)
            }
            None => match lang {
                "py" | "python" => EmbeddedFilePath::Autogenerated(PySourceType::Python),
                "pyi" => EmbeddedFilePath::Autogenerated(PySourceType::Stub),
                "ipynb" => EmbeddedFilePath::Autogenerated(PySourceType::Ipynb),
                "" => {
                    bail!(
                        "Cannot auto-generate file name for code block \
                        with empty language specifier in test `{test_name}`"
                    );
                }
                _ => {
                    bail!(
                        "Cannot auto-generate file name for code block \
                        with language `{lang}` in test `{test_name}`"
                    );
                }
            },
        };

        if let FileGrouping::ByPath(files) = &mut self.grouping {
            if let Some(&index) = files.get(&path) {
                if path.is_explicit() {
                    bail!(
                        "Test `{test_name}` has duplicate files named `{}`.",
                        path.as_str(),
                    );
                }

                if files.len() > 1 {
                    bail!(
                        "Merged snippets in test `{test_name}` are not allowed \
                        in the presence of other files."
                    );
                }

                let file = &mut self.files[index];
                if !file.code.is_empty() && !file.code.ends_with('\n') {
                    bail!(
                        "Cannot append a snippet to a file without a trailing newline in test `{test_name}`."
                    );
                }
                file.append_code(backtick_offsets, code);
                self.snapshot_target = Some(index);
                return Ok(());
            }

            if files
                .values()
                .any(|id| self.files[*id].code_blocks.len() > 1)
            {
                bail!(
                    "Merged snippets in test `{test_name}` are not allowed \
                    in the presence of other files."
                );
            }
            files.insert(path.clone(), self.files.next_index());
        }

        let index = self.files.push(EmbeddedFile {
            path,
            section,
            lang,
            code: Cow::Borrowed(code),
            code_blocks: vec![CodeBlock {
                backticks: backtick_offsets,
                embedded_start_offset: TextSize::ZERO,
                inline_snapshot_block: None,
            }],
        });
        self.snapshot_target = Some(index);
        Ok(())
    }

    fn process_config_block(&mut self, code: &str) -> anyhow::Result<()> {
        if self.current_section_has_config {
            bail!("Multiple TOML configuration blocks in the same section are not allowed.");
        }

        let config: C = toml::from_str(code).context("Error while parsing Markdown TOML config")?;

        (self.validate_config)(&config)?;

        let current_section = &mut self.sections[self.stack.top()];
        current_section.config = config;

        self.current_section_has_config = true;

        Ok(())
    }

    fn process_inline_snapshot(
        &mut self,
        code: &'s str,
        offsets: BacktickOffsets,
        language: Option<&'s str>,
    ) -> anyhow::Result<()> {
        let Some(index) = self.snapshot_target else {
            let backtick_start = line_number(offsets.start(), self.source);

            bail!(
                "`snapshot` code block on line {backtick_start} \
                must follow a checkable code block in the same section."
            );
        };

        let file = &mut self.files[index];
        if !file.is_checkable() {
            let backtick_start = line_number(offsets.start(), self.source);

            bail!(
                "`snapshot` code block on line {backtick_start} \
                must follow a checkable code block in the same section \
                but it follows a `{}` block.",
                file.lang
            );
        }

        let code_block = file.code_blocks.last_mut().context("Missing code block")?;

        if let Some(existing_block) = &code_block.inline_snapshot_block {
            let code_block_start = line_number(code_block.backtick_offsets().start(), self.source);
            let backtick_start = line_number(offsets.start(), self.source);
            let existing_start = line_number(existing_block.range.start(), self.source);

            bail!(
                "Code block on line `{code_block_start}` \
                has more than one `snapshot` block: first on line {existing_start} \
                and another on line {backtick_start}.",
            );
        }

        code_block.inline_snapshot_block = Some(InlineSnapshotBlock {
            expected: code,
            language,
            range: offsets,
        });

        Ok(())
    }

    fn process_mdtest_directive(
        &mut self,
        directive: MdtestDirective,
        value: Option<String>,
    ) -> anyhow::Result<()> {
        if self.current_section_has_config {
            bail!(
                "Section config to enable {directive} must come before \
                 everything else (including TOML configuration blocks).",
            );
        }
        if self.current_section_has_files() {
            bail!(
                "Section config to enable {directive} must come before \
                 everything else (including embedded files).",
            );
        }

        let directives = &mut self.sections[self.stack.top()].directives;
        if directives.insert(directive, value).is_some() {
            bail!(
                "Section config to enable {directive} should appear \
                 at most once.",
            );
        }

        Ok(())
    }

    fn current_section_has_files(&self) -> bool {
        self.files
            .last()
            .is_some_and(|file| file.section == self.stack.top())
    }

    fn pop_sections_to_level(&mut self, level: usize) {
        while level <= self.sections[self.stack.top()].level.into() {
            self.stack.pop();
            // We would have errored before pushing a child section if there were files, so we know
            // no parent section can have files.
            if let FileGrouping::ByPath(files) = &mut self.grouping {
                files.clear();
            }
        }
    }

    fn line_number(&self, char_index: TextSize) -> u32 {
        line_number(char_index, self.source)
    }
}

fn line_number(char_index: TextSize, source: &str) -> u32 {
    source.count_lines(TextRange::up_to(char_index)) + 1
}

/// Splits fence attributes on whitespace outside quoted values.
fn split_attributes(attributes: &str) -> impl Iterator<Item = &str> {
    let mut quote = None;
    attributes.split(move |c: char| {
        match quote {
            Some(end) if c == end => quote = None,
            None if matches!(c, '\'' | '"') => quote = Some(c),
            _ => {}
        }
        quote.is_none() && c.is_ascii_whitespace()
    })
}

/// Returns the number of backticks on a potential closing fence line, or zero
/// for ordinary content. Markdown allows up to three spaces before the fence
/// and only spaces or tabs after it.
pub(super) fn closing_fence_len(line: &str) -> usize {
    let unindented = line.trim_start_matches(' ');
    if line.len() - unindented.len() > 3 || !unindented.starts_with("```") {
        return 0;
    }
    let fence = unindented.trim_end_matches([' ', '\t']);
    if fence.bytes().all(|byte| byte == b'`') {
        fence.len()
    } else {
        0
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum MdtestDirective {
    /// A directive to skip pull types.
    PullTypesSkip,

    ExpectPanic,
}

impl std::fmt::Display for MdtestDirective {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            MdtestDirective::PullTypesSkip => f.write_str("skipping the pull-types visitor"),
            MdtestDirective::ExpectPanic => f.write_str("expected panics"),
        }
    }
}

#[cfg(test)]
mod tests {
    use anyhow::Context;
    use ruff_python_ast::PySourceType;
    use ruff_python_trivia::textwrap::dedent;
    use ruff_source_file::{LineIndex, OneIndexed};

    use insta::assert_snapshot;
    use serde::Deserialize;

    use crate::parser::EmbeddedFilePath;

    /// A minimal copy of `ty_test::config::MarkdownTestConfig` for testing the
    /// parser.
    ///
    /// Supports the following options:
    ///
    /// ```toml
    /// [project]
    /// dependencies = ["package==1.2.3"]
    ///
    /// [environment]
    /// typeshed = "path/to/typeshed"
    /// ```
    #[derive(Clone, Debug, Default, Deserialize)]
    #[serde(rename_all = "kebab-case", deny_unknown_fields)]
    #[expect(
        unused,
        reason = "These fields are only used for testing deserialization and never read"
    )]
    struct TestConfig {
        project: Option<Project>,
        environment: Option<Environment>,
    }

    #[derive(Clone, Debug, Default, Deserialize)]
    struct Project {
        #[expect(unused)]
        dependencies: Option<Vec<String>>,
    }

    #[derive(Clone, Debug, Default, Deserialize)]
    struct Environment {
        #[expect(unused)]
        typeshed: Option<String>,
    }

    fn parse<'s>(
        title: &'s str,
        source: &'s str,
    ) -> anyhow::Result<super::MarkdownTestSuite<'s, TestConfig>> {
        super::parse::<TestConfig>(title, source, |_| Ok(()))
    }

    #[test]
    fn empty() {
        let mf = parse("file.md", "").unwrap();

        assert!(mf.tests().next().is_none());
    }

    #[test]
    fn markdown_lines_for_merged_snippets() -> anyhow::Result<()> {
        let source = dedent(
            "
            # Test

            Part 1

            ```py
            a = 1
            b = 2
            ```

            Part 2

            ```py
            c = 3
            ```
            ",
        );
        let source = source.trim_start();
        let suite = parse("file.md", source)?;
        let file = suite.files.first().context("missing file")?;
        let index = LineIndex::from_source_text(source);

        // Line 3 skips the intervening prose. Line 4 is past the end of the file.
        let lines = [0, 1, 2, 3].map(|row| {
            file.markdown_line(&index, OneIndexed::from_zero_indexed(row))
                .get()
        });
        assert_eq!(lines, [6, 7, 13, 13]);
        Ok(())
    }

    #[test]
    fn single_file_test() {
        let source = dedent(
            "
            ```py
            x = 1
            ```
            ",
        );
        let mf = parse("file.md", &source).unwrap();

        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };

        assert_snapshot!(test.name(), @"file.md (a8decfe8bd23e259)");

        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(
            file.path,
            EmbeddedFilePath::Autogenerated(PySourceType::Python)
        );
        assert_eq!(file.lang, "py");
        assert_eq!(file.code, "x = 1\n");
    }

    #[test]
    fn no_new_line_at_eof() {
        let source = dedent(
            "
            ```py
            x = 1
            ```",
        );
        let mf = parse("file.md", &source).unwrap();

        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };

        assert_snapshot!(test.name(), @"file.md (a8decfe8bd23e259)");

        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(
            file.path,
            EmbeddedFilePath::Autogenerated(PySourceType::Python)
        );
        assert_eq!(file.lang, "py");
        assert_eq!(file.code, "x = 1\n");
    }

    #[test]
    fn notebook_test() {
        let source = dedent(
            "
            ```ipynb
            {}
            ```
            ",
        );
        let mf = parse("file.md", &source).unwrap();

        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };

        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(
            file.path,
            EmbeddedFilePath::Autogenerated(PySourceType::Ipynb)
        );
        assert_eq!(file.lang, "ipynb");
        assert_eq!(file.code, "{}\n");
    }

    #[test]
    fn explicitly_named_toml_file() {
        let source = dedent(
            r#"
            `ruff.toml`:

            ```toml
            lint.select = ["F401"]
            ```
            "#,
        );
        let mf = parse("file.md", &source).unwrap();

        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };

        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(file.path, EmbeddedFilePath::Explicit("ruff.toml"));
        assert_eq!(file.lang, "toml");
        assert_eq!(file.code, "lint.select = [\"F401\"]\n");
    }

    #[test]
    fn multiple_tests() {
        let source = dedent(
            "
            # One

            ```py
            x = 1
            ```

            # Two

            ```py
            y = 2
            ```

            # Three

            `mod_a.pyi`:

            ```pyi
            a: int
            ```

            `mod_b.pyi`:

            ```pyi
            b: str
            ```
            ",
        );
        let mf = parse("file.md", &source).unwrap();

        let [test1, test2, test3] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected three tests");
        };

        assert_snapshot!(test1.name(), @"file.md - One (9f620a533a21278)");
        assert_snapshot!(test2.name(), @"file.md - Two (1b4d4ef5a2cebbdc)");
        assert_snapshot!(test3.name(), @"file.md - Three (26479e23633dda57)");

        let [file] = test1.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(
            file.path,
            EmbeddedFilePath::Autogenerated(PySourceType::Python)
        );
        assert_eq!(file.lang, "py");
        assert_eq!(file.code, "x = 1\n");

        let [file] = test2.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(
            file.path,
            EmbeddedFilePath::Autogenerated(PySourceType::Python)
        );
        assert_eq!(file.lang, "py");
        assert_eq!(file.code, "y = 2\n");

        let [file_1, file_2] = test3.files().collect::<Vec<_>>()[..] else {
            panic!("expected two files");
        };

        assert_eq!(file_1.relative_path(), "mod_a.pyi");
        assert_eq!(file_1.lang, "pyi");
        assert_eq!(file_1.code, "a: int\n");

        assert_eq!(file_2.relative_path(), "mod_b.pyi");
        assert_eq!(file_2.lang, "pyi");
        assert_eq!(file_2.code, "b: str\n");
    }

    #[test]
    fn multiple_file_tests() {
        let source = dedent(
            "
            # One

            `main.py`:

            ```py
            from foo import y
            ```

            `foo.py`:

            ```py
            y = 2
            ```

            # Two

            ```py
            y = 2
            ```
            ",
        );
        let mf = parse("file.md", &source).unwrap();

        let [test1, test2] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected two tests");
        };

        assert_snapshot!(test1.name(), @"file.md - One (9f620a533a21278)");
        assert_snapshot!(test2.name(), @"file.md - Two (1b4d4ef5a2cebbdc)");

        let [main, foo] = test1.files().collect::<Vec<_>>()[..] else {
            panic!("expected two files");
        };

        assert_eq!(main.relative_path(), "main.py");
        assert_eq!(main.lang, "py");
        assert_eq!(main.code, "from foo import y\n");

        assert_eq!(foo.relative_path(), "foo.py");
        assert_eq!(foo.lang, "py");
        assert_eq!(foo.code, "y = 2\n");

        let [file] = test2.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(
            file.path,
            EmbeddedFilePath::Autogenerated(PySourceType::Python)
        );
        assert_eq!(file.lang, "py");
        assert_eq!(file.code, "y = 2\n");
    }

    #[test]
    fn merged_snippets() {
        let source = dedent(
            "
            # One

            This is the first part of the embedded file:

            ```py
            x = 1
            ```

            And this is the second part:

            ```py
            y = 2
            ```

            And this is the third part:

            ```py
            z = 3
            ```
            ",
        );
        let mf = parse("file.md", &source).unwrap();

        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };

        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(
            file.path,
            EmbeddedFilePath::Autogenerated(PySourceType::Python)
        );
        assert_eq!(file.lang, "py");
        assert_eq!(file.code, "x = 1\ny = 2\nz = 3\n");
        let snippets: Vec<_> = file.blocks().map(|(_, code)| code).collect();
        assert_eq!(snippets, ["x = 1\n", "y = 2\n", "z = 3\n"]);
    }

    #[test]
    fn omit_trailing_newline_on_last_snippet() -> anyhow::Result<()> {
        let source = dedent(
            r#"
            ```py
            x = 1
            ```

            ```py {data-mdtest-trailing-newline="false"}
            y = 2
            ```
            "#,
        )
        .replace('\n', "\r\n");
        let suite = parse("file.md", &source)?;
        let file = suite.files.first().context("missing file")?;
        assert_eq!(file.code, "x = 1\r\ny = 2");
        Ok(())
    }

    #[test]
    fn cannot_omit_the_newline_on_an_empty_last_line() {
        let source = dedent(
            r#"
            # One

            ```py {data-mdtest-trailing-newline="false"}
            x = 1

            ```
            "#,
        );
        let error = parse("file.md", source.trim_start()).expect_err("Should fail to parse");
        assert_eq!(
            error.to_string(),
            r#"`data-mdtest-trailing-newline="false"` on line 3 requires a nonempty last line."#
        );
    }

    #[test]
    fn trailing_newline_requires_an_attached_value() {
        let source = dedent(
            r#"
            # One

            ```py {data-mdtest-trailing-newline = "false"}
            x = 1
            ```
            "#,
        );
        let error = parse("file.md", source.trim_start()).expect_err("Should fail to parse");
        assert_eq!(
            error.to_string(),
            r#"Expected `data-mdtest-trailing-newline="true"` or `data-mdtest-trailing-newline="false"` on line 3."#
        );
    }

    #[test]
    fn quoted_metadata_does_not_set_mdtest_options() -> anyhow::Result<()> {
        let source = dedent(
            r#"
            ```py {title="The data-mdtest-trailing-newline attribute"}
            x = 1
            ```

            ```py {data-mdtest-trailing-newline="false" title='With data-mdtest-trailing-newline="true" set'}
            y = 2
            ```
            "#,
        );
        let suite = parse("file.md", &source)?;
        let file = suite.files.first().context("missing file")?;
        assert_eq!(file.code, "x = 1\ny = 2");
        Ok(())
    }

    #[test]
    fn cannot_append_to_an_unterminated_line() {
        let source = dedent(
            r#"
            # One

            ```py {data-mdtest-trailing-newline="false"}
            x = 1
            ```

            ```py
            y = 2
            ```
            "#,
        );
        let error = parse("file.md", &source).expect_err("Should fail to parse");
        assert_eq!(
            error.to_string(),
            "Cannot append a snippet to a file without a trailing newline in test `One`."
        );
    }

    #[test]
    fn snapshots_follow_the_preceding_block_when_languages_alternate() -> anyhow::Result<()> {
        let source = dedent(
            "
            # Mixed

            ```py
            x = 1
            ```

            ```pyi
            y:int
            ```

            ```py
            y: int
            ```

            ```snapshot
            y: int
            ```
            ",
        );

        let standalone = super::parse_standalone::<TestConfig>("file.md", &source)?;
        let blocks: Vec<_> = standalone
            .files
            .iter()
            .flat_map(super::EmbeddedFile::blocks)
            .map(|(block, input)| (input, block.inline_snapshot_block().map(|s| s.expected)))
            .collect();
        assert_eq!(standalone.files.len(), 3);
        assert_eq!(
            blocks,
            [
                ("x = 1\n", None),
                ("y:int\n", None),
                ("y: int\n", Some("y: int\n"))
            ]
        );
        Ok(())
    }

    #[test]
    fn no_merged_snippets_for_explicit_paths() {
        let source = dedent(
            "
            # One

            `foo.py`:

            ```py
            x = 1
            ```

            `foo.py`:

            ```py
            y = 2
            ```
            ",
        );
        let err = parse("file.md", &source).expect_err("Should fail to parse");
        assert_eq!(
            err.to_string(),
            "Test `One` has duplicate files named `foo.py`."
        );
    }

    #[test]
    fn disallow_merged_snippets_in_presence_of_explicit_paths() {
        for source in [
            // Merged snippets first
            "
            # One

            ```py
            x = 1
            ```

            ```py
            y = 2
            ```

            `foo.py`:

            ```py
            print('hello')
            ```
            ",
            // Explicit path first
            "
            # One

            `foo.py`:

            ```py
            print('hello')
            ```

            ```py
            x = 1
            ```

            ```py
            y = 2
            ```
            ",
        ] {
            let err = parse("file.md", &dedent(source)).expect_err("Should fail to parse");
            assert_eq!(
                err.to_string(),
                "Merged snippets in test `One` are not allowed in the presence of other files."
            );
        }
    }

    #[test]
    fn disallow_pyi_snippets_in_presence_of_merged_py_snippets() {
        let source = dedent(
            "
            # One

            ```py
            x = 1
            ```

            ```py
            y = 2
            ```

            ```pyi
            x: int
            ```
            ",
        );
        let err = parse("file.md", &source).expect_err("Should fail to parse");
        assert_eq!(
            err.to_string(),
            "Merged snippets in test `One` are not allowed in the presence of other files."
        );
    }

    #[test]
    fn disallow_merging_python_snippets_across_a_stub() {
        let source = dedent(
            "
            # One

            ```py
            x = 1
            ```

            ```pyi
            x: int
            ```

            ```py
            y = 2
            ```
            ",
        );
        let err = parse("file.md", &source).expect_err("Should fail to parse");
        assert_eq!(
            err.to_string(),
            "Merged snippets in test `One` are not allowed in the presence of other files."
        );
    }

    #[test]
    fn custom_file_path() {
        let source = dedent(
            "
            `foo.py`:

            ```py
            x = 1
            ```
            ",
        );
        let mf = parse("file.md", &source).unwrap();

        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };
        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(file.relative_path(), "foo.py");
        assert_eq!(file.lang, "py");
        assert_eq!(file.code, "x = 1\n");
    }

    #[test]
    fn multi_line_file() {
        let source = dedent(
            "
            ```py
            x = 1
            y = 2
            ```
            ",
        );
        let mf = parse("file.md", &source).unwrap();

        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };
        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(file.code, "x = 1\ny = 2\n");
    }

    #[test]
    fn empty_and_newline_only_files() -> anyhow::Result<()> {
        let source = dedent(
            "
            ```py
            ```

            ```pyi

            ```
            ",
        );

        let suite = parse("file.md", &source)?;
        let files: Vec<_> = suite.files.iter().map(|file| file.code.as_ref()).collect();
        assert_eq!(files, ["", "\n"]);
        Ok(())
    }

    #[test]
    fn no_lang() {
        let source = dedent(
            "
            # No language specifier

            ```
            x = 10
            ```
            ",
        );

        let err = parse("file.md", &source).expect_err("Should fail to parse");
        assert_eq!(
            err.to_string(),
            "Cannot auto-generate file name for code block \
            with empty language specifier in test `No language specifier`"
        );
    }

    #[test]
    fn cannot_generate_name_for_lang() {
        let source = dedent(
            "
            # JSON test?

            ```json
            {}
            ```
            ",
        );
        let err = parse("file.md", &source).expect_err("Should fail to parse");
        assert_eq!(
            err.to_string(),
            "Cannot auto-generate file name for code block with language `json` \
            in test `JSON test?`"
        );
    }

    #[test]
    fn snapshot_after_ignored_example() {
        let source = dedent(
            r#"
            ```py
            x=1
            ```

            ```py {data-mdtest="ignore"}
            y=2
            ```

            ```snapshot
            ```
            "#,
        );
        let error = super::parse_standalone::<TestConfig>("file.md", &source)
            .expect_err("A snapshot cannot skip an ignored example");
        assert_eq!(
            error.to_string(),
            "`snapshot` code block on line 10 must follow a checkable code block in the same section."
        );
    }

    #[test]
    fn ignores_pycon_blocks() {
        let source = dedent(
            "
            # Example

            ```pycon
            >>> 1 + 1
            2
            ```

            ```py
            x = 1
            ```
            ",
        );

        let mf = parse("file.md", &source).unwrap();
        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };
        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(file.code, "x = 1\n");
    }

    #[test]
    fn ignores_python_blocks_with_ignore_metadata() {
        let source = dedent(
            r#"
            # Example

            ```python {.example data-mdtest="ignore" title="Ignored example"}
            x: int = "wrong, but not checked"
            ```

            ```py {title='Using data-mdtest="ignore" here'}
            x = 1
            ```
            "#,
        );

        let mf = parse("file.md", &source).unwrap();
        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };
        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(file.code, "x = 1\n");
    }

    #[test]
    fn mismatching_lang() {
        let source = dedent(
            "
            # Accidental stub

            `a.py`:

            ```pyi
            x = 1
            ```
            ",
        );
        let err = parse("file.md", &source).expect_err("Should fail to parse");
        assert_eq!(
            err.to_string(),
            "File extension of test file path `a.py` in test `Accidental stub` \
            does not match language specified `pyi` of code block on line `6`"
        );
    }

    #[test]
    fn files_with_no_extension_can_have_any_lang() {
        let source = dedent(
            "
            `lorem`:

            ```foo
            x = 1
            ```
            ",
        );

        let mf = parse("file.md", &source).unwrap();

        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };
        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(file.relative_path(), "lorem");
        assert_eq!(file.code, "x = 1\n");
    }

    #[test]
    fn files_with_lang_text_can_have_any_paths() {
        let source = dedent(
            "
            `lorem.yaml`:

            ```text
            x = 1
            ```
            ",
        );

        let mf = parse("file.md", &source).unwrap();

        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };
        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(file.relative_path(), "lorem.yaml");
        assert_eq!(file.code, "x = 1\n");
    }

    #[test]
    fn unterminated_code_block_1() {
        let source = dedent(
            "
            ```
            x = 1
            ",
        );
        let err = parse("file.md", &source).expect_err("Should fail to parse");
        assert_eq!(err.to_string(), "Unterminated code block on line 2.");
    }

    #[test]
    fn unterminated_code_block_2() {
        let source = dedent(
            "
            ## A well-fenced block

            ```py
            y = 2
            ```

            ## A not-so-well-fenced block

            ```py
            x = 1
            ",
        );
        let err = parse("file.md", &source).expect_err("Should fail to parse");
        assert_eq!(err.to_string(), "Unterminated code block on line 10.");
    }

    #[test]
    fn header_start_at_beginning_of_line() {
        let source = dedent(
            "
            # A test

                # not a header

            ```py
            x = 1
            ```
            ",
        );
        let mf = parse("file.md", &source).unwrap();

        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };

        assert_snapshot!(test.name(), @"file.md - A test (1b4e27e6123dc8e7)");
    }

    #[test]
    fn code_blocks_must_not_be_indented() {
        let source = dedent(
            "
            # A test?

                ```py
                x = 1
                ```
            ",
        );
        let err = parse("file.md", &source).expect_err("Should fail to parse");
        assert_eq!(err.to_string(), "Indented code blocks are not supported.");
    }

    #[test]
    fn no_header_inside_test() {
        let source = dedent(
            "
            # One

            ```py
            x = 1
            ```

            ## Two
            ",
        );
        let err = parse("file.md", &source).expect_err("Should fail to parse");
        assert_eq!(
            err.to_string(),
            "Header 'Two' not valid inside a test case; parent 'One' has code files."
        );
    }

    #[test]
    fn line_break_in_header_1() {
        let source = dedent(
            "
            #
            Foo

            ```py
            x = 1
            ```
            ",
        );

        let mf = parse("file.md", &source).unwrap();

        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };
        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(test.section.title, "file.md");
        assert_eq!(
            file.path,
            EmbeddedFilePath::Autogenerated(PySourceType::Python)
        );
        assert_eq!(file.code, "x = 1\n");
    }

    #[test]
    fn line_break_in_header_2() {
        let source = dedent(
            "
            # Foo

            ##
            Lorem

            ```py
            x = 1
            ```
            ",
        );

        let mf = parse("file.md", &source).unwrap();

        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };
        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(test.section.title, "Foo");
        assert_eq!(
            file.path,
            EmbeddedFilePath::Autogenerated(PySourceType::Python)
        );
        assert_eq!(file.code, "x = 1\n");
    }

    #[test]
    fn no_duplicate_name_files_in_test() {
        let source = dedent(
            "
            `foo.py`:

            ```py
            x = 1
            ```

            `foo.py`:

            ```py
            y = 2
            ```
            ",
        );
        let err = parse("file.md", &source).expect_err("Should fail to parse");
        assert_eq!(
            err.to_string(),
            "Test `file.md` has duplicate files named `foo.py`."
        );
    }

    #[test]
    fn no_usage_of_autogenerated_name() {
        let source = dedent(
            "
            # Name clash

            `mdtest_snippet.py`:

            ```py
            x = 1
            ```

            ```py
            y = 2
            ```
            ",
        );
        let err = parse("file.md", &source).expect_err("Should fail to parse");
        assert_eq!(
            err.to_string(),
            "The file name `mdtest_snippet.py` in test `Name clash` must not be used explicitly."
        );
    }

    #[test]
    fn separate_path() {
        let source = dedent(
            "
            `foo.py`:

            ```py
            x = 1
            ```
            ",
        );

        let mf = parse("file.md", &source).unwrap();

        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };
        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(file.relative_path(), "foo.py");
        assert_eq!(file.code, "x = 1\n");
    }

    #[test]
    fn separate_path_whitespace_1() {
        let source = dedent(
            "
            `foo.py` :

            ```py
            x = 1
            ```
            ",
        );

        let mf = parse("file.md", &source).unwrap();

        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };
        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(file.relative_path(), "foo.py");
        assert_eq!(file.code, "x = 1\n");
    }

    #[test]
    fn separate_path_whitespace_2() {
        let source = dedent(
            "
            `foo.py`:
            ```py
            x = 1
            ```
            ",
        );

        let mf = parse("file.md", &source).unwrap();

        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };
        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(file.relative_path(), "foo.py");
        assert_eq!(file.code, "x = 1\n");
    }

    #[test]
    fn path_with_space() {
        let source = dedent(
            "
            `foo bar.py`:

            ```py
            x = 1
            ```
            ",
        );

        let mf = parse("file.md", &source).unwrap();

        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };
        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(file.relative_path(), "foo bar.py");
        assert_eq!(file.code, "x = 1\n");
    }

    #[test]
    fn path_with_line_break() {
        let source = dedent(
            "
            `foo
            .py`:

            ```py
            x = 1
            ```
            ",
        );

        let mf = parse("file.md", &source).unwrap();

        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };
        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(
            file.path,
            EmbeddedFilePath::Autogenerated(PySourceType::Python)
        );
        assert_eq!(file.code, "x = 1\n");
    }

    #[test]
    fn path_with_backtick() {
        let source = dedent(
            "
            `foo`bar.py`:

            ```py
            x = 1
            ```
            ",
        );

        let mf = parse("file.md", &source).unwrap();

        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };
        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(
            file.path,
            EmbeddedFilePath::Autogenerated(PySourceType::Python)
        );
        assert_eq!(file.code, "x = 1\n");
    }

    #[test]
    fn path_colon_on_next_line() {
        let source = dedent(
            "
            `foo.py`
            :

            ```py
            x = 1
            ```
            ",
        );

        let mf = parse("file.md", &source).unwrap();

        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };
        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(
            file.path,
            EmbeddedFilePath::Autogenerated(PySourceType::Python)
        );
        assert_eq!(file.code, "x = 1\n");
    }

    #[test]
    fn random_trailing_backtick_quoted() {
        let source = dedent(
            "
            A long sentence that forces a line break
            `int`:

            ```py
            x = 1
            ```
            ",
        );

        let mf = parse("file.md", &source).unwrap();

        let [test] = &mf.tests().collect::<Vec<_>>()[..] else {
            panic!("expected one test");
        };
        let [file] = test.files().collect::<Vec<_>>()[..] else {
            panic!("expected one file");
        };

        assert_eq!(
            file.path,
            EmbeddedFilePath::Autogenerated(PySourceType::Python)
        );
        assert_eq!(file.code, "x = 1\n");
    }

    #[test]
    fn no_newline_between_prose_and_code() {
        // Regression test for https://github.com/astral-sh/ruff/issues/15923
        let source = dedent(
            "
            Some code:
            No newline between prose and code:
            ```py
            # A syntax error:
            §
            ```
            ",
        );

        parse("file.md", &source).expect_err(
            "Code blocks must start on a new line and be preceded by at least one blank line.",
        );
    }

    #[test]
    fn unbraced_metadata_not_allowed() {
        let source = dedent(
            "
            ```py foo=bar
            x = 1
            ```
            ",
        );
        let err = parse("file.md", &source).expect_err("Should fail to parse");
        assert_eq!(
            err.to_string(),
            "Trailing code-block metadata must use the `{...}` attribute-list syntax."
        );
    }

    #[test]
    fn duplicate_section_directive_not_allowed() {
        let source = dedent(
            "
            # Some header

            <!-- expect-panic -->
            <!--expect-panic-->

            ```py
            x = 1
            ```
            ",
        );
        let err = parse("file.md", &source).expect_err("Should fail to parse");
        assert_eq!(
            err.to_string(),
            "Section config to enable expected panics should appear at most once.",
        );
    }

    #[test]
    fn section_directive_ignores_whitespace() {
        let source = dedent(
            "
            # Some header

            <!--       expect-panic   :   some message   -->

            ```py
            x = 1
            ```
            ",
        );
        let suite = parse("file.md", &source).unwrap();
        let test = suite.tests().next().unwrap();
        assert_eq!(test.should_expect_panic(), Ok(Some("some message")));
    }

    #[test]
    fn section_directive_must_appear_before_config() {
        let source = dedent(
            "
            # Some header

            ```toml
            [environment]
            typeshed = \"/typeshed\"
            ```

            <!-- expect-panic -->

            ```py
            x = 1
            ```
            ",
        );
        let err = parse("file.md", &source).expect_err("Should fail to parse");
        assert_eq!(
            err.to_string(),
            "Section config to enable expected panics must \
             come before everything else \
             (including TOML configuration blocks).",
        );
    }

    #[test]
    fn section_directive_must_appear_before_embedded_files() {
        let source = dedent(
            "
            # Some header

            ```py
            x = 1
            ```

            <!-- expect-panic -->
            ",
        );
        let err = parse("file.md", &source).expect_err("Should fail to parse");
        assert_eq!(
            err.to_string(),
            "Section config to enable expected panics must \
             come before everything else \
             (including embedded files).",
        );
    }

    #[test]
    fn obvious_typos_in_directives_are_detected() {
        let source = dedent(
            "
            # Some header
            <!-- expect-painc -->
            ```py
            x = 1
            ```
            ",
        );
        let err = parse("file.md", &source).expect_err("Should fail to parse");
        assert_eq!(
            err.to_string(),
            "Unknown HTML comment `expect-painc` -- possibly a typo? \
            (Add to `HTML_COMMENT_ALLOWLIST` if this is a false positive)",
        );
    }

    #[test]
    fn allowlisted_html_comments_are_permitted() {
        let source = dedent(
            "
            # Some header
            <!-- markdownlint-disable -->
            <!-- markdownlint-enable -->
            <!-- markdownlint-disable MD010 -->
            <!-- fmt:off -->

            ```py
            x = 1
            ```

            <!-- fmt:on -->
            <!-- markdownlint-enable MD010 -->
            <!-- markdownlint-disable MD013 MD014 -->
            <!-- markdownlint-enable MD013 MD014 -->
            ",
        );
        let parse_result = parse("file.md", &source);
        assert!(parse_result.is_ok(), "{parse_result:?}");
        assert!(parse("file.md", "# Header\n<!-- markdownlint-disabled MD010 -->").is_err());
    }
}
