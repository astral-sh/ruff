# Pattern matching

```toml
[environment]
python-version = "3.10"
```

## With wildcard

```py
def _(target: int):
    match target:
        case 1:
            y = 2
        case _:
            y = 3

    reveal_type(y)  # revealed: Literal[2, 3]
```

## Without wildcard

```py
def _(target: int):
    match target:
        case 1:
            y = 2
        case 2:
            y = 3

    # revealed: Literal[2, 3]
    # error: [possibly-unresolved-reference]
    reveal_type(y)
```

## With sequence wildcard

```py
from collections.abc import Sequence

def sequence_star_pattern_is_exhaustive(paths: list[int]) -> None:
    match paths:
        case [*_paths]:
            raise ValueError

    reveal_type(paths)  # revealed: Never

def sequence_star_pattern_is_not_exhaustive_for_text(paths: Sequence[str]) -> None:
    match paths:
        case [*_paths]:
            raise ValueError

    # `str`, `bytes`, and `bytearray` are subtypes of `Sequence`, but sequence
    # patterns explicitly do not match them.
    # TODO: After https://github.com/astral-sh/ty/issues/3314 is fixed, the
    # `Sequence[str] & bytes` and `Sequence[str] & bytearray` intersections
    # should simplify to `Never`.
    reveal_type(paths)  # revealed: str | (Sequence[str] & bytes) | (Sequence[str] & bytearray)

def sequence_prefix_star_pattern_is_not_catch_all(paths: Sequence[str]) -> None:
    match paths:
        case []:
            raise ValueError
        case [_first]:
            raise ValueError
        case [_first, _second, *_paths]:
            raise ValueError

    # The failed length checks are not retained for a sequence whose length can change.
    reveal_type(paths)  # revealed: Sequence[str]

def normalize_version(
    version: str | tuple[int, int] | tuple[int, int, int],
) -> str:
    match version:
        case [major, minor, *_rest]:
            return f"{major}.{minor}"

    reveal_type(version)  # revealed: str
    return version.strip()

def exact_sequence_pattern_is_exhaustive(value: tuple[int, str]) -> int:
    match value:
        case int(), str():
            return 1

def refutable_exact_sequence_pattern_is_not_exhaustive(value: tuple[int]) -> int:  # error: [invalid-implicit-return]
    match value:
        case [int(real=0)]:
            return 1

def guarded_exact_sequence_pattern_is_not_exhaustive(
    value: tuple[int, str], flag: bool
) -> int:  # error: [invalid-implicit-return]
    match value:
        case [int(), str()] if flag:
            return 1

def guarded_then_unguarded_exact_sequence_patterns_are_exhaustive(value: tuple[int, str], flag: bool) -> int:
    match value:
        case [int(), str()] if flag:
            return 1
        case [int(), str()]:
            return 2
```

## Basic match

```py
def _(target: int):
    y = 1
    y = 2

    match target:
        case 1:
            y = 3
        case 2:
            y = 4

    reveal_type(y)  # revealed: Literal[2, 3, 4]
```

## Value match

A value pattern matches based on equality: the first `case` branch here will be taken if `subject`
is equal to `2`, even if `subject` is not an instance of `int`. By default, we assume that
subclasses of `C` do not override equality, so the `case` branch cannot be taken when the type `C`
is disjoint from the type `Literal[2]`.

This leads us to infer `Literal[1]` as the type of `y` after the `match` statement:

```py
class C: ...

def _(subject: C):
    y = 1
    match subject:
        case 2:
            y = 3
    reveal_type(y)  # revealed: Literal[1]
```

However, in this variant, we can prove that `D` here does not have a custom `__eq__` implementation,
since it is `@final`. This means that we know it does not compare equal to `2`, allowing us to infer
`Literal[1]` after the `match` statement

```py
from typing import final

@final
class D: ...

def _(subject: D):
    y = 1
    match subject:
        case 2:
            y = 3
    reveal_type(y)  # revealed: Literal[1]
```

## Class match

A `case` branch with a class pattern is taken if the subject is an instance of the given class, and
all subpatterns in the class pattern match.

### Without arguments

