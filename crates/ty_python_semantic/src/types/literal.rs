use std::cmp::Ordering;
use std::fmt;

use crate::ProgramEnvironment;
use bitflags::bitflags;
use compact_str::{CompactString, ToCompactString};
use itertools::Itertools;
use num_bigint::{BigInt, Sign};
use ruff_python_ast::name::Name;
use rustc_hash::FxHashSet;

use crate::Db;
use crate::types::enums::EnumClassLiteral;
use crate::types::set_theoretic::RecursivelyDefined;
use crate::types::{ClassLiteral, KnownClass, Truthiness, Type, UnionType};
use ty_python_core::definition::Definition;
use ty_python_core::{place_table, use_def_map};

/// A literal value. See [`LiteralValueTypeKind`] for details.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
pub struct LiteralValueType<'db>(LiteralValueTypeInner<'db>);

/// Each variant carries a [`LiteralFlags`] byte alongside its payload.
/// Because the flags byte fits into the padding between the enum discriminant
/// (1 byte) and the 4-byte-aligned payload, the overall size of this enum
/// stays at 12 bytes, the same as the original flagless representation.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
enum LiteralValueTypeInner<'db> {
    Int(SmallInt, LiteralFlags),
    BigInt(BigIntLiteral<'db>, LiteralFlags),
    Bool(bool, LiteralFlags),
    String(StringLiteralType<'db>, LiteralFlags),
    Enum(EnumLiteralType<'db>, LiteralFlags),
    Bytes(BytesLiteralType<'db>, LiteralFlags),
    LiteralString(LiteralFlags),
}

bitflags! {
    /// Bit-packed flags for promotability and recursive-definition status.
    ///
    /// Stored in each [`LiteralValueTypeInner`] variant, fitting into the
    /// discriminant's padding so that the enum size is unchanged.
    #[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
    pub(super) struct LiteralFlags: u8 {
        const PROMOTABLE = 1 << 0;
        const RECURSIVELY_DEFINED = 1 << 1;
    }
}

impl get_size2::GetSize for LiteralFlags {}

impl LiteralFlags {
    fn new(promotable: bool, recursively_defined: RecursivelyDefined) -> Self {
        let mut flags = Self::empty();
        flags.set(Self::PROMOTABLE, promotable);
        flags.set(Self::RECURSIVELY_DEFINED, recursively_defined.is_yes());
        flags
    }

    const fn is_promotable(self) -> bool {
        self.intersects(Self::PROMOTABLE)
    }

    const fn recursively_defined(self) -> RecursivelyDefined {
        if self.intersects(Self::RECURSIVELY_DEFINED) {
            RecursivelyDefined::Yes
        } else {
            RecursivelyDefined::No
        }
    }

    fn with_promotable(mut self, promotable: bool) -> Self {
        self.set(Self::PROMOTABLE, promotable);
        self
    }

    fn with_recursively_defined(mut self, value: RecursivelyDefined) -> Self {
        self.set(Self::RECURSIVELY_DEFINED, value.is_yes());
        self
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) enum LiteralValueTypeKind<'db> {
    /// An integer literal
    Int(IntLiteralType<'db>),
    /// A boolean literal, either `True` or `False`.
    Bool(bool),
    /// A string literal whose value is known
    String(StringLiteralType<'db>),
    /// A singleton type that represents a specific enum member
    Enum(EnumLiteralType<'db>),
    /// A string known to originate only from literal values, but whose value is not known,
    /// unlike `String` above.
    LiteralString,
    /// A bytes literal
    Bytes(BytesLiteralType<'db>),
}

impl LiteralValueTypeKind<'_> {
    pub(super) fn known_class(self) -> Option<KnownClass> {
        match self {
            Self::Int(_) => Some(KnownClass::Int),
            Self::Bool(_) => Some(KnownClass::Bool),
            Self::String(_) | Self::LiteralString => Some(KnownClass::Str),
            Self::Bytes(_) => Some(KnownClass::Bytes),
            Self::Enum(_) => None,
        }
    }
}

impl<'db> LiteralValueType<'db> {
    pub(crate) fn new(
        kind: impl Into<LiteralValueTypeKind<'db>>,
        is_promotable: bool,
    ) -> LiteralValueType<'db> {
        let flags = LiteralFlags::new(is_promotable, RecursivelyDefined::No);
        Self::from_kind(kind.into(), flags)
    }

    pub(super) fn flags(self) -> LiteralFlags {
        match self.0 {
            LiteralValueTypeInner::Int(_, f)
            | LiteralValueTypeInner::BigInt(_, f)
            | LiteralValueTypeInner::Bool(_, f)
            | LiteralValueTypeInner::String(_, f)
            | LiteralValueTypeInner::Enum(_, f)
            | LiteralValueTypeInner::Bytes(_, f)
            | LiteralValueTypeInner::LiteralString(f) => f,
        }
    }

    pub(super) fn with_flags(self, flags: LiteralFlags) -> Self {
        Self::from_kind(self.kind(), flags)
    }

    pub(crate) fn with_recursively_defined(self, value: RecursivelyDefined) -> Self {
        self.with_flags(self.flags().with_recursively_defined(value))
    }

    pub(crate) fn recursively_defined(self) -> RecursivelyDefined {
        self.flags().recursively_defined()
    }

    /// Creates a literal value that may be promoted.
    pub(crate) fn promotable(kind: impl Into<LiteralValueTypeKind<'db>>) -> LiteralValueType<'db> {
        Self::new(kind, true)
    }

    /// Creates a literal value that should not be promoted.
    pub(crate) fn unpromotable(
        kind: impl Into<LiteralValueTypeKind<'db>>,
    ) -> LiteralValueType<'db> {
        Self::new(kind, false)
    }

    fn from_kind(kind: LiteralValueTypeKind<'db>, flags: LiteralFlags) -> Self {
        Self(match kind {
            LiteralValueTypeKind::Int(IntLiteralType::Small(v)) => {
                LiteralValueTypeInner::Int(v, flags)
            }
            LiteralValueTypeKind::Int(IntLiteralType::Big(v)) => {
                LiteralValueTypeInner::BigInt(v, flags)
            }
            LiteralValueTypeKind::Bool(v) => LiteralValueTypeInner::Bool(v, flags),
            LiteralValueTypeKind::String(v) => LiteralValueTypeInner::String(v, flags),
            LiteralValueTypeKind::Enum(v) => LiteralValueTypeInner::Enum(v, flags),
            LiteralValueTypeKind::Bytes(v) => LiteralValueTypeInner::Bytes(v, flags),
            LiteralValueTypeKind::LiteralString => LiteralValueTypeInner::LiteralString(flags),
        })
    }

    /// Returns the unpromotable form of this literal value.
    #[must_use]
    pub(crate) fn to_unpromotable(self) -> Self {
        self.with_flags(self.flags().with_promotable(false))
    }

    /// Returns `true` if this literal value should be eagerly promoted to its instance type.
    pub(crate) fn is_promotable(self) -> bool {
        self.flags().is_promotable()
    }

    pub(crate) const fn kind(self) -> LiteralValueTypeKind<'db> {
        match self.0 {
            LiteralValueTypeInner::Int(v, _) => LiteralValueTypeKind::Int(IntLiteralType::Small(v)),
            LiteralValueTypeInner::BigInt(v, _) => {
                LiteralValueTypeKind::Int(IntLiteralType::Big(v))
            }
            LiteralValueTypeInner::Bool(v, _) => LiteralValueTypeKind::Bool(v),
            LiteralValueTypeInner::String(v, _) => LiteralValueTypeKind::String(v),
            LiteralValueTypeInner::Enum(v, _) => LiteralValueTypeKind::Enum(v),
            LiteralValueTypeInner::Bytes(v, _) => LiteralValueTypeKind::Bytes(v),
            LiteralValueTypeInner::LiteralString(_) => LiteralValueTypeKind::LiteralString,
        }
    }

    /// Returns whether these literal types are known to have no value in common.
    pub(super) fn is_disjoint_from(self, db: &'db dyn Db, other: Self) -> bool {
        match (self.kind(), other.kind()) {
            (LiteralValueTypeKind::String(_), LiteralValueTypeKind::LiteralString)
            | (LiteralValueTypeKind::LiteralString, LiteralValueTypeKind::String(_)) => false,
            (LiteralValueTypeKind::Enum(left), LiteralValueTypeKind::Enum(right))
                if left.enum_class_literal(db) == right.enum_class_literal(db)
                    && !left.enum_class_literal(db).aliases_are_known(db) =>
            {
                false
            }
            (left, right) => left != right,
        }
    }

    pub(crate) fn as_bytes(self) -> Option<BytesLiteralType<'db>> {
        if let LiteralValueTypeKind::Bytes(v) = self.kind() {
            Some(v)
        } else {
            None
        }
    }

    pub(crate) const fn as_enum(self) -> Option<EnumLiteralType<'db>> {
        if let LiteralValueTypeKind::Enum(v) = self.kind() {
            Some(v)
        } else {
            None
        }
    }

    pub(crate) fn as_string(self) -> Option<StringLiteralType<'db>> {
        if let LiteralValueTypeKind::String(v) = self.kind() {
            Some(v)
        } else {
            None
        }
    }

    pub(crate) const fn as_bool(self) -> Option<bool> {
        if let LiteralValueTypeKind::Bool(v) = self.kind() {
            Some(v)
        } else {
            None
        }
    }

    pub(crate) const fn as_int(self) -> Option<IntLiteralType<'db>> {
        if let LiteralValueTypeKind::Int(v) = self.kind() {
            Some(v)
        } else {
            None
        }
    }

    /// Whether this literal represents a single built-in value.
    pub(super) fn is_concrete_builtin(self) -> bool {
        matches!(
            self.kind(),
            LiteralValueTypeKind::Int(_)
                | LiteralValueTypeKind::Bool(_)
                | LiteralValueTypeKind::String(_)
                | LiteralValueTypeKind::Bytes(_)
        )
    }

    pub(crate) const fn is_int(self) -> bool {
        self.as_int().is_some()
    }

    pub(crate) fn is_bool(self) -> bool {
        matches!(self.kind(), LiteralValueTypeKind::Bool(..))
    }

    pub(crate) fn is_literal_string(self) -> bool {
        matches!(self.kind(), LiteralValueTypeKind::LiteralString)
    }

    pub(crate) fn is_string(self) -> bool {
        matches!(self.kind(), LiteralValueTypeKind::String(..))
    }

    pub fn is_enum(self) -> bool {
        matches!(self.kind(), LiteralValueTypeKind::Enum(..))
    }

    pub(crate) fn is_bytes(self) -> bool {
        matches!(self.kind(), LiteralValueTypeKind::Bytes(..))
    }

    pub(crate) fn fallback_instance(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Type<'db> {
        match self.kind() {
            LiteralValueTypeKind::String(_) | LiteralValueTypeKind::LiteralString => {
                KnownClass::Str.to_instance(db, env)
            }
            LiteralValueTypeKind::Bool(_) => KnownClass::Bool.to_instance(db, env),
            LiteralValueTypeKind::Int(_) => KnownClass::Int.to_instance(db, env),
            LiteralValueTypeKind::Bytes(_) => KnownClass::Bytes.to_instance(db, env),
            LiteralValueTypeKind::Enum(literal) => literal.enum_class_instance(db, env),
        }
    }
}

