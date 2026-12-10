//! Parse TOML for the playground.
//!
//! The editor needs a partial document even while a setting is incomplete.
//! Keep the original ranges and types so the worker can give VS Code a
//! syntax tree that distinguishes an integer like 20 from the float 20.0.

use std::ops::Range;

use serde::Serialize;
use toml::de::{DeTable, DeValue};
use wasm_bindgen::prelude::*;

mod completion;

// Return plain JS values so the worker can inspect the tree without calling back into WASM.
// wasm-bindgen infers `any` for `JsValue`. With `unchecked_return_type`,
// TypeScript checks the worker against the types we declare below.
#[wasm_bindgen(typescript_custom_section)]
const TYPES: &str = r#"
export interface Span {
    start: number;
    end: number;
}

export interface ParsedToml {
    root: TomlNode;
    errors: { message: string; range: Span | undefined }[];
}

export interface TomlNode {
    range: Span;
    value: string | boolean | bigint | number | TomlNode[]
        | { entries: [key: string, range: Span, value: TomlNode][] }
        | { datetime: "date" | "time" | "date-time" }
        | { error: string };
}

export interface CompletionContext {
    path: [key: string, array: boolean][];
    existing: string[];
    kind: "key" | "value" | "table" | "arrayTable";
    range: Span;
    prefix: string;
    quote: "" | "'" | '"';
    suffix: string;
}
"#;

/// Use TOML syntax to find the replacement range, spacing, quote style and
/// missing punctuation. The worker uses the schema to suggest candidates.
///
/// In `rules.all =|  'w'`, the range starts at the cursor (`|`) and ends
/// after `'w'`. The prefix preserves both spaces before the single-quoted value.
#[wasm_bindgen(js_name = completionContext, unchecked_return_type = "CompletionContext | undefined")]
pub fn completion_context(text: &str, offset: usize) -> Result<JsValue, JsError> {
    let context = completion::context(text, offset);
    Ok(serde_wasm_bindgen::to_value(&context)?)
}

/// Parse a possibly incomplete document, preserving each key and value's
/// UTF-16 range for diagnostics and hovers in the original TOML.
#[wasm_bindgen(unchecked_return_type = "ParsedToml")]
pub fn parse(source: &str) -> Result<JsValue, JsError> {
    let (root, errors) = DeTable::parse_recoverable(source);
    let offsets = Offsets::new(source);
    let doc = Document {
        root: Node {
            range: offsets.range(0..source.len()),
            value: Value::table(root.get_ref(), &offsets),
        },
        errors: errors
            .into_iter()
            .map(|error| TomlDiagnostic {
                message: error.message().to_owned(),
                range: error.span().map(|span| offsets.range(span)),
            })
            .collect(),
    };
    Ok(serde_wasm_bindgen::to_value(&doc)?)
}

#[derive(Serialize)]
struct Document<'a> {
    root: Node<'a>,
    errors: Vec<TomlDiagnostic>,
}

#[derive(Serialize)]
struct TomlDiagnostic {
    message: String,
    range: Option<Range<usize>>,
}

#[derive(Serialize)]
struct Node<'a> {
    range: Range<usize>,
    value: Value<'a>,
}

// serde-wasm-bindgen sends i128 as bigint and f64 as number, so the worker
// can distinguish 20 from 20.0 without a separate type tag.
#[derive(Serialize)]
#[serde(untagged)]
enum Value<'a> {
    Table {
        entries: Vec<(&'a str, Range<usize>, Node<'a>)>,
    },
    Array(Vec<Node<'a>>),
    String(&'a str),
    Integer(i128),
    Float(f64),
    Boolean(bool),
    Datetime {
        datetime: &'static str,
    },
    Invalid {
        error: &'static str,
    },
}

impl<'a> Value<'a> {
    fn table(table: &'a DeTable<'_>, offsets: &Offsets) -> Self {
        let entries = table
            .iter()
            .map(|(key, value)| {
                let range = offsets.range(key.span());
                (key.get_ref().as_ref(), range, Self::node(value, offsets))
            })
            .collect();
        Self::Table { entries }
    }

    fn node(input: &'a toml::Spanned<DeValue<'_>>, offsets: &Offsets) -> Node<'a> {
        let invalid = Self::Invalid {
            error: "Number out of range.",
        };
        let value = match input.get_ref() {
            DeValue::Table(table) => Self::table(table, offsets),
            DeValue::Array(a) => Self::Array(a.iter().map(|v| Self::node(v, offsets)).collect()),
            DeValue::String(s) => Self::String(s),
            DeValue::Boolean(b) => Self::Boolean(*b),
            DeValue::Integer(i) => {
                i128::from_str_radix(i.as_str(), i.radix()).map_or(invalid, Self::Integer)
            }
            // Keep explicit infinities distinct from overflowing literals like 1e999.
            DeValue::Float(f) => match f.as_str().parse::<f64>() {
                Ok(n) if !n.is_infinite() || f.as_str().ends_with("inf") => Self::Float(n),
                _ => invalid,
            },
            DeValue::Datetime(dt) => Self::Datetime {
                datetime: match (dt.date, dt.time) {
                    (Some(_), Some(_)) => "date-time",
                    (Some(_), None) => "date",
                    _ => "time",
                },
            },
        };
        Node {
            range: offsets.range(input.span()),
            value,
        }
    }
}

/// UTF-16 offsets at character boundaries, with no allocation for ASCII files.
struct Offsets(Vec<usize>);

impl Offsets {
    fn new(text: &str) -> Self {
        let mut offsets = Vec::new();
        if !text.is_ascii() {
            let mut units = 0;
            for ch in text.chars() {
                offsets.resize(offsets.len() + ch.len_utf8(), units);
                units += ch.len_utf16();
            }
            offsets.push(units);
        }
        Self(offsets)
    }

    fn get(&self, byte: usize) -> usize {
        self.0.get(byte).copied().unwrap_or(byte)
    }

    fn range(&self, bytes: Range<usize>) -> Range<usize> {
        self.get(bytes.start)..self.get(bytes.end)
    }
}
