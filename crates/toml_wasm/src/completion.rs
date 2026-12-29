//! Find the syntactic context for completions. An unfinished key like
//! `rules.inv` may be missing from the recovered table, but the parser
//! events still tell us that `inv` is a key under `rules`.

use std::borrow::Cow;
use std::ops::Range;

use serde::Serialize;
use toml_parser::Source;
use toml_parser::decoder::Encoding;
use toml_parser::parser::EventKind::{
    ArrayClose, ArrayOpen, ArrayTableClose, ArrayTableOpen, Comment, InlineTableClose,
    InlineTableOpen, KeySep, KeyValSep, Newline, Scalar, SimpleKey, StdTableClose, StdTableOpen,
    ValueSep, Whitespace,
};
use toml_parser::parser::{Event, RecursionGuard, parse_document};

use crate::Offsets;

// Match toml::de::DeTable's limit for both nested containers and dotted keys.
const MAX_DEPTH: u32 = 80;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
enum Kind {
    Key,
    Value,
    Table,
    ArrayTable,
}

#[derive(Serialize)]
pub(super) struct CompletionContext<'a> {
    /// Each key and whether the path continues inside one of its array items.
    path: Vec<(Cow<'a, str>, bool)>,
    existing: Vec<Cow<'a, str>>,
    kind: Kind,
    range: Range<usize>,
    prefix: &'a str,
    quote: &'static str,
    suffix: &'static str,
}

pub(super) fn context(text: &str, offset: usize) -> Option<CompletionContext<'_>> {
    let source = Source::new(text);
    let tokens = source.lex().into_vec();
    let mut events = Vec::with_capacity(tokens.len());
    parse_document(
        &tokens,
        &mut RecursionGuard::new(&mut events, MAX_DEPTH),
        &mut (),
    );
    // Recovery inserts empty closing delimiters for unfinished arrays and inline tables.
    events.retain(|e| match e.kind() {
        Whitespace => false,
        ArrayClose | InlineTableClose => !e.span().is_empty(),
        _ => true,
    });

    let offsets = Offsets::new(text);
    // A cursor just after a key or scalar still edits that token.
    let cursor = events
        .iter()
        .position(|e| {
            let end = offsets.get(e.span().end());
            end > offset || (end == offset && matches!(e.kind(), SimpleKey | Scalar))
        })
        .unwrap_or(events.len());
    let (before, after) = events.split_at(cursor);
    let mut target = Path::default();
    for &event in before {
        target.visit(source, event)?;
    }
    if target.keys.len() >= MAX_DEPTH as usize {
        return None;
    }
    let kind = target.kind(before)?;
    let mut range = offset..offset;
    let mut prefix = "";
    let mut quote = "";
    let mut suffix = "";
    if let Some(event) = after.first() {
        let span = event.span();
        if target.in_array()
            && offset <= offsets.get(span.start())
            && let Some(next) = after
                .iter()
                .find(|e| !matches!(e.kind(), Comment | Newline))
            && matches!(next.kind(), Scalar | ArrayOpen | InlineTableOpen)
            && offset < offsets.get(next.span().start())
        {
            // Insert before a separate element, preserving the gap and any comments.
            suffix = ",";
        } else if matches!(event.kind(), SimpleKey | Scalar) {
            // Monaco edits stay on one line. An unfinished string can include the CR in CRLF.
            let token = source.get(event)?.as_str().trim_end_matches('\r');
            range = offsets.range(span.start()..span.start() + token.len());
            if offset > range.end || token.contains(['\r', '\n']) {
                return None;
            }
            // Monaco requires the edit to include the cursor. Only spaces and tabs
            // can precede the token here, so their UTF-16 and byte lengths agree.
            if offset < range.start {
                let gap = range.start - offset;
                prefix = text.get(span.start() - gap..span.start())?;
                range.start = offset;
            }
            quote = match event.encoding() {
                Some(Encoding::LiteralString | Encoding::MlLiteralString) => "'",
                Some(Encoding::BasicString | Encoding::MlBasicString) => "\"",
                None => "",
            };
            suffix = match (kind, after.get(1).map(Event::kind)) {
                (_, Some(KeySep | StdTableClose | ArrayTableClose)) => "",
                (Kind::Table, _) => "]",
                // The parser emits ArrayTableClose only for a complete `]]`.
                (Kind::ArrayTable, _) if text[span.end()..].starts_with(']') => "]",
                (Kind::ArrayTable, _) => "]]",
                _ => "",
            };
        } else if offset > offsets.get(span.start())
            || matches!(event.kind(), ArrayOpen | InlineTableOpen)
        {
            // A scalar edit before an existing container would leave it in place.
            return None;
        }
    }
    let (array_depths, existing) = target.table(source, &events, cursor, kind)?;
    let path = target
        .keys
        .into_iter()
        .enumerate()
        .map(|(i, key)| (key, array_depths.contains(&(i + 1))))
        .collect();
    Some(CompletionContext {
        path,
        existing,
        kind,
        range,
        prefix,
        quote,
        suffix,
    })
}

/// The path of keys at a parser event. Commas and newlines return to the
/// innermost array or inline table, or to the last table header.
#[derive(Default)]
struct Path<'a> {
    keys: Vec<Cow<'a, str>>,
    parents: Vec<(usize, Kind)>,
}