impl From<i64> for LiteralValueTypeKind<'_> {
    fn from(v: i64) -> Self {
        Self::Int(IntLiteralType::from_i64(v))
    }
}

impl<'db> From<IntLiteralType<'db>> for LiteralValueTypeKind<'db> {
    fn from(value: IntLiteralType<'db>) -> Self {
        Self::Int(value)
    }
}

impl From<bool> for LiteralValueTypeKind<'_> {
    fn from(v: bool) -> Self {
        Self::Bool(v)
    }
}

impl<'db> From<StringLiteralType<'db>> for LiteralValueTypeKind<'db> {
    fn from(v: StringLiteralType<'db>) -> Self {
        Self::String(v)
    }
}

impl<'db> From<BytesLiteralType<'db>> for LiteralValueTypeKind<'db> {
    fn from(v: BytesLiteralType<'db>) -> Self {
        Self::Bytes(v)
    }
}

impl<'db> From<EnumLiteralType<'db>> for LiteralValueTypeKind<'db> {
    fn from(v: EnumLiteralType<'db>) -> Self {
        Self::Enum(v)
    }
}

impl<'db> From<LiteralValueType<'db>> for Type<'db> {
    fn from(value: LiteralValueType<'db>) -> Self {
        Type::LiteralValue(value)
    }
}

