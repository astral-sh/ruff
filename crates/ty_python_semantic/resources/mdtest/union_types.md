# Union types

This test suite covers certain basic properties and simplification strategies for union types.

## Basic unions

```py
from typing import Literal

def _(u1: int | str, u2: Literal[0] | Literal[1], u3: type[int] | type[str]) -> None:
    reveal_type(u1)  # revealed: int | str
    reveal_type(u2)  # revealed: Literal[0, 1]
    reveal_type(u3)  # revealed: type[int | str]
```

## Duplicate elements are collapsed

```py
def _(u1: int | int | str, u2: int | str | int) -> None:
    reveal_type(u1)  # revealed: int | str
    reveal_type(u2)  # revealed: int | str
```

## `Never` is removed

`Never` is an empty set, a type with no inhabitants. Its presence in a union is always redundant,
and so we eagerly simplify it away. `NoReturn` is equivalent to `Never`.

```py
from typing_extensions import Never, NoReturn

def never(u1: int | Never, u2: int | Never | str) -> None:
    reveal_type(u1)  # revealed: int
    reveal_type(u2)  # revealed:  int | str

def noreturn(u1: int | NoReturn, u2: int | NoReturn | str) -> None:
    reveal_type(u1)  # revealed: int
    reveal_type(u2)  # revealed:  int | str
```

## `object` subsumes everything

Unions with `object` can be simplified to `object`:

```py
from typing_extensions import Never, Any

def _(
    u1: int | object,
    u2: object | int,
    u3: Any | object,
    u4: object | Any,
    u5: object | Never,
    u6: Never | object,
    u7: int | str | object | bytes | Any,
) -> None:
    reveal_type(u1)  # revealed: object
    reveal_type(u2)  # revealed: object
    reveal_type(u3)  # revealed: object
    reveal_type(u4)  # revealed: object
    reveal_type(u5)  # revealed: object
    reveal_type(u6)  # revealed: object
    reveal_type(u7)  # revealed: object
```

## Flattening of nested unions

```py
from typing import Literal

def _(
    u1: (int | str) | bytes,
    u2: int | (str | bytes),
    u3: int | (str | (bytes | bytearray)),
) -> None:
    reveal_type(u1)  # revealed: int | str | bytes
    reveal_type(u2)  # revealed: int | str | bytes
    reveal_type(u3)  # revealed: int | str | bytes | bytearray
```

## Simplification using subtyping

The type `S | T` can be simplified to `T` if `S` is a subtype of `T`:

```py
from typing_extensions import Literal, LiteralString

def _(
    u1: str | LiteralString, u2: LiteralString | str, u3: Literal["a"] | str | LiteralString, u4: str | bytes | LiteralString
) -> None:
    reveal_type(u1)  # revealed: str
    reveal_type(u2)  # revealed: str
    reveal_type(u3)  # revealed: str
    reveal_type(u4)  # revealed: str | bytes
```

## Redundancy without subtyping

We can simplify away a union member even if it isn't a subtype of the result. This can happen when
comparing two fully static types requires us to compare gradual types in attribute annotations or
method signatures.

```py
from typing import Any, Callable, Protocol
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_pure_redundant_with, is_subtype_of

class Reader(Protocol):
    def read(self) -> Any: ...

class File:
    def read(self) -> Any: ...

class Parser:
    def __init__(self, source: Reader) -> None: ...

Parse = Callable[[File], Parser]
```

Both `TypeOf[Parser]` (the type of the class object `Parser`) and `Parse` are fully static. We only
encounter `Any` when we compare them structurally.

To see whether we can drop `TypeOf[Parser]` from the union, we check whether calling `Parser` with a
`File` would satisfy `Parse`. This requires comparing `File.read` with `Reader.read`. Both return
`Any`.

Since `Any` is redundant with itself, we simplify the union to `Parse`. But `Any` is not a *subtype*
of itself, so `TypeOf[Parser]` is not a subtype of the simplified union.

```py
def _(parse: TypeOf[Parser] | Parse) -> None:
    reveal_type(parse)  # revealed: (File, /) -> Parser

static_assert(is_pure_redundant_with(TypeOf[Parser], Parse))
static_assert(not is_subtype_of(TypeOf[Parser], TypeOf[Parser] | Parse))
```

Even two fully static nominal types can require the same structural comparison. Here,
`ReaderConsumer` inherits from `Consumer[Reader]`. To simplify `ReaderConsumer | Consumer[File]`, we
check whether `File` satisfies `Reader` because `Consumer` is contravariant.