impl<'a> Path<'a> {
    fn visit(&mut self, source: Source<'a>, event: Event) -> Option<()> {
        match event.kind() {
            StdTableOpen | ArrayTableOpen => {
                self.keys.clear();
                self.parents.clear();
            }
            SimpleKey => {
                let mut name = Cow::Borrowed("");
                source.get(event)?.decode_key(&mut name, &mut ());
                self.keys.push(name);
            }
            StdTableClose | ArrayTableClose | InlineTableOpen => {
                self.parents.push((self.keys.len(), Kind::Key));
            }
            ArrayOpen => self.parents.push((self.keys.len(), Kind::Value)),
            ArrayClose | InlineTableClose => {
                self.parents.pop();
            }
            Newline | ValueSep => self.keys.truncate(self.parents.last().map_or(0, |p| p.0)),
            _ => {}
        }
        Some(())
    }

    fn in_array(&self) -> bool {
        matches!(self.parents.last(), Some((_, Kind::Value)))
    }

    fn kind(&self, before: &[Event]) -> Option<Kind> {
        // In a dotted key, look back to the start of the key to distinguish
        // a table header like [lint.isort] from a setting like lint.select.
        let mut previous = before.iter().rev().map(Event::kind);
        let anchor = match previous.next() {
            // A newline alone doesn't separate array elements.
            Some(Newline) if self.in_array() => {
                previous.find(|kind| !matches!(kind, Comment | Newline))
            }
            Some(KeySep) => previous.find(|kind| !matches!(kind, SimpleKey | KeySep)),
            other => other,
        };
        match anchor {
            Some(StdTableOpen) => Some(Kind::Table),
            Some(ArrayTableOpen) => Some(Kind::ArrayTable),
            Some(KeyValSep | ArrayOpen) => Some(Kind::Value),
            Some(Newline | ValueSep) => Some(self.parents.last().map_or(Kind::Key, |p| p.1)),
            Some(InlineTableOpen) | None => Some(Kind::Key),
            _ => None,
        }
    }

    /// Collect keys in the cursor's table. Each `[[overrides]]` has its own
    /// keys but shares a schema with the other entries.
    fn table(
        &self,
        source: Source<'a>,
        events: &[Event],
        cursor: usize,
        kind: Kind,
    ) -> Option<(Vec<usize>, Vec<Cow<'a, str>>)> {
        let is_value = matches!(kind, Kind::Value);
        let mut current = Self::default();
        let mut existing = Vec::new();
        let mut array_depths = Vec::new();
        for (i, &event) in events.iter().enumerate() {
            // Only key completions need to exclude keys after the cursor.
            if is_value && i == cursor {
                break;
            }
            current.visit(source, event)?;
            let path = &current.keys;
            if event.kind() == SimpleKey
                && !is_value
                && i != cursor
                && let Some([key]) = path.strip_prefix(self.keys.as_slice())
            {
                // [lint.isort] leaves [lint] available, but a dotted assignment
                // like lint.select = [] defines its parent table.
                if matches!(kind, Kind::Table)
                    && events.get(i + 1).is_some_and(|e| e.kind() == KeySep)
                    && matches!(
                        current.kind(&events[..i]),
                        Some(Kind::Table | Kind::ArrayTable)
                    )
                {
                    continue;
                }
                existing.push(key.clone());
            }
            if matches!(event.kind(), ArrayTableClose | ArrayOpen | InlineTableOpen)
                && self.keys.starts_with(path)
            {
                // Stop at the next element of an array containing the cursor.
                if i > cursor {
                    break;
                }
                if event.kind() != InlineTableOpen {
                    array_depths.retain(|&depth| depth < path.len());
                    array_depths.push(path.len());
                }
                existing.clear();
            }
        }

        Some((array_depths, existing))
    }
}

#[cfg(test)]
mod tests {
    use super::context;

    #[test]
    fn incomplete_key_in_an_override() -> Result<(), &'static str> {
        let text = "[[overrides]]\n[overrides.rules]\nall = 'warn'\ninvalid-arg";
        let ctx = context(text, text.len()).ok_or("expected a key completion")?;
        assert_eq!(
            ctx.path,
            [("overrides".into(), true), ("rules".into(), false)]
        );
        assert_eq!(ctx.existing, ["all"]);
        assert_eq!(&text[ctx.range], "invalid-arg");
        Ok(())
    }

    #[test]
    fn parent_table_headers() -> Result<(), &'static str> {
        for (declaration, defined) in [
            ("[a.b]", false),
            ("[[a.b]]", false),
            ("[a]", true),
            ("a.b = 1", true),
            ("[a.b]\n[a]", true),
        ] {
            let text = format!("{declaration}\n[a");
            let ctx = context(&text, text.len()).ok_or("expected a table completion")?;
            assert_eq!(ctx.existing.iter().any(|key| key == "a"), defined, "{text}");
        }
        Ok(())
    }

    #[test]
    fn array_boundaries() -> Result<(), &'static str> {
        let text = "select = [\n  'F'\n]";
        assert!(context(text, "select = ".len()).is_none());
        assert!(context(text, text.len() - 1).is_none());
        let start = "select = [".len();
        let ctx = context(text, start).ok_or("expected an array element")?;
        assert_eq!(ctx.path, [("select".into(), true)]);
        assert_eq!(ctx.range, start..start);
        assert_eq!(ctx.suffix, ",");
        Ok(())
    }

    #[test]
    fn deeply_nested_dotted_key() {
        let text = "a.".repeat(1000);
        assert!(context(&text, text.len()).is_none());
    }
}
