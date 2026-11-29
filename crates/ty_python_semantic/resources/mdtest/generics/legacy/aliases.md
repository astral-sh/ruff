# Generic type aliases: legacy syntax

## Ambiguous overload returns through generic aliases

Aliases are expanded when comparing the structure of ambiguous return types. Recursive aliases
retain their outer structure, but recursive references fall back to `Unknown`, even when each
reference changes the alias's type arguments.

```py
from typing import Any, TypeVar, overload

T = TypeVar("T")
Wrapped = dict[str, list[T]]
Growing = tuple[T, list["Growing[list[T]]"]]

@overload
def wrapped(value: int) -> Wrapped[int]: ...
@overload
def wrapped(value: str) -> Wrapped[str]: ...
def wrapped(value): ...
@overload
def growing(value: int) -> Growing[int]: ...
@overload
def growing(value: str) -> Growing[str]: ...
def growing(value): ...
def _(value: Any):
    reveal_type(wrapped(value))  # revealed: dict[str, list[Unknown]]
    reveal_type(growing(value))  # revealed: tuple[Unknown, list[Unknown]]
```

## Recursive calls returning a generic alias

```py
from typing import TypeVar
from typing_extensions import TypeAliasType

T = TypeVar("T")
Chain = TypeAliasType("Chain", "tuple[T, Chain[T] | None]", type_params=(T,))

def chain(value: T, recurse: bool) -> Chain[T]:
    if recurse:
        _, tail = chain(1, False)
        if tail is not None:
            # revealed: Literal[1]
            reveal_type(tail[0])
    return value, (value, None)
```

## Negation after specializing a recursive alias

Substituting `object` for `T` makes `A[T]` equal to `object`, even though its definition is
recursive. Its negation is therefore `Never`.

```py
from typing import TypeVar
from typing_extensions import Never, assert_type
from ty_extensions import Not

T = TypeVar("T")
A = T | list["A[T]"]

def f(x: Not[A[object]]):
    assert_type(x, Never)
```

Specialization can also expose two negations. They cancel, leaving the specialized list or `int`.

```py
B = Not[list["B[T]"] | T]

def g(x: Not[B[int]]):
    assert_type(x, list[B[int]] | int)
```

## Excluding a recursive alias from a list

`Without[A]` describes a list that is not an `A`. Since `list[Any]` is gradual, its `Any` can stand
for a different type in each union member. The exclusion still matters: the element type does not
simplify to `list[Any]`.

```py
from typing import Any, TypeVar
from typing_extensions import TypeAliasType
from ty_extensions import Intersection, Not

T = TypeVar("T")
Without = TypeAliasType("Without", Intersection[list[Any], Not[T]], type_params=(T,))
A = TypeAliasType("A", "list[Without[A] | A]")

def f(x: A):
    reveal_type(x[0])  # revealed: (list[Any] & ~A) | list[Without[A] | A]
```

## Excluding a recursive alias from `object`

Here, specializing `Without` with `object` leaves just `Not[A]`. The alias `A` contains no gradual
types, so `Without[object, A] | A` covers every object.

```py
from typing import TypeVar
from typing_extensions import TypeAliasType, assert_type
from ty_extensions import Intersection, Not

T = TypeVar("T")
U = TypeVar("U")
Without = TypeAliasType("Without", Intersection[T, Not[U]], type_params=(T, U))
A = TypeAliasType("A", "list[Without[object, A] | A]")

def f(x: A):
    assert_type(x[0], object)
```

## Materializing a recursive alias nested in its own argument

In `Node[Node[Any]]`, the inner node comes from the type argument. Its payload materializes to
`object` even when the outer node is still being visited. The recursive child, in contrast, wraps
the payload in another `list` each time it unfolds.

```py
from typing import Any, TypeVar
from ty_extensions import Bottom, Top

T = TypeVar("T")
Node = tuple[T, tuple["Node[list[T]]", ...]]

def nested(node: Top[Node[Node[Any]]]) -> int:
    return node[0][0]  # error: [invalid-explicit-return] "expected `int`, found `object`"

def static(node: Top[Node[Node[int]]]) -> int:
    return node[0][0]  # no diagnostic

def bottom(node: Bottom[Node[Node[Any]]]):
    reveal_type(node[0][0])  # revealed: Never
```

A dictionary alongside the nested node can cause us to materialize `Node[Any]` first. Switching the
order of these tuple elements leaves the payload type unchanged.

```py
def dictionary_first(pair: Top[tuple[dict[Any, Node[Any]], Node[Node[Any]]]]) -> int:
    return pair[1][0][0]  # error: [invalid-explicit-return] "expected `int`, found `object`"

def dictionary_last(pair: Top[tuple[Node[Node[Any]], dict[Any, Node[Any]]]]) -> int:
    return pair[0][0][0]  # error: [invalid-explicit-return] "expected `int`, found `object`"
```

When the dictionary is first, a negative `TypeIs` check also rules out the entire tuple. This relies
on materializing the dictionary value even though the key already requires a marker. The reverse
tuple order still leaves part of the tuple in the negative branch.