```py
from typing import Generic, TypeVar

T_contra = TypeVar("T_contra", contravariant=True)

class Consumer(Generic[T_contra]):
    def consume(self, value: T_contra) -> None: ...

class ReaderConsumer(Consumer[Reader]): ...

def _(consumer: ReaderConsumer | Consumer[File]) -> None:
    reveal_type(consumer)  # revealed: Consumer[File]

static_assert(is_pure_redundant_with(ReaderConsumer, Consumer[File]))
static_assert(not is_subtype_of(ReaderConsumer, ReaderConsumer | Consumer[File]))
```

For two fully static types `S` and `T`, we expect both to be redundant with `S | T`. Adding a
subclass of `File` exposes a case where this depends on the order of the union members.

```py
class TextFile(File):
    def read(self) -> str:
        return ""

S = Consumer[File]
T = ReaderConsumer | Consumer[TextFile]
```

When building `S | T`, we drop `ReaderConsumer` because it's redundant with `S`, as shown above. We
then drop `S` because any consumer that accepts a `File` also accepts a `TextFile`.

When building `T | S`, we first compare `ReaderConsumer` with `Consumer[TextFile]`. We keep both
because `TextFile.read` returns `str`, which isn't redundant with `Any`. Adding `S` leaves `T`
unchanged because `S` is redundant with `Consumer[TextFile]`.

In `S | T`, we discarded `ReaderConsumer` even though it isn't redundant with the only remaining
type, `Consumer[TextFile]`. That's why the redundancy check for `T` fails.

```py
def _(x: S | T, y: T | S) -> None:
    # TODO: Both orders should give equivalent types.
    reveal_type(x)  # revealed: Consumer[TextFile]
    reveal_type(y)  # revealed: ReaderConsumer | Consumer[TextFile]

# TODO: This assertion should pass.
#
# error: [static-assert-error]
static_assert(is_pure_redundant_with(T, S | T))
```

## Boolean literals

The union `Literal[True] | Literal[False]` is exactly equivalent to `bool`:

```py
from typing import Literal

def _(
    u1: Literal[True, False],
    u2: bool | Literal[True],
    u3: Literal[True] | bool,
    u4: Literal[True] | Literal[True, 17],
    u5: Literal[True, False, True, 17],
) -> None:
    reveal_type(u1)  # revealed: bool
    reveal_type(u2)  # revealed: bool
    reveal_type(u3)  # revealed: bool
    reveal_type(u4)  # revealed: Literal[True, 17]
    reveal_type(u5)  # revealed: bool | Literal[17]
```

## Enum literals

```toml
[environment]
python-version = "3.12"
```

```py
from enum import Enum
from typing import Any, Literal, Protocol
from ty_extensions import Intersection

class Color(Enum):
    RED = "red"
    GREEN = "green"
    BLUE = "blue"

def _(
    u1: Literal[Color.RED, Color.GREEN],
    u2: Color | Literal[Color.RED],
    u3: Literal[Color.RED] | Color,
    u4: Literal[Color.RED] | Literal[Color.RED, Color.GREEN],
    u5: Literal[Color.RED, Color.GREEN, Color.BLUE],
    u6: Literal[Color.RED] | Literal[Color.GREEN] | Literal[Color.BLUE],
) -> None:
    reveal_type(u1)  # revealed: Literal[Color.RED, Color.GREEN]
    reveal_type(u2)  # revealed: Color
    reveal_type(u3)  # revealed: Color
    reveal_type(u4)  # revealed: Literal[Color.RED, Color.GREEN]
    reveal_type(u5)  # revealed: Color
    reveal_type(u6)  # revealed: Color

def _(
    u1: Intersection[Literal[Color.RED], Any] | Literal[Color.RED],
    u2: Literal[Color.RED] | Intersection[Literal[Color.RED], Any],
):
    reveal_type(u1)  # revealed: Literal[Color.RED]
    reveal_type(u2)  # revealed: Literal[Color.RED]
```

A protocol can distinguish enum members by their `name`. Only `Color.RED` is redundant in a union
with `NamedRed`, in either operand order.

```py
class NamedRed(Protocol):
    @property
    def name(self) -> Literal["RED"]: ...

def _(
    literals_first: Literal[Color.RED, Color.GREEN] | NamedRed = Color.GREEN,
    protocol_first: NamedRed | Literal[Color.RED, Color.GREEN] = Color.GREEN,
):
    reveal_type(literals_first)  # revealed: Literal[Color.GREEN] | NamedRed
    reveal_type(protocol_first)  # revealed: NamedRed | Literal[Color.GREEN]
```