/// We infer `int` for decimal literals above CPython's default digit limit. We still
/// infer exact values for literals in other bases, but we don't suggest inserting
/// their decimal spelling into Python source if it would exceed this limit.
const MAX_DECIMAL_DIGITS: usize = 4_300;

/// An integer literal. Every value that fits in an `i64` is stored inline. All other
/// values are interned, so equality and hashing never need to look up the value.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, get_size2::GetSize, salsa::SalsaValue)]
pub(crate) enum IntLiteralType<'db> {
    Small(SmallInt),
    Big(BigIntLiteral<'db>),
}

impl<'db> IntLiteralType<'db> {
    pub(super) const fn from_i64(value: i64) -> Self {
        Self::Small(SmallInt::from_i64(value))
    }

    fn from_bigint(db: &'db dyn Db, value: BigInt) -> Self {
        match i64::try_from(&value) {
            Ok(value) => Self::from_i64(value),
            Err(_) => Self::Big(BigIntLiteral::new(db, value)),
        }
    }

    /// Infers the value of an unsigned integer token. Decimal conversion takes quadratic
    /// time, so we return `None` above CPython's default limit of 4,300 digits. Parsing
    /// binary, octal and hexadecimal literals takes linear time and needs no such limit.
    pub(super) fn from_ast(db: &'db dyn Db, int: &ruff_python_ast::Int) -> Option<Self> {
        if let Some(value) = int.as_u64() {
            return Some(match i64::try_from(value) {
                Ok(value) => Self::from_i64(value),
                Err(_) => Self::Big(BigIntLiteral::new(db, BigInt::from(value))),
            });
        }

        let text = int.as_big_literal()?;
        let (digits, radix) = match text.as_bytes() {
            [b'0', b'x' | b'X', ..] => (&text[2..], 16),
            [b'0', b'o' | b'O', ..] => (&text[2..], 8),
            [b'0', b'b' | b'B', ..] => (&text[2..], 2),
            // The parser has already stripped underscores from decimal literals.
            _ if text.len() <= MAX_DECIMAL_DIGITS => (text, 10),
            _ => return None,
        };
        // Python allows an underscore immediately after a base prefix. `parse_bytes`
        // accepts underscores between digits but requires a digit at the start.
        let digits = digits.trim_start_matches('_');
        Some(Self::from_bigint(
            db,
            BigInt::parse_bytes(digits.as_bytes(), radix)?,
        ))
    }