```py
from typing import final

class Foo:
    pass

class FooSub(Foo):
    pass

class Bar:
    pass

@final
class Baz:
    pass

def _(target: FooSub):
    y = 1

    match target:
        case Baz():
            y = 2
        case Foo():
            y = 3
        case Bar():
            y = 4

    reveal_type(y)  # revealed: Literal[3]

def _(target: FooSub):
    y = 1

    match target:
        case Baz():
            y = 2
        case Bar():
            y = 3
        case Foo():
            y = 4

    reveal_type(y)  # revealed: Literal[3, 4]

def _(target: FooSub | str):
    y = 1

    match target:
        case Baz():
            y = 2
        case Foo():
            y = 3
        case Bar():
            y = 4

    reveal_type(y)  # revealed: Literal[1, 3, 4]
```

### Tuple subclasses

Expanding the possible element types of a tuple subclass preserves its class identity. A class
pattern matching that subclass is exhaustive, including when it appears inside a sequence pattern.

```py
from typing import NamedTuple, final

class Point(NamedTuple):
    x: bool

def named_tuple(value: Point) -> int:  # ok
    match value:
        case Point():
            return 42

def nested_named_tuple(value: tuple[Point]) -> int:  # ok
    match value:
        case [Point()]:
            return 42

@final
class TupleSubclass(tuple[bool]): ...

def tuple_subclass(value: TupleSubclass) -> int:  # ok
    match value:
        case TupleSubclass():
            return 42
```

A guard or a refutable attribute pattern can still leave values unmatched:

```py
def guarded(value: Point, flag: bool) -> int:  # error: [invalid-implicit-return] "can implicitly return `None`"
    match value:
        case Point() if flag:
            return 42

def refutable(value: Point) -> int:  # error: [invalid-implicit-return] "can implicitly return `None`"
    match value:
        case Point(x=True):
            return 42
```

### Dynamic class

A dynamically typed class expression may match any value, but we cannot prove which values it does
not match. The failed branch therefore keeps the original subject type, and later cases remain
reachable.

```py
from typing import Any

DynamicClass: Any = int

def _(target: int | str):
    match target:
        case DynamicClass() as whole:
            reveal_type(target)  # revealed: (int & Any) | (str & Any)
            reveal_type(whole)  # revealed: (int & Any) | (str & Any)
            y = 1
        case _:
            reveal_type(target)  # revealed: int | str
            y = 2

    reveal_type(y)  # revealed: Literal[1, 2]
```

### Subclass-of type

A class pattern whose class expression has type `type[Base]` is not guaranteed to match a `Base`
subject. `PatternClass` can evaluate to any subclass of `Base`, and a `Base` instance need not be an
instance of that subclass. The `PatternClass` arm must therefore not be considered guaranteed to
match, and the fallback arm remains reachable.

```py
class Base: ...
class Derived(Base): ...

PatternClass: type[Base] = Derived

def _(target: Base):
    match target:
        case PatternClass():
            reveal_type(target)  # revealed: Base
            y = 1
        case _:
            reveal_type(target)  # revealed: Base
            y = 2

    reveal_type(y)  # revealed: Literal[1, 2]
```

### `collections.abc.Callable`

```py
from collections import abc

def _(subj: abc.Callable[..., str]) -> None:
    y = 1

    match subj:
        case abc.Callable():
            y = 2
        case _:
            y = 3

    reveal_type(y)  # revealed: Literal[2]

def _(subj: None) -> None:
    y = 1

    match subj:
        case abc.Callable():
            y = 2

    reveal_type(y)  # revealed: Literal[1]

def _(subj: int | abc.Callable[..., str]) -> None:
    y = 1

    match subj:
        case abc.Callable():
            y = 2
        case _:
            y = 3

    reveal_type(y)  # revealed: Literal[2, 3]
```

### With arguments