The same simplification applies through a type alias for the protocol.

```py
type Red = NamedRed

def _(
    literals_first: Literal[Color.RED, Color.GREEN] | Red = Color.GREEN,
    alias_first: Red | Literal[Color.RED, Color.GREEN] = Color.GREEN,
):
    reveal_type(literals_first)  # revealed: Literal[Color.GREEN] | NamedRed
    reveal_type(alias_first)  # revealed: NamedRed | Literal[Color.GREEN]
```

A negative `TypeIs` check excludes `T` from `Color.BLUE`. Since `T` is a subtype of `RedOrBlue`,
adding `RedOrBlue` restores `Color.BLUE`. If we have already found that `RedOrBlue` covers
`Color.RED`, we remove `Color.RED` before restoring `Color.BLUE`. Otherwise, the three literals
would combine into `Color` and ty would reject the return.

```py
from collections.abc import Callable
from typing_extensions import TypeIs

class RedOrBlue(Protocol):
    @property
    def name(self) -> Literal["RED", "BLUE"]: ...

def pick[T: RedOrBlue](
    test: Callable[[object], TypeIs[T]],
    value: T,
    fallback: RedOrBlue,
    index: int,
) -> Literal[Color.GREEN] | RedOrBlue:
    if value is Color.RED or test(Color.BLUE):
        return fallback
    direct = (Color.RED, Color.GREEN, Color.BLUE, fallback)[index]
    reveal_type(direct)  # revealed: Literal[Color.GREEN] | RedOrBlue
    # Here the protocol first restores T, which in turn restores Color.BLUE.
    return (Color.RED, Color.GREEN, value, Color.BLUE, fallback)[index]
```

If the protocol covers neither of the earlier literals, restoring the third completes the enum. We
can then narrow `Color` to its last remaining member.

```py
def pick_red[T: NamedRed](
    test: Callable[[object], TypeIs[T]],
    fallback: NamedRed,
    index: int,
) -> Literal[Color.RED] | None:
    if test(Color.RED):
        return None
    color = (Color.GREEN, Color.BLUE, Color.RED, fallback)[index]
    if isinstance(color, Color) and color not in (Color.GREEN, Color.BLUE):
        return color
    return None
```

## Unions of integer literals with a numerator protocol

An integer is its own numerator, so only `1` satisfies this protocol.

```py
from typing import Literal, Protocol

class NumeratorOne(Protocol):
    @property
    def numerator(self) -> Literal[1]: ...

def _(literals_first: Literal[1, 2] | NumeratorOne, protocol_first: NumeratorOne | Literal[1, 2]):
    reveal_type(literals_first)  # revealed: Literal[2] | NumeratorOne
    reveal_type(protocol_first)  # revealed: NumeratorOne | Literal[2]
```

## Unions of string and bytes literals with a sequence

A string is a sequence of its characters, and a bytes object is a sequence of integers. Only
literals whose elements all satisfy the sequence's element type are redundant in the union.

```py
from collections.abc import Sequence
from typing import Literal
from ty_extensions import Intersection

def _(
    strings: Literal["aa", "ab"] | Sequence[Literal["a"]],
    bytes_: Literal[b"ab", b"aa"] | Sequence[Literal[97]],
    nested: Literal["aa", "ab"] | Intersection[str, Sequence[Literal["a"]]],
):
    reveal_type(strings)  # revealed: Literal["ab"] | Sequence[Literal["a"]]
    reveal_type(bytes_)  # revealed: Literal[b"ab"] | Sequence[Literal[97]]
    reveal_type(nested)  # revealed: Literal["ab"] | (str & Sequence[Literal["a"]])
```

## Unions of string and bytes literals with a length protocol

For both strings and bytes, a protocol can distinguish literals by their length.

```py
from typing import Literal, Protocol

class LengthOne(Protocol):
    def __len__(self) -> Literal[1]: ...

def _(
    strings_first: Literal["a", "ab"] | LengthOne,
    strings_last: LengthOne | Literal["a", "ab"],
    bytes_first: Literal[b"a", b"ab"] | LengthOne,
    bytes_last: LengthOne | Literal[b"a", b"ab"],
):
    reveal_type(strings_first)  # revealed: Literal["ab"] | LengthOne
    reveal_type(strings_last)  # revealed: LengthOne | Literal["ab"]
    reveal_type(bytes_first)  # revealed: Literal[b"ab"] | LengthOne
    reveal_type(bytes_last)  # revealed: LengthOne | Literal[b"ab"]
```

## Unions of class objects and built-in literals

