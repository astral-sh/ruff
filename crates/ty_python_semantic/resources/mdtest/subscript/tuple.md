# Tuple subscripts

## Indexing

```toml
[environment]
python-version = "3.11"
```

```py
t = (1, "a", "b")

reveal_type(t[0])  # revealed: Literal[1]
reveal_type(t[1])  # revealed: Literal["a"]
reveal_type(t[-1])  # revealed: Literal["b"]
reveal_type(t[-2])  # revealed: Literal["a"]

reveal_type(t[False])  # revealed: Literal[1]
reveal_type(t[True])  # revealed: Literal["a"]

a = t[4]  # error: [index-out-of-bounds]
reveal_type(a)  # revealed: Unknown

b = t[-4]  # error: [index-out-of-bounds]
reveal_type(b)  # revealed: Unknown
```

Precise types for index operations are also inferred for tuple subclasses:

```py
class I0: ...
class I1: ...
class I2: ...
class I3: ...
class I5: ...
class HeterogeneousSubclass0(tuple[()]): ...

# revealed: Overload[(self, index: SupportsIndex, /) -> Never, (self, index: slice[SupportsIndex | None, SupportsIndex | None, SupportsIndex | None], /) -> tuple[()]]
reveal_type(HeterogeneousSubclass0.__getitem__)

def f0(h0: HeterogeneousSubclass0, i: int):
    # error: [index-out-of-bounds]
    reveal_type(h0[0])  # revealed: Unknown
    # error: [index-out-of-bounds]
    reveal_type(h0[1])  # revealed: Unknown
    # error: [index-out-of-bounds]
    reveal_type(h0[-1])  # revealed: Unknown

    reveal_type(h0[:])  # revealed: tuple[()]
    reveal_type(h0.__getitem__(slice(None)))  # revealed: tuple[()]
    reveal_type(h0[i])  # revealed: Never

class HeterogeneousSubclass1(tuple[I0]): ...

# revealed: Overload[(self, index: SupportsIndex, /) -> I0, (self, index: slice[SupportsIndex | None, SupportsIndex | None, SupportsIndex | None], /) -> tuple[I0, ...]]
reveal_type(HeterogeneousSubclass1.__getitem__)

def f0(h1: HeterogeneousSubclass1, i: int):
    reveal_type(h1[0])  # revealed: I0
    # error: [index-out-of-bounds]
    reveal_type(h1[1])  # revealed: Unknown
    reveal_type(h1[-1])  # revealed: I0
    reveal_type(h1[i])  # revealed: I0

# Element at index 2 is deliberately the same as the element at index 1,
# to illustrate that the `__getitem__` overloads for these two indices are combined
class HeterogeneousSubclass4(tuple[I0, I1, I0, I3]): ...

# revealed: Overload[(self, index: Literal[-4, -2, 0, 2], /) -> I0, (self, index: Literal[-3, 1], /) -> I1, (self, index: Literal[-1, 3], /) -> I3, (self, index: SupportsIndex, /) -> I0 | I1 | I3, (self, index: slice[SupportsIndex | None, SupportsIndex | None, SupportsIndex | None], /) -> tuple[I0 | I1 | I3, ...]]
reveal_type(HeterogeneousSubclass4.__getitem__)

def f(h4: HeterogeneousSubclass4, i: int):
    reveal_type(h4[0])  # revealed: I0
    reveal_type(h4[1])  # revealed: I1
    reveal_type(h4[2])  # revealed: I0
    reveal_type(h4[3])  # revealed: I3
    reveal_type(h4[-1])  # revealed: I3
    reveal_type(h4[-2])  # revealed: I0
    reveal_type(h4[-3])  # revealed: I1
    reveal_type(h4[-4])  # revealed: I0
    reveal_type(h4[i])  # revealed: I0 | I1 | I3

class MixedSubclass(tuple[I0, *tuple[I1, ...], I2, I3, I2, I5]): ...

# revealed: Overload[(self, index: Literal[0], /) -> I0, (self, index: Literal[-5], /) -> I1 | I0, (self, index: Literal[-1], /) -> I5, (self, index: Literal[1], /) -> I1 | I2, (self, index: Literal[-4, -2], /) -> I2, (self, index: Literal[2, 3], /) -> I1 | I2 | I3, (self, index: Literal[-3], /) -> I3, (self, index: Literal[4], /) -> I1 | I2 | I3 | I5, (self, index: SupportsIndex, /) -> I0 | I1 | I2 | I3 | I5, (self, index: slice[SupportsIndex | None, SupportsIndex | None, SupportsIndex | None], /) -> tuple[I0 | I1 | I2 | I3 | I5, ...]]
reveal_type(MixedSubclass.__getitem__)

def g(m: MixedSubclass, i: int):
    reveal_type(m[0])  # revealed: I0
    reveal_type(m[1])  # revealed: I1 | I2
    reveal_type(m[2])  # revealed: I1 | I2 | I3
    reveal_type(m[3])  # revealed: I1 | I2 | I3
    reveal_type(m[4])  # revealed: I1 | I2 | I3 | I5
    reveal_type(m[5])  # revealed: I1 | I2 | I3 | I5
    reveal_type(m[10])  # revealed: I1 | I2 | I3 | I5

    reveal_type(m[-1])  # revealed: I5
    reveal_type(m[-2])  # revealed: I2
    reveal_type(m[-3])  # revealed: I3
    reveal_type(m[-4])  # revealed: I2
    reveal_type(m[-5])  # revealed: I0 | I1
    reveal_type(m[-6])  # revealed: I0 | I1
    reveal_type(m[-10])  # revealed: I0 | I1

    reveal_type(m[i])  # revealed: I0 | I1 | I2 | I3 | I5

class MixedSubclass2(tuple[I0, I1, *tuple[I2, ...], I3]): ...

# revealed: Overload[(self, index: Literal[0], /) -> I0, (self, index: Literal[-2], /) -> I2 | I1, (self, index: Literal[1], /) -> I1, (self, index: Literal[-3], /) -> I2 | I1 | I0, (self, index: Literal[-1], /) -> I3, (self, index: Literal[2], /) -> I2 | I3, (self, index: SupportsIndex, /) -> I0 | I1 | I2 | I3, (self, index: slice[SupportsIndex | None, SupportsIndex | None, SupportsIndex | None], /) -> tuple[I0 | I1 | I2 | I3, ...]]
reveal_type(MixedSubclass2.__getitem__)

def g(m: MixedSubclass2, i: int):
    reveal_type(m[0])  # revealed: I0
    reveal_type(m[1])  # revealed: I1
    reveal_type(m[2])  # revealed: I2 | I3
    reveal_type(m[3])  # revealed: I2 | I3

    reveal_type(m[-1])  # revealed: I3
    reveal_type(m[-2])  # revealed: I1 | I2
    reveal_type(m[-3])  # revealed: I0 | I1 | I2
    reveal_type(m[-4])  # revealed: I0 | I1 | I2
```