    pub(super) const fn as_i64(self) -> Option<i64> {
        match self {
            Self::Small(value) => Some(value.as_i64()),
            Self::Big(_) => None,
        }
    }

    pub(super) const fn is_zero(self) -> bool {
        matches!(self.as_i64(), Some(0))
    }

    pub(super) fn is_positive(self, db: &'db dyn Db) -> bool {
        !self.is_zero() && !self.is_negative(db)
    }

    pub(super) fn is_negative(self, db: &'db dyn Db) -> bool {
        match self {
            Self::Small(value) => value.as_i64().is_negative(),
            // This stays cheap even for huge integers. Salsa returns a reference to the
            // interned `BigInt` by ID, and reading its sign never touches the digits.
            Self::Big(value) => value.value(db).sign() == Sign::Minus,
        }
    }

    pub(super) fn negated(self, db: &'db dyn Db) -> Self {
        match self {
            Self::Small(value) => match value.as_i64().checked_neg() {
                Some(negated) => Self::from_i64(negated),
                None => Self::from_bigint(db, -BigInt::from(i64::MIN)),
            },
            // Negating a borrowed `BigInt` copies its magnitude, and Salsa hashes the result
            // when interning it. Both steps are linear, but we expect them to be very cheap
            // in practice. Even for a literal with 65,536 hexadecimal digits, the magnitude
            // we copy and hash is only 32 KiB.
            Self::Big(value) => Self::from_bigint(db, -value.value(db)),
        }
    }