```py
from typing import Literal

def _(dtype: type[float] | Literal["float", "double"]):
    reveal_type(dtype)  # revealed: type[float] | Literal["float", "double"]
    if isinstance(dtype, str):
        reveal_type(dtype)  # revealed: Literal["float", "double"]

def _(a: type[float] | Literal[b"f", b"d"], b: Literal[1, 2] | type[float]):
    reveal_type(a)  # revealed: type[float] | Literal[b"f", b"d"]
    reveal_type(b)  # revealed: Literal[1, 2] | type[float]
```

If the metaclass never returns, there is no class object to include in the union.

```py
from typing_extensions import Never

def meta(*args: object) -> Never:
    raise ValueError

class C(metaclass=meta): ...

def _(x: type[C] | Literal["a"]):
    reveal_type(x)  # revealed: Literal["a"]

def _(x: type[C] | Literal[1, 2], y: type[C] | Literal[b"a", b"b"]):
    reveal_type(x)  # revealed: Literal[1, 2]
    reveal_type(y)  # revealed: Literal[b"a", b"b"]
```

## Class objects in unions of instances

A class object can be covered by its metaclass or one of the metaclass's bases. An instance of `C`
and the class object `C` remain distinct, even when the class object appears twice.

```toml
[environment]
python-version = "3.12"
```

```py
class Meta(type): ...
class DerivedMeta(Meta): ...
class A(metaclass=Meta): ...
class B(metaclass=DerivedMeta): ...
class C: ...

def _(value: str | bytes | int | range | bytearray | Exception | C | Meta):
    reveal_type([value, C, A, B, C])  # revealed: list[str | bytes | int | range | bytearray | Exception | C | Meta | <class 'C'>]
```

When a metaclass has a generic base, its specialization matters.

```py
class Tag[T]:
    value: T

class StringMeta(type, Tag[str]): ...
class IntMeta(type, Tag[int]): ...
class X(metaclass=StringMeta): ...
class Y(metaclass=IntMeta): ...

def _(value: str | bytes | int | range | bytearray | Exception | C | Tag[str]):
    reveal_type([value, X, Y])  # revealed: list[str | bytes | int | range | bytearray | Exception | C | Tag[str] | <class 'Y'>]
```

A metaclass that never returns contributes no class object.

```py
from typing import Never

def fail(*args: object) -> Never:
    raise ValueError

class Missing(metaclass=fail): ...

def _(value: str | bytes | int | range | bytearray | Exception | C | Meta):
    reveal_type([value, Missing])  # revealed: list[str | bytes | int | range | bytearray | Exception | C | Meta]
```

## A specialized sequence can distinguish literals of the same kind

The sequence covers only strings made up entirely of `"a"`.

```py
from collections.abc import Sequence
from typing import Literal

def _(x: Sequence[Literal["a"]] | type[float] | Literal["ab", "aa", "ac"]):
    reveal_type(x)  # revealed: Sequence[Literal["a"]] | type[float] | Literal["ab", "ac"]
```

## Do not erase `Unknown`

```py
from ty_extensions._internal import Unknown

def _(u1: Unknown | str, u2: str | Unknown) -> None:
    reveal_type(u1)  # revealed: Unknown | str
    reveal_type(u2)  # revealed: str | Unknown
```

## Collapse multiple `Unknown`s

Since `Unknown` is a gradual type, it is not a subtype of anything, but multiple `Unknown`s in a
union are still redundant:

```py
from ty_extensions._internal import Unknown

def _(u1: Unknown | Unknown | str, u2: Unknown | str | Unknown, u3: str | Unknown | Unknown) -> None:
    reveal_type(u1)  # revealed: Unknown | str
    reveal_type(u2)  # revealed: Unknown | str
    reveal_type(u3)  # revealed: str | Unknown
```

## Subsume multiple elements

Simplifications still apply when `Unknown` is present.

```py
from ty_extensions._internal import Unknown

def _(u1: int | Unknown | bool) -> None:
    reveal_type(u1)  # revealed: int | Unknown
```

## Union of intersections

We can simplify unions of intersections:

```py
from ty_extensions import Intersection, Not

class P: ...
class Q: ...

def _(
    i1: Intersection[P, Q] | Intersection[P, Q],
    i2: Intersection[P, Q] | Intersection[Q, P],
) -> None:
    reveal_type(i1)  # revealed: P & Q
    reveal_type(i2)  # revealed: P & Q
```

Excluding the same class from unrelated alternatives keeps both. In `Q & Child`, `Child` satisfies
the `P` bound in `P & Q` even though it comes second.

