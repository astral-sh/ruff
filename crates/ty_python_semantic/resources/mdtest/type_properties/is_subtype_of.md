# Subtype relation

```toml
[environment]
python-version = "3.12"
```

The `is_subtype_of(S, T)` relation below checks if type `S` is a subtype of type `T`.

A fully static type `S` is a subtype of another fully static type `T` iff the set of values
represented by `S` is a subset of the set of values represented by `T`.

A non fully static type `S` can also be safely considered a subtype of a non fully static type `T`,
if all possible materializations of `S` represent sets of values that are a subset of every possible
set of values represented by a materialization of `T`.

See the [typing documentation] for more information.

## Basic builtin types

- `bool` is a subtype of `int`. This is modeled after Python's runtime behavior, where `int` is a
    supertype of `bool` (present in `bool`s bases and MRO).
- `int` is not a subtype of `float`/`complex`, although this is muddied by the
    [special case for float and complex] where annotations of `float` and `complex` are interpreted
    as `int | float` and `int | float | complex`, respectively.

```py
from ty_extensions import static_assert, JustFloat, JustComplex
from ty_extensions._internal import is_subtype_of

static_assert(is_subtype_of(bool, bool))
static_assert(is_subtype_of(bool, int))
static_assert(is_subtype_of(bool, object))

static_assert(is_subtype_of(int, int))
static_assert(is_subtype_of(int, object))

static_assert(is_subtype_of(object, object))

static_assert(not is_subtype_of(int, bool))
static_assert(not is_subtype_of(int, str))
static_assert(not is_subtype_of(object, int))

static_assert(not is_subtype_of(int, JustFloat))
static_assert(not is_subtype_of(int, JustComplex))

static_assert(is_subtype_of(TypeError, Exception))
static_assert(is_subtype_of(FloatingPointError, Exception))
```

## Class hierarchies

```py
from ty_extensions import static_assert
from ty_extensions._internal import is_subtype_of
from typing_extensions import Never

class A: ...
class B1(A): ...
class B2(A): ...
class C(B1, B2): ...

static_assert(is_subtype_of(B1, A))
static_assert(not is_subtype_of(A, B1))

static_assert(is_subtype_of(B2, A))
static_assert(not is_subtype_of(A, B2))

static_assert(not is_subtype_of(B1, B2))
static_assert(not is_subtype_of(B2, B1))

static_assert(is_subtype_of(C, B1))
static_assert(is_subtype_of(C, B2))
static_assert(not is_subtype_of(B1, C))
static_assert(not is_subtype_of(B2, C))
static_assert(is_subtype_of(C, A))
static_assert(not is_subtype_of(A, C))

static_assert(is_subtype_of(Never, A))
static_assert(is_subtype_of(Never, B1))
static_assert(is_subtype_of(Never, B2))
static_assert(is_subtype_of(Never, C))

static_assert(is_subtype_of(A, object))
static_assert(is_subtype_of(B1, object))
static_assert(is_subtype_of(B2, object))
static_assert(is_subtype_of(C, object))
```

## Literal types

```py
from typing_extensions import Literal, LiteralString
from ty_extensions import static_assert, JustFloat
from ty_extensions._internal import TypeOf, is_subtype_of
from enum import Enum

class Answer(Enum):
    NO = 0
    YES = 1

class Single(Enum):
    VALUE = 1

# Boolean literals
static_assert(is_subtype_of(Literal[True], bool))
static_assert(is_subtype_of(Literal[True], int))
static_assert(is_subtype_of(Literal[True], object))

# Integer literals
static_assert(is_subtype_of(Literal[1], int))
static_assert(is_subtype_of(Literal[1], object))

static_assert(not is_subtype_of(Literal[1], bool))

static_assert(not is_subtype_of(Literal[1], JustFloat))

# String literals
static_assert(is_subtype_of(Literal["foo"], LiteralString))
static_assert(is_subtype_of(Literal["foo"], str))
static_assert(is_subtype_of(Literal["foo"], object))

static_assert(is_subtype_of(LiteralString, str))
static_assert(is_subtype_of(LiteralString, object))

# Bytes literals
static_assert(is_subtype_of(Literal[b"foo"], bytes))
static_assert(is_subtype_of(Literal[b"foo"], object))

# Enum literals
static_assert(is_subtype_of(Literal[Answer.YES], Literal[Answer.YES]))
static_assert(is_subtype_of(Literal[Answer.YES], Answer))
static_assert(is_subtype_of(Literal[Answer.YES, Answer.NO], Answer))
static_assert(is_subtype_of(Answer, Literal[Answer.YES, Answer.NO]))

static_assert(not is_subtype_of(Literal[Answer.YES], Literal[Answer.NO]))

static_assert(is_subtype_of(Literal[Single.VALUE], Single))
static_assert(is_subtype_of(Single, Literal[Single.VALUE]))
```

## Statically empty and non-empty ranges

```py
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

type EmptyRange = TypeOf[range(0)]
type NonEmptyRange = TypeOf[range(1)]

static_assert(not is_subtype_of(EmptyRange, NonEmptyRange))
static_assert(not is_subtype_of(NonEmptyRange, EmptyRange))
static_assert(is_subtype_of(EmptyRange, range))
static_assert(is_subtype_of(NonEmptyRange, range))
```

## Heterogeneous tuple types

```py
from typing import Any, Sized
from ty_extensions import static_assert
from ty_extensions._internal import is_subtype_of

class A1: ...
class B1(A1): ...
class A2: ...
class B2(A2): ...
class Unrelated: ...

static_assert(is_subtype_of(B1, A1))
static_assert(is_subtype_of(B2, A2))

# Zero-element tuples
static_assert(is_subtype_of(tuple[()], tuple[()]))
static_assert(is_subtype_of(tuple[()], Sized))
static_assert(not is_subtype_of(tuple[()], tuple[Unrelated]))

# One-element tuples
static_assert(is_subtype_of(tuple[B1], tuple[A1]))
static_assert(is_subtype_of(tuple[Any], Sized))
static_assert(not is_subtype_of(tuple[B1], tuple[Unrelated]))
static_assert(not is_subtype_of(tuple[B1], tuple[()]))
static_assert(not is_subtype_of(tuple[B1], tuple[A1, Unrelated]))

# Two-element tuples
static_assert(is_subtype_of(tuple[B1, B2], tuple[A1, A2]))
static_assert(is_subtype_of(tuple[Any, Any], Sized))
static_assert(not is_subtype_of(tuple[B1, B2], tuple[Unrelated, A2]))
static_assert(not is_subtype_of(tuple[B1, B2], tuple[A1, Unrelated]))
static_assert(not is_subtype_of(tuple[B1, B2], tuple[Unrelated, Unrelated]))
static_assert(not is_subtype_of(tuple[B1, B2], tuple[()]))
static_assert(not is_subtype_of(tuple[B1, B2], tuple[A1]))
static_assert(not is_subtype_of(tuple[B1, B2], tuple[A1, A2, Unrelated]))
static_assert(is_subtype_of(tuple[int], tuple[object, ...]))
```

## Subtyping of heterogeneous tuple types and homogeneous tuple types

While a homogeneous tuple type is not a subtype of any heterogeneous tuple types, a heterogeneous
tuple type can be a subtype of a homogeneous tuple type, and homogeneous tuple types can be subtypes
of `Sequence`:

```pyi
from typing import Literal, Any, Sequence
from ty_extensions import static_assert, AlwaysFalsy
from ty_extensions._internal import is_subtype_of

static_assert(is_subtype_of(tuple[Literal[1], Literal[2]], tuple[Literal[1, 2], ...]))
static_assert(is_subtype_of(tuple[Literal[1], Literal[2]], tuple[Literal[1], *tuple[Literal[2], ...]]))
static_assert(is_subtype_of(tuple[Literal[1], Literal[2]], tuple[*tuple[Literal[1], ...], Literal[2]]))
static_assert(is_subtype_of(tuple[Literal[1], Literal[2]], tuple[Literal[1], *tuple[str, ...], Literal[2]]))
static_assert(is_subtype_of(tuple[Literal[1], Literal[2]], tuple[Literal[1], Literal[2], *tuple[str, ...]]))
static_assert(is_subtype_of(tuple[Literal[1], Literal[2]], tuple[*tuple[str, ...], Literal[1], Literal[2]]))
static_assert(is_subtype_of(tuple[Literal[1], Literal[2]], tuple[int, ...]))
static_assert(is_subtype_of(tuple[Literal[1], Literal[2]], tuple[int | str, ...]))
static_assert(is_subtype_of(tuple[Literal[1], Literal[2]], tuple[~AlwaysFalsy, ...]))
static_assert(is_subtype_of(tuple[Literal[1], Literal[2]], Sequence[int]))
static_assert(is_subtype_of(tuple[int, ...], Sequence[int]))

static_assert(is_subtype_of(tuple[()], tuple[Literal[1, 2], ...]))
static_assert(is_subtype_of(tuple[()], tuple[int, ...]))
static_assert(is_subtype_of(tuple[()], tuple[int | str, ...]))
static_assert(is_subtype_of(tuple[()], tuple[~AlwaysFalsy, ...]))
static_assert(is_subtype_of(tuple[()], Sequence[int]))

static_assert(not is_subtype_of(tuple[Literal[1], Literal[2]], tuple[Any, ...]))
static_assert(not is_subtype_of(tuple[int, int], tuple[str, ...]))
static_assert(not is_subtype_of(tuple[int, ...], Sequence[Any]))
static_assert(not is_subtype_of(tuple[Any, ...], Sequence[int]))
```

## Subtyping of two mixed tuple types

```py
from typing import Literal, Any, Sequence
from ty_extensions import static_assert, AlwaysFalsy
from ty_extensions._internal import is_subtype_of

static_assert(
    is_subtype_of(
        tuple[Literal[1], Literal[2], *tuple[int, ...], Literal[9], Literal[10]],
        tuple[Literal[1], Literal[2], *tuple[int, ...], Literal[9], Literal[10]],
    )
)
static_assert(
    is_subtype_of(
        tuple[Literal[1], Literal[2], *tuple[int, ...], Literal[9], Literal[10]],
        tuple[Literal[1], Literal[2], *tuple[int, ...], Literal[10]],
    )
)
static_assert(
    is_subtype_of(
        tuple[Literal[1], Literal[2], *tuple[int, ...], Literal[9], Literal[10]],
        tuple[Literal[1], Literal[2], *tuple[int, ...]],
    )
)

static_assert(
    is_subtype_of(
        tuple[Literal[1], Literal[2], *tuple[int, ...], Literal[9], Literal[10]],
        tuple[Literal[1], *tuple[int, ...], Literal[9], Literal[10]],
    )
)
static_assert(
    is_subtype_of(
        tuple[Literal[1], Literal[2], *tuple[int, ...], Literal[9], Literal[10]],
        tuple[Literal[1], *tuple[int, ...], Literal[10]],
    )
)
static_assert(
    is_subtype_of(
        tuple[Literal[1], Literal[2], *tuple[int, ...], Literal[9], Literal[10]],
        tuple[Literal[1], *tuple[int, ...]],
    )
)

static_assert(
    is_subtype_of(
        tuple[Literal[1], Literal[2], *tuple[int, ...], Literal[9], Literal[10]],
        tuple[*tuple[int, ...], Literal[9], Literal[10]],
    )
)
static_assert(
    is_subtype_of(
        tuple[Literal[1], Literal[2], *tuple[int, ...], Literal[9], Literal[10]],
        tuple[*tuple[int, ...], Literal[10]],
    )
)
static_assert(
    is_subtype_of(
        tuple[Literal[1], Literal[2], *tuple[int, ...], Literal[9], Literal[10]],
        tuple[*tuple[int, ...]],
    )
)

static_assert(
    not is_subtype_of(
        tuple[Literal["foo"], *tuple[int, ...]],
        tuple[int, ...],
    )
)
static_assert(
    not is_subtype_of(
        tuple[*tuple[int, ...], Literal["foo"]],
        tuple[int, ...],
    )
)
static_assert(
    not is_subtype_of(
        tuple[Literal[1], Literal[2], *tuple[int, ...], Literal[10]],
        tuple[Literal[1], Literal[2], *tuple[int, ...], Literal[9], Literal[10]],
    )
)
static_assert(
    not is_subtype_of(
        tuple[Literal[1], Literal[2], *tuple[int, ...]],
        tuple[Literal[1], Literal[2], *tuple[int, ...], Literal[9], Literal[10]],
    )
)

static_assert(
    not is_subtype_of(
        tuple[Literal[1], *tuple[int, ...], Literal[9], Literal[10]],
        tuple[Literal[1], Literal[2], *tuple[int, ...], Literal[9], Literal[10]],
    )
)
static_assert(
    not is_subtype_of(
        tuple[Literal[1], *tuple[int, ...], Literal[10]],
        tuple[Literal[1], Literal[2], *tuple[int, ...], Literal[9], Literal[10]],
    )
)
static_assert(
    not is_subtype_of(
        tuple[Literal[1], *tuple[int, ...]],
        tuple[Literal[1], Literal[2], *tuple[int, ...], Literal[9], Literal[10]],
    )
)

static_assert(
    not is_subtype_of(
        tuple[*tuple[int, ...], Literal[9], Literal[10]],
        tuple[Literal[1], Literal[2], *tuple[int, ...], Literal[9], Literal[10]],
    )
)
static_assert(
    not is_subtype_of(
        tuple[*tuple[int, ...], Literal[10]],
        tuple[Literal[1], Literal[2], *tuple[int, ...], Literal[9], Literal[10]],
    )
)
static_assert(
    not is_subtype_of(
        tuple[*tuple[int, ...]],
        tuple[Literal[1], Literal[2], *tuple[int, ...], Literal[9], Literal[10]],
    )
)
```

## Subtyping of the gradual tuple

```toml
[environment]
python-version = "3.12"
```

As a [special case][gradual tuple], `tuple[Any, ...]` is a [gradual][gradual form] tuple type, not
only in the type of its elements, but also in its length.