```py
from typing_extensions import assert_never
from dataclasses import dataclass

@dataclass
class Point:
    x: int
    y: int

class Other: ...

def _(target: Point):
    y = 1

    match target:
        case Point(0, 0):
            y = 2
        case Point(x=0, y=1):
            y = 3
        case Point(x=1, y=0):
            y = 4

    reveal_type(y)  # revealed: Literal[1, 2, 3, 4]

def _(target: Point):
    match target:
        case Point(x, y):  # irrefutable sub-patterns
            pass
        case _:
            assert_never(target)

def _(target: Point | Other):
    match target:
        case Point(0, 0):
            reveal_type(target)  # revealed: Point
        case Point(x=0, y=1):
            reveal_type(target)  # revealed: Point
        case Point(x=1, y=0):
            reveal_type(target)  # revealed: Point
        case Other():
            reveal_type(target)  # revealed: Other

def missing_attribute_does_not_make_or_pattern_exhaustive(target: Point):
    y = 1

    match target:
        case Point(missing=_) | Other():
            y = 2

    reveal_type(y)  # revealed: Literal[1, 2]
```

## Singleton match

Singleton patterns are matched based on identity, not equality comparisons or `isinstance()` checks.

```py
from typing import Literal

def _(target: Literal[True, False]):
    y = 1

    match target:
        case True:
            y = 2
        case False:
            y = 3
        case None:
            y = 4

    reveal_type(y)  # revealed: Literal[2, 3]

def _(target: bool):
    y = 1

    match target:
        case True:
            y = 2
        case False:
            y = 3
        case None:
            y = 4

    reveal_type(y)  # revealed: Literal[2, 3]

def _(target: None):
    y = 1

    match target:
        case True:
            y = 2
        case False:
            y = 3
        case None:
            y = 4

    reveal_type(y)  # revealed: Literal[4]

def _(target: None | Literal[True]):
    y = 1

    match target:
        case True:
            y = 2
        case False:
            y = 3
        case None:
            y = 4

    reveal_type(y)  # revealed: Literal[2, 4]

# bool is an int subclass
def _(target: int):
    y = 1

    match target:
        case True:
            y = 2
        case False:
            y = 3
        case None:
            y = 4

    reveal_type(y)  # revealed: Literal[1, 2, 3]

def _(target: str):
    y = 1

    match target:
        case True:
            y = 2
        case False:
            y = 3
        case None:
            y = 4

    reveal_type(y)  # revealed: Literal[1]
```

## Matching on enums

```py
from enum import Enum

class Answer(Enum):
    NO = 0
    YES = 1

def _(answer: Answer):
    y = 0
    match answer:
        case Answer.YES:
            reveal_type(answer)  # revealed: Literal[Answer.YES]
            y = 1
        case Answer.NO:
            reveal_type(answer)  # revealed: Literal[Answer.NO]
            y = 2

    reveal_type(y)  # revealed: Literal[1, 2]
```

## Matching on enum value patterns in invalid code

This is a regression test for <https://github.com/astral-sh/ty/issues/3481>.

```toml
[environment]
python-version = "3.14"
```

```py
from enum import Enum
from typing import TypeVar

def f(x: T): ...
def g(x: T): ...

f()  # error: [missing-argument] "No argument provided for required parameter `x`"
g()  # error: [missing-argument]

class C(Enum):
    a = 1
    b = 2

match m:  # error: [unresolved-reference] "Name `m` used when not defined"
    case C.a:
        _()  # error: [unresolved-reference] "Name `_` used when not defined"
    case _:
        _()  # error: [unresolved-reference]

T = TypeVar
```

## Or match

A `|` pattern matches if any of the subpatterns match.

```py
from typing import Literal, final

def _(target: Literal["foo", "baz"]):
    y = 1

    match target:
        case "foo" | "bar":
            y = 2
        case "baz":
            y = 3

    reveal_type(y)  # revealed: Literal[2, 3]

def _(target: None):
    y = 1

    match target:
        case None | 3:
            y = 2
        case "foo" | 4 | True:
            y = 3

    reveal_type(y)  # revealed: Literal[2]

@final
class Baz:
    pass

def _(target: int | None | float):
    y = 1

    match target:
        case None | 3:
            y = 2
        case Baz():
            y = 3

    reveal_type(y)  # revealed: Literal[1, 2]

class Foo: ...

def _(target: None | Foo):
    y = 1

    match target:
        case Baz() | True | False:
            y = 2
        case int():
            y = 3

    reveal_type(y)  # revealed: Literal[1, 3]
```

## `as` patterns

An `as` pattern binds the value matched by the pattern on its left. The bound name gets the type of
the subject after that pattern succeeds.