```py
class R: ...
class Child(P): ...

def _(
    distinct: Intersection[P, Not[R]] | Intersection[Q, Not[R]],
    narrower_last: Intersection[P, Q] | Intersection[Q, Child],
    narrower_first: Intersection[Q, Child] | Intersection[P, Q],
):
    reveal_type(distinct)  # revealed: (P & ~R) | (Q & ~R)
    reveal_type(narrower_last)  # revealed: P & Q
    reveal_type(narrower_first)  # revealed: P & Q
```

After both conjunctions fail, `primary` lacks at least one attribute from each group of three. The
type of `fallback` subsumes all nine combinations because each also excludes `buffer`.

```py
def select(primary, fallback, use_primary: bool):
    if hasattr(primary, "buffer") or hasattr(fallback, "buffer"):
        return
    if hasattr(primary, "read") and hasattr(primary, "seek") and hasattr(primary, "tell"):
        return
    if hasattr(primary, "write") and hasattr(primary, "writelines") and hasattr(primary, "flush"):
        return

    selected = primary if use_primary else fallback
    reveal_type(selected)  # revealed: Unknown & ~<Protocol with members 'buffer'>
```

Recombining the truthy and falsy parts of `int` also subsumes the earlier `bool` operand.

```py
from typing import Union
from ty_extensions import AlwaysFalsy, AlwaysTruthy

TruthyInt = Intersection[int, Not[AlwaysFalsy]]
FalsyInt = Intersection[int, Not[AlwaysTruthy]]
reveal_type(Union[bool, TruthyInt, FalsyInt])  # revealed: <types.UnionType special-form 'int'>
```

## Unions of gradual literals

When we intersect literals with `Any`, distinct values still give distinct alternatives.
`LiteralString` can subsume a particular string.

```py
from typing import Any, Literal
from typing_extensions import LiteralString
from ty_extensions import Intersection

def _(
    distinct: Intersection[Any, Literal["a"]] | Intersection[Literal["b"], Any],
    same: Intersection[Literal["a"], Any] | Intersection[Any, Literal["a"]],
    broader: Intersection[Literal["a"], Any] | Intersection[Any, LiteralString],
    mixed: Intersection[Any, LiteralString] | Intersection[Any, Literal[1]],
):
    reveal_type(distinct)  # revealed: (Any & Literal["a"]) | (Literal["b"] & Any)
    reveal_type(same)  # revealed: Literal["a"] & Any
    reveal_type(broader)  # revealed: Any & LiteralString
    reveal_type(mixed)  # revealed: (Any & LiteralString) | (Any & Literal[1])
```

## Unions of literals with `AlwaysTruthy` and `AlwaysFalsy`

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Literal, Union
from ty_extensions import AlwaysTruthy, AlwaysFalsy, static_assert
from ty_extensions._internal import is_equivalent_to

type strings = Literal["foo", ""]
type ints = Literal[0, 1]
type bytes = Literal[b"foo", b""]

def _(
    strings_or_truthy: strings | AlwaysTruthy,
    truthy_or_strings: AlwaysTruthy | strings,
    strings_or_falsy: strings | AlwaysFalsy,
    falsy_or_strings: AlwaysFalsy | strings,
    ints_or_truthy: ints | AlwaysTruthy,
    truthy_or_ints: AlwaysTruthy | ints,
    ints_or_falsy: ints | AlwaysFalsy,
    falsy_or_ints: AlwaysFalsy | ints,
    bytes_or_truthy: bytes | AlwaysTruthy,
    truthy_or_bytes: AlwaysTruthy | bytes,
    bytes_or_falsy: bytes | AlwaysFalsy,
    falsy_or_bytes: AlwaysFalsy | bytes,
):
    reveal_type(strings_or_truthy)  # revealed: Literal[""] | AlwaysTruthy
    reveal_type(truthy_or_strings)  # revealed: AlwaysTruthy | Literal[""]

    reveal_type(strings_or_falsy)  # revealed: Literal["foo"] | AlwaysFalsy
    reveal_type(falsy_or_strings)  # revealed: AlwaysFalsy | Literal["foo"]

    reveal_type(ints_or_truthy)  # revealed: Literal[0] | AlwaysTruthy
    reveal_type(truthy_or_ints)  # revealed: AlwaysTruthy | Literal[0]

    reveal_type(ints_or_falsy)  # revealed: Literal[1] | AlwaysFalsy
    reveal_type(falsy_or_ints)  # revealed: AlwaysFalsy | Literal[1]

    reveal_type(bytes_or_truthy)  # revealed: Literal[b""] | AlwaysTruthy
    reveal_type(truthy_or_bytes)  # revealed: AlwaysTruthy | Literal[b""]

    reveal_type(bytes_or_falsy)  # revealed: Literal[b"foo"] | AlwaysFalsy
    reveal_type(falsy_or_bytes)  # revealed: AlwaysFalsy | Literal[b"foo"]