Its subtyping follows the general rule for subtyping of gradual types.

```py
from typing import Any, Never
from ty_extensions import static_assert
from ty_extensions._internal import is_subtype_of

static_assert(not is_subtype_of(tuple[Any, ...], tuple[Any, ...]))
static_assert(not is_subtype_of(tuple[Any, ...], tuple[Any]))
static_assert(not is_subtype_of(tuple[Any, ...], tuple[Any, Any]))
static_assert(not is_subtype_of(tuple[Any, ...], tuple[int, ...]))
static_assert(not is_subtype_of(tuple[Any, ...], tuple[int]))
static_assert(not is_subtype_of(tuple[Any, ...], tuple[int, int]))
static_assert(is_subtype_of(tuple[Any, ...], tuple[object, ...]))
static_assert(not is_subtype_of(tuple[Never, ...], tuple[Any, ...]))
static_assert(not is_subtype_of(tuple[()], tuple[Any, ...]))
static_assert(not is_subtype_of(tuple[Never], tuple[Any, ...]))
```

Same applies when `tuple[Any, ...]` is unpacked into a mixed tuple.

```py
static_assert(not is_subtype_of(tuple[int, *tuple[Any, ...]], tuple[int, *tuple[Any, ...]]))
static_assert(not is_subtype_of(tuple[int, *tuple[Any, ...]], tuple[Any, ...]))
static_assert(not is_subtype_of(tuple[int, *tuple[Any, ...]], tuple[Any]))
static_assert(not is_subtype_of(tuple[int, *tuple[Any, ...]], tuple[Any, Any]))
static_assert(not is_subtype_of(tuple[int, *tuple[Any, ...]], tuple[int, *tuple[int, ...]]))
static_assert(not is_subtype_of(tuple[int, *tuple[Any, ...]], tuple[int, ...]))
static_assert(not is_subtype_of(tuple[int, *tuple[Any, ...]], tuple[int]))
static_assert(not is_subtype_of(tuple[int, *tuple[Any, ...]], tuple[int, int]))

static_assert(not is_subtype_of(tuple[*tuple[Any, ...], int], tuple[*tuple[Any, ...], int]))
static_assert(not is_subtype_of(tuple[*tuple[Any, ...], int], tuple[Any, ...]))
static_assert(not is_subtype_of(tuple[*tuple[Any, ...], int], tuple[Any]))
static_assert(not is_subtype_of(tuple[*tuple[Any, ...], int], tuple[Any, Any]))
static_assert(not is_subtype_of(tuple[*tuple[Any, ...], int], tuple[*tuple[int, ...], int]))
static_assert(not is_subtype_of(tuple[*tuple[Any, ...], int], tuple[int, ...]))
static_assert(not is_subtype_of(tuple[*tuple[Any, ...], int], tuple[int]))
static_assert(not is_subtype_of(tuple[*tuple[Any, ...], int], tuple[int, int]))

static_assert(not is_subtype_of(tuple[int, *tuple[Any, ...], int], tuple[int, *tuple[Any, ...], int]))
static_assert(not is_subtype_of(tuple[int, *tuple[Any, ...], int], tuple[Any, ...]))
static_assert(not is_subtype_of(tuple[int, *tuple[Any, ...], int], tuple[Any]))
static_assert(not is_subtype_of(tuple[int, *tuple[Any, ...], int], tuple[Any, Any]))
static_assert(not is_subtype_of(tuple[int, *tuple[Any, ...], int], tuple[int, *tuple[int, ...], int]))
static_assert(not is_subtype_of(tuple[int, *tuple[Any, ...], int], tuple[int, ...]))
static_assert(not is_subtype_of(tuple[int, *tuple[Any, ...], int], tuple[int]))
static_assert(not is_subtype_of(tuple[int, *tuple[Any, ...], int], tuple[int, int]))
```

Unbounded homogeneous tuples of a non-Any type are defined to be the _union_ of all tuple lengths,
not the _gradual choice_ of them, so no variable-length tuples are a subtype of _any_ fixed-length
tuple.

```py
static_assert(not is_subtype_of(tuple[int, ...], tuple[Any, ...]))
static_assert(not is_subtype_of(tuple[int, ...], tuple[Any]))
static_assert(not is_subtype_of(tuple[int, ...], tuple[Any, Any]))
static_assert(is_subtype_of(tuple[int, ...], tuple[int, ...]))
static_assert(not is_subtype_of(tuple[int, ...], tuple[int]))
static_assert(not is_subtype_of(tuple[int, ...], tuple[int, int]))

static_assert(not is_subtype_of(tuple[int, *tuple[int, ...]], tuple[int, *tuple[Any, ...]]))
static_assert(not is_subtype_of(tuple[int, *tuple[int, ...]], tuple[Any, ...]))
static_assert(not is_subtype_of(tuple[int, *tuple[int, ...]], tuple[Any]))
static_assert(not is_subtype_of(tuple[int, *tuple[int, ...]], tuple[Any, Any]))
static_assert(is_subtype_of(tuple[int, *tuple[int, ...]], tuple[int, *tuple[int, ...]]))
static_assert(is_subtype_of(tuple[int, *tuple[int, ...]], tuple[int, ...]))
static_assert(not is_subtype_of(tuple[int, *tuple[int, ...]], tuple[int]))
static_assert(not is_subtype_of(tuple[int, *tuple[int, ...]], tuple[int, int]))

static_assert(not is_subtype_of(tuple[*tuple[int, ...], int], tuple[*tuple[Any, ...], int]))
static_assert(not is_subtype_of(tuple[*tuple[int, ...], int], tuple[Any, ...]))
static_assert(not is_subtype_of(tuple[*tuple[int, ...], int], tuple[Any]))
static_assert(not is_subtype_of(tuple[*tuple[int, ...], int], tuple[Any, Any]))
static_assert(is_subtype_of(tuple[*tuple[int, ...], int], tuple[*tuple[int, ...], int]))
static_assert(is_subtype_of(tuple[*tuple[int, ...], int], tuple[int, ...]))
static_assert(not is_subtype_of(tuple[*tuple[int, ...], int], tuple[int]))
static_assert(not is_subtype_of(tuple[*tuple[int, ...], int], tuple[int, int]))

static_assert(not is_subtype_of(tuple[int, *tuple[int, ...], int], tuple[int, *tuple[Any, ...], int]))
static_assert(not is_subtype_of(tuple[int, *tuple[int, ...], int], tuple[Any, ...]))
static_assert(not is_subtype_of(tuple[int, *tuple[int, ...], int], tuple[Any]))
static_assert(not is_subtype_of(tuple[int, *tuple[int, ...], int], tuple[Any, Any]))
static_assert(is_subtype_of(tuple[int, *tuple[int, ...], int], tuple[int, *tuple[int, ...], int]))
static_assert(is_subtype_of(tuple[int, *tuple[int, ...], int], tuple[int, ...]))
static_assert(not is_subtype_of(tuple[int, *tuple[int, ...], int], tuple[int]))
static_assert(not is_subtype_of(tuple[int, *tuple[int, ...], int], tuple[int, int]))
```

## Union types

```py
from ty_extensions import static_assert
from ty_extensions._internal import is_subtype_of
from typing import Literal

class A: ...
class B1(A): ...
class B2(A): ...
class Unrelated1: ...
class Unrelated2: ...

static_assert(is_subtype_of(B1, A))
static_assert(is_subtype_of(B2, A))

# Union on the right hand side
static_assert(is_subtype_of(B1, A | Unrelated1))
static_assert(is_subtype_of(B1, Unrelated1 | A))

static_assert(not is_subtype_of(B1, Unrelated1 | Unrelated2))

# Union on the left hand side
static_assert(is_subtype_of(B1 | B2, A))
static_assert(is_subtype_of(B1 | B2 | A, object))

static_assert(not is_subtype_of(B1 | Unrelated1, A))
static_assert(not is_subtype_of(Unrelated1 | B1, A))

# Union on both sides
static_assert(is_subtype_of(B1 | bool, A | int))
static_assert(is_subtype_of(B1 | bool, int | A))

static_assert(not is_subtype_of(B1 | bool, Unrelated1 | int))
static_assert(not is_subtype_of(B1 | bool, int | Unrelated1))

# Example: Unions of literals
static_assert(is_subtype_of(Literal[1, 2, 3], int))
static_assert(not is_subtype_of(Literal[1, "two", 3], int))
```

## Intersection types

```pyi
from typing_extensions import Literal, LiteralString
from ty_extensions import static_assert
from ty_extensions._internal import is_subtype_of

class A: ...
class B1(A): ...
class B2(A): ...
class C(B1, B2): ...
class Unrelated: ...

static_assert(is_subtype_of(B1, A))
static_assert(is_subtype_of(B2, A))
static_assert(is_subtype_of(C, A))
static_assert(is_subtype_of(C, B1))
static_assert(is_subtype_of(C, B2))

# For complements, the subtyping relation is reversed:
static_assert(is_subtype_of(~A, ~B1))
static_assert(is_subtype_of(~A, ~B2))
static_assert(is_subtype_of(~A, ~C))
static_assert(is_subtype_of(~B1, ~C))
static_assert(is_subtype_of(~B2, ~C))

# The intersection of two types is a subtype of both:
static_assert(is_subtype_of(B1 & B2, B1))
static_assert(is_subtype_of(B1 & B2, B2))
# … and of their common supertype:
static_assert(is_subtype_of(B1 & B2, A))

# A common subtype of two types is a subtype of their intersection:
static_assert(is_subtype_of(C, B1 & B2))
# … but not the other way around:
static_assert(not is_subtype_of(B1 & B2, C))

# "Removing" B1 from A leaves a subtype of A.
static_assert(is_subtype_of(A & ~B1, A))
static_assert(is_subtype_of(A & ~B1, ~B1))

# B1 and B2 are not disjoint, so this is not true:
static_assert(not is_subtype_of(B2, A & ~B1))
# … but for two disjoint subtypes, it is:
static_assert(is_subtype_of(Literal[2], int & ~Literal[1]))

# A and Unrelated are not related, so this is not true:
static_assert(not is_subtype_of(A & ~B1, ~Unrelated))
# … but for a disjoint type like `None`, it is:
static_assert(is_subtype_of(A & ~B1, ~None))

# Complements of types are still subtypes of `object`:
static_assert(is_subtype_of(~A, object))

# More examples:
static_assert(is_subtype_of(type[str], ~None))
static_assert(is_subtype_of(~LiteralString, object))

static_assert(not is_subtype_of(int & ~Literal[2], int & ~Literal[3]))
static_assert(not is_subtype_of(~Literal[2], ~Literal[3]))
static_assert(not is_subtype_of(~Literal[2], ~int))
static_assert(not is_subtype_of(int, ~Literal[3]))
static_assert(not is_subtype_of(Literal[1], int & ~Literal[1]))
```

## Intersections with non-fully-static negated elements

A type can be a _subtype_ of an intersection containing negated elements only if the _top_
materialization of that type is disjoint from the _top_ materialization of all negated elements in
the intersection. This differs from assignability, which should do the disjointness check against
the _bottom_ materialization of the negated elements.

```pyi
from typing_extensions import Any, Never, Sequence
from ty_extensions import static_assert
from ty_extensions._internal import is_subtype_of

# The top materialization of `tuple[Any]` is `tuple[object]`,
# which is disjoint from `tuple[()]` but not `tuple[int]`,
# so `tuple[()]` is a subtype of `~tuple[Any]` but `tuple[int]`
# is not.
static_assert(is_subtype_of(tuple[()], ~tuple[Any]))
static_assert(not is_subtype_of(tuple[int], ~tuple[Any]))
static_assert(not is_subtype_of(tuple[Any], ~tuple[Any]))

# The top materialization of `tuple[Any, ...]` is `tuple[object, ...]`,
# so no tuple type can be considered a subtype of `~tuple[Any, ...]`
static_assert(not is_subtype_of(tuple[()], ~tuple[Any, ...]))
static_assert(not is_subtype_of(tuple[int], ~tuple[Any, ...]))
static_assert(not is_subtype_of(tuple[int, ...], ~tuple[Any, ...]))
static_assert(not is_subtype_of(tuple[object, ...], ~tuple[Any, ...]))
static_assert(not is_subtype_of(tuple[Any, ...], ~tuple[Any, ...]))

# Similarly, the top materialization of `Sequence[Any]` is `Sequence[object]`,
# so no sequence type can be considered a subtype of `~Sequence[Any]`.
static_assert(not is_subtype_of(tuple[()], ~Sequence[Any]))
static_assert(not is_subtype_of(tuple[int], ~Sequence[Any]))
static_assert(not is_subtype_of(tuple[int, ...], ~Sequence[Any]))
static_assert(not is_subtype_of(tuple[object, ...], ~Sequence[Any]))
static_assert(not is_subtype_of(tuple[Any, ...], ~Sequence[Any]))
static_assert(not is_subtype_of(list[Never], ~Sequence[Any]))
static_assert(not is_subtype_of(list[Any], ~Sequence[Any]))
static_assert(not is_subtype_of(list[int], ~Sequence[Any]))
```

## Special types

### `Never`

`Never` is a subtype of all types.

```py
from typing_extensions import Literal, Never
from ty_extensions import AlwaysTruthy, AlwaysFalsy, static_assert
from ty_extensions._internal import is_subtype_of

static_assert(is_subtype_of(Never, Never))
static_assert(is_subtype_of(Never, Literal[True]))
static_assert(is_subtype_of(Never, bool))
static_assert(is_subtype_of(Never, int))
static_assert(is_subtype_of(Never, object))

static_assert(is_subtype_of(Never, AlwaysTruthy))
static_assert(is_subtype_of(Never, AlwaysFalsy))
```

### `AlwaysTruthy` and `AlwaysFalsy`

```toml
[environment]
python-version = "3.11"
```