### Value-pattern aliases

Value patterns use `==`, and `as` binds the original subject rather than the value written in the
pattern. Broad builtin types are treated as if they use builtin equality, so matching `1` narrows
`x` to that integer literal without adding the boolean literal that compares equal to it. After that
pattern fails, matching `"foo"` narrows `x` to that string literal.

```py
def _(target: int | str):
    y = 1

    match target:
        case 1 as x:
            y = 2
            reveal_type(x)  # revealed: Literal[1]
        case "foo" as x:
            y = 3
            reveal_type(x)  # revealed: Literal["foo"]
        case _:
            y = 4

    reveal_type(y)  # revealed: Literal[2, 3, 4]
```

### Enabling strict equality narrowing

With strict equality narrowing enabled, broad builtin types are preserved both in the capture and
when narrowing the subject for later cases:

```toml
[analysis]
strict-equality-semantics = true
```

```py
def _(target: int | str):
    match target:
        case 1 as x:
            reveal_type(x)  # revealed: int | str
        case "foo" as x:
            reveal_type(x)  # revealed: (int & ~Literal[1] & ~Literal[True]) | str
```

### Narrowing a value alias

When every possible value has known equality behavior, the value pattern can narrow the bound name.
Here, matching `1` narrows `item` to `Literal[1]`.

```py
from typing import Literal

def value_alias(target: Literal[1, 2]):
    match target:
        case 1 as item:
            reveal_type(item)  # revealed: Literal[1]
```

### Bindings that always match

A wildcard alias and a capture pattern both match every subject, so they bind the subject's full
type.

```py
from typing import Literal

def wildcard_alias(target: Literal[1, 2]):
    match target:
        case _ as item:
            reveal_type(item)  # revealed: Literal[1, 2]

def capture_pattern(target: Literal[1, 2]):
    match target:
        case item:
            reveal_type(item)  # revealed: Literal[1, 2]
```

## Guard with object that implements `__bool__` incorrectly

```py
class NotBoolable:
    __bool__: int = 3

def _(target: int, flag: NotBoolable):
    y = 1
    match target:
        # error: [unsupported-bool-conversion] "Boolean conversion is not supported for type `NotBoolable`"
        case 1 if flag:
            y = 2
        case 2:
            y = 3

    reveal_type(y)  # revealed: Literal[1, 2, 3]
```

## Reachability after guarded patterns

In these examples, an always-true guard makes the later case with the same pattern unreachable. A
false or ambiguous guard can let the later case match.

```py
def always_true_guard(value: int | str) -> None:
    match value:
        # The guard is statically known to be true, so the second case is unreachable.
        case str() if True:
            result = 1
        case str():
            result = 2
        case _:
            result = 3
    reveal_type(result)  # revealed: Literal[1, 3]

def always_false_guard(value: int | str) -> None:
    match value:
        # The guard is always false, so strings can reach the second case.
        case str() if False:
            result = 1
        case str():
            result = 2
        case _:
            result = 3
    reveal_type(result)  # revealed: Literal[2, 3]

def ambiguous_guard(value: int | str, flag: bool) -> None:
    match value:
        # The guard may be false, so strings can reach the second case.
        case str() if flag:
            result = 1
        case str():
            result = 2
        case _:
            result = 3
    reveal_type(result)  # revealed: Literal[1, 2, 3]
```

## Repeated guards on the match subject

When `Handler()` matches but its guard fails, a `Handler` can reach the last case. Keeping that
alternative lets us diagnose the missing argument.

```py
class Ready: ...

class Handler:
    def __call__(self, data: bytes) -> None: ...

def dispatch(x: object):
    match x:
        case str() if isinstance(x, Ready):
            return
        case Handler() if isinstance(x, Ready):
            return
        case _ if callable(x):
            x()  # error: [missing-argument] "data"
```

The subject can belong to several subclasses of `Base`. After the guard fails, each subsequent
pattern can double the number of alternatives. The `G` pattern can split more than 16 pairs that
differ only in whether they match `F`, so we combine those pairs. This loses the signature of
`F.__call__`. A subclass of both `B` and `F` can reach the calls below, where we miss its required
`flag` argument.