The stdlib API `os.stat` is a commonly used API that returns an instance of a tuple subclass
(`os.stat_result`), and therefore provides a good integration test for tuple subclasses.

```py
import os
import stat
from ty_extensions._internal import reveal_mro

reveal_type(os.stat("my_file.txt"))  # revealed: stat_result
reveal_type(os.stat("my_file.txt")[stat.ST_MODE])  # revealed: int
reveal_type(os.stat("my_file.txt")[stat.ST_ATIME])  # revealed: float

# revealed: (<class 'stat_result'>, <class 'structseq[float]'>, <class 'tuple[int, int, int, int, int, int, int, float, float, float]'>, <class 'Sequence[float]'>, <class 'Reversible[float]'>, <class 'Collection[float]'>, <class 'Iterable[float]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(os.stat_result)

# There are no specific overloads for the `float` elements in `os.stat_result`,
# because the fallback `(self, index: SupportsIndex, /) -> int | float` overload
# gives the right result for those elements in the tuple, and we aim to synthesize
# the minimum number of overloads for any given tuple
#
# revealed: Overload[(self, index: Literal[-10, -9, -8, -7, -6, -5, -4, 0, 1, 2, 3, 4, 5, 6], /) -> int, (self, index: SupportsIndex, /) -> float, (self, index: slice[SupportsIndex | None, SupportsIndex | None, SupportsIndex | None], /) -> tuple[float, ...]]
reveal_type(os.stat_result.__getitem__)
```

But perhaps the most commonly used tuple subclass instance is the singleton `sys.version_info`:

```py
import sys

# revealed: Overload[(self, index: Literal[-5, -4, -3, -1, 0, 1, 2, 4], /) -> int, (self, index: Literal[-2, 3], /) -> Literal["alpha", "beta", "candidate", "final"], (self, index: SupportsIndex, /) -> int | Literal["alpha", "beta", "candidate", "final"], (self, index: slice[SupportsIndex | None, SupportsIndex | None, SupportsIndex | None], /) -> tuple[int | Literal["alpha", "beta", "candidate", "final"], ...]]
reveal_type(type(sys.version_info).__getitem__)
```

Because of the synthesized `__getitem__` overloads we synthesize for tuples and tuple subclasses,
tuples are naturally understood as being subtypes of protocols that have precise return types from
`__getitem__` method members:

```py
from typing import Protocol, Literal
from ty_extensions import static_assert
from ty_extensions._internal import is_subtype_of

class IntFromZeroSubscript(Protocol):
    def __getitem__(self, index: Literal[0], /) -> int: ...

static_assert(is_subtype_of(tuple[int, str], IntFromZeroSubscript))

class TupleSubclass(tuple[int, str]): ...

static_assert(is_subtype_of(TupleSubclass, IntFromZeroSubscript))
```

## Slices

```py
def _(m: int, n: int):
    t = (1, "a", None, b"b")

    reveal_type(t[0:0])  # revealed: tuple[()]
    reveal_type(t[0:1])  # revealed: tuple[Literal[1]]
    reveal_type(t[0:2])  # revealed: tuple[Literal[1], Literal["a"]]
    reveal_type(t[0:4])  # revealed: tuple[Literal[1], Literal["a"], None, Literal[b"b"]]
    reveal_type(t[0:5])  # revealed: tuple[Literal[1], Literal["a"], None, Literal[b"b"]]
    reveal_type(t[1:3])  # revealed: tuple[Literal["a"], None]

    reveal_type(t[-2:4])  # revealed: tuple[None, Literal[b"b"]]
    reveal_type(t[-3:-1])  # revealed: tuple[Literal["a"], None]
    reveal_type(t[-10:10])  # revealed: tuple[Literal[1], Literal["a"], None, Literal[b"b"]]

    reveal_type(t[0:])  # revealed: tuple[Literal[1], Literal["a"], None, Literal[b"b"]]
    reveal_type(t[2:])  # revealed: tuple[None, Literal[b"b"]]
    reveal_type(t[4:])  # revealed: tuple[()]
    reveal_type(t[:0])  # revealed: tuple[()]
    reveal_type(t[:2])  # revealed: tuple[Literal[1], Literal["a"]]
    reveal_type(t[:10])  # revealed: tuple[Literal[1], Literal["a"], None, Literal[b"b"]]
    reveal_type(t[:])  # revealed: tuple[Literal[1], Literal["a"], None, Literal[b"b"]]

    reveal_type(t[::-1])  # revealed: tuple[Literal[b"b"], None, Literal["a"], Literal[1]]
    reveal_type(t[::2])  # revealed: tuple[Literal[1], None]
    reveal_type(t[-2:-5:-1])  # revealed: tuple[None, Literal["a"], Literal[1]]
    reveal_type(t[::-2])  # revealed: tuple[Literal[b"b"], Literal["a"]]
    reveal_type(t[-1::-3])  # revealed: tuple[Literal[b"b"], Literal[1]]

    reveal_type(t[None:2:None])  # revealed: tuple[Literal[1], Literal["a"]]
    reveal_type(t[1:None:1])  # revealed: tuple[Literal["a"], None, Literal[b"b"]]
    reveal_type(t[None:None:None])  # revealed: tuple[Literal[1], Literal["a"], None, Literal[b"b"]]

    start = 1
    stop = None
    step = 2
    reveal_type(t[start:stop:step])  # revealed: tuple[Literal["a"], Literal[b"b"]]

    reveal_type(t[False:True])  # revealed: tuple[Literal[1]]
    reveal_type(t[True:3])  # revealed: tuple[Literal["a"], None]

    t[0:4:0]  # error: [zero-stepsize-in-slice]
    t[:4:0]  # error: [zero-stepsize-in-slice]
    t[0::0]  # error: [zero-stepsize-in-slice]
    t[::0]  # error: [zero-stepsize-in-slice]

    tuple_slice = t[m:n]
    reveal_type(tuple_slice)  # revealed: tuple[Literal[1, "a", b"b"] | None, ...]

def invalid_slice_bound(t: tuple[int, ...], start: float) -> tuple[int, ...]:
    return t[start:]  # error: [invalid-argument-type]

class I0: ...
class I1: ...
class I2: ...
class I3: ...
class HeterogeneousTupleSubclass(tuple[I0, I1, I2, I3]): ...

def __(t: HeterogeneousTupleSubclass, m: int, n: int):
    reveal_type(t[0:0])  # revealed: tuple[()]
    reveal_type(t[0:1])  # revealed: tuple[I0]
    reveal_type(t[0:2])  # revealed: tuple[I0, I1]
    reveal_type(t[0:4])  # revealed: tuple[I0, I1, I2, I3]
    reveal_type(t[0:5])  # revealed: tuple[I0, I1, I2, I3]
    reveal_type(t[1:3])  # revealed: tuple[I1, I2]

    reveal_type(t[-2:4])  # revealed: tuple[I2, I3]
    reveal_type(t[-3:-1])  # revealed: tuple[I1, I2]
    reveal_type(t[-10:10])  # revealed: tuple[I0, I1, I2, I3]

    reveal_type(t[0:])  # revealed: tuple[I0, I1, I2, I3]
    reveal_type(t[2:])  # revealed: tuple[I2, I3]
    reveal_type(t[4:])  # revealed: tuple[()]
    reveal_type(t[:0])  # revealed: tuple[()]
    reveal_type(t[:2])  # revealed: tuple[I0, I1]
    reveal_type(t[:10])  # revealed: tuple[I0, I1, I2, I3]
    reveal_type(t[:])  # revealed: tuple[I0, I1, I2, I3]

    reveal_type(t[::-1])  # revealed: tuple[I3, I2, I1, I0]
    reveal_type(t[::2])  # revealed: tuple[I0, I2]
    reveal_type(t[-2:-5:-1])  # revealed: tuple[I2, I1, I0]
    reveal_type(t[::-2])  # revealed: tuple[I3, I1]
    reveal_type(t[-1::-3])  # revealed: tuple[I3, I0]

    reveal_type(t[None:2:None])  # revealed: tuple[I0, I1]
    reveal_type(t[1:None:1])  # revealed: tuple[I1, I2, I3]
    reveal_type(t[None:None:None])  # revealed: tuple[I0, I1, I2, I3]

    start = 1
    stop = None
    step = 2
    reveal_type(t[start:stop:step])  # revealed: tuple[I1, I3]

    reveal_type(t[False:True])  # revealed: tuple[I0]
    reveal_type(t[True:3])  # revealed: tuple[I1, I2]

    t[0:4:0]  # error: [zero-stepsize-in-slice]
    t[:4:0]  # error: [zero-stepsize-in-slice]
    t[0::0]  # error: [zero-stepsize-in-slice]
    t[::0]  # error: [zero-stepsize-in-slice]

    tuple_slice = t[m:n]
    reveal_type(tuple_slice)  # revealed: tuple[I0 | I1 | I2 | I3, ...]
```