```pyi
from ty_extensions import AlwaysTruthy, AlwaysFalsy, static_assert
from ty_extensions._internal import is_subtype_of
from typing_extensions import Literal, LiteralString

static_assert(is_subtype_of(Literal[1], AlwaysTruthy))
static_assert(is_subtype_of(Literal[0], AlwaysFalsy))

static_assert(is_subtype_of(AlwaysTruthy, object))
static_assert(is_subtype_of(AlwaysFalsy, object))

static_assert(not is_subtype_of(Literal[1], AlwaysFalsy))
static_assert(not is_subtype_of(Literal[0], AlwaysTruthy))

static_assert(not is_subtype_of(str, AlwaysTruthy))
static_assert(not is_subtype_of(str, AlwaysFalsy))

# TODO: No errors
# error: [static-assert-error]
static_assert(is_subtype_of(bool, Literal[False] | AlwaysTruthy))
# error: [static-assert-error]
static_assert(is_subtype_of(bool, Literal[True] | AlwaysFalsy))
# error: [static-assert-error]
static_assert(is_subtype_of(LiteralString, Literal[""] | AlwaysTruthy))
static_assert(not is_subtype_of(Literal[True] | AlwaysFalsy, Literal[False] | AlwaysTruthy))

# TODO: No errors
# The condition `is_subtype_of(T & U, U)` must still be satisfied after the following transformations:
# `LiteralString & AlwaysTruthy` -> `LiteralString & ~Literal[""]`
# error: [static-assert-error]
static_assert(is_subtype_of(LiteralString & ~Literal[""], AlwaysTruthy))
# error: [static-assert-error]
static_assert(is_subtype_of(LiteralString & ~Literal["", "a"], AlwaysTruthy))
# `LiteralString & ~AlwaysFalsy` -> `LiteralString & ~Literal[""]`
# error: [static-assert-error]
static_assert(is_subtype_of(LiteralString & ~Literal[""], ~AlwaysFalsy))
# error: [static-assert-error]
static_assert(is_subtype_of(LiteralString & ~Literal["", "a"], ~AlwaysFalsy))

class Length2TupleSubclass(tuple[int, str]): ...

static_assert(is_subtype_of(Length2TupleSubclass, AlwaysTruthy))

class EmptyTupleSubclass(tuple[()]): ...

static_assert(is_subtype_of(EmptyTupleSubclass, AlwaysFalsy))

class TupleSubclassWithAtLeastLength2(tuple[int, *tuple[str, ...], bytes]): ...

static_assert(is_subtype_of(TupleSubclassWithAtLeastLength2, AlwaysTruthy))

class UnknownLength(tuple[int, ...]): ...

static_assert(not is_subtype_of(UnknownLength, AlwaysTruthy))
static_assert(not is_subtype_of(UnknownLength, AlwaysFalsy))

class Invalid(tuple[int, str]):
    # TODO: we should emit an error here (Liskov violation)
    def __bool__(self) -> Literal[False]:
        return False

static_assert(is_subtype_of(Invalid, AlwaysFalsy))
```

### `TypeGuard` and `TypeIs`

Fully-static `TypeGuard[...]` and `TypeIs[...]` are subtypes of `bool`.

```py
from ty_extensions import static_assert
from ty_extensions._internal import is_subtype_of
from typing_extensions import TypeGuard, TypeIs

static_assert(is_subtype_of(TypeGuard[str], bool))
static_assert(is_subtype_of(TypeGuard[str], int))
static_assert(is_subtype_of(TypeIs[str], bool))
static_assert(is_subtype_of(TypeIs[str], int))
```

`TypeIs` is invariant. `TypeGuard` is covariant.

```py
from ty_extensions import static_assert
from ty_extensions._internal import is_equivalent_to, is_subtype_of
from typing_extensions import TypeGuard, TypeIs

static_assert(is_subtype_of(TypeGuard[int], TypeGuard[int]))
static_assert(is_subtype_of(TypeGuard[bool], TypeGuard[int]))
static_assert(is_subtype_of(TypeIs[int], TypeIs[int]))
static_assert(is_subtype_of(TypeIs[int], TypeIs[int]))

static_assert(is_subtype_of(TypeGuard[bool], TypeGuard[int]))
static_assert(not is_subtype_of(TypeGuard[int], TypeGuard[bool]))
static_assert(not is_subtype_of(TypeIs[bool], TypeIs[int]))
static_assert(not is_subtype_of(TypeIs[int], TypeIs[bool]))
```

### Module literals

```py
from types import ModuleType
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of
from typing_extensions import assert_type
import typing

assert_type(typing, TypeOf[typing])

static_assert(is_subtype_of(TypeOf[typing], ModuleType))
```

### Slice literals

The type of a slice literal is currently inferred as a specialization of `slice`.

```py
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

# slice's default specialization is slice[Any, Any, Any], which does not participate in subtyping.
static_assert(not is_subtype_of(TypeOf[1:2:3], slice))
static_assert(is_subtype_of(TypeOf[1:2:3], slice[int]))
```

### Special forms

```py
from typing import _SpecialForm, Literal
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

static_assert(is_subtype_of(TypeOf[Literal], _SpecialForm))
static_assert(is_subtype_of(TypeOf[Literal], object))

static_assert(not is_subtype_of(_SpecialForm, TypeOf[Literal]))
```

## Class literal types and `type[…]`

### Basic

```py
from typing import _SpecialForm, Any
from typing_extensions import Literal, assert_type
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

class Meta(type): ...
class HasCustomMetaclass(metaclass=Meta): ...

type LiteralBool = TypeOf[bool]
type LiteralInt = TypeOf[int]
type LiteralStr = TypeOf[str]
type LiteralObject = TypeOf[object]

assert_type(bool, LiteralBool)
assert_type(int, LiteralInt)
assert_type(str, LiteralStr)
assert_type(object, LiteralObject)

# bool

static_assert(is_subtype_of(LiteralBool, LiteralBool))
static_assert(is_subtype_of(LiteralBool, type[bool]))
static_assert(is_subtype_of(LiteralBool, type[int]))
static_assert(is_subtype_of(LiteralBool, type[object]))
static_assert(is_subtype_of(LiteralBool, type))
static_assert(is_subtype_of(LiteralBool, object))

static_assert(not is_subtype_of(LiteralBool, LiteralInt))
static_assert(not is_subtype_of(LiteralBool, LiteralObject))
static_assert(not is_subtype_of(LiteralBool, bool))

static_assert(not is_subtype_of(type, type[bool]))

static_assert(not is_subtype_of(LiteralBool, type[Any]))

# int

static_assert(is_subtype_of(LiteralInt, LiteralInt))
static_assert(is_subtype_of(LiteralInt, type[int]))
static_assert(is_subtype_of(LiteralInt, type[object]))
static_assert(is_subtype_of(LiteralInt, type))
static_assert(is_subtype_of(LiteralInt, object))

static_assert(not is_subtype_of(LiteralInt, LiteralObject))
static_assert(not is_subtype_of(LiteralInt, int))

static_assert(not is_subtype_of(type, type[int]))

static_assert(not is_subtype_of(LiteralInt, type[Any]))

# str

static_assert(is_subtype_of(LiteralStr, type[str]))
static_assert(is_subtype_of(LiteralStr, type))
static_assert(is_subtype_of(LiteralStr, type[object]))

static_assert(not is_subtype_of(type[str], LiteralStr))

static_assert(not is_subtype_of(LiteralStr, type[Any]))

# custom metaclasses

type LiteralHasCustomMetaclass = TypeOf[HasCustomMetaclass]

static_assert(is_subtype_of(LiteralHasCustomMetaclass, Meta))
static_assert(is_subtype_of(Meta, type[object]))
static_assert(is_subtype_of(Meta, type))

static_assert(not is_subtype_of(Meta, type[type]))

static_assert(not is_subtype_of(Meta, type[Any]))

# generics

type LiteralListOfInt = TypeOf[list[int]]

assert_type(list[int], LiteralListOfInt)

static_assert(is_subtype_of(LiteralListOfInt, type))

static_assert(not is_subtype_of(LiteralListOfInt, type[Any]))
```

### Unions of class literals

```py
from typing_extensions import assert_type
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

class Base: ...
class Derived(Base): ...
class Unrelated: ...

type LiteralBase = TypeOf[Base]
type LiteralDerived = TypeOf[Derived]
type LiteralUnrelated = TypeOf[Unrelated]

assert_type(Base, LiteralBase)
assert_type(Derived, LiteralDerived)
assert_type(Unrelated, LiteralUnrelated)

static_assert(is_subtype_of(LiteralBase, type))
static_assert(is_subtype_of(LiteralBase, object))

static_assert(is_subtype_of(LiteralBase, type[Base]))
static_assert(is_subtype_of(LiteralDerived, type[Base]))
static_assert(is_subtype_of(LiteralDerived, type[Derived]))

static_assert(not is_subtype_of(LiteralBase, type[Derived]))
static_assert(is_subtype_of(type[Derived], type[Base]))

static_assert(is_subtype_of(LiteralBase | LiteralUnrelated, type))
static_assert(is_subtype_of(LiteralBase | LiteralUnrelated, object))
```

## Non-fully-static types

A non-fully-static type can be considered a subtype of another type if all possible materializations
of the first type represent sets of values that are a subset of every possible set of values
represented by a materialization of the second type.

```pyi
from ty_extensions import static_assert
from ty_extensions._internal import Unknown, is_subtype_of
from typing_extensions import Any

static_assert(not is_subtype_of(Any, Any))
static_assert(not is_subtype_of(Any, int))
static_assert(not is_subtype_of(int, Any))
static_assert(is_subtype_of(Any, object))
static_assert(not is_subtype_of(object, Any))

static_assert(is_subtype_of(int, Any | int))
static_assert(is_subtype_of(Any & int, int))
static_assert(not is_subtype_of(tuple[int, int], tuple[int, Any]))

class Covariant[T]:
    def get(self) -> T:
        raise NotImplementedError

static_assert(not is_subtype_of(Covariant[Any], Covariant[Any]))
static_assert(not is_subtype_of(Covariant[Any], Covariant[int]))
static_assert(not is_subtype_of(Covariant[int], Covariant[Any]))
static_assert(is_subtype_of(Covariant[Any], Covariant[object]))
static_assert(not is_subtype_of(Covariant[object], Covariant[Any]))

class Contravariant[T]:
    def receive(self, input: T): ...

static_assert(not is_subtype_of(Contravariant[Any], Contravariant[Any]))
static_assert(not is_subtype_of(Contravariant[Any], Contravariant[int]))
static_assert(not is_subtype_of(Contravariant[int], Contravariant[Any]))
static_assert(not is_subtype_of(Contravariant[Any], Contravariant[object]))
static_assert(is_subtype_of(Contravariant[object], Contravariant[Any]))

class Invariant[T]:
    mutable_attribute: T

static_assert(not is_subtype_of(Invariant[Any], Invariant[Any]))
static_assert(not is_subtype_of(Invariant[Any], Invariant[int]))
static_assert(not is_subtype_of(Invariant[int], Invariant[Any]))
static_assert(not is_subtype_of(Invariant[Any], Invariant[object]))
static_assert(not is_subtype_of(Invariant[object], Invariant[Any]))
```

The same for `Unknown`:

```pyi
static_assert(not is_subtype_of(Unknown, Unknown))
static_assert(not is_subtype_of(Unknown, int))
static_assert(not is_subtype_of(int, Unknown))
static_assert(is_subtype_of(Unknown, object))
static_assert(not is_subtype_of(object, Unknown))

static_assert(is_subtype_of(int, Unknown | int))
static_assert(is_subtype_of(Unknown & int, int))
static_assert(not is_subtype_of(tuple[int, int], tuple[int, Unknown]))
```

Instances of classes that inherit `Any` are not subtypes of some other `Arbitrary` class, because
the `Any` they inherit from could materialize to something (e.g. `object`) that is not a subclass of
that class.

Similarly, they are not subtypes of `Any`, because there are possible materializations of `Any` that
would not satisfy the subtype relation.

They are subtypes of `object`.

```pyi
class InheritsAny(Any):
    pass

class Arbitrary:
    pass

static_assert(not is_subtype_of(InheritsAny, Arbitrary))
static_assert(not is_subtype_of(InheritsAny, Any))
static_assert(is_subtype_of(InheritsAny, object))
```

Similar for subclass-of types:

```pyi
static_assert(not is_subtype_of(type[Any], type[Any]))
static_assert(not is_subtype_of(type[object], type[Any]))
static_assert(not is_subtype_of(type[Any], type[Arbitrary]))
static_assert(is_subtype_of(type[Any], type[object]))
```

A covariant specialization whose argument is a recursive alias remains a subtype of the same
specialization with `object`. A gradual invariant branch must not cause recursive materialization to
unfold indefinitely.

```pyi
type RecursiveGradual = Covariant[RecursiveGradual] | Invariant[Any]

static_assert(is_subtype_of(Covariant[RecursiveGradual], Covariant[object]))
```

## Generic protocol materializations

Every gradual type is a supertype of its bottom materialization and a subtype of its top
materialization. Here, we check this for generic protocols:

```py
from typing import Any, Protocol
from ty_extensions import Bottom, Top, static_assert
from ty_extensions._internal import is_subtype_of

class Unbounded[T](Protocol):
    def read(self) -> T: ...
    def other(self) -> Any: ...

static_assert(is_subtype_of(Unbounded[Any], Top[Unbounded[Any]]))
static_assert(is_subtype_of(Bottom[Unbounded[Any]], Unbounded[Any]))
static_assert(is_subtype_of(Bottom[Unbounded[Any]], Top[Unbounded[Any]]))
static_assert(not is_subtype_of(Unbounded[Any], Bottom[Unbounded[Any]]))
static_assert(not is_subtype_of(Top[Unbounded[Any]], Unbounded[Any]))
static_assert(not is_subtype_of(Top[Unbounded[Any]], Bottom[Unbounded[Any]]))
```

The same relations hold when the type parameter has a bound:

```py
class Bounded[T: str](Protocol):
    def read(self) -> T: ...
    def other(self) -> Any: ...

static_assert(is_subtype_of(Bounded[Any], Top[Bounded[Any]]))
static_assert(is_subtype_of(Bottom[Bounded[Any]], Bounded[Any]))
static_assert(is_subtype_of(Bottom[Bounded[Any]], Top[Bounded[Any]]))
static_assert(not is_subtype_of(Bounded[Any], Bottom[Bounded[Any]]))
static_assert(not is_subtype_of(Top[Bounded[Any]], Bounded[Any]))
static_assert(not is_subtype_of(Top[Bounded[Any]], Bottom[Bounded[Any]]))
```

These relations also hold between distinct protocols with the same members:

```py
class EquivalentBounded[T: str](Protocol):
    def read(self) -> T: ...
    def other(self) -> Any: ...

static_assert(is_subtype_of(Bounded[Any], Top[EquivalentBounded[Any]]))
static_assert(is_subtype_of(Bottom[Bounded[Any]], EquivalentBounded[Any]))
static_assert(is_subtype_of(Bottom[Bounded[Any]], Top[EquivalentBounded[Any]]))
static_assert(not is_subtype_of(Bounded[Any], Bottom[EquivalentBounded[Any]]))
static_assert(not is_subtype_of(Top[Bounded[Any]], EquivalentBounded[Any]))
static_assert(not is_subtype_of(Top[Bounded[Any]], Bottom[EquivalentBounded[Any]]))
```

The same relations also hold when the type parameter has constraints:

```py
class Constrained[T: (str, bytes)](Protocol):
    def read(self) -> T: ...
    def other(self) -> Any: ...

static_assert(is_subtype_of(Constrained[Any], Top[Constrained[Any]]))
static_assert(is_subtype_of(Bottom[Constrained[Any]], Constrained[Any]))
static_assert(is_subtype_of(Bottom[Constrained[Any]], Top[Constrained[Any]]))
static_assert(not is_subtype_of(Constrained[Any], Bottom[Constrained[Any]]))
static_assert(not is_subtype_of(Top[Constrained[Any]], Constrained[Any]))
static_assert(not is_subtype_of(Top[Constrained[Any]], Bottom[Constrained[Any]]))
static_assert(not is_subtype_of(Constrained[str], Top[Constrained[bytes]]))
```

A bound also limits the parameter type of a contravariant protocol. The same structural relations
hold between distinct protocols with this method:

```py
class Writer[T: str](Protocol):
    def write(self, value: T) -> None: ...

class EquivalentWriter[T: str](Protocol):
    def write(self, value: T) -> None: ...

static_assert(is_subtype_of(Writer[Any], Top[EquivalentWriter[Any]]))
static_assert(is_subtype_of(Bottom[Writer[Any]], EquivalentWriter[Any]))
static_assert(is_subtype_of(Bottom[Writer[Any]], Top[EquivalentWriter[Any]]))
static_assert(not is_subtype_of(Writer[Any], Bottom[EquivalentWriter[Any]]))
static_assert(not is_subtype_of(Top[Writer[Any]], EquivalentWriter[Any]))
static_assert(not is_subtype_of(Top[Writer[Any]], Bottom[EquivalentWriter[Any]]))
```

Constraints also limit both the read and write types of a mutable attribute. These protocols are
invariant, and their structural relations still respect the materialization directions:

```py
class Cell[T: (str, bytes)](Protocol):
    value: T

class EquivalentCell[T: (str, bytes)](Protocol):
    value: T

static_assert(is_subtype_of(Cell[Any], Top[EquivalentCell[Any]]))
static_assert(is_subtype_of(Bottom[Cell[Any]], EquivalentCell[Any]))
static_assert(is_subtype_of(Bottom[Cell[Any]], Top[EquivalentCell[Any]]))
static_assert(not is_subtype_of(Cell[Any], Bottom[EquivalentCell[Any]]))
static_assert(not is_subtype_of(Top[Cell[Any]], EquivalentCell[Any]))
static_assert(not is_subtype_of(Top[Cell[Any]], Bottom[EquivalentCell[Any]]))
```

If a class inherits from the protocol explicitly, we treat it as a subtype, even if it has invalid
overrides:

```py
class InvalidOverride(Bounded[str]):
    # TODO: this should be an invalid-override error (https://github.com/astral-sh/ty/issues/2156)
    read = None

static_assert(is_subtype_of(InvalidOverride, Bounded[str]))
static_assert(is_subtype_of(InvalidOverride, Top[Bounded[str]]))
static_assert(is_subtype_of(InvalidOverride, Top[Bounded[Any]]))
static_assert(not is_subtype_of(InvalidOverride, Bottom[Bounded[str]]))
static_assert(not is_subtype_of(InvalidOverride, Bottom[Bounded[Any]]))
static_assert(not is_subtype_of(InvalidOverride, Top[EquivalentBounded[Any]]))
```

## Callable

The general principle is that a callable type is a subtype of another if it's more flexible in what
it accepts and more specific in what it returns.

References:

- <https://typing.python.org/en/latest/spec/callables.html#assignability-rules-for-callables>
- <https://typing.python.org/en/latest/spec/callables.html#assignment>

### Return type

Return types are covariant.

```py
from typing import Callable
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

static_assert(is_subtype_of(Callable[[], int], Callable[[], float]))
static_assert(not is_subtype_of(Callable[[], float], Callable[[], int]))
```

### Optional return type

```py
from typing import Callable
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

flag: bool = True

def optional_return_type() -> int | None:
    if flag:
        return 1
    return None

def required_return_type() -> int:
    return 1

static_assert(not is_subtype_of(TypeOf[optional_return_type], TypeOf[required_return_type]))
# TypeOf[some_function] is a singleton function-literal type,  not a general callable type
static_assert(not is_subtype_of(TypeOf[required_return_type], TypeOf[optional_return_type]))
static_assert(is_subtype_of(TypeOf[optional_return_type], Callable[[], int | None]))
```

### Parameter types

Parameter types are contravariant.

#### Positional-only

```py
from typing import Callable
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, TypeOf, is_subtype_of

def float_param(a: float, /) -> None: ...
def int_param(a: int, /) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[float_param], RegularCallableTypeOf[int_param]))
static_assert(not is_subtype_of(RegularCallableTypeOf[int_param], RegularCallableTypeOf[float_param]))

static_assert(is_subtype_of(TypeOf[int_param], Callable[[int], None]))
static_assert(is_subtype_of(TypeOf[float_param], Callable[[float], None]))

static_assert(not is_subtype_of(Callable[[int], None], TypeOf[int_param]))
static_assert(not is_subtype_of(Callable[[float], None], TypeOf[float_param]))
```

Parameter name is not required to be the same for positional-only parameters at the same position:

```py
def int_param_different_name(b: int, /) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[int_param], RegularCallableTypeOf[int_param_different_name]))
static_assert(is_subtype_of(RegularCallableTypeOf[int_param_different_name], RegularCallableTypeOf[int_param]))
```

Multiple positional-only parameters are checked in order:

```py
def multi_param1(a: float, b: int, c: str, /) -> None: ...
def multi_param2(b: int, c: bool, a: str, /) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[multi_param1], RegularCallableTypeOf[multi_param2]))
static_assert(not is_subtype_of(RegularCallableTypeOf[multi_param2], RegularCallableTypeOf[multi_param1]))

static_assert(is_subtype_of(TypeOf[multi_param1], Callable[[float, int, str], None]))

static_assert(not is_subtype_of(Callable[[float, int, str], None], TypeOf[multi_param1]))
```

#### Positional-only with default value

If the parameter has a default value, it's treated as optional. This means that the parameter at the
corresponding position in the supertype does not need to have a default value.

```py
from typing import Callable
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, TypeOf, is_subtype_of

def float_with_default(a: float = 1, /) -> None: ...
def int_with_default(a: int = 1, /) -> None: ...
def int_without_default(a: int, /) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[float_with_default], RegularCallableTypeOf[int_with_default]))
static_assert(not is_subtype_of(RegularCallableTypeOf[int_with_default], RegularCallableTypeOf[float_with_default]))

static_assert(is_subtype_of(RegularCallableTypeOf[int_with_default], RegularCallableTypeOf[int_without_default]))
static_assert(not is_subtype_of(RegularCallableTypeOf[int_without_default], RegularCallableTypeOf[int_with_default]))

static_assert(is_subtype_of(TypeOf[int_with_default], Callable[[int], None]))
static_assert(is_subtype_of(TypeOf[int_with_default], Callable[[], None]))
static_assert(is_subtype_of(TypeOf[float_with_default], Callable[[float], None]))

static_assert(not is_subtype_of(Callable[[int], None], TypeOf[int_with_default]))
static_assert(not is_subtype_of(Callable[[float], None], TypeOf[float_with_default]))
```

As the parameter itself is optional, it can be omitted in the supertype:

```py
def empty() -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[int_with_default], RegularCallableTypeOf[empty]))
static_assert(not is_subtype_of(RegularCallableTypeOf[int_without_default], RegularCallableTypeOf[empty]))
static_assert(not is_subtype_of(RegularCallableTypeOf[empty], RegularCallableTypeOf[int_with_default]))
```

The subtype can include any number of positional-only parameters as long as they have the default
value:

```py
def multi_param(a: float = 1, b: int = 2, c: str = "3", /) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[multi_param], RegularCallableTypeOf[empty]))
static_assert(not is_subtype_of(RegularCallableTypeOf[empty], RegularCallableTypeOf[multi_param]))
```

#### Positional-only with other kinds

If a parameter is declared as positional-only, then the corresponding parameter in the supertype
cannot be any other parameter kind.

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of

def positional_only(a: int, /) -> None: ...
def standard(a: int) -> None: ...
def keyword_only(*, a: int) -> None: ...
def variadic(*a: int) -> None: ...
def keyword_variadic(**a: int) -> None: ...

static_assert(not is_subtype_of(RegularCallableTypeOf[positional_only], RegularCallableTypeOf[standard]))
static_assert(not is_subtype_of(RegularCallableTypeOf[positional_only], RegularCallableTypeOf[keyword_only]))
static_assert(not is_subtype_of(RegularCallableTypeOf[positional_only], RegularCallableTypeOf[variadic]))
static_assert(not is_subtype_of(RegularCallableTypeOf[positional_only], RegularCallableTypeOf[keyword_variadic]))
```

#### Standard

A standard parameter is either a positional or a keyword parameter.

Unlike positional-only parameters, standard parameters should have the same name in the subtype.

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of

def int_param_a(a: int) -> None: ...
def int_param_b(b: int) -> None: ...

static_assert(not is_subtype_of(RegularCallableTypeOf[int_param_a], RegularCallableTypeOf[int_param_b]))
static_assert(not is_subtype_of(RegularCallableTypeOf[int_param_b], RegularCallableTypeOf[int_param_a]))
```

Apart from the name, it behaves the same as positional-only parameters.

```py
def float_param(a: float) -> None: ...
def int_param(a: int) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[float_param], RegularCallableTypeOf[int_param]))
static_assert(not is_subtype_of(RegularCallableTypeOf[int_param], RegularCallableTypeOf[float_param]))
```

With the same rules for default values as well.

```py
def float_with_default(a: float = 1) -> None: ...
def int_with_default(a: int = 1) -> None: ...
def empty() -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[float_with_default], RegularCallableTypeOf[int_with_default]))
static_assert(not is_subtype_of(RegularCallableTypeOf[int_with_default], RegularCallableTypeOf[float_with_default]))

static_assert(is_subtype_of(RegularCallableTypeOf[int_with_default], RegularCallableTypeOf[int_param]))
static_assert(not is_subtype_of(RegularCallableTypeOf[int_param], RegularCallableTypeOf[int_with_default]))

static_assert(is_subtype_of(RegularCallableTypeOf[int_with_default], RegularCallableTypeOf[empty]))
static_assert(not is_subtype_of(RegularCallableTypeOf[empty], RegularCallableTypeOf[int_with_default]))
```

Multiple standard parameters are checked in order along with their names:

```py
def multi_param1(a: float, b: int, c: str) -> None: ...
def multi_param2(a: int, b: bool, c: str) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[multi_param1], RegularCallableTypeOf[multi_param2]))
static_assert(not is_subtype_of(RegularCallableTypeOf[multi_param2], RegularCallableTypeOf[multi_param1]))
```

The subtype can include as many standard parameters as long as they have the default value:

```py
def multi_param_default(a: float = 1, b: int = 2, c: str = "s") -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[multi_param_default], RegularCallableTypeOf[empty]))
static_assert(not is_subtype_of(RegularCallableTypeOf[empty], RegularCallableTypeOf[multi_param_default]))
```

#### Standard with keyword-only

A keyword-only parameter in the supertype can be substituted with the corresponding standard
parameter in the subtype with the same name. This is because a standard parameter is more flexible
than a keyword-only parameter.

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of

def standard_a(a: int) -> None: ...
def keyword_b(*, b: int) -> None: ...

# The name of the parameters are different
static_assert(not is_subtype_of(RegularCallableTypeOf[standard_a], RegularCallableTypeOf[keyword_b]))

def standard_float(a: float) -> None: ...
def keyword_int(*, a: int) -> None: ...

# Here, the name of the parameters are the same
static_assert(is_subtype_of(RegularCallableTypeOf[standard_float], RegularCallableTypeOf[keyword_int]))

def standard_with_default(a: int = 1) -> None: ...
def keyword_with_default(*, a: int = 1) -> None: ...
def empty() -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[standard_with_default], RegularCallableTypeOf[keyword_with_default]))
static_assert(is_subtype_of(RegularCallableTypeOf[standard_with_default], RegularCallableTypeOf[empty]))
```

The position of the keyword-only parameters does not matter:

```py
def multi_standard(a: float, b: int, c: str) -> None: ...
def multi_keyword(*, b: bool, c: str, a: int) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[multi_standard], RegularCallableTypeOf[multi_keyword]))
```

#### Standard with positional-only

A positional-only parameter in the supertype can be substituted with the corresponding standard
parameter in the subtype at the same position. This is because a standard parameter is more flexible
than a positional-only parameter.

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of

def standard_a(a: int) -> None: ...
def positional_b(b: int, /) -> None: ...

# The names are not important in this context
static_assert(is_subtype_of(RegularCallableTypeOf[standard_a], RegularCallableTypeOf[positional_b]))

def standard_float(a: float) -> None: ...
def positional_int(a: int, /) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[standard_float], RegularCallableTypeOf[positional_int]))

def standard_with_default(a: int = 1) -> None: ...
def positional_with_default(a: int = 1, /) -> None: ...
def empty() -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[standard_with_default], RegularCallableTypeOf[positional_with_default]))
static_assert(is_subtype_of(RegularCallableTypeOf[standard_with_default], RegularCallableTypeOf[empty]))
```