Every `B` matches the last pattern, `Base()`. We keep the split on `G` and diagnose the missing
`data` argument for a subject that belongs to both `B` and `G`.

```py
from ty_extensions import Intersection, Not
from typing_extensions import assert_type

class Base: ...
class A(Base): ...
class B(Base): ...
class C(Base): ...
class D(Base): ...
class E(Base): ...

class F(Base):
    def __call__(self, data: bytes, flag: bool) -> None: ...

class G(Base, Handler): ...

def already_narrowed(x: object):
    # This initial check shifts a narrowing checkpoint into the match.
    assert_type(x, object)
    if x is None:
        return
    match x:
        case A() if isinstance(x, Ready):
            return
        case B() if isinstance(x, Ready):
            return
        case C() if isinstance(x, Ready):
            return
        case D() if isinstance(x, Ready):
            return
        case E() if isinstance(x, Ready):
            return
        case F() if isinstance(x, Ready):
            return
        case G() if isinstance(x, Ready):
            return
        case Base() if isinstance(x, Ready):
            return

    if isinstance(x, Ready):
        assert_type(x, Intersection[Ready, Not[Base]])
    elif isinstance(x, B) and not isinstance(x, (A, C, D, E)):
        # revealed: (B & ~A & ~Ready & ~C & ~D & ~E & ~G) | (B & G & ~A & ~Ready & ~C & ~D & ~E)
        reveal_type(x)
        if callable(x):
            x()  # error: [missing-argument] "data"
            x(b"")  # TODO: Diagnose the missing flag for F.
```

Keep the alternatives separate when they can materialize independently. The guard tests `ReadyRows`,
which inherits from `Box[Values]` through `Rows`. The `Any` in the base of `Values` can materialize
as `int` on the path that matches `F` and as `str` on the other path.

```py
from typing import Any, Generic, TypeVar

T_co = TypeVar("T_co", covariant=True)

class Box(Generic[T_co]): ...
class Values(list[Any]): ...
class Rows(Box[Values]): ...
class ReadyRows(Rows): ...

def take_box(x: Intersection[Box[list[int]], F] | Intersection[Box[list[str]], Not[F]]) -> None: ...
def gradual(x: object):
    if x is None:
        return
    match x:
        case A() if isinstance(x, ReadyRows):
            return
        case B() if isinstance(x, ReadyRows):
            return
        case C() if isinstance(x, ReadyRows):
            return
        case D() if isinstance(x, ReadyRows):
            return
        case E() if isinstance(x, ReadyRows):
            return
        case F() if isinstance(x, ReadyRows):
            return
        case G() if isinstance(x, ReadyRows):
            return
    if not isinstance(x, Rows):
        return
    take_box(x)
```

A `Child` is an `A`, so it can reach the last case only if it is not `Ready`. Even though many
alternatives still exclude `Ready`, the guard changes to `Other`. We keep the split on `B` so that
each alternative matches one of the overloads.

```py
from typing import overload

class Child(A): ...
class Other: ...

@overload
def classify(x: B) -> int: ...
@overload
def classify(x: Not[B]) -> str: ...
def classify(x: object) -> int | str:
    return 1 if isinstance(x, B) else ""

def different_guards(x: object):
    match x:
        case A() if isinstance(x, Ready):
            return
        case C() if isinstance(x, Ready):
            return
        case D() if isinstance(x, Ready):
            return
        case E() if isinstance(x, Ready):
            return
        case F() if isinstance(x, Ready):
            return
        case G() if isinstance(x, Ready):
            return
        case B() if isinstance(x, Ready):
            return
        case Child() if isinstance(x, Other):
            return
    reveal_type(classify(x))  # revealed: str | int
```

The sixteen exception types already exclude `ReadyText`, but none can match `TextHandler`. They
don't contribute any pairs. Even though the next case repeats the guard, we keep the split on
`TextHandler` and diagnose the missing argument when a tagged string can also be a handler.

