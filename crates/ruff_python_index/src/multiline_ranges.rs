use std::cmp::Ordering;

use ruff_python_ast::token::{Token, TokenKind};
use ruff_text_size::{Ranged, TextRange};

/// Stores the ranges of all triple-quoted string literals (`TokenKind::String`)
/// and triple-quoted f-string middle tokens (`TokenKind::FStringMiddle`) in a file,
/// each sorted by [`TextRange::start`].
pub struct MultilineRanges {
    string_ranges: Vec<TextRange>,
    fstring_middle_ranges: Vec<TextRange>,
}

impl MultilineRanges {
    /// Returns the ranges of all triple-quoted [`TokenKind::String`] tokens sorted by
    /// [`TextRange::start`].
    ///
    /// Single-line triple-quoted string literals are included; interpolated string tokens
    /// (`FStringMiddle`) are excluded.
    #[inline]
    pub fn triple_quoted_string_ranges(&self) -> &[TextRange] {
        &self.string_ranges
    }

    /// Returns `true` if the given range is inside a multiline string.
    pub fn contains_range(&self, target: TextRange) -> bool {
        contains_range(&self.string_ranges, target)
            || contains_range(&self.fstring_middle_ranges, target)
    }

    /// Returns `true` if the given range intersects with any multiline string.
    pub fn intersects(&self, target: TextRange) -> bool {
        intersects(&self.string_ranges, target) || intersects(&self.fstring_middle_ranges, target)
    }
}

fn contains_range(ranges: &[TextRange], target: TextRange) -> bool {
    ranges
        .binary_search_by(|range| {
            if range.contains_range(target) {
                Ordering::Equal
            } else if range.end() < target.start() {
                Ordering::Less
            } else {
                Ordering::Greater
            }
        })
        .is_ok()
}

fn intersects(ranges: &[TextRange], target: TextRange) -> bool {
    ranges
        .binary_search_by(|range| {
            if target.intersect(*range).is_some() {
                Ordering::Equal
            } else if range.end() < target.start() {
                Ordering::Less
            } else {
                Ordering::Greater
            }
        })
        .is_ok()
}

#[derive(Default)]
pub(crate) struct MultilineRangesBuilder {
    string_ranges: Vec<TextRange>,
    fstring_middle_ranges: Vec<TextRange>,
}

impl MultilineRangesBuilder {
    pub(crate) fn visit_token(&mut self, token: &Token) {
        if !token.is_triple_quoted_string() {
            return;
        }
        match token.kind() {
            TokenKind::String => self.string_ranges.push(token.range()),
            TokenKind::FStringMiddle => self.fstring_middle_ranges.push(token.range()),
            _ => {}
        }
    }

    pub(crate) fn finish(self) -> MultilineRanges {
        MultilineRanges {
            string_ranges: self.string_ranges,
            fstring_middle_ranges: self.fstring_middle_ranges,
        }
    }
}