The position of the positional-only parameters matter:

```py
def multi_standard(a: float, b: int, c: str) -> None: ...
def multi_positional1(b: int, c: bool, a: str, /) -> None: ...

# Here, the type of the parameter `a` makes the subtype relation invalid
def multi_positional2(b: int, a: float, c: str, /) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[multi_standard], RegularCallableTypeOf[multi_positional1]))
static_assert(not is_subtype_of(RegularCallableTypeOf[multi_standard], RegularCallableTypeOf[multi_positional2]))
```

#### Standard with variadic

A variadic or keyword-variadic parameter in the supertype cannot be substituted with a standard
parameter in the subtype.

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of

def standard(a: int) -> None: ...
def variadic(*a: int) -> None: ...
def keyword_variadic(**a: int) -> None: ...

static_assert(not is_subtype_of(RegularCallableTypeOf[standard], RegularCallableTypeOf[variadic]))
static_assert(not is_subtype_of(RegularCallableTypeOf[standard], RegularCallableTypeOf[keyword_variadic]))
```

#### Variadic

The name of the variadic parameter does not need to be the same in the subtype.

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of

def variadic_float(*args2: float) -> None: ...
def variadic_int(*args1: int) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[variadic_float], RegularCallableTypeOf[variadic_int]))
static_assert(not is_subtype_of(RegularCallableTypeOf[variadic_int], RegularCallableTypeOf[variadic_float]))
```

The variadic parameter does not need to be present in the supertype:

```py
def empty() -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[variadic_int], RegularCallableTypeOf[empty]))
static_assert(not is_subtype_of(RegularCallableTypeOf[empty], RegularCallableTypeOf[variadic_int]))
```

#### Variadic with positional-only

If the subtype has a variadic parameter then any unmatched positional-only parameter from the
supertype should be checked against the variadic parameter.

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of

def variadic(a: int, /, *args: float) -> None: ...

# Here, the parameter `b` and `c` are unmatched
def positional_only(a: int, b: float, c: int, /) -> None: ...

# Here, the parameter `b` is unmatched and there's also a variadic parameter
def positional_variadic(a: int, b: float, /, *args: int) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[variadic], RegularCallableTypeOf[positional_only]))
static_assert(is_subtype_of(RegularCallableTypeOf[variadic], RegularCallableTypeOf[positional_variadic]))
```

#### Variadic with an unpacked positional suffix

A variadic positional parameter must accept both the unpacked elements and any fixed positional
suffix in the supertype.

```py
from typing import Callable, Never, Unpack, cast
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of

def accepts_objects(*args: object) -> None: ...
def accepts_strings_or_none(*args: str | None) -> None: ...
def accepts_strings(*args: str) -> None: ...

static_assert(
    is_subtype_of(
        RegularCallableTypeOf[accepts_objects],
        Callable[[Unpack[tuple[str, ...]], None], None],
    )
)
static_assert(
    is_subtype_of(
        RegularCallableTypeOf[accepts_strings_or_none],
        Callable[[Unpack[tuple[str, ...]], None], None],
    )
)
static_assert(
    not is_subtype_of(
        RegularCallableTypeOf[accepts_strings],
        Callable[[Unpack[tuple[str, ...]], None], None],
    )
)
```

A required suffix can align with a longer suffix or an equivalent positional prefix when all the
unpacked elements have the same type.

```py
def requires_one_integer(*args: *tuple[*tuple[int, ...], int]) -> None: ...

type OneOrMoreIntegers = RegularCallableTypeOf[requires_one_integer]

static_assert(is_subtype_of(OneOrMoreIntegers, Callable[[*tuple[int, ...], int, int], None]))
static_assert(is_subtype_of(OneOrMoreIntegers, Callable[[int, *tuple[int, ...]], None]))
```

A type alias for the variadic element does not prevent the required suffix from matching.

```py
type Integer = int

def requires_one_aliased_integer(*args: *tuple[*tuple[Integer, ...], int]) -> None: ...

type AliasedIntegers = RegularCallableTypeOf[requires_one_aliased_integer]

static_assert(is_subtype_of(AliasedIntegers, Callable[[int, *tuple[int, ...]], None]))
```

A longer suffix is aligned from the end when its other elements fit the source variadic parameter.

```py
def requires_string_suffix(*args: *tuple[*tuple[object, ...], str]) -> None: ...
def requires_string_after_integers(*args: *tuple[*tuple[int, ...], str]) -> None: ...

type StringSuffix = RegularCallableTypeOf[requires_string_suffix]
type IntegerStringSuffix = RegularCallableTypeOf[requires_string_after_integers]

static_assert(is_subtype_of(StringSuffix, Callable[[*tuple[object, ...], int, str], None]))
static_assert(is_subtype_of(IntegerStringSuffix, Callable[[*tuple[int, ...], int, str], None]))
```

A named positional prefix cannot make a callback with a required unpacked suffix compatible with a
target that accepts no positional arguments.

```py
def named_prefix_and_suffix(name: int, *args: *tuple[*tuple[int, ...], int]) -> None: ...
def accepts_no_positional_arguments() -> None: ...

static_assert(
    not is_subtype_of(
        RegularCallableTypeOf[named_prefix_and_suffix],
        RegularCallableTypeOf[accepts_no_positional_arguments],
    )
)
```

A positional parameter cannot also be filled by a target keyword argument.

```py
def occupies_keyword(a: int, *args: int, **kwargs: int) -> None: ...
def accepts_keyword(*args: *tuple[*tuple[int, ...], int], **kwargs: int) -> None: ...

type OccupiesKeyword = RegularCallableTypeOf[occupies_keyword]
type AcceptsKeyword = RegularCallableTypeOf[accepts_keyword]

static_assert(not is_subtype_of(OccupiesKeyword, AcceptsKeyword))
```

An uninhabited keyword parameter cannot collide with an occupied positional parameter.

```py
type Bottom = Never

def rejects_keywords(*args: *tuple[*tuple[int, ...], int], **kwargs: Bottom) -> None: ...
def rejects_named_keyword(*args: *tuple[*tuple[int, ...], int], a: Never = cast(Never, 0)) -> None: ...

static_assert(is_subtype_of(OccupiesKeyword, RegularCallableTypeOf[rejects_keywords]))
static_assert(is_subtype_of(OccupiesKeyword, RegularCallableTypeOf[rejects_named_keyword]))
```

Variadic target keywords must be compatible with optional source keyword-only parameters unless an
occupied target prefix prevents the corresponding name from being passed.

```py
def optional_keyword_source(*args: object, flag: int = 0, **kwargs: str) -> None: ...
def unprotected_keyword_target(*args: *tuple[*tuple[int, ...], int], **kwargs: str) -> None: ...
def protected_keyword_target(flag: int, *args: *tuple[*tuple[int, ...], int], **kwargs: str) -> None: ...

static_assert(
    not is_subtype_of(
        RegularCallableTypeOf[optional_keyword_source],
        RegularCallableTypeOf[unprotected_keyword_target],
    )
)
static_assert(
    is_subtype_of(
        RegularCallableTypeOf[optional_keyword_source],
        RegularCallableTypeOf[protected_keyword_target],
    )
)
```

Passing a target argument positionally cannot satisfy a required source keyword-only parameter. A
required target keyword-only parameter with the same name does satisfy it.

```py
def requires_named_keyword(*args: int, a: int) -> None: ...
def positional_keyword_target(a: int, *args: *tuple[*tuple[int, ...], int]) -> None: ...
def required_keyword_target(*args: *tuple[*tuple[int, ...], int], a: int) -> None: ...

static_assert(
    not is_subtype_of(
        RegularCallableTypeOf[requires_named_keyword],
        RegularCallableTypeOf[positional_keyword_target],
    )
)
static_assert(
    is_subtype_of(
        RegularCallableTypeOf[requires_named_keyword],
        RegularCallableTypeOf[required_keyword_target],
    )
)
```

The same mismatch produces an assignment diagnostic when the target signature is used as an
annotation.

```py
type PositionalKeywordTarget = RegularCallableTypeOf[positional_keyword_target]

# error: [invalid-assignment]
callback: PositionalKeywordTarget = requires_named_keyword
```

A positional-only target prefix cannot prevent variadic keywords from colliding with an occupied
source parameter. A matching positional-or-keyword target prefix does prevent that collision.

```py
def unprotected_positional_prefix(a: int, /, *args: *tuple[*tuple[int, ...], int], **kwargs: int) -> None: ...
def protected_positional_prefix(a: int, *args: *tuple[*tuple[int, ...], int], **kwargs: int) -> None: ...

static_assert(not is_subtype_of(OccupiesKeyword, RegularCallableTypeOf[unprotected_positional_prefix]))
static_assert(is_subtype_of(OccupiesKeyword, RegularCallableTypeOf[protected_positional_prefix]))
```

Equivalent empty or fixed-length unpacked parameters are compatible, but cannot be reused for
additional positional arguments.

```py
def accepts_no_arguments(*args: Unpack[tuple[()]]) -> None: ...
def accepts_one_integer(*args: Unpack[tuple[int]]) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[accepts_no_arguments], Callable[[Unpack[tuple[()]]], None]))
static_assert(is_subtype_of(RegularCallableTypeOf[accepts_one_integer], Callable[[Unpack[tuple[int]]], None]))
static_assert(
    not is_subtype_of(
        RegularCallableTypeOf[accepts_no_arguments],
        Callable[[int, Unpack[tuple[str, ...]], None], None],
    )
)
static_assert(
    not is_subtype_of(
        RegularCallableTypeOf[accepts_no_arguments],
        Callable[[Unpack[tuple[str, ...]], None], None],
    )
)
static_assert(
    not is_subtype_of(
        RegularCallableTypeOf[accepts_one_integer],
        Callable[[int, Unpack[tuple[str, ...]], None], None],
    )
)
static_assert(
    not is_subtype_of(
        RegularCallableTypeOf[accepts_one_integer],
        Callable[[Unpack[tuple[tuple[int], ...]], tuple[int]], None],
    )
)
```

#### Variadic with other kinds

Variadic parameter in a subtype can only be used to match against an unmatched positional-only
parameters from the supertype, not any other parameter kind.

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of, is_assignable_to

def variadic(*args: int) -> None: ...

# Both positional-only parameters are unmatched so uses the variadic parameter but the other
# parameter `c` remains and cannot be matched.
def standard(a: int, b: float, /, c: int) -> None: ...

# Similarly, for other kinds
def keyword_only(a: int, /, *, b: int) -> None: ...
def keyword_variadic(a: int, /, **kwargs: int) -> None: ...

static_assert(not is_subtype_of(RegularCallableTypeOf[variadic], RegularCallableTypeOf[standard]))
static_assert(not is_subtype_of(RegularCallableTypeOf[variadic], RegularCallableTypeOf[keyword_only]))
static_assert(not is_subtype_of(RegularCallableTypeOf[variadic], RegularCallableTypeOf[keyword_variadic]))
```

But, there are special cases when matching against standard parameters. This is due to the fact that
a standard parameter can be passed as a positional or keyword parameter. This means that the
subtyping relation needs to consider both cases.

```py
def variadic_keyword(*args: int, **kwargs: int) -> None: ...
def standard_int(a: int) -> None: ...
def standard_float(a: float) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[variadic_keyword], RegularCallableTypeOf[standard_int]))
static_assert(not is_subtype_of(RegularCallableTypeOf[variadic_keyword], RegularCallableTypeOf[standard_float]))
```

If the type of either the variadic or keyword-variadic parameter is not a supertype of the standard
parameter, then the subtyping relation is invalid.

```py
def variadic_bool(*args: bool, **kwargs: int) -> None: ...
def keyword_variadic_bool(*args: int, **kwargs: bool) -> None: ...

static_assert(not is_subtype_of(RegularCallableTypeOf[variadic_bool], RegularCallableTypeOf[standard_int]))
static_assert(not is_subtype_of(RegularCallableTypeOf[keyword_variadic_bool], RegularCallableTypeOf[standard_int]))
```

The standard parameter can follow a variadic parameter in the subtype.

```py
def standard_variadic_int(a: int, *args: int) -> None: ...
def standard_variadic_float(a: int, *args: float) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[variadic_keyword], RegularCallableTypeOf[standard_variadic_int]))
static_assert(not is_subtype_of(RegularCallableTypeOf[variadic_keyword], RegularCallableTypeOf[standard_variadic_float]))
```

An optional keyword-only parameter with the same name accepts the keyword form of the call. The
positional form passes its argument to `*args` and leaves that keyword-only parameter unset.

```py
def variadic_a(*args: int, a: int = 0) -> None: ...
def required_a(*args: int, a: int) -> None: ...
def variadic_b(*args: int, b: int) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[variadic_a], RegularCallableTypeOf[standard_int]))
static_assert(not is_subtype_of(RegularCallableTypeOf[required_a], RegularCallableTypeOf[standard_int]))
# The parameter name is different
static_assert(not is_subtype_of(RegularCallableTypeOf[variadic_b], RegularCallableTypeOf[standard_int]))
```

A variadic positional parameter alone cannot match a positional-or-keyword parameter because
variadic positional parameters can only be called positionally.

```py
def only_variadic(*args: int) -> None: ...

static_assert(not is_subtype_of(RegularCallableTypeOf[only_variadic], RegularCallableTypeOf[standard_int]))
static_assert(not is_assignable_to(RegularCallableTypeOf[only_variadic], RegularCallableTypeOf[standard_int]))
```

