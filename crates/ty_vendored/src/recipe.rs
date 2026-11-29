//! Build-local format for known, valid stubs. Never read recipes from user input.
use ruff_python_ast::{
    Alias, Arguments, AtomicNodeIndex, BoolOp, BytesLiteral, BytesLiteralFlags, BytesLiteralValue,
    CmpOp, Decorator, ElifElseClause, Expr, ExprAttribute, ExprBinOp, ExprBoolOp,
    ExprBooleanLiteral, ExprBytesLiteral, ExprCall, ExprCompare, ExprContext, ExprEllipsisLiteral,
    ExprList, ExprName, ExprNoneLiteral, ExprNumberLiteral, ExprStringLiteral, ExprSubscript,
    ExprTuple, ExprUnaryOp, Identifier, Keyword, ModModule, Number, Operator, Parameter,
    ParameterWithDefault, Parameters, Stmt, StmtAnnAssign, StmtAssign, StmtAugAssign, StmtClassDef,
    StmtExpr, StmtFunctionDef, StmtIf, StmtImport, StmtImportFrom, StringFlags, StringLiteral,
    StringLiteralFlags, StringLiteralValue, TypeParams, UnaryOp,
    name::Name,
    str::{Quote, TripleQuotes},
    str_prefix::{ByteStringPrefix, StringLiteralPrefix},
    token::{Token, TokenFlags, TokenKind, Tokens},
};
use ruff_python_parser::Parsed;
use ruff_text_size::{Ranged, TextRange, TextSize};
use thin_vec::ThinVec;

pub(super) const STUBS: [&str; 3] = [
    "stdlib/builtins.pyi",
    "stdlib/typing.pyi",
    "stdlib/os/__init__.pyi",
];

#[derive(Default)]
struct Output {
    bytes: Vec<u8>,
    position: u32,
}
struct Input<'a> {
    bytes: &'a [u8],
    position: u32,
}
impl<'a> Input<'a> {
    #[inline]
    fn take(&mut self, len: usize) -> &'a [u8] {
        let (result, rest) = self.bytes.split_at(len);
        self.bytes = rest;
        result
    }
}

/// Records syntax for the bundled stubs before node indexing. The build verifies
/// that decoding preserves tokens, ranges, and syntax for every eligible version.
pub(super) fn encode(parsed: &Parsed<ModModule>) -> Vec<u8> {
    let mut out = Output::default();
    parsed.syntax().write(&mut out);
    u32::try_from(parsed.tokens().len())
        .unwrap()
        .write(&mut out);
    for tok in parsed.tokens() {
        tok.kind().write(&mut out);
        tok.range().write(&mut out);
        u32::from(tok.flags().bits()).write(&mut out);
    }
    out.bytes
}

/// Reconstructs a fresh, unindexed module. Only pass bytes from this build's
/// encoder. The format is private and assumes error-free input.
pub(super) fn decode(bytes: &[u8]) -> Parsed<ModModule> {
    let mut input = Input { bytes, position: 0 };
    let syntax = ModModule::read(&mut input);
    let n = u32::read(&mut input);
    let mut tokens = Vec::with_capacity(n as usize);
    for _ in 0..n {
        let kind = TokenKind::read(&mut input);
        let range = TextRange::read(&mut input);
        #[expect(clippy::cast_possible_truncation, reason = "The writer widened a u16")]
        let flags = TokenFlags::from_bits_retain(u32::read(&mut input) as u16);
        tokens.push(Token::new(kind, range, flags));
    }
    assert!(input.bytes.is_empty(), "Trailing data in bundled stub");
    Parsed::from_valid_syntax(syntax, Tokens::new(tokens))
}