## Slices into `NewType`s

Slicing a tuple-based `NewType` produces a plain tuple with the sliced element types. The result can
be unpacked to construct another instance of the `NewType`.

```py
from typing import NewType

MyTuple = NewType("MyTuple", tuple[int, str, None])

def _(t: MyTuple, end: int):
    reveal_type(t[:2])  # revealed: tuple[int, str]
    reveal_type(t[1:])  # revealed: tuple[str, None]
    reveal_type(t[::-1])  # revealed: tuple[None, str, int]
    reveal_type(t[::2])  # revealed: tuple[int, None]
    reveal_type(t[:0])  # revealed: tuple[()]
    reveal_type(t[:])  # revealed: tuple[int, str, None]
    reveal_type(t[:end])  # revealed: tuple[int | str | None, ...]
    t[::0]  # error: [zero-stepsize-in-slice]

    prefix: tuple[int, str] = t[:2]
    replaced = MyTuple((*t[:1], "replacement", *t[2:]))
    reveal_type(replaced)  # revealed: MyTuple
```

This also works through multiple layers of `NewType`.

```py
Nested = NewType("Nested", MyTuple)

def _(t: Nested):
    reveal_type(t[:2])  # revealed: tuple[int, str]
```

## Slices into variable-length `NewType`s

```toml
[environment]
python-version = "3.11"
```