```py
Errors = (
    ArithmeticError
    | AssertionError
    | AttributeError
    | BufferError
    | EOFError
    | ImportError
    | LookupError
    | MemoryError
    | NameError
    | OSError
    | ReferenceError
    | RuntimeError
    | StopIteration
    | SyntaxError
    | TypeError
    | ValueError
)

class ReadyText(str): ...
class TaggedText(str): ...
class OtherText(str): ...
class TextHandler(str, Handler): ...

def dispatch_text(x: Errors | str | None):
    if x is None:
        return
    match x:
        case TaggedText() if isinstance(x, ReadyText):
            return
        case TextHandler() if isinstance(x, ReadyText):
            return
        case OtherText() if isinstance(x, ReadyText):
            return
    if not isinstance(x, OtherText) and isinstance(x, TaggedText) and callable(x):
        x()  # error: [missing-argument] "data"
```

The same reasoning applies when we negate the second test. Every exception passes
`not isinstance(x, TextHandler)`, so none of them can split.

```py
def dispatch_unhandled_text(x: Errors | str | None):
    if x is None:
        return
    if isinstance(x, TaggedText):
        if isinstance(x, ReadyText):
            return
    if not isinstance(x, TextHandler):
        if isinstance(x, ReadyText):
            return
    if isinstance(x, OtherText):
        if isinstance(x, ReadyText):
            return
    if not isinstance(x, OtherText) and isinstance(x, TaggedText) and callable(x):
        x()  # error: [missing-argument] "data"
```

## Repeated guards with an intervening call

A subclass of both `A` and `Handler` can reach the final call when `skip` returns false. We keep the
`Handler` alternative and diagnose its missing argument even when a narrowing checkpoint falls on
`skip(x)`.

```py
class Ready: ...
class A: ...
class B: ...
class C: ...
class D: ...
class E: ...
class F: ...

class Handler:
    def __call__(self, data: bytes) -> None: ...

def skip(value: Handler) -> bool:
    return False

def dispatch(x: object):
    len(())  # Shift the checkpoint onto skip(x).
    if x is None:
        return
    match x:
        case A() if isinstance(x, Ready):
            return
        case B() if isinstance(x, Ready):
            return
        case C() if isinstance(x, Ready):
            return
        case D() if isinstance(x, Ready):
            return
        case E() if isinstance(x, Ready):
            return
    if isinstance(x, Handler):
        if isinstance(x, Ready):
            return
        if skip(x):
            return
    if isinstance(x, F):
        if isinstance(x, Ready):
            return
    if isinstance(x, A) and not isinstance(x, (B, C, D, E, F)) and callable(x):
        x()  # error: [missing-argument] "data"
```

## Many inputs can narrow to the same handler

The first case splits each exception type into tagged and untagged alternatives. Any of them could
also be a `Handler`. But every handler is already a `Plugin`, so only two alternatives remain on the
path where the second pattern matches and its guard fails. We have tagged and untagged handlers that
aren't strings. Even when the third case repeats the guard, there are too few pairs to combine.
Keeping the distinction between handlers and other plugins lets us diagnose the missing argument.

```py
class Plugin: ...
class Tagged: ...
class Other: ...

class Handler(Plugin):
    def __call__(self, data: bytes) -> None: ...

Event = Plugin | OSError | TypeError | ValueError | LookupError | RuntimeError | NameError | ImportError | SyntaxError

def dispatch(x: Event | None):
    if x is None:
        return
    match x:
        case Tagged() if isinstance(x, str):
            return
        case Handler() if isinstance(x, str):
            return
        case Other() if isinstance(x, str):
            return
    if not isinstance(x, Other) and isinstance(x, Tagged) and callable(x):
        x()  # error: [missing-argument] "data"

class Callback(Tagged, Handler): ...

dispatch(Callback())
```

## Reachability after guarded enum patterns

An enum member matched by an always-true guarded case cannot reach the same pattern in a later case.
A false or ambiguous guard can leave that pattern reachable.

```toml
[rules]
# enabled for "educational purposes" in this section
redundant-condition-strict = "error"
```