#### Keyword-only

For keyword-only parameters, the name should be the same:

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of

def keyword_int(*, a: int) -> None: ...
def keyword_float(*, a: float) -> None: ...
def keyword_b(*, b: int) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[keyword_float], RegularCallableTypeOf[keyword_int]))
static_assert(not is_subtype_of(RegularCallableTypeOf[keyword_int], RegularCallableTypeOf[keyword_float]))
static_assert(not is_subtype_of(RegularCallableTypeOf[keyword_int], RegularCallableTypeOf[keyword_b]))
```

But, the order of the keyword-only parameters is not required to be the same:

```py
def keyword_ab(*, a: float, b: float) -> None: ...
def keyword_ba(*, b: int, a: int) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[keyword_ab], RegularCallableTypeOf[keyword_ba]))
static_assert(not is_subtype_of(RegularCallableTypeOf[keyword_ba], RegularCallableTypeOf[keyword_ab]))
```

#### Keyword-only with default

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of

def float_with_default(*, a: float = 1) -> None: ...
def int_with_default(*, a: int = 1) -> None: ...
def int_keyword(*, a: int) -> None: ...
def empty() -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[float_with_default], RegularCallableTypeOf[int_with_default]))
static_assert(not is_subtype_of(RegularCallableTypeOf[int_with_default], RegularCallableTypeOf[float_with_default]))

static_assert(is_subtype_of(RegularCallableTypeOf[int_with_default], RegularCallableTypeOf[int_keyword]))
static_assert(not is_subtype_of(RegularCallableTypeOf[int_keyword], RegularCallableTypeOf[int_with_default]))

static_assert(is_subtype_of(RegularCallableTypeOf[int_with_default], RegularCallableTypeOf[empty]))
static_assert(not is_subtype_of(RegularCallableTypeOf[empty], RegularCallableTypeOf[int_with_default]))
```

Keyword-only parameters with default values can be mixed with the ones without default values in any
order:

```py
# A keyword-only parameter with a default value follows the one without a default value (it's valid)
def mixed(*, b: int = 1, a: int) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[mixed], RegularCallableTypeOf[int_keyword]))
static_assert(not is_subtype_of(RegularCallableTypeOf[int_keyword], RegularCallableTypeOf[mixed]))
```

#### Keyword-only with standard

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of

def keywords1(*, a: int, b: int) -> None: ...
def standard(b: float, a: float) -> None: ...

static_assert(not is_subtype_of(RegularCallableTypeOf[keywords1], RegularCallableTypeOf[standard]))
static_assert(is_subtype_of(RegularCallableTypeOf[standard], RegularCallableTypeOf[keywords1]))
```

The subtype can include additional standard parameters as long as it has the default value:

```py
def standard_with_default(b: float, a: float, c: float = 1) -> None: ...
def standard_without_default(b: float, a: float, c: float) -> None: ...

static_assert(not is_subtype_of(RegularCallableTypeOf[standard_without_default], RegularCallableTypeOf[keywords1]))
static_assert(is_subtype_of(RegularCallableTypeOf[standard_with_default], RegularCallableTypeOf[keywords1]))
```

Here, we mix keyword-only parameters with standard parameters:

```py
def keywords2(*, a: int, c: int, b: int) -> None: ...
def mixed(b: float, a: float, *, c: float) -> None: ...

static_assert(not is_subtype_of(RegularCallableTypeOf[keywords2], RegularCallableTypeOf[mixed]))
static_assert(is_subtype_of(RegularCallableTypeOf[mixed], RegularCallableTypeOf[keywords2]))
```

But, we shouldn't consider any unmatched positional-only parameters:

```py
def mixed_positional(b: float, /, a: float, *, c: float) -> None: ...

static_assert(not is_subtype_of(RegularCallableTypeOf[mixed_positional], RegularCallableTypeOf[keywords2]))
```

But, an unmatched variadic parameter is still valid:

```py
def mixed_variadic(*args: float, a: float, b: float, c: float, **kwargs: float) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[mixed_variadic], RegularCallableTypeOf[keywords2]))
```

#### Keyword-variadic

The name of the keyword-variadic parameter does not need to be the same in the subtype.

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of

def kwargs_float(**kwargs2: float) -> None: ...
def kwargs_int(**kwargs1: int) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[kwargs_float], RegularCallableTypeOf[kwargs_int]))
static_assert(not is_subtype_of(RegularCallableTypeOf[kwargs_int], RegularCallableTypeOf[kwargs_float]))
```

A variadic parameter can be added in a subtype, since callers can omit it:

```py
def empty() -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[kwargs_int], RegularCallableTypeOf[empty]))
static_assert(not is_subtype_of(RegularCallableTypeOf[empty], RegularCallableTypeOf[kwargs_int]))
```

A positional parameter with default can also be added to the subtype, since callers can omit it:

```py
def positional_with_default(x: int = 0) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[positional_with_default], RegularCallableTypeOf[empty]))
static_assert(not is_subtype_of(RegularCallableTypeOf[empty], RegularCallableTypeOf[positional_with_default]))

def positional_with_default_and_kwargs(x: int = 0, **kwargs: int) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[positional_with_default_and_kwargs], RegularCallableTypeOf[empty]))
static_assert(not is_subtype_of(RegularCallableTypeOf[empty], RegularCallableTypeOf[positional_with_default_and_kwargs]))

static_assert(is_subtype_of(RegularCallableTypeOf[positional_with_default_and_kwargs], RegularCallableTypeOf[kwargs_int]))
static_assert(not is_subtype_of(RegularCallableTypeOf[kwargs_int], RegularCallableTypeOf[positional_with_default_and_kwargs]))

def positional_only_with_default_and_kwargs(x: int = 0, /, **kwargs: int) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[positional_only_with_default_and_kwargs], RegularCallableTypeOf[empty]))
static_assert(not is_subtype_of(RegularCallableTypeOf[empty], RegularCallableTypeOf[positional_only_with_default_and_kwargs]))

static_assert(is_subtype_of(RegularCallableTypeOf[positional_only_with_default_and_kwargs], RegularCallableTypeOf[kwargs_int]))
static_assert(
    not is_subtype_of(RegularCallableTypeOf[kwargs_int], RegularCallableTypeOf[positional_only_with_default_and_kwargs])
)
```

#### Keyword-variadic with keyword-only

If the subtype has a keyword-variadic parameter then any unmatched keyword-only parameter from the
supertype should be checked against the keyword-variadic parameter.

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of

def kwargs(**kwargs: float) -> None: ...
def keyword_only(*, a: int, b: float, c: bool) -> None: ...
def keyword_variadic(*, a: int, **kwargs: int) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[kwargs], RegularCallableTypeOf[keyword_only]))
static_assert(is_subtype_of(RegularCallableTypeOf[kwargs], RegularCallableTypeOf[keyword_variadic]))
```

This is valid only for keyword-only parameters, not any other parameter kind:

```py
def mixed1(a: int, *, b: int) -> None: ...

# Same as above but with the default value
def mixed2(a: int = 1, *, b: int) -> None: ...

static_assert(not is_subtype_of(RegularCallableTypeOf[kwargs], RegularCallableTypeOf[mixed1]))
static_assert(not is_subtype_of(RegularCallableTypeOf[kwargs], RegularCallableTypeOf[mixed2]))
```

#### Empty

When the supertype has an empty list of parameters, then the subtype can have any kind of parameters
as long as they contain the default values for non-variadic parameters.

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of

def empty() -> None: ...
def mixed(a: int = 1, /, b: int = 2, *args: int, c: int = 3, **kwargs: int) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[mixed], RegularCallableTypeOf[empty]))
static_assert(not is_subtype_of(RegularCallableTypeOf[empty], RegularCallableTypeOf[mixed]))
```

#### Object

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, TypeOf, is_subtype_of
from typing import Callable

def f1(a: int, b: str, /, *c: float, d: int = 1, **e: float) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[f1], object))
static_assert(not is_subtype_of(object, RegularCallableTypeOf[f1]))

def _(
    f3: Callable[[int, str], None],
) -> None:
    static_assert(is_subtype_of(TypeOf[f3], object))
    static_assert(not is_subtype_of(object, TypeOf[f3]))

class C:
    def foo(self) -> None: ...

static_assert(is_subtype_of(TypeOf[C.foo], object))
static_assert(not is_subtype_of(object, TypeOf[C.foo]))
```

#### Gradual form

A callable type with `...` parameters can be considered a supertype of a callable type that accepts
any arguments of any type, but otherwise is not a subtype or supertype of any callable type.

```py
from typing import Callable, Never
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of

def bottom(*args: object, **kwargs: object) -> Never:
    raise Exception()

type BottomCallable = RegularCallableTypeOf[bottom]

static_assert(is_subtype_of(BottomCallable, Callable[..., Never]))
static_assert(is_subtype_of(BottomCallable, Callable[..., int]))

static_assert(not is_subtype_of(Callable[[], object], Callable[..., object]))
static_assert(not is_subtype_of(Callable[..., object], Callable[[], object]))
```

An optional positional-only parameter of type `object` can accept any first argument. A narrower
type restricts which calls the function accepts.

```py
def any_first(value: object = None, /, *args: object, **kwargs: object) -> None: ...
def string_first(value: str = "", /, *args: object, **kwargs: object) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[any_first], Callable[..., None]))
static_assert(not is_subtype_of(RegularCallableTypeOf[string_first], Callable[..., None]))
```

According to the spec, `*args: Any, **kwargs: Any` is equivalent to `...`. This is a subtle but
important distinction. No materialization of the former signature (if taken literally) can have any
required arguments, but `...` can materialize to a signature with required arguments. The below test
would not pass if we didn't handle this special case.

```py
from typing import Callable, Any
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of

def f(*args: Any, **kwargs: Any) -> Any: ...

static_assert(not is_subtype_of(RegularCallableTypeOf[f], Callable[[], object]))
```

#### Bottom callables with gradual positional prefixes

A callable accepting every argument list is a subtype of a gradual callable with any positional
prefix when its return type is compatible.

```py
from typing import Any, Callable, Concatenate, Never
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of

def bottom(*args: object, **kwargs: object) -> Never:
    raise Exception()

type BottomCallable = RegularCallableTypeOf[bottom]

static_assert(is_subtype_of(BottomCallable, Callable[Concatenate[int, ...], None]))
static_assert(is_subtype_of(BottomCallable, Callable[Concatenate[int, str, ...], None]))
```

A callable with an optional positional-only parameter and a dynamically typed variadic tail is also
a supertype of the bottom callable.

```py
def gradual_prefix(value: int = 0, /, *args: Any, **kwargs: Any) -> None: ...

static_assert(is_subtype_of(BottomCallable, RegularCallableTypeOf[gradual_prefix]))
```

#### Object-variadic callables with matching gradual prefixes

An object-variadic callable with a matching positional-only prefix accepts every materialization of
the gradual tail. A positional-or-keyword source parameter can receive a second value from a target
call such as `callback(1, value=2)`.

```py
from typing import Callable, Concatenate
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of

def positional_or_keyword(value: int, *args: object, **kwargs: object) -> None: ...
def positional_only(value: int, /, *args: object, **kwargs: object) -> None: ...

type GradualIntCallable = Callable[Concatenate[int, ...], None]

static_assert(not is_subtype_of(RegularCallableTypeOf[positional_or_keyword], GradualIntCallable))
static_assert(is_subtype_of(RegularCallableTypeOf[positional_only], GradualIntCallable))
```

An unrestricted variadic parameter can satisfy additional positional parameters in the target.

```py
static_assert(
    is_subtype_of(
        RegularCallableTypeOf[positional_only],
        Callable[Concatenate[int, str, ...], None],
    )
)
```

Unpacked positional parameters are normalized before comparing an unrestricted variadic tail.

```py
def unpacked_prefix(*args: *tuple[int, *tuple[object, ...]], **kwargs: object) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[unpacked_prefix], GradualIntCallable))
```

#### Object-variadic callables with incompatible gradual prefixes

A source callable cannot be a subtype when its prefix has an incompatible parameter or requires more
positional arguments than the target's prefix.

```py
from typing import Callable, Concatenate
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of

type GradualIntCallable = Callable[Concatenate[int, ...], None]

def wrong_prefix(value: str, *args: object, **kwargs: object) -> None: ...
def extra_required(value: int, another: str, *args: object, **kwargs: object) -> None: ...

static_assert(not is_subtype_of(RegularCallableTypeOf[wrong_prefix], GradualIntCallable))
static_assert(not is_subtype_of(RegularCallableTypeOf[extra_required], GradualIntCallable))
```

Both variadic parameters must accept every possible argument from the gradual tail.

```py
def restricted_args(value: int, *args: int, **kwargs: object) -> None: ...
def restricted_kwargs(value: int, *args: object, **kwargs: int) -> None: ...

static_assert(not is_subtype_of(RegularCallableTypeOf[restricted_args], GradualIntCallable))
static_assert(not is_subtype_of(RegularCallableTypeOf[restricted_kwargs], GradualIntCallable))
```

An additional keyword-only parameter also restricts the otherwise unrestricted variadic tail.

```py
def required_keyword(value: int, *args: object, flag: int, **kwargs: object) -> None: ...
def optional_keyword(value: int, *args: object, flag: int = 0, **kwargs: object) -> None: ...

static_assert(not is_subtype_of(RegularCallableTypeOf[required_keyword], GradualIntCallable))
static_assert(not is_subtype_of(RegularCallableTypeOf[optional_keyword], GradualIntCallable))
```

The return type must remain compatible even when the parameters accept every possible call.

```py
def wrong_return(value: int, *args: object, **kwargs: object) -> int:
    return 1

static_assert(not is_subtype_of(RegularCallableTypeOf[wrong_return], GradualIntCallable))
```

### Classes with `__call__`

```py
from typing import Callable, Any
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of, is_assignable_to

class A:
    def __call__(self, a: int) -> int:
        return a

a = A()