    /// Compares the numeric values, including when only one fits in an `i64`.
    pub(super) fn cmp(self, db: &'db dyn Db, other: Self) -> Ordering {
        match (self, other) {
            (Self::Small(a), Self::Small(b)) => a.as_i64().cmp(&b.as_i64()),
            (Self::Big(a), Self::Big(b)) => a.value(db).cmp(b.value(db)),
            (Self::Big(_), Self::Small(_)) => {
                if self.is_negative(db) {
                    Ordering::Less
                } else {
                    Ordering::Greater
                }
            }
            (Self::Small(_), Self::Big(_)) => other.cmp(db, self).reverse(),
        }
    }

    /// Creates a promotable literal type for this integer.
    pub(super) fn into_type(self) -> Type<'db> {
        Type::LiteralValue(LiteralValueType::promotable(self))
    }

    /// Returns the type of Python's decimal string representation of this integer.
    /// We infer an exact string literal for values that fit in an `i64` and `LiteralString`
    /// otherwise to avoid the cost of decimal conversion.
    pub(super) fn repr(self, db: &'db dyn Db) -> Type<'db> {
        match self {
            Self::Small(value) => Type::string_literal(db, value.as_i64().to_compact_string()),
            Self::Big(_) => Type::literal_string(),
        }
    }
}

/// An inline `i64`. Storing the two halves separately keeps the payload four-byte
/// aligned so that `LiteralValueType` stays at 12 bytes.
#[derive(Copy, Clone, PartialEq, Eq, Hash, get_size2::GetSize)]
pub(crate) struct SmallInt {
    high: u32,
    low: u32,
}

impl SmallInt {
    pub(super) const fn as_i64(self) -> i64 {
        ((self.high as i64) << 32) | self.low as i64
    }

    #[expect(clippy::cast_possible_truncation)]
    const fn from_i64(value: i64) -> Self {
        let value = value.cast_unsigned();

        Self {
            high: (value >> 32) as u32,
            low: value as u32,
        }
    }
}

impl fmt::Debug for SmallInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.as_i64(), f)
    }
}

/// An integer outside the range of an `i64`.
#[salsa::interned(debug, heap_size=bigint_heap_size)]
pub(crate) struct BigIntLiteral<'db> {
    #[returns(ref)]
    value: BigInt,
}

#[salsa::tracked]
impl<'db> BigIntLiteral<'db> {
    /// Returns the full decimal spelling, including the sign for negative values.
    /// Cache it so checking for ambiguous abbreviations and displaying the type share
    /// a single conversion, even for very large non-decimal literals.
    #[salsa::tracked(returns(deref), heap_size=ruff_memory_usage::heap_size)]
    pub(super) fn decimal(self, db: &'db dyn Db) -> Box<str> {
        self.value(db).to_str_radix(10).into_boxed_str()
    }