```py
from typing import NewType

Homogeneous = NewType("Homogeneous", tuple[int, ...])
Mixed = NewType("Mixed", tuple[int, *tuple[str, ...], bool])

def _(homogeneous: Homogeneous, mixed: Mixed):
    reveal_type(homogeneous[:0])  # revealed: tuple[()]
    reveal_type(homogeneous[1:])  # revealed: tuple[int, ...]
    reveal_type(mixed[:1])  # revealed: tuple[int]
    reveal_type(mixed[1:-1])  # revealed: tuple[str, ...]
    reveal_type(mixed[::-1])  # revealed: tuple[bool, *tuple[str, ...], int]
```

## Slices into mixed tuples

```toml
[environment]
python-version = "3.11"
```

```py
class P0: ...
class P1: ...
class P2: ...
class V: ...
class S0: ...
class S1: ...
class S2: ...

def mixed_static_slices(
    t: tuple[P0, P1, P2, *tuple[V, ...], S0, S1, S2],
) -> None:
    reveal_type(t[:])  # revealed: tuple[P0, P1, P2, *tuple[V, ...], S0, S1, S2]

    reveal_type(t[:0])  # revealed: tuple[()]
    reveal_type(t[5:2])  # revealed: tuple[()]
    reveal_type(t[0:0:-1])  # revealed: tuple[()]
    reveal_type(t[0:-1:-1])  # revealed: tuple[()]

    reveal_type(t[:3])  # revealed: tuple[P0, P1, P2]
    reveal_type(t[:6])  # revealed: tuple[P0, P1, P2, V | S0, V | S0 | S1, V | S0 | S1 | S2]
    reveal_type(t[1:5:2])  # revealed: tuple[P1, V | S0]

    reveal_type(t[-3:])  # revealed: tuple[S0, S1, S2]
    reveal_type(t[2:0:-1])  # revealed: tuple[P2, P1]
    reveal_type(t[-1:-3:-1])  # revealed: tuple[S2, S1]

    reveal_type(t[1:])  # revealed: tuple[P1, P2, *tuple[V, ...], S0, S1, S2]
    reveal_type(t[3:])  # revealed: tuple[*tuple[V, ...], S0, S1, S2]
    reveal_type(t[1:-1])  # revealed: tuple[P1, P2, *tuple[V, ...], S0, S1]

    reveal_type(t[3:5])  # revealed: tuple[V | S0, V | S0 | S1]
    reveal_type(t[2:-1:3])  # revealed: tuple[P2, *tuple[V | S0 | S1, ...]]
    reveal_type(t[::2])  # revealed: tuple[P0, P2, *tuple[V | S0 | S1 | S2, ...]]

    reveal_type(t[::-1])  # revealed: tuple[S2, S1, S0, *tuple[V, ...], P2, P1, P0]
    reveal_type(t[:1:-1])  # revealed: tuple[S2, S1, S0, *tuple[V, ...], P2]
    reveal_type(t[:-9:-1])  # revealed: tuple[S2, S1, S0, *tuple[V | P2 | P1 | P0, ...]]
    reveal_type(t[-2:0:-1])  # revealed: tuple[S1, S0, *tuple[V, ...], P2, P1]

    reveal_type(t[::-2])  # revealed: tuple[S2, S0, *tuple[V | P2 | P1 | P0, ...]]
    reveal_type(t[:0:-2])  # revealed: tuple[S2, S0, *tuple[V | P2 | P1, ...]]
    reveal_type(t[:-9:-2])  # revealed: tuple[S2, S0, *tuple[V | P2 | P1 | P0, ...]]
    reveal_type(t[-3:1:-2])  # revealed: tuple[S0, *tuple[V | P2, ...]]

    reveal_type(t[-4:])  # revealed: tuple[P2 | V, S0, S1, S2]
    reveal_type(t[3::-1])  # revealed: tuple[S0 | V, P2, P1, P0]
    reveal_type(t[-9::-1])  # revealed: tuple[V | P2 | P1 | P0, ...]
    reveal_type(t[-9:0:-1])  # revealed: tuple[V | P2 | P1, ...]
    reveal_type(t[-1:-5:-1])  # revealed: tuple[S2, S1, S0, V | P2]
    reveal_type(t[2147483647::-1])  # revealed: tuple[S2 | S1 | S0 | V | P2 | P1 | P0, ...]

def homogeneous_static_slices(t: tuple[*tuple[V, ...]]) -> None:
    reveal_type(t[:])  # revealed: tuple[V, ...]
    reveal_type(t[-1:-1])  # revealed: tuple[()]
    reveal_type(t[0:-1:-1])  # revealed: tuple[()]
    reveal_type(t[::-1])  # revealed: tuple[V, ...]

def prefix_only_static_slices(t: tuple[P0, *tuple[V, ...]]) -> None:
    reveal_type(t[:])  # revealed: tuple[P0, *tuple[V, ...]]
    reveal_type(t[:-1])  # revealed: tuple[P0 | V, ...]
    reveal_type(t[::-1])  # revealed: tuple[*tuple[V, ...], P0]

def suffix_only_static_slices(t: tuple[*tuple[V, ...], S0, S1]) -> None:
    reveal_type(t[:])  # revealed: tuple[*tuple[V, ...], S0, S1]
    reveal_type(t[1:])  # revealed: tuple[*tuple[V | S0, ...], S1]
    reveal_type(t[1:3])  # revealed: tuple[V | S0 | S1, ...]
    reveal_type(t[::-1])  # revealed: tuple[S1, S0, *tuple[V, ...]]
```