static_assert(is_subtype_of(A, Callable[[int], int]))
static_assert(not is_subtype_of(A, Callable[[], int]))
static_assert(not is_subtype_of(Callable[[int], int], A))
static_assert(not is_subtype_of(A, Callable[[Any], int]))
static_assert(not is_subtype_of(A, Callable[[int], Any]))

def f(fn: Callable[[int], int]) -> None: ...

f(a)
```

### Classes with `__call__` as attribute

An instance type can be a subtype of a compatible callable type if the instance type's class has a
callable `__call__` attribute.

```py
from __future__ import annotations

from typing import Callable
from ty_extensions import static_assert
from ty_extensions._internal import is_subtype_of

def call_impl(a: A, x: int) -> str:
    return ""

class A:
    __call__: Callable[[A, int], str] = call_impl

static_assert(is_subtype_of(A, Callable[[int], str]))
static_assert(not is_subtype_of(A, Callable[[int], int]))
reveal_type(A()(1))  # revealed: str
```

### Class literals

This section also tests assignability of class-literals to callback protocols, since the rules for
assignability of class-literals to callback protocols are the same as the rules for assignability of
class-literals to `Callable` types.

```toml
[environment]
python-version = "3.12"
```

#### Classes with metaclasses

```py
from typing import Callable, Protocol, overload
from typing_extensions import Self
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

class MetaWithReturn(type):
    def __call__(cls) -> "A":
        return super().__call__()

class A(metaclass=MetaWithReturn): ...

class Returns[T](Protocol):
    def __call__(self) -> T: ...

class ReturnsWithArgument[T1, T2](Protocol):
    def __call__(self, arg: T1, /) -> T2: ...

static_assert(is_subtype_of(TypeOf[A], Callable[[], A]))
static_assert(is_subtype_of(TypeOf[A], Returns[A]))
static_assert(not is_subtype_of(TypeOf[A], Callable[[object], A]))
static_assert(not is_subtype_of(TypeOf[A], ReturnsWithArgument[object, A]))

class MetaWithDifferentReturn(type):
    def __call__(cls) -> int:
        return super().__call__()

class B(metaclass=MetaWithDifferentReturn): ...

static_assert(is_subtype_of(TypeOf[B], Callable[[], int]))
static_assert(is_subtype_of(TypeOf[B], Returns[int]))
static_assert(not is_subtype_of(TypeOf[B], Callable[[], B]))
static_assert(not is_subtype_of(TypeOf[B], Returns[B]))

class MetaWithOverloadReturn(type):
    @overload
    def __call__(cls, x: int) -> int: ...
    @overload
    def __call__(cls) -> str: ...
    def __call__(cls, x: int | None = None) -> str | int:
        return super().__call__()

class C(metaclass=MetaWithOverloadReturn): ...

static_assert(is_subtype_of(TypeOf[C], Callable[[int], int]))
static_assert(is_subtype_of(TypeOf[C], Callable[[], str]))
static_assert(is_subtype_of(TypeOf[C], ReturnsWithArgument[int, int]))
static_assert(is_subtype_of(TypeOf[C], Returns[str]))
```

#### Classes with `__new__`

```py
from typing import Callable, overload, Protocol
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

class A:
    def __new__(cls, a: int) -> int:
        return a

class Returns[T](Protocol):
    def __call__(self) -> T: ...

class ReturnsWithArgument[T1, T2](Protocol):
    def __call__(self, arg: T1, /) -> T2: ...

static_assert(is_subtype_of(TypeOf[A], Callable[[int], int]))
static_assert(is_subtype_of(TypeOf[A], ReturnsWithArgument[int, int]))
static_assert(not is_subtype_of(TypeOf[A], Callable[[], int]))
static_assert(not is_subtype_of(TypeOf[A], Returns[int]))

class B: ...
class C(B): ...

class D:
    def __new__(cls) -> B:
        return B()

class E(D):
    def __new__(cls) -> C:
        return C()

static_assert(is_subtype_of(TypeOf[E], Callable[[], C]))
static_assert(is_subtype_of(TypeOf[E], Returns[C]))
static_assert(is_subtype_of(TypeOf[E], Callable[[], B]))
static_assert(is_subtype_of(TypeOf[E], Returns[B]))
static_assert(not is_subtype_of(TypeOf[D], Callable[[], C]))
static_assert(not is_subtype_of(TypeOf[D], Returns[C]))
static_assert(is_subtype_of(TypeOf[D], Callable[[], B]))
static_assert(is_subtype_of(TypeOf[D], Returns[B]))

class F:
    @overload
    def __new__(cls) -> int: ...
    @overload
    def __new__(cls, x: int) -> "F": ...
    def __new__(cls, x: int | None = None) -> "int | F":
        return 1 if x is None else object.__new__(cls)

    def __init__(self, y: str) -> None: ...

static_assert(is_subtype_of(TypeOf[F], Callable[[int], F]))
static_assert(is_subtype_of(TypeOf[F], Callable[[], int]))
static_assert(not is_subtype_of(TypeOf[F], Callable[[str], F]))
```

#### Classes with `__call__` and `__new__`

If `__call__` and `__new__` are both present, `__call__` takes precedence.

```py
from typing import Callable, Protocol
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

class MetaWithIntReturn(type):
    def __call__(cls) -> int:
        return super().__call__()

class F(metaclass=MetaWithIntReturn):
    def __new__(cls) -> str:
        return ""

class Returns[T](Protocol):
    def __call__(self) -> T: ...

static_assert(is_subtype_of(TypeOf[F], Callable[[], int]))
static_assert(is_subtype_of(TypeOf[F], Returns[int]))
static_assert(not is_subtype_of(TypeOf[F], Callable[[], str]))
static_assert(not is_subtype_of(TypeOf[F], Returns[str]))
```

#### Classes with `__init__`

```py
from typing import Callable, overload, Protocol
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

class Returns[T](Protocol):
    def __call__(self) -> T: ...

class ReturnsWithArgument[T1, T2](Protocol):
    def __call__(self, arg: T1, /) -> T2: ...

class A:
    def __init__(self, a: int) -> None: ...

static_assert(is_subtype_of(TypeOf[A], Callable[[int], A]))
static_assert(is_subtype_of(TypeOf[A], ReturnsWithArgument[int, A]))
static_assert(not is_subtype_of(TypeOf[A], Callable[[], A]))
static_assert(not is_subtype_of(TypeOf[A], Returns[A]))

class B:
    @overload
    def __init__(self, a: int) -> None: ...
    @overload
    def __init__(self) -> None: ...
    def __init__(self, a: int | None = None) -> None: ...

static_assert(is_subtype_of(TypeOf[B], Callable[[int], B]))
static_assert(is_subtype_of(TypeOf[B], ReturnsWithArgument[int, B]))
static_assert(is_subtype_of(TypeOf[B], Callable[[], B]))
static_assert(is_subtype_of(TypeOf[B], Returns[B]))

class D[T]:
    def __init__(self, x: T) -> None: ...

static_assert(is_subtype_of(TypeOf[D[int]], Callable[[int], D[int]]))
static_assert(is_subtype_of(TypeOf[D[int]], ReturnsWithArgument[int, D[int]]))
static_assert(not is_subtype_of(TypeOf[D[int]], Callable[[str], D[int]]))
static_assert(not is_subtype_of(TypeOf[D[int]], ReturnsWithArgument[str, D[int]]))
```

#### Classes with `__init__` and `__new__`

```py
from typing import Callable, overload, Self, Protocol
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

class Returns[T](Protocol):
    def __call__(self) -> T: ...

class ReturnsWithArgument[T1, T2](Protocol):
    def __call__(self, arg: T1, /) -> T2: ...

class A:
    def __new__(cls, a: int) -> Self:
        return super().__new__(cls)

    def __init__(self, a: int) -> None: ...

static_assert(is_subtype_of(TypeOf[A], Callable[[int], A]))
static_assert(is_subtype_of(TypeOf[A], ReturnsWithArgument[int, A]))
static_assert(not is_subtype_of(TypeOf[A], Callable[[], A]))
static_assert(not is_subtype_of(TypeOf[A], Returns[A]))

class B:
    def __new__(cls, a: int) -> int:
        return 0

    def __init__(self, a: str) -> None: ...

static_assert(is_subtype_of(TypeOf[B], Callable[[int], int]))
static_assert(is_subtype_of(TypeOf[B], ReturnsWithArgument[int, int]))
static_assert(not is_subtype_of(TypeOf[B], Callable[[str], B]))
static_assert(not is_subtype_of(TypeOf[B], ReturnsWithArgument[str, B]))

class C:
    def __new__(cls, *args, **kwargs) -> "C":
        return super().__new__(cls)

    def __init__(self, x: int) -> None: ...

# Not subtype because __new__ signature is not fully static
static_assert(not is_subtype_of(TypeOf[C], Callable[[int], C]))
static_assert(not is_subtype_of(TypeOf[C], ReturnsWithArgument[int, C]))
static_assert(not is_subtype_of(TypeOf[C], Callable[[], C]))
static_assert(not is_subtype_of(TypeOf[C], Returns[C]))

class D: ...

class E:
    @overload
    def __new__(cls) -> int: ...
    @overload
    def __new__(cls, x: int) -> D: ...
    def __new__(cls, x: int | None = None) -> int | D:
        return D()

    def __init__(self, y: str) -> None: ...

static_assert(is_subtype_of(TypeOf[E], Callable[[int], D]))
static_assert(is_subtype_of(TypeOf[E], ReturnsWithArgument[int, D]))
static_assert(is_subtype_of(TypeOf[E], Callable[[], int]))
static_assert(is_subtype_of(TypeOf[E], Returns[int]))

class F[T]:
    def __new__(cls, x: T) -> "F[T]":
        return super().__new__(cls)

    def __init__(self, x: T) -> None: ...

static_assert(is_subtype_of(TypeOf[F[int]], Callable[[int], F[int]]))
static_assert(is_subtype_of(TypeOf[F[int]], ReturnsWithArgument[int, F[int]]))
static_assert(not is_subtype_of(TypeOf[F[int]], Callable[[str], F[int]]))
static_assert(not is_subtype_of(TypeOf[F[int]], ReturnsWithArgument[str, F[int]]))
```

#### Classes with `__call__`, `__new__` and `__init__`

If `__call__`, `__new__` and `__init__` are all present, `__call__` takes precedence.

```py
from typing import Callable, Protocol
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

class Returns[T](Protocol):
    def __call__(self) -> T: ...

class ReturnsWithArgument[T1, T2](Protocol):
    def __call__(self, arg: T1, /) -> T2: ...

class MetaWithIntReturn(type):
    def __call__(cls) -> int:
        return super().__call__()

class F(metaclass=MetaWithIntReturn):
    def __new__(cls) -> str:
        return ""

    def __init__(self, x: int) -> None: ...

static_assert(is_subtype_of(TypeOf[F], Callable[[], int]))
static_assert(is_subtype_of(TypeOf[F], Returns[int]))
static_assert(not is_subtype_of(TypeOf[F], Callable[[], str]))
static_assert(not is_subtype_of(TypeOf[F], Returns[str]))
static_assert(not is_subtype_of(TypeOf[F], Callable[[int], F]))
static_assert(not is_subtype_of(TypeOf[F], ReturnsWithArgument[int, F]))
```

### Classes with no constructor methods

```py
from typing import Callable, Protocol
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

class Returns[T](Protocol):
    def __call__(self) -> T: ...

class A: ...

static_assert(is_subtype_of(TypeOf[A], Callable[[], A]))
static_assert(is_subtype_of(TypeOf[A], Returns[A]))
```

### Bound methods

```py
from typing import Callable
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

class A:
    def f(self, a: int) -> int:
        return a

    @classmethod
    def g(cls, a: int) -> int:
        return a

a = A()

static_assert(is_subtype_of(TypeOf[a.f], Callable[[int], int]))
static_assert(is_subtype_of(TypeOf[a.g], Callable[[int], int]))
static_assert(is_subtype_of(TypeOf[A.g], Callable[[int], int]))

static_assert(not is_subtype_of(TypeOf[a.f], Callable[[float], int]))
static_assert(not is_subtype_of(TypeOf[A.g], Callable[[], int]))

static_assert(is_subtype_of(TypeOf[A.f], Callable[[A, int], int]))
```

### Bound receivers and `Self`

A bound method exposes its captured receiver through the read-only `__self__` attribute. A method
bound to a subclass can therefore be a subtype of the same method bound to its base class, but not
the reverse. A `Self` return type follows the same direction.

```py
from typing import Self
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

class Base:
    def plain(self) -> int:
        return 0

    def returns_self(self) -> Self:
        return self

    def accepts_self(self, other: Self) -> None: ...
    @classmethod
    def make(cls) -> Self:
        return cls()

class Child(Base): ...

def check(base: Base, child: Child):
    static_assert(is_subtype_of(TypeOf[child.plain], TypeOf[base.plain]))
    static_assert(not is_subtype_of(TypeOf[base.plain], TypeOf[child.plain]))
    static_assert(is_subtype_of(TypeOf[child.returns_self], TypeOf[base.returns_self]))
    static_assert(not is_subtype_of(TypeOf[base.returns_self], TypeOf[child.returns_self]))
```

`Self` in a remaining parameter is contravariant: a method that requires a `Child` cannot replace
one that accepts any `Base`. The reverse substitution still fails the captured-receiver requirement.

```py
def check_parameters(base: Base, child: Child):
    static_assert(not is_subtype_of(TypeOf[child.accepts_self], TypeOf[base.accepts_self]))
    static_assert(not is_subtype_of(TypeOf[base.accepts_self], TypeOf[child.accepts_self]))
```

Classmethods capture the class object, while `Self` in their return type describes an instance.

```py
def check_classmethods(base: Base, child: Child):
    static_assert(is_subtype_of(TypeOf[child.make], TypeOf[base.make]))
    static_assert(not is_subtype_of(TypeOf[base.make], TypeOf[child.make]))
```

### Structurally related `TypedDict` receivers

Bound methods retain structural relationships between their captured `TypedDict` receivers. Equal
schemas remain compatible even when they have different class names, and an extra required field
makes the receiver more specific:

```py
from typing import TypedDict
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