type SA = Union[Literal[""], AlwaysTruthy, Literal["foo"]]
static_assert(is_equivalent_to(SA, Literal[""] | AlwaysTruthy))

type SD = Union[Literal[""], AlwaysTruthy, Literal["foo"], AlwaysFalsy, AlwaysTruthy, int]
static_assert(is_equivalent_to(SD, AlwaysTruthy | AlwaysFalsy | int))

type BA = Union[Literal[b""], AlwaysTruthy, Literal[b"foo"]]
static_assert(is_equivalent_to(BA, Literal[b""] | AlwaysTruthy))

type BD = Union[Literal[b""], AlwaysTruthy, Literal[b"foo"], AlwaysFalsy, AlwaysTruthy, int]
static_assert(is_equivalent_to(BD, AlwaysTruthy | AlwaysFalsy | int))

type IA = Union[Literal[0], AlwaysTruthy, Literal[1]]
static_assert(is_equivalent_to(IA, Literal[0] | AlwaysTruthy))

type ID = Union[Literal[0], AlwaysTruthy, Literal[1], AlwaysFalsy, AlwaysTruthy, str]
static_assert(is_equivalent_to(ID, AlwaysTruthy | AlwaysFalsy | str))
```

## Unions with intersections of literals and Any

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Any, Literal
from ty_extensions import Intersection

type SA = Literal[""]
type SB = Intersection[Literal[""], Any]
type SC = SA | SB
type SD = SB | SA

def _(c: SC, d: SD):
    reveal_type(c)  # revealed: Literal[""]
    reveal_type(d)  # revealed: Literal[""]

type IA = Literal[0]
type IB = Intersection[Literal[0], Any]
type IC = IA | IB
type ID = IB | IA

def _(c: IC, d: ID):
    reveal_type(c)  # revealed: Literal[0]
    reveal_type(d)  # revealed: Literal[0]

type BA = Literal[b""]
type BB = Intersection[Literal[b""], Any]
type BC = BA | BB
type BD = BB | BA

def _(c: BC, d: BD):
    reveal_type(c)  # revealed: Literal[b""]
    reveal_type(d)  # revealed: Literal[b""]
```

## Unions of tuples

`tuple[()]` is a subtype of `tuple[int, ...]`, so it is redundant in their union. In contrast,
`tuple[Any, ...]` can materialize to `tuple[int]`, but `tuple[()] | tuple[Any, ...]` cannot: every
materialization of the union must still allow `()`.

```toml
[environment]
python-version = "3.11"
```

```py
from typing import Any

def f(
    a: tuple[()] | tuple[int, ...],
    b: tuple[int, ...] | tuple[()],
    c: tuple[int] | tuple[str, ...],
    d: tuple[str, ...] | tuple[int],
    e: tuple[()] | tuple[Any, ...],
    f: tuple[Any, ...] | tuple[()],
    g: tuple[Any, ...] | tuple[Any | str, ...],
    h: tuple[Any | str, ...] | tuple[Any, ...],
):
    reveal_type(a)  # revealed: tuple[int, ...]
    reveal_type(b)  # revealed: tuple[int, ...]
    reveal_type(c)  # revealed: tuple[int] | tuple[str, ...]
    reveal_type(d)  # revealed: tuple[str, ...] | tuple[int]
    reveal_type(e)  # revealed: tuple[()] | tuple[Any, ...]
    reveal_type(f)  # revealed: tuple[Any, ...] | tuple[()]
    reveal_type(g)  # revealed: tuple[Any | str, ...]
    reveal_type(h)  # revealed: tuple[Any | str, ...]

    one: tuple[int] = e  # error: [invalid-assignment]
```

Since `tuple[Any, ...]` can itself materialize to `tuple[()]`, the bottom materialization of the
union is exactly `tuple[()]`.

```py
from ty_extensions import Bottom

def _(x: Bottom[tuple[()] | tuple[Any, ...]]) -> tuple[int]:
    reveal_type(x)  # revealed: tuple[()]
    return x  # error: [invalid-explicit-return]
```

The same rule applies to a gradual segment between fixed elements and to a union where
`tuple[Never, ...]` contributes the empty tuple.