```py
from enum import Enum
from typing import Literal

class Color(Enum):
    RED = 1
    BLUE = 2

def enum_with_always_true_guard(value: Literal[Color.RED, Color.BLUE]) -> None:
    match value:
        # The guard is statically known to be true, so the second case is unreachable.
        case Color.RED if True:
            result = 1
        case Color.RED:
            result = 2
        case _:
            result = 3

    reveal_type(result)  # revealed: Literal[1, 3]

def enum_with_always_false_guard(value: Literal[Color.RED, Color.BLUE]) -> None:
    match value:
        # The guard is always false, so `Color.RED` can reach the second case.
        case Color.RED if False:
            result = 1
        case Color.RED:
            result = 2
        case _:
            result = 3

    reveal_type(result)  # revealed: Literal[2, 3]

def enum_with_ambiguous_guard(value: Literal[Color.RED, Color.BLUE], flag: bool) -> None:
    match value:
        # The guard may be false, so `Color.RED` can reach the second case.
        case Color.RED if flag:
            result = 1
        case Color.RED:
            result = 2
        case _:
            result = 3

    reveal_type(result)  # revealed: Literal[1, 2, 3]
```

The type of a name captured by the pattern can make the guard always true:

```py
def enum_with_capture_dependent_guard(value: Literal[Color.RED, Color.BLUE]) -> None:
    match value:
        # `red` is always `Color.RED`, so the guard is true and the second case is unreachable.
        case Color.RED as red if red is Color.RED:  # error: [redundant-condition-strict] "always true"
            result = 1
        case Color.RED:
            result = 2
        case _:
            result = 3

    reveal_type(result)  # revealed: Literal[1, 3]
```

## Matching on enum | None without covering None

When matching on a union of an enum and None, code after the match should still be reachable if None
is not covered by any case, even when all enum members are covered.

```py
from enum import Enum

class Answer(Enum):
    YES = 1
    NO = 2

def _(answer: Answer | None):
    y = 0
    match answer:
        case Answer.YES:
            y = 1
        case Answer.NO:
            y = 2

    # The match is not exhaustive because None is not covered,
    # so y could still be 0
    reveal_type(y)  # revealed: Literal[0, 1, 2]

def _(answer: Answer | None):
    match answer:
        case Answer.YES:
            return 1
        case Answer.NO:
            return 2

    # Code here is reachable because None is not covered
    reveal_type(answer)  # revealed: None
    return 3

class Foo: ...

def _(answer: Answer | None):
    match answer:
        case Answer.YES:
            return
        case Answer.NO:
            return

    # New assignments after the match should not be `Never`
    x = Foo()
    reveal_type(x)  # revealed: Foo
```

## Invalid class patterns

For class patterns, the runtime first checks that the match pattern is an instance of `type`, and
then uses `isinstance` to check the match.

If the match pattern is not an instance of `type`, we raise a diagnostic:

```py
from typing import Any
from ty_extensions import Intersection

def _(val, Valid1: type | Any, Valid2: Intersection[type, Any], Valid3: type[Any], Valid4: type[int]):
    Invalid1 = "foo"

    match val:
        # error: [invalid-match-pattern] "`Literal["foo"]` cannot be used in a class pattern because it is not a type"
        case Invalid1(): ...

    Invalid2 = int | str

    match val:
        # error: [invalid-match-pattern] "`<types.UnionType special-form 'int | str'>` cannot be used in a class pattern because it is not a type"
        case Invalid2():
            pass
        case Valid1():  # fine
            pass
        case Valid2():  # fine
            pass
        case Valid3():  # fine
            pass
        case Valid4():  # fine
            pass
```

We also raise a diagnostic if the class cannot be used with `isinstance`:

```py
from typing import Any, TypedDict

def _(val):
    Invalid3 = Any

    match val:
        # TODO: this should be an `invalid-match-pattern` error
        case Invalid3(): ...

    class Invalid4(TypedDict): ...

    match val:
        # TODO: this could have the `invalid-match-pattern` error code instead.
        # error: [isinstance-against-typed-dict] "`TypedDict` class `Invalid4` cannot be used in a class pattern"
        case Invalid4(): ...
```

We do not raise a diagnostic for dynamic types:

```py
def _(val, UnknownSymbol):
    reveal_type(UnknownSymbol)  # revealed: Unknown

    match val:
        case UnknownSymbol(): ...
```

We also do not raise a diagnostic if the match pattern is a non-statically known instance of `type`:

```py
def _(val, IntOrStr: type[int | str]):
    match val:
        case IntOrStr():
            print(f"Matched as {IntOrStr}: {val!r}")
```