class First(TypedDict):
    value: int

class Same(TypedDict):
    value: int

class Extended(TypedDict):
    value: int
    label: str

def check(first: First, same: Same, extended: Extended):
    static_assert(is_subtype_of(TypeOf[first.copy], TypeOf[same.copy]))
    static_assert(is_subtype_of(TypeOf[extended.copy], TypeOf[first.copy]))
    static_assert(not is_subtype_of(TypeOf[first.copy], TypeOf[extended.copy]))
```

### Recursive `TypedDict` receivers

Recursive fields do not make methods with incompatible captured receivers interchangeable. The
literal tags below still distinguish the two schemas:

```py
from __future__ import annotations

from typing import Literal, TypedDict
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

class Left(TypedDict):
    child: Left
    kind: Literal["left"]

class Right(TypedDict):
    child: Right
    kind: Literal["right"]

def check(left: Left, right: Right):
    static_assert(not is_subtype_of(TypeOf[left.copy], TypeOf[right.copy]))
    static_assert(not is_subtype_of(TypeOf[right.copy], TypeOf[left.copy]))
```

### Distinct method implementations

A compatible receiver and signature do not make methods with different `__func__` values
interchangeable:

```py
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

class Original:
    def method(self) -> int:
        return 0

class Changed(Original):
    def method(self) -> int:
        return 1

def check(original: Original, changed: Changed):
    static_assert(not is_subtype_of(TypeOf[changed.method], TypeOf[original.method]))
```

### Overloads

#### Subtype overloaded

For `B <: A`, if a callable `B` is overloaded with two or more signatures, it is a subtype of
callable `A` if _at least one_ of the overloaded signatures in `B` is a subtype of `A`.

`overloaded.pyi`:

```pyi
from typing import overload

class A: ...
class B: ...
class C: ...

@overload
def overloaded(x: A) -> None: ...
@overload
def overloaded(x: B) -> None: ...
```

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of
from overloaded import A, B, C, overloaded

def accepts_a(x: A) -> None: ...
def accepts_b(x: B) -> None: ...
def accepts_c(x: C) -> None: ...

static_assert(is_subtype_of(RegularCallableTypeOf[overloaded], RegularCallableTypeOf[accepts_a]))
static_assert(is_subtype_of(RegularCallableTypeOf[overloaded], RegularCallableTypeOf[accepts_b]))
static_assert(not is_subtype_of(RegularCallableTypeOf[overloaded], RegularCallableTypeOf[accepts_c]))
```

#### Supertype overloaded

For `B <: A`, if a callable `A` is overloaded with two or more signatures, callable `B` is a subtype
of `A` if `B` is a subtype of _all_ of the signatures in `A`.

`overloaded.pyi`:

```pyi
from typing import overload

class Grandparent: ...
class Parent(Grandparent): ...
class Child(Parent): ...

@overload
def overloaded(a: Child) -> None: ...
@overload
def overloaded(a: Parent) -> None: ...
@overload
def overloaded(a: Grandparent) -> None: ...
```

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of
from overloaded import Grandparent, Parent, Child, overloaded

# This is a subtype of only the first overload
def child(a: Child) -> None: ...

# This is a subtype of the first and second overload
def parent(a: Parent) -> None: ...

# This is the only function that's a subtype of all overloads
def grandparent(a: Grandparent) -> None: ...

static_assert(not is_subtype_of(RegularCallableTypeOf[child], RegularCallableTypeOf[overloaded]))
static_assert(not is_subtype_of(RegularCallableTypeOf[parent], RegularCallableTypeOf[overloaded]))
static_assert(is_subtype_of(RegularCallableTypeOf[grandparent], RegularCallableTypeOf[overloaded]))
```

#### Both overloads

For `B <: A`, if both `A` and `B` is a callable that's overloaded with two or more signatures, then
`B` is a subtype of `A` if for _every_ signature in `A`, there is _at least one_ signature in `B`
that is a subtype of it.

`overloaded.pyi`:

```pyi
from typing import overload

class Grandparent: ...
class Parent(Grandparent): ...
class Child(Parent): ...
class Other: ...

@overload
def pg(a: Parent) -> None: ...
@overload
def pg(a: Grandparent) -> None: ...
@overload
def po(a: Parent) -> None: ...
@overload
def po(a: Other) -> None: ...
@overload
def go(a: Grandparent) -> None: ...
@overload
def go(a: Other) -> None: ...
@overload
def cpg(a: Child) -> None: ...
@overload
def cpg(a: Parent) -> None: ...
@overload
def cpg(a: Grandparent) -> None: ...
@overload
def empty_go() -> Child: ...
@overload
def empty_go(a: Grandparent) -> None: ...
@overload
def empty_go(a: Other) -> Other: ...
@overload
def empty_cp() -> Parent: ...
@overload
def empty_cp(a: Child) -> None: ...
@overload
def empty_cp(a: Parent) -> None: ...
```

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of
from overloaded import pg, po, go, cpg, empty_go, empty_cp

static_assert(is_subtype_of(RegularCallableTypeOf[pg], RegularCallableTypeOf[cpg]))
static_assert(is_subtype_of(RegularCallableTypeOf[cpg], RegularCallableTypeOf[pg]))

static_assert(not is_subtype_of(RegularCallableTypeOf[po], RegularCallableTypeOf[pg]))
static_assert(not is_subtype_of(RegularCallableTypeOf[pg], RegularCallableTypeOf[po]))

static_assert(is_subtype_of(RegularCallableTypeOf[go], RegularCallableTypeOf[pg]))
static_assert(not is_subtype_of(RegularCallableTypeOf[pg], RegularCallableTypeOf[go]))

# Overload 1 in `empty_go` is a subtype of overload 1 in `empty_cp`
# Overload 2 in `empty_go` is a subtype of overload 2 in `empty_cp`
# Overload 2 in `empty_go` is a subtype of overload 3 in `empty_cp`
#
# All overloads in `empty_cp` has a subtype in `empty_go`
static_assert(is_subtype_of(RegularCallableTypeOf[empty_go], RegularCallableTypeOf[empty_cp]))

static_assert(not is_subtype_of(RegularCallableTypeOf[empty_cp], RegularCallableTypeOf[empty_go]))
```

#### Order of overloads

Order of overloads is irrelevant for subtyping.

`overloaded.pyi`:

```pyi
from typing import overload

class A: ...
class B: ...

@overload
def overload_ab(x: A) -> None: ...
@overload
def overload_ab(x: B) -> None: ...
@overload
def overload_ba(x: B) -> None: ...
@overload
def overload_ba(x: A) -> None: ...
```

```py
from overloaded import overload_ab, overload_ba
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of

static_assert(is_subtype_of(RegularCallableTypeOf[overload_ab], RegularCallableTypeOf[overload_ba]))
static_assert(is_subtype_of(RegularCallableTypeOf[overload_ba], RegularCallableTypeOf[overload_ab]))
```

#### Overloaded callable with many arity-incompatible overloads

When an overloaded source callable has many overloads with different arities, overloads whose
positional parameter count is less than the target's should be quickly rejected without expensive
per-parameter type comparisons.

`many_overloads.pyi`:

```pyi
from typing import overload

@overload
def many(a: int) -> int: ...
@overload
def many(a: int, b: int) -> int: ...
@overload
def many(a: int, b: int, c: int) -> int: ...
@overload
def many(a: int, b: int, c: int, d: int) -> int: ...
@overload
def many(a: int, b: int, c: int, d: int, e: int) -> int: ...
```

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_subtype_of
from many_overloads import many

def two_args(a: int, b: int) -> int:
    return 0

def five_args(a: int, b: int, c: int, d: int, e: int) -> int:
    return 0

def six_args(a: int, b: int, c: int, d: int, e: int, f: int) -> int:
    return 0

def variadic_args(*args: int) -> int:
    return 0

static_assert(is_subtype_of(RegularCallableTypeOf[many], RegularCallableTypeOf[two_args]))
static_assert(is_subtype_of(RegularCallableTypeOf[many], RegularCallableTypeOf[five_args]))
static_assert(not is_subtype_of(RegularCallableTypeOf[many], RegularCallableTypeOf[six_args]))
static_assert(not is_subtype_of(RegularCallableTypeOf[many], RegularCallableTypeOf[variadic_args]))
```

### Generic callables

A generic callable can be considered equivalent to an intersection of all of its possible
specializations. That means that a generic callable is a subtype of any particular specialization.
(If someone expects a function that works with a particular specialization, it's fine to hand them
the generic callable.)

```py
from typing import Callable
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, TypeOf, is_subtype_of

def identity[T](t: T) -> T:
    return t

static_assert(is_subtype_of(TypeOf[identity], Callable[[int], int]))
static_assert(is_subtype_of(TypeOf[identity], Callable[[str], str]))
static_assert(not is_subtype_of(TypeOf[identity], Callable[[str], int]))

static_assert(is_subtype_of(RegularCallableTypeOf[identity], Callable[[int], int]))
static_assert(is_subtype_of(RegularCallableTypeOf[identity], Callable[[str], str]))
static_assert(not is_subtype_of(RegularCallableTypeOf[identity], Callable[[str], int]))
```

The reverse is not true — if someone expects a generic function that can be called with any
specialization, we cannot hand them a function that only works with one specialization.

```py
static_assert(not is_subtype_of(Callable[[int], int], TypeOf[identity]))
static_assert(not is_subtype_of(Callable[[str], str], TypeOf[identity]))
static_assert(not is_subtype_of(Callable[[str], int], TypeOf[identity]))

static_assert(not is_subtype_of(Callable[[int], int], RegularCallableTypeOf[identity]))
static_assert(not is_subtype_of(Callable[[str], str], RegularCallableTypeOf[identity]))
static_assert(not is_subtype_of(Callable[[str], int], RegularCallableTypeOf[identity]))
```

The same specialization must satisfy the parameter type, return type, and declared upper bound.

```py
def bounded[T: int](value: T, /) -> T:
    return value

static_assert(is_subtype_of(TypeOf[bounded], Callable[[int], int]))
static_assert(is_subtype_of(TypeOf[bounded], Callable[[bool], bool]))
static_assert(not is_subtype_of(TypeOf[bounded], Callable[[str], str]))
static_assert(not is_subtype_of(TypeOf[bounded], Callable[[int], bool]))
```

When the argument type is an outer type variable `U`, the comparison requires `U ≤ T ≤ int`.
Eliminating the local `T` leaves `U ≤ int`.

```py
from ty_extensions._internal import is_constraint_set_subtype_of

def check[U](value: U):
    when = is_constraint_set_subtype_of(TypeOf[bounded], Callable[[U], object])
    static_assert(when == is_constraint_set_subtype_of(U, int))
```

A constrained type variable specializes to one of its declared choices. Here, passing a `bool`
selects `int`, so the return type can be wider than the argument type.

```py
def constrained[T: (int, str)](value: T, /) -> T:
    return value

static_assert(is_subtype_of(TypeOf[constrained], Callable[[bool], int]))
static_assert(not is_subtype_of(TypeOf[constrained], Callable[[bool], bool]))
```

## String literals and Sequence

String literals are subtypes of `Sequence[Literal[chars...]]` because strings are sequences of their
characters.

```py
from typing import Literal, Sequence, Iterable, Collection, Reversible
from ty_extensions import static_assert
from ty_extensions._internal import is_subtype_of

static_assert(is_subtype_of(Literal["abba"], Sequence[Literal["a", "b"]]))
static_assert(is_subtype_of(Literal["abb"], Iterable[Literal["a", "b"]]))
static_assert(is_subtype_of(Literal["abb"], Collection[Literal["a", "b"]]))
static_assert(is_subtype_of(Literal["abb"], Reversible[Literal["a", "b"]]))
static_assert(is_subtype_of(Literal["aaa"], Sequence[Literal["a"]]))
static_assert(is_subtype_of(Literal[""], Sequence[Literal["a", "b"]]))  # empty string
static_assert(is_subtype_of(Literal["ab"], Sequence[Literal["a", "b", "c"]]))  # subset of allowed chars

# String literals are NOT subtypes when they contain chars outside the allowed set
static_assert(not is_subtype_of(Literal["abc"], Sequence[Literal["a", "b"]]))  # 'c' not allowed
static_assert(not is_subtype_of(Literal["x"], Sequence[Literal["a", "b"]]))  # 'x' not allowed
static_assert(not is_subtype_of(Literal["aa"], Sequence[Literal[""]]))
```

## Bytes literals and Sequence

Bytes literals are sequences of integers.

```py
from typing import Literal, Sequence, Iterable, Collection, Reversible
from ty_extensions import static_assert
from ty_extensions._internal import is_subtype_of

static_assert(is_subtype_of(Literal[b"abba"], Sequence[int]))
static_assert(is_subtype_of(Literal[b"abba"], Sequence[Literal[97, 98]]))
static_assert(is_subtype_of(Literal[b"abb"], Iterable[int]))
static_assert(is_subtype_of(Literal[b"abb"], Iterable[Literal[97, 98]]))
static_assert(is_subtype_of(Literal[b"abb"], Collection[int]))
static_assert(is_subtype_of(Literal[b"abb"], Collection[Literal[97, 98]]))
static_assert(is_subtype_of(Literal[b""], Sequence[int]))

static_assert(not is_subtype_of(Literal[b"abc"], Sequence[Literal[97, 98]]))  # '99' not allowed

# bytes literals are NOT subtypes of non-int element sequences
static_assert(not is_subtype_of(Literal[b"abc"], Sequence[str]))
```

[gradual form]: https://typing.python.org/en/latest/spec/glossary.html#term-gradual-form
[gradual tuple]: https://typing.python.org/en/latest/spec/tuples.html#tuple-type-form
[special case for float and complex]: https://typing.python.org/en/latest/spec/special-types.html#special-cases-for-float-and-complex
[typing documentation]: https://typing.python.org/en/latest/spec/concepts.html#subtype-supertype-and-type-equivalence