    /// Returns whether this integer fits ty's digit limit for decimal literals in generated code.
    pub(super) fn fits_decimal_limit(self, db: &'db dyn Db) -> bool {
        self.decimal(db).trim_start_matches('-').len() <= MAX_DECIMAL_DIGITS
    }

    /// Abbreviates integers longer than 40 decimal digits for display in diagnostics.
    pub(super) fn abbreviation(self, db: &'db dyn Db) -> Option<AbbreviatedInt<'db>> {
        let decimal = self.decimal(db);
        let digits = decimal.trim_start_matches('-');
        if digits.len() <= 40 {
            return None;
        }

        Some(AbbreviatedInt {
            negative: decimal.starts_with('-'),
            leading: &digits[..8],
            trailing: &digits[digits.len() - 8..],
            digits: digits.len(),
        })
    }
}

impl get_size2::GetSize for BigIntLiteral<'_> {}

// Estimate the storage for the magnitude. BigInt doesn't expose its spare capacity.
fn bigint_heap_size((value,): &(BigInt,)) -> usize {
    value.iter_u32_digits().len() * size_of::<u32>()
}

/// The parts of an integer visible in its abbreviated display. Distinct integers with
/// the same abbreviation need to be displayed in full when they occur together.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(super) struct AbbreviatedInt<'db> {
    negative: bool,
    leading: &'db str,
    trailing: &'db str,
    digits: usize,
}

impl fmt::Display for AbbreviatedInt<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.negative {
            f.write_str("-")?;
        }
        write!(
            f,
            "{}…{} ({} digits)",
            self.leading, self.trailing, self.digits
        )
    }
}

#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub struct StringLiteralType<'db> {
    #[returns(deref)]
    pub(crate) value: CompactString,
}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for StringLiteralType<'_> {}

impl<'db> StringLiteralType<'db> {
    /// The length of the string, as would be returned by Python's `len()`.
    pub(crate) fn python_len(self, db: &'db dyn Db) -> usize {
        self.value(db).chars().count()
    }
}

#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub struct BytesLiteralType<'db> {
    #[returns(deref)]
    pub(crate) value: Box<[u8]>,
}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for BytesLiteralType<'_> {}

impl<'db> BytesLiteralType<'db> {
    pub(crate) fn python_len(self, db: &'db dyn Db) -> usize {
        self.value(db).len()
    }
}

/// A singleton type corresponding to a specific enum member.
///
/// For the enum variant `Answer.YES` of the enum below, this type would store
/// a reference to `Answer` in `enum_class` and the name "YES" in `name`.
/// ```py
/// class Answer(Enum):
///     NO = 0
///     YES = 1
/// ```
#[salsa::interned(debug, heap_size=ruff_memory_usage::heap_size)]
pub struct EnumLiteralType<'db> {
    /// The enum class this literal belongs to.
    #[returns(copy)]
    pub(crate) enum_class_literal: EnumClassLiteral<'db>,
    /// The name of the enum member
    #[returns(ref)]
    pub(crate) name: Name,
}

// The Salsa heap is tracked separately.
impl get_size2::GetSize for EnumLiteralType<'_> {}