## Indexes into homogeneous and mixed tuples

```toml
[environment]
python-version = "3.11"
```

```py
from typing import Literal

def homogeneous(t: tuple[str, ...]) -> None:
    reveal_type(t[0])  # revealed: str
    reveal_type(t[1])  # revealed: str
    reveal_type(t[2])  # revealed: str
    reveal_type(t[3])  # revealed: str

    reveal_type(t[-1])  # revealed: str
    reveal_type(t[-2])  # revealed: str
    reveal_type(t[-3])  # revealed: str
    reveal_type(t[-4])  # revealed: str

def mixed(t: tuple[Literal[1], Literal[2], Literal[3], *tuple[str, ...], Literal[8], Literal[9], Literal[10]]) -> None:
    reveal_type(t[0])  # revealed: Literal[1]
    reveal_type(t[1])  # revealed: Literal[2]
    reveal_type(t[2])  # revealed: Literal[3]
    reveal_type(t[3])  # revealed: str | Literal[8]
    reveal_type(t[4])  # revealed: str | Literal[8, 9]
    reveal_type(t[5])  # revealed: str | Literal[8, 9, 10]

    reveal_type(t[-1])  # revealed: Literal[10]
    reveal_type(t[-2])  # revealed: Literal[9]
    reveal_type(t[-3])  # revealed: Literal[8]
    reveal_type(t[-4])  # revealed: Literal[3] | str
    reveal_type(t[-5])  # revealed: Literal[2, 3] | str
    reveal_type(t[-6])  # revealed: Literal[1, 2, 3] | str
```

## `tuple` as generic alias

For tuple instances, we can track more detailed information about the length and element types of
the tuple. This information carries over to the generic alias that the tuple is an instance of.

```py
def _(a: tuple, b: tuple[int], c: tuple[int, str], d: tuple[int, ...]) -> None:  # error: [missing-type-argument]
    reveal_type(a)  # revealed: tuple[Unknown, ...]
    reveal_type(b)  # revealed: tuple[int]
    reveal_type(c)  # revealed: tuple[int, str]
    reveal_type(d)  # revealed: tuple[int, ...]

reveal_type(tuple)  # revealed: <class 'tuple'>
reveal_type(tuple[int])  # revealed: <class 'tuple[int]'>
reveal_type(tuple[int, str])  # revealed: <class 'tuple[int, str]'>
reveal_type(tuple[int, ...])  # revealed: <class 'tuple[int, ...]'>
```

```py
from typing import Any

def _(
    # error: [missing-type-argument]
    a: type[tuple],
    b: type[tuple[int]],
    c: type[tuple[int, ...]],
    d: type[tuple[Any, ...]],
) -> None:
    reveal_type(a)  # revealed: type[tuple[Unknown, ...]]
    reveal_type(b)  # revealed: type[tuple[int]]
    reveal_type(c)  # revealed: type[tuple[int, ...]]
    reveal_type(d)  # revealed: type[tuple[Any, ...]]
```

## Inheritance

```toml
[environment]
python-version = "3.9"
```