```py
from typing import Never

def _(
    fixed: tuple[int, str] | tuple[int, *tuple[Any, ...], str],
    variable: tuple[Never, ...] | tuple[Any, ...],
):
    reveal_type(fixed)  # revealed: tuple[int, str] | tuple[int, *tuple[Any, ...], str]
    reveal_type(variable)  # revealed: tuple[Never, ...] | tuple[Any, ...]
```

Two gradual segments must line up before we can simplify their union. Even with the same minimum
length, a required first element and a required last element can impose different constraints.

```py
def _(
    aligned: tuple[bool, *tuple[Any, ...]] | tuple[int, *tuple[Any, ...]],
    shifted: tuple[Any, *tuple[Any, ...]] | tuple[*tuple[Any, ...], Any],
):
    reveal_type(aligned)  # revealed: tuple[int, *tuple[Any, ...]]
    reveal_type(shifted)  # revealed: tuple[Any, *tuple[Any, ...]] | tuple[*tuple[Any, ...], Any]
```

Two tuples can share their first class object and differ in a later element. Even if `B` inherits
from `A`, the class objects `A` and `B` are distinct. A `type[A]` element covers both, just as an
`int` element covers both integer literals.

```py
class A: ...
class B(A): ...

def _(flag: bool, cls: type[A], n: int):
    classes = (A, A) if flag else (A, B)
    reveal_type(classes)  # revealed: tuple[<class 'A'>, <class 'A'>] | tuple[<class 'A'>, <class 'B'>]
    reveal_type(classes if flag else (A, cls))  # revealed: tuple[<class 'A'>, type[A]]

    values = (A, 1) if flag else (A, 2)
    reveal_type(values)  # revealed: tuple[<class 'A'>, Literal[1]] | tuple[<class 'A'>, Literal[2]]
    reveal_type(values if flag else (A, n))  # revealed: tuple[<class 'A'>, int]
```

## Tuple unions with narrowed built-in elements

A tuple alternative is redundant when its element type is covered by another alternative, including
when that element is a built-in type narrowed by an exclusion. The `float` annotation includes
`int`, so it also covers `int & ~bool`:

```py
from ty_extensions import Intersection, Not

def numeric(value: tuple[Intersection[int, Not[bool]]] | tuple[float]):
    reveal_type(value)  # revealed: tuple[float]
```

## Tuple unions with built-in exclusions

Matching the positive class is not enough to establish redundancy: its exclusions also matter. For
example, a subclass of both `Marker` and `str` can inhabit the first tuple alternative below, but
neither branch of the second:

```py
from ty_extensions import Intersection, Not

class Marker: ...

def different_exclusions(
    value: tuple[Intersection[Marker, Not[int]]] | tuple[Intersection[Marker, Not[str]] | bytes],
):
    reveal_type(value)  # revealed: tuple[Marker & ~int] | tuple[(Marker & ~str) | bytes]
```

## Tuple unions with different exclusions on the same base

`Base & ~Y` covers `Child & ~Y`, so adding the child's tuple leaves the union unchanged. Excluding a
third class, or starting from an unrelated class, leaves an additional tuple in the union.

```py
from ty_extensions import Intersection, Not

class Base: ...
class Child(Base): ...
class X: ...
class Y: ...
class Z: ...

def compare(
    flag: bool,
    target: tuple[Intersection[Base, Not[X]] | Intersection[Base, Not[Y]]],
    covered: tuple[Intersection[Child, Not[Y]]],
    different_exclusion: tuple[Intersection[Child, Not[Z]]],
    unrelated: tuple[Intersection[Z, Not[X]]],
):
    reveal_type(covered if flag else target)  # revealed: tuple[(Base & ~X) | (Base & ~Y)]
    reveal_type(different_exclusion if flag else target)  # revealed: tuple[Child & ~Z] | tuple[(Base & ~X) | (Base & ~Y)]
    reveal_type(unrelated if flag else target)  # revealed: tuple[Z & ~X] | tuple[(Base & ~X) | (Base & ~Y)]
```

## Tuple unions with multiple inheritance

Either base of `Both` can cover the narrower tuple, depending on which type its element excludes. A
`Left` that excludes `str` can still be an `int` outside `Right`, so its tuple stays in the union.