impl<'db> EnumLiteralType<'db> {
    pub(crate) fn enum_class(self, db: &'db dyn Db) -> ClassLiteral<'db> {
        self.enum_class_literal(db).class_literal(db)
    }

    pub(crate) fn enum_class_instance(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> Type<'db> {
        self.enum_class(db).to_non_generic_instance(db, env)
    }

    pub(crate) fn definition(self, db: &'db dyn Db) -> Option<Definition<'db>> {
        let ClassLiteral::Static(class) = self.enum_class(db) else {
            return None;
        };

        let scope = class.body_scope(db);
        let symbol_id = place_table(db, scope).symbol_id(self.name(db))?;

        use_def_map(db, scope)
            .end_of_scope_symbol_bindings(symbol_id)
            .find_map(|binding| binding.binding.definition())
    }
}

#[derive(Clone, Copy)]
pub(super) enum LiteralComparisonKind {
    Equality,
    Identity,
}

impl LiteralComparisonKind {
    fn bool_key<'db>(self, value: bool) -> Type<'db> {
        match self {
            Self::Equality => Type::int_literal(i64::from(value)),
            Self::Identity => Type::bool_literal(value),
        }
    }

    fn keys<'db>(self, db: &'db dyn Db, ty: Type<'db>) -> impl Iterator<Item = Type<'db>> {
        let (first, second) = match ty.as_literal_value_kind() {
            Some(LiteralValueTypeKind::Bool(value)) => (self.bool_key(value), None),
            Some(kind) => (Type::LiteralValue(LiteralValueType::promotable(kind)), None),
            None if ty.is_bool(db) => (self.bool_key(false), Some(self.bool_key(true))),
            None => (ty, None), // NoneType
        };
        std::iter::once(first).chain(second)
    }

    fn key_set<'db>(self, db: &'db dyn Db, literals: &[Type<'db>]) -> FxHashSet<Type<'db>> {
        literals.iter().flat_map(|&ty| self.keys(db, ty)).collect()
    }
}

const MAX_LITERAL_COMPARISON_PAIRS: usize = 4096;

fn comparison_class<'db>(db: &'db dyn Db, ty: Type<'db>) -> Option<KnownClass> {
    match ty.as_literal_value_kind() {
        Some(LiteralValueTypeKind::LiteralString) => None,
        Some(literal) => literal.known_class(),
        // Both boolean literals together simplify to `bool`.
        None if ty.is_bool(db) => Some(KnownClass::Bool),
        None if ty.is_none(db) => Some(KnownClass::NoneType),
        _ => None,
    }
}

/// Index the needle once so that each builtin container element needs just a lookup.
pub(super) struct LiteralMembership<'db> {
    keys: FxHashSet<Type<'db>>,
}

impl<'db> LiteralMembership<'db> {
    pub(super) fn new(db: &'db dyn Db, needle: Type<'db>, num_elements: usize) -> Option<Self> {
        if num_elements < 2 || !matches!(needle, Type::Union(_) | Type::TypeAlias(_)) {
            return None;
        }
        // Expanding aliases inside the union can change which comparisons the
        // element-wise evaluator proves disjoint.
        let union = needle.resolve_type_alias(db).as_union()?;
        let literals = union.elements(db);
        if literals.len().saturating_mul(num_elements) <= MAX_LITERAL_COMPARISON_PAIRS
            || union.has_aliases(db)
            || !literals
                .iter()
                .all(|&ty| comparison_class(db, ty).is_some())
        {
            return None;
        }

        // With multiple distinct equality keys, no single builtin element can prove
        // membership. A union like `Literal[0, False]` has only one key.
        let keys = LiteralComparisonKind::Equality.key_set(db, literals);
        (keys.len() > 1).then_some(Self { keys })
    }

    pub(super) fn element_truthiness(
        &self,
        db: &'db dyn Db,
        element: Type<'db>,
    ) -> Option<Truthiness> {
        comparison_class(db, element)?;
        let mut keys = LiteralComparisonKind::Equality.keys(db, element);
        Some(if keys.any(|key| self.keys.contains(&key)) {
            Truthiness::Ambiguous
        } else {
            Truthiness::AlwaysFalse
        })
    }
}

/// Two unions of builtin literal values whose Cartesian product is expensive to compare.
#[derive(Clone, Copy)]
pub(super) struct WideLiteralComparison<'db> {
    left: &'db [Type<'db>],
    right: &'db [Type<'db>],
}