```py
from ty_extensions._internal import reveal_mro

class A(tuple[int, str]): ...

# revealed: (<class 'A'>, <class 'tuple[int, str]'>, <class 'Sequence[int | str]'>, <class 'Reversible[int | str]'>, <class 'Collection[int | str]'>, <class 'Iterable[int | str]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(A)

class C(tuple): ...  # error: [missing-type-argument]

# revealed: (<class 'C'>, <class 'tuple[Unknown, ...]'>, <class 'Sequence[Unknown]'>, <class 'Reversible[Unknown]'>, <class 'Collection[Unknown]'>, <class 'Iterable[Unknown]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(C)
```

## `typing.Tuple`

### Correspondence with `tuple`

`typing.Tuple` can be used interchangeably with `tuple`:

```py
from typing import Any, Tuple

class A: ...

def _(c: Tuple, d: Tuple[int, A], e: Tuple[Any, ...]):
    reveal_type(c)  # revealed: tuple[Unknown, ...]
    reveal_type(d)  # revealed: tuple[int, A]
    reveal_type(e)  # revealed: tuple[Any, ...]
```

### Conditional import with a `tuple` fallback

```py
try:
    from typing import Tuple
except ImportError:
    Tuple = tuple

def _(pair: Tuple[int, str]):
    reveal_type(pair)  # revealed: tuple[int, str]
```

An invalid element type produces one diagnostic.

```py
pair: Tuple[int, 1]  # error: [invalid-type-form] "Int literals are not allowed"
```

### Conditional alias with an invalid alternative

When one binding is invalid in a type expression, ty keeps the tuple type from the valid binding.

```py
from typing import _SpecialForm

def _(flag: bool, form: _SpecialForm):
    if flag:
        Alias = tuple
    else:
        Alias = form

    def check(pair: Alias[int, str]):  # error: [invalid-type-form]
        reveal_type(pair)  # revealed: tuple[int, str] | Unknown
```

### Inheritance

Inheriting from `Tuple` results in a MRO with `builtins.tuple` and `typing.Generic`. `Tuple` itself
is not a class.

```toml
[environment]
python-version = "3.9"
```

```py
from typing import Tuple
from ty_extensions._internal import reveal_mro

class A(Tuple[int, str]): ...

# revealed: (<class 'A'>, <class 'tuple[int, str]'>, <class 'Sequence[int | str]'>, <class 'Reversible[int | str]'>, <class 'Collection[int | str]'>, <class 'Iterable[int | str]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(A)

class C(Tuple): ...

# revealed: (<class 'C'>, <class 'tuple[Unknown, ...]'>, <class 'Sequence[Unknown]'>, <class 'Reversible[Unknown]'>, <class 'Collection[Unknown]'>, <class 'Iterable[Unknown]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(C)
```

## Union subscript access

```py
def test(val: tuple[str] | tuple[int]):
    reveal_type(val[0])  # revealed: str | int

def test2(val: tuple[str, None] | list[int | float]):
    reveal_type(val[0])  # revealed: str | float
```

## Repeated indexing with a union of indices

An index can select either zero or the value from the previous iteration. Repeatedly adding one can
produce arbitrarily large integers, so the result has type `int`.

```py
from typing import Literal

def count(n: int, index: Literal[0, 1]):
    value = 0
    for _ in range(n):
        value = (0, value)[index] + 1
    reveal_type(value)  # revealed: int
```

## Union subscript access with non-indexable type

```py
def test3(val: tuple[str] | tuple[int] | int):
    # error: [not-subscriptable] "Cannot subscript object of type `int` with no `__getitem__` method"
    reveal_type(val[0])  # revealed: str | int | Unknown
```

## Intersection subscript access

```py
from ty_extensions import Intersection

class Foo: ...
class Bar: ...

def test4(val: Intersection[tuple[Foo], tuple[Bar]]):
    reveal_type(val[0])  # revealed: Foo & Bar
```

## Intersection slice access

```py
from ty_extensions import Intersection

class A: ...
class B: ...
class C: ...
class D: ...

def f(
    x: tuple[A, B],
    y: tuple[C, D],
    z: Intersection[tuple[A, B], tuple[C, D]],
):
    reveal_type(x[1:])  # revealed: tuple[B]
    reveal_type(y[1:])  # revealed: tuple[D]
    reveal_type(z[1:])  # revealed: tuple[B] & tuple[D]
```

```py
class A: ...
class B: ...
class C: ...

def g(x: tuple[A, B]):
    reveal_type(x[1:])  # revealed: tuple[B]
    if isinstance(x, C):
        reveal_type(x[1:])  # revealed: tuple[B]
```