/// The writer and reader visit fields in the same order because range starts
/// are relative to the preceding start. Node indices are assigned after decoding.
trait Codec: Sized {
    fn write(&self, out: &mut Output);
    fn read(input: &mut Input<'_>) -> Self;
}

impl Codec for u8 {
    #[inline]
    fn write(&self, out: &mut Output) {
        out.bytes.push(*self);
    }
    #[inline]
    fn read(input: &mut Input<'_>) -> Self {
        input.take(1)[0]
    }
}

impl Codec for u32 {
    fn write(&self, out: &mut Output) {
        let mut n = *self;
        while n >= 128 {
            ((n.to_le_bytes()[0]) | 128).write(out);
            n >>= 7;
        }
        (n.to_le_bytes()[0]).write(out);
    }
    #[inline]
    fn read(input: &mut Input<'_>) -> Self {
        let mut value = 0;
        let mut shift = 0;
        loop {
            let byte = u8::read(input);
            value |= u32::from(byte & 127) << shift;
            if byte < 128 {
                return value;
            }
            shift += 7;
        }
    }
}
impl Codec for bool {
    fn write(&self, out: &mut Output) {
        u8::from(*self).write(out);
    }
    fn read(input: &mut Input<'_>) -> Self {
        u8::read(input) != 0
    }
}
// Starts can move backwards, e.g. when switching from AST nodes to tokens.
// Zigzag encoding keeps both positive and negative deltas small.
impl Codec for TextSize {
    fn write(&self, out: &mut Output) {
        let offset = u32::from(*self);
        let delta = offset.wrapping_sub(out.position).cast_signed();
        ((delta << 1) ^ (delta >> 31)).cast_unsigned().write(out);
        out.position = offset;
    }
    #[inline]
    fn read(input: &mut Input<'_>) -> Self {
        let n = u32::read(input);
        let delta = (n >> 1) ^ (0u32.wrapping_sub(n & 1));
        input.position = input.position.wrapping_add(delta);
        input.position.into()
    }
}
impl Codec for TextRange {
    fn write(&self, out: &mut Output) {
        self.start().write(out);
        u32::from(self.len()).write(out);
    }
    #[inline]
    fn read(input: &mut Input<'_>) -> Self {
        Self::at(TextSize::read(input), u32::read(input).into())
    }
}
impl Codec for AtomicNodeIndex {
    fn write(&self, _: &mut Output) {}
    fn read(_: &mut Input<'_>) -> Self {
        Self::default()
    }
}
impl<T: Codec> Codec for Option<T> {
    fn write(&self, out: &mut Output) {
        self.is_some().write(out);
        if let Some(value) = self {
            value.write(out);
        }
    }
    fn read(input: &mut Input<'_>) -> Self {
        bool::read(input).then(|| T::read(input))
    }
}
impl<T: Codec> Codec for Box<T> {
    fn write(&self, out: &mut Output) {
        (**self).write(out);
    }
    fn read(input: &mut Input<'_>) -> Self {
        Box::new(T::read(input))
    }
}
macro_rules! list {
    ($ty:ty) => {
        impl<T: Codec> Codec for $ty {
            fn write(&self, out: &mut Output) {
                u32::try_from(self.len()).unwrap().write(out);
                for item in self.iter() {
                    item.write(out);
                }
            }
            fn read(input: &mut Input<'_>) -> Self {
                let n = u32::read(input);
                (0..n).map(|_| T::read(input)).collect()
            }
        }
    };
}
list!(Vec<T>);
list!(ThinVec<T>);
list!(Box<[T]>);
macro_rules! string {
    ($ty:ty) => {
        impl Codec for $ty {
            fn write(&self, out: &mut Output) {
                u32::try_from(self.len()).unwrap().write(out);
                out.bytes.extend_from_slice(self.as_bytes());
            }
            fn read(input: &mut Input<'_>) -> Self {
                let n = u32::read(input) as usize;
                std::str::from_utf8(input.take(n)).unwrap().into()
            }
        }
    };
}
string!(Box<str>);
string!(Name);
impl Codec for Number {
    fn write(&self, out: &mut Output) {
        match self {
            Self::Int(n) => {
                0u8.write(out);
                out.bytes.extend(n.as_u64().unwrap().to_le_bytes());
            }
            Self::Float(n) => {
                1u8.write(out);
                out.bytes.extend(n.to_le_bytes());
            }
            Self::Complex { .. } => panic!("Unexpected complex literal"),
        }
    }
    fn read(input: &mut Input<'_>) -> Self {
        let float = bool::read(input);
        let bytes = input.take(8).try_into().unwrap();
        if float {
            Self::Float(f64::from_le_bytes(bytes))
        } else {
            Self::Int(u64::from_le_bytes(bytes).into())
        }
    }
}
macro_rules! literal {
    ($value:ty,$flags:ty,$choices:expr) => {
        impl Codec for $value {
            fn write(&self, out: &mut Output) {
                u32::try_from(self.as_slice().len()).unwrap().write(out);
                for item in self.as_slice() {
                    item.write(out);
                }
            }
            fn read(input: &mut Input<'_>) -> Self {
                match u32::read(input) {
                    1 => Self::single(Codec::read(input)),
                    count => Self::concatenated((0..count).map(|_| Codec::read(input)).collect()),
                }
            }
        }
        impl Codec for $flags {
            fn write(&self, out: &mut Output) {
                let prefix =
                    u8::try_from($choices.iter().position(|p| *p == self.prefix()).unwrap())
                        .unwrap();
                prefix.write(out);
                (self.quote_style() == Quote::Single).write(out);
                self.triple_quotes().is_yes().write(out);
            }
            fn read(input: &mut Input<'_>) -> Self {
                Self::empty()
                    .with_prefix($choices[usize::from(u8::read(input))])
                    .with_quote_style(if bool::read(input) {
                        Quote::Single
                    } else {
                        Quote::Double
                    })
                    .with_triple_quotes(if bool::read(input) {
                        TripleQuotes::Yes
                    } else {
                        TripleQuotes::No
                    })
            }
        }
    };
}
literal!(
    StringLiteralValue,
    StringLiteralFlags,
    [
        StringLiteralPrefix::Empty,
        StringLiteralPrefix::Raw { uppercase: false }
    ]
);
literal!(
    BytesLiteralValue,
    BytesLiteralFlags,
    [ByteStringPrefix::Regular]
);
impl Codec for TypeParams {
    fn write(&self, _: &mut Output) {
        panic!("Unexpected type parameters")
    }
    fn read(_: &mut Input<'_>) -> Self {
        unreachable!()
    }
}

macro_rules! record {
    ($ty:ident: $($field:ident),* $(,)?) => {
        impl Codec for $ty {
            fn write(&self, out: &mut Output) {
                $(self.$field.write(out);)*
            }
            fn read(input: &mut Input<'_>) -> Self {
                Self { $($field: Codec::read(input)),* }
            }
        }
    }
}
macro_rules! choice {
    ($ty:ident: $($variant:ident),* $(,)?) => {
        impl Codec for $ty {
            fn write(&self, out: &mut Output) {
                enum Tag { $($variant),* }
                match self {
                    $(Self::$variant(node) => {
                        (Tag::$variant as u8).write(out);
                        node.write(out);
                    }),*,
                    _ => panic!("Unsupported syntax: {self:?}")
                }
            }
            fn read(input: &mut Input<'_>) -> Self {
                enum Tag { $($variant),* }
                match u8::read(input) {
                    $(code if code == Tag::$variant as u8 => Self::$variant(Codec::read(input))),*,
                    _ => unreachable!()
                }
            }
        }
    }
}
macro_rules! unit {
    ($ty:ident: $($variant:ident),* $(,)?) => {
        impl Codec for $ty {
            fn write(&self, out: &mut Output) {
                enum Tag { $($variant),* }
                let tag = match self { $(Self::$variant => Tag::$variant),* };
                (tag as u8).write(out);
            }
            #[inline]
            fn read(input: &mut Input<'_>) -> Self {
                [$(Self::$variant),*][usize::from(u8::read(input))]
            }
        }
    }
}

choice!(Stmt: FunctionDef, ClassDef, Assign, AugAssign, AnnAssign, If, Import, ImportFrom, Expr);
choice!(Expr: BoolOp, BinOp, UnaryOp, Compare, Call, StringLiteral, BytesLiteral, NumberLiteral,
    BooleanLiteral, NoneLiteral, EllipsisLiteral, Attribute, Subscript, Name, List, Tuple);
record!(ModModule: node_index, range, body);
record!(ElifElseClause: range, node_index, test, body);
record!(Parameter: range, node_index, name, annotation);
record!(Keyword: range, node_index, arg, value);
record!(Alias: range, node_index, name, asname);
record!(Decorator: range, node_index, expression);
record!(Parameters: range, node_index, posonlyargs, args, vararg, kwonlyargs, kwarg);
record!(ParameterWithDefault: range, node_index, parameter, default);
record!(Arguments: range, node_index, args, keywords);
record!(Identifier: id, range, node_index);
record!(StringLiteral: range, node_index, value, flags);
record!(BytesLiteral: range, node_index, value, flags);
record!(StmtFunctionDef: node_index, range, is_async, decorator_list, name, type_params, parameters,
    returns, body);
record!(StmtClassDef: node_index, range, decorator_list, name, type_params, arguments, body);
record!(StmtAssign: node_index, range, targets, value);
record!(StmtAugAssign: node_index, range, target, op, value);
record!(StmtAnnAssign: node_index, range, target, annotation, value, simple);
record!(StmtIf: node_index, range, test, body, elif_else_clauses);
record!(StmtImport: node_index, range, names, is_lazy);
record!(StmtImportFrom: node_index, range, module, names, level, is_lazy);
record!(StmtExpr: node_index, range, value);
record!(ExprBoolOp: node_index, range, op, values);
record!(ExprBinOp: node_index, range, left, op, right);
record!(ExprUnaryOp: node_index, range, op, operand);
record!(ExprCompare: node_index, range, ops, operands);
record!(ExprCall: node_index, range_start, func, arguments);
record!(ExprStringLiteral: node_index, range, value);
record!(ExprBytesLiteral: node_index, range, value);
record!(ExprNumberLiteral: node_index, range, value);
record!(ExprBooleanLiteral: node_index, range, value);
record!(ExprNoneLiteral: node_index, range);
record!(ExprEllipsisLiteral: node_index, range);
record!(ExprAttribute: node_index, range, value, attr, ctx);
record!(ExprSubscript: node_index, range, value, slice, ctx);
record!(ExprName: node_index, range, id, ctx);
record!(ExprList: node_index, range, elts, ctx);
record!(ExprTuple: node_index, range, elts, ctx, parenthesized);
unit!(TokenKind: Identifier, Int, Float, Complex, String, FStringStart, FStringMiddle, FStringEnd,
    TStringStart, TStringMiddle, TStringEnd, IpyEscapeCommand, Comment, Newline, NonLogicalNewline,
    Indent, Dedent, EndOfFile, Question, Exclamation, Lpar, Rpar, Lsqb, Rsqb, Colon, Comma, Semi,
    Plus, Minus, Star, Slash, Vbar, Amper, Less, Greater, Equal, Dot, Percent, Lbrace, Rbrace,
    EqEqual, NotEqual, LessEqual, GreaterEqual, Tilde, CircumFlex, LeftShift, RightShift,
    DoubleStar, DoubleStarEqual, PlusEqual, MinusEqual, StarEqual, SlashEqual, PercentEqual,
    AmperEqual, VbarEqual, CircumflexEqual, LeftShiftEqual, RightShiftEqual, DoubleSlash,
    DoubleSlashEqual, ColonEqual, At, AtEqual, Rarrow, Ellipsis, And, As, Assert, Async, Await,
    Break, Class, Continue, Def, Del, Elif, Else, Except, False, Finally, For, From, Global, If,
    Import, In, Is, Lambda, None, Nonlocal, Not, Or, Pass, Raise, Return, True, Try, While, With,
    Yield, Case, Lazy, Match, Type, Unknown);
unit!(CmpOp: Eq, NotEq, Lt, LtE, Gt, GtE, Is, IsNot, In, NotIn);
unit!(UnaryOp: Invert, Not, UAdd, USub);
unit!(Operator: Add, Sub, Mult, MatMult, Div, Mod, Pow, LShift, RShift, BitOr, BitXor, BitAnd,
    FloorDiv);
unit!(ExprContext: Load, Store, Del, Invalid);
unit!(BoolOp: And, Or);