```py
from ty_extensions import Intersection, Not

class Left: ...
class Right: ...
class Both(Left, Right): ...

def compare(
    flag: bool,
    target: tuple[Intersection[Left, Not[int]] | Intersection[Right, Not[str]]],
    via_left: tuple[Intersection[Both, Not[int]]],
    via_right: tuple[Intersection[Both, Not[str]]],
    left_excluding_str: tuple[Intersection[Left, Not[str]]],
):
    reveal_type(via_left if flag else target)  # revealed: tuple[(Left & ~int) | (Right & ~str)]
    reveal_type(via_right if flag else target)  # revealed: tuple[(Left & ~int) | (Right & ~str)]
    reveal_type(left_excluding_str if flag else target)  # revealed: tuple[Left & ~str] | tuple[(Left & ~int) | (Right & ~str)]
```

## Tuple unions with a base of `Any`

Inheriting from `Any` preserves the distinction between a known subclass and an unrelated class when
simplifying tuple unions.

```py
from typing import Any
from ty_extensions import Intersection, Not

class Base(Any): ...
class Child(Base): ...

def compare(
    unrelated: tuple[Intersection[Base, Not[int]]] | tuple[str | bytes],
    inherited: tuple[Intersection[Child, Not[int]]] | tuple[Intersection[Base, Not[int]] | bytes],
):
    reveal_type(unrelated)  # revealed: tuple[Base & ~int] | tuple[str | bytes]
    reveal_type(inherited)  # revealed: tuple[(Base & ~int) | bytes]
```

## Tuple unions with a recursive generic base

`Node & ~Excluded` covers `Child & ~Excluded` even when `Node` appears in its own base class
specialization.

```py
from ty_extensions import Intersection, Not

class Node(list["Node"]): ...
class Child(Node): ...
class Excluded: ...

def recursive(
    value: tuple[Intersection[Child, Not[Excluded]]] | tuple[Intersection[Node, Not[Excluded]] | str],
):
    reveal_type(value)  # revealed: tuple[(Node & ~Excluded) | str]
```

## Unions of other generic containers

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Any

class Covariant[T]:
    def get(self) -> T:
        raise NotImplementedError

class Contravariant[T]:
    def receive(self, input: T) -> None: ...

class Invariant[T]:
    mutable_attribute: T

def _(
    c: Covariant[Any] | Covariant[Any | str],
    d: Covariant[Any | str] | Covariant[Any],
    e: Contravariant[Any | str] | Contravariant[Any],
    f: Contravariant[Any] | Contravariant[Any | str],
    g: Invariant[Any] | Invariant[Any | str],
    h: Invariant[Any | str] | Invariant[Any],
):
    reveal_type(c)  # revealed: Covariant[Any | str]
    reveal_type(d)  # revealed: Covariant[Any | str]
    reveal_type(e)  # revealed: Contravariant[Any]
    reveal_type(f)  # revealed: Contravariant[Any]
    reveal_type(g)  # revealed: Invariant[Any] | Invariant[Any | str]
    reveal_type(h)  # revealed: Invariant[Any | str] | Invariant[Any]
```

A type alias does not make a gradual type argument static. Covariant unions simplify the same way
whether the gradual argument is written directly or hidden behind one or more aliases.

```py
type GradualAlias = Any | str
type NestedGradualAlias = GradualAlias

def gradual_aliases(
    direct_first: Covariant[Any] | Covariant[GradualAlias],
    direct_last: Covariant[GradualAlias] | Covariant[Any],
    nested_first: Covariant[Any] | Covariant[NestedGradualAlias],
    nested_last: Covariant[NestedGradualAlias] | Covariant[Any],
) -> None:
    reveal_type(direct_first)  # revealed: Covariant[GradualAlias]
    reveal_type(direct_last)  # revealed: Covariant[GradualAlias]
    reveal_type(nested_first)  # revealed: Covariant[NestedGradualAlias]
    reveal_type(nested_last)  # revealed: Covariant[NestedGradualAlias]
```

Matching top materializations do not establish that gradual tuple arguments have the same shape. A
bounded generic must preserve which tuple position contains the gradual element, including in its
bottom materialization.

```py
from ty_extensions import Bottom, Top, static_assert
from ty_extensions._internal import is_equivalent_to

type L = tuple[Any, int]
type R = tuple[int, Any]

class C[T: tuple[int, int]]:
    def get(self) -> T:
        raise NotImplementedError

static_assert(is_equivalent_to(Top[C[L]], Top[C[R]]))
static_assert(not is_equivalent_to(Bottom[C[L]], Bottom[C[R]]))
static_assert(not is_equivalent_to(C[L], C[R]))
static_assert(not is_equivalent_to(C[L] | C[R], C[L]))
static_assert(not is_equivalent_to(C[R] | C[L], C[R]))
```