impl<'db> WideLiteralComparison<'db> {
    pub(super) fn new(
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        left: Type<'db>,
        right: Type<'db>,
    ) -> Option<Self> {
        // Only unions and their aliases need expansion. In particular, a single literal
        // against a wide union still gets a precise, linear comparison.
        if !matches!(left, Type::Union(_) | Type::TypeAlias(_))
            || !matches!(right, Type::Union(_) | Type::TypeAlias(_))
        {
            return None;
        }
        let elements = |ty: Type<'db>| {
            ty.expand_top_level_aliases(db, env)
                .as_union()
                .map(|union| union.elements(db))
        };
        let left = elements(left)?;
        let right = elements(right)?;
        (left.len().saturating_mul(right.len()) > MAX_LITERAL_COMPARISON_PAIRS
            && left
                .iter()
                .chain(right)
                .all(|&ty| comparison_class(db, ty).is_some()))
        .then_some(Self { left, right })
    }

    /// Determine whether the operands can compare equal without visiting every pair.
    ///
    /// A lexicographic tuple comparison reaches later elements only if the preceding ones
    /// can compare equal. Preserving disjointness here avoids checking an unreachable
    /// comparison between later elements.
    pub(super) fn truthiness(self, db: &'db dyn Db, kind: LiteralComparisonKind) -> Truthiness {
        if self.matching_literals(db, kind).next().is_some() {
            // Even when some values match, the wide union also contains other values.
            Truthiness::Ambiguous
        } else {
            Truthiness::AlwaysFalse
        }
    }

    fn matching_literals(
        self,
        db: &'db dyn Db,
        kind: LiteralComparisonKind,
    ) -> impl Iterator<Item = Type<'db>> {
        // Equality filters the left operand. An identity check constrains it by the right
        // operand's type, including its union order and the promotability of its literals.
        let (candidates, other) = match kind {
            LiteralComparisonKind::Equality => (self.left, self.right),
            LiteralComparisonKind::Identity => (self.right, self.left),
        };
        let other_keys = kind.key_set(db, other);
        candidates.iter().copied().filter_map(move |ty| {
            // For identity, intersecting the left operand with the right-hand `bool` already
            // preserves the literal flags of any matching left-hand boolean.
            if matches!(kind, LiteralComparisonKind::Equality) && ty.is_bool(db) {
                let [matches_false, matches_true] =
                    [false, true].map(|value| other_keys.contains(&kind.bool_key(value)));
                return match (matches_false, matches_true) {
                    (true, true) => Some(ty),
                    (false, false) => None,
                    _ => Some(Type::bool_literal(matches_true)),
                };
            }
            kind.keys(db, ty)
                .any(|key| other_keys.contains(&key))
                .then_some(ty)
        })
    }

    /// Check operator support once per pair of builtin classes. Their methods accept the same
    /// operand types for every literal value, even when the result depends on those values.
    pub(super) fn widened_operands(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
    ) -> (Type<'db>, Type<'db>) {
        (
            Self::widen(db, env, self.left),
            Self::widen(db, env, self.right),
        )
    }

    fn widen(db: &'db dyn Db, env: &ProgramEnvironment<'db>, elements: &[Type<'db>]) -> Type<'db> {
        UnionType::from_elements(
            db,
            env,
            elements
                .iter()
                .filter_map(|&ty| comparison_class(db, ty))
                .unique()
                .map(|class| class.to_instance(db, env)),
        )
    }

    /// Disjoint operands produce `Some(Type::Never)`. Applying a nonempty constraint
    /// intersects it with the original operand. When the shared literals would form a
    /// large product, narrow to their builtin classes.
    pub(super) fn positive_constraint(
        self,
        db: &'db dyn Db,
        env: &ProgramEnvironment<'db>,
        kind: LiteralComparisonKind,
    ) -> Option<Type<'db>> {
        let shared: Vec<_> = self.matching_literals(db, kind).collect();
        if shared.as_slice() == self.left {
            return None;
        }
        Some(
            if shared.len() <= 1
                || shared.len().saturating_mul(self.left.len()) <= MAX_LITERAL_COMPARISON_PAIRS
            {
                UnionType::from_elements(db, env, shared)
            } else {
                Self::widen(db, env, &shared)
            },
        )
    }
}