```py
from typing_extensions import TypeIs, assert_type

Data = tuple[dict[Any, Node[Any]], Node[Node[Any]]]

def is_data(value: object) -> TypeIs[Data]:
    raise NotImplementedError

def narrow(value: Data | str) -> str:
    if is_data(value):
        return ""
    assert_type(value, str)
    return value  # no diagnostic
```

## Negative type narrowing with a nested recursive alias

These predicates test the same union in opposite orders. Ruling it out leaves `str` in each case.

```py
from typing import Any, TypeVar
from typing_extensions import TypeIs, assert_type

T = TypeVar("T")
Node = tuple["Node[list[T]]", ...] | T
Mapping = dict[Any, Node[Any]]
Payload = tuple[Node[Node[Any]]]

def mapping_first(value: object) -> TypeIs[Mapping | Payload]:
    raise NotImplementedError

def payload_first(value: object) -> TypeIs[Payload | Mapping]:
    raise NotImplementedError

def first(value: Mapping | Payload | str) -> str:
    if mapping_first(value):
        return ""
    assert_type(value, str)
    return value  # no diagnostic

def last(value: Mapping | Payload | str) -> str:
    if payload_first(value):
        return ""
    assert_type(value, str)
    return value  # no diagnostic
```

## Recursive tuple elements in a protocol

Each element of `A` must be both another `A` and an `Items`. We can inspect an element without
expanding the tuple indefinitely, and an integer still fails that requirement.

```py
from collections.abc import Iterator
from typing import Any, Protocol, TypeVar
from typing_extensions import TypeAliasType, assert_type
from ty_extensions import Intersection

class Items(Protocol):
    def __iter__(self) -> Iterator[Any]: ...

T = TypeVar("T")
WithItems = TypeAliasType("WithItems", Intersection[Items, T], type_params=(T,))
A = TypeAliasType("A", "tuple[WithItems[A], ...]")

def f(x: A):
    assert_type(x[0], WithItems[A])
    y: int = x[0]  # error: [invalid-assignment]
```

## Recursive tuple elements in `Iterable`

We use the element type of `Iterable` when simplifying its intersection with a tuple. That
simplification also preserves a recursive element type.

```py
from collections.abc import Iterable
from typing import Any, TypeVar
from typing_extensions import TypeAliasType, assert_type
from ty_extensions import Intersection

T = TypeVar("T")
WithIterable = TypeAliasType("WithIterable", Intersection[Iterable[Any], T], type_params=(T,))
A = TypeAliasType("A", "tuple[WithIterable[A], ...]")

def f(x: A):
    assert_type(x[0], WithIterable[A])
```

## Boolean aliases after substitution

Subtracting `True` from `bool` leaves only `False`. Using aliases for the arguments to `Minus` does
not prevent that simplification.

```py
from typing import Literal, TypeVar
from typing_extensions import TypeAliasType
from ty_extensions import Intersection, Not

T = TypeVar("T")
U = TypeVar("U")
Minus = TypeAliasType("Minus", Intersection[T, Not[U]], type_params=(T, U))
Boolean = TypeAliasType("Boolean", bool)
TrueLiteral = TypeAliasType("TrueLiteral", Literal[True])

def f(x: Minus[Boolean, TrueLiteral]):
    reveal_type(x)  # revealed: Literal[False]
```

## Capturing an enclosing type parameter

An alias defined inside a generic function refers to that function's type parameter.

```py
from typing import TypeVar
from typing_extensions import TypeAliasType

T = TypeVar("T")

def outer(value: T) -> T:
    Captured = TypeAliasType("Captured", T)

    def identity(other: Captured) -> Captured:
        return other

    return identity(value)  # ok
```

The alias can also have its own parameters. Specializing them preserves the captured parameter.

```py
U = TypeVar("U")

def generic_outer(value: T) -> tuple[T, int]:
    Pair = TypeAliasType("Pair", tuple[T, U], type_params=(U,))

    def integers(other: Pair[int]) -> Pair[int]:
        return other

    def strings(other: Pair[str]) -> Pair[str]:
        return other

    strings((value, "text"))  # ok
    integers((value, "text"))  # error: [invalid-argument-type]
    return integers((value, 1))  # ok
```

## Constructor inference through captured alias parameters

A class-local alias captures its class's type parameter. Constructing another instance inside the
class infers a new specialization without constraining the enclosing instance's type parameter.

```py
from typing import Generic, TypeVar
from typing_extensions import TypeAliasType

T = TypeVar("T")

class Box(Generic[T]):
    Items = TypeAliasType("Items", list[T])

    def __init__(self, value: Items) -> None: ...
    def copy(self, value: list[T]) -> None:
        # revealed: Box[T@Box]
        reveal_type(Box(value))
        # revealed: Box[int]
        reveal_type(Box([1]))
```

The alias's own parameters retain their specialization while its captured class parameter is
inferred for the new instance.

```py
U = TypeVar("U")

class PairBox(Generic[T]):
    Pair = TypeAliasType("Pair", tuple[T, U], type_params=(U,))

    def __init__(self, value: Pair[int]) -> None: ...
    def copy(self, value: T) -> None:
        # revealed: PairBox[T@PairBox]
        reveal_type(PairBox((value, 1)))
        # revealed: PairBox[str]
        reveal_type(PairBox(("text", 1)))
        PairBox((value, "wrong"))  # error: [invalid-argument-type]
```
