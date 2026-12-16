# Tests for ty's `instance-layout-conflict` error code

## `__slots__`: not specified or empty

```py
class A: ...

class B:
    __slots__ = ()

class C:
    __slots__ = ("lorem", "ipsum")

class AB(A, B): ...  # fine
class AC(A, C): ...  # fine
class BC(B, C): ...  # fine
class ABC(A, B, C): ...  # fine
```

## `__slots__`: incompatible tuples

```py
class A:
    __slots__ = ("a", "b")

class B:
    __slots__ = ("c", "d")

class C(  # snapshot: instance-layout-conflict
    A,
    B,
): ...
```

```snapshot
error[instance-layout-conflict]: Class will raise `TypeError` at runtime due to incompatible bases
  --> src/mdtest_snippet.py:7:7
   |
 7 |   class C(  # snapshot: instance-layout-conflict
   |  _______^
 8 | |     A,
 9 | |     B,
10 | | ): ...
   | |_^ Bases `A` and `B` cannot be combined in multiple inheritance
info: Two classes cannot coexist in a class's MRO if their instances have incompatible memory layouts
 --> src/mdtest_snippet.py:8:5
  |
8 |     A,
  |     - `A` instances have a distinct memory layout because `A` defines non-empty `__slots__`
9 |     B,
  |     - `B` instances have a distinct memory layout because `B` defines non-empty `__slots__`
```

## `__slots__` are the same value

```py
class A:
    __slots__ = ("a", "b")

class B:
    __slots__ = ("a", "b")

class C(  # error: [instance-layout-conflict]
    A,
    B,
): ...
```

## `__slots__` is a string

```py
class A:
    __slots__ = "abc"

class B:
    __slots__ = ("abc",)

class AB(  # error: [instance-layout-conflict]
    A,
    B,
): ...
```

## Slot names that are not statically known

A nonempty tuple still creates a distinct instance layout when its individual slot names are not
known.

```py
def create(name: str) -> None:
    class A:
        __slots__ = (name,)

    class B:
        __slots__ = ("value",)

    class C(A, B): ...  # error: [instance-layout-conflict]
```

A variable-length tuple also creates a distinct instance layout when its type guarantees at least
one slot name.

```py
from typing_extensions import Unpack

def create_with_variadic_slots(names: tuple[str, Unpack[tuple[str, ...]]]) -> None:
    class VariadicSlots:
        __slots__ = names

    class KnownSlots:
        __slots__ = ("value",)

    class Incompatible(VariadicSlots, KnownSlots): ...  # error: [instance-layout-conflict]
```

## Synthesized `__slots__` from dataclasses

```py
from dataclasses import dataclass

@dataclass(slots=True)
class F: ...

@dataclass(slots=True)
class G: ...

class H(F, G): ...  # fine because both classes have empty `__slots__`

@dataclass(slots=True)
class I:
    x: int

@dataclass(slots=True)
class J:
    y: int

class K(I, J): ...  # error: [instance-layout-conflict]
```

## Invalid `__slots__` definitions

TODO: Emit diagnostics

```py
class NonString1:
    __slots__ = 42

class NonString2:
    __slots__ = b"ar"

class NonIdentifier1:
    __slots__ = "42"

class NonIdentifier2:
    __slots__ = ("lorem", "42")

class NonIdentifier3:
    __slots__ = (e for e in ("lorem", "42"))
```

## Inherited `__slots__`

```py
class A:
    __slots__ = ("a", "b")

class B(A): ...

class C:
    __slots__ = ("c", "d")

class D(C): ...
class E(  # error: [instance-layout-conflict]
    B,
    D,
): ...
```

## A single "disjoint base"

```py
class A:
    __slots__ = ("a", "b")

class B(A): ...
class C(A): ...
class D(B, A): ...  # fine
class E(B, C, A): ...  # fine
```

## Post-hoc modifications to `__slots__`

Concatenating slot names preserves the tuple's exact elements, so both bases contribute a nonempty
instance layout.

```py
class A:
    __slots__ = ()
    __slots__ += ("a", "b")

reveal_type(A.__slots__)  # revealed: tuple[Literal["a"], Literal["b"]]

class B:
    __slots__ = ("c", "d")

class C(A, B): ...  # error: [instance-layout-conflict]
```

## Explicitly annotated `__slots__`

We do not emit false positives on classes with empty `__slots__` definitions, even if the
`__slots__` definitions are annotated with variadic tuples:

```py
class Foo:
    __slots__: tuple[str, ...] = ()

class Bar:
    __slots__: tuple[str, ...] = ()

class Baz(Foo, Bar): ...  # fine
```

## Builtins with implicit layouts

Certain classes implemented in C extensions also have an extended instance memory layout, in the
same way as classes that define non-empty `__slots__`. CPython internally calls all such classes
with a unique instance memory layout "solid bases", but [PEP 800](https://peps.python.org/pep-0800/)
calls these classes "disjoint bases", and this is the term we generally use. The `@disjoint_base`
decorator introduced by this PEP provides a generalised way for type checkers to identify such
classes.

```py
from typing_extensions import Protocol, TypedDict, disjoint_base

# fmt: off

class A(  # snapshot: instance-layout-conflict
    int,
    str
): ...

class B:
    __slots__ = ("b",)

class C(  # snapshot: instance-layout-conflict
    int,
    B,
): ...
class D(int): ...

class E(  # snapshot: instance-layout-conflict
    D,
    str
): ...

class F(int, bytes, bytearray): ...  # snapshot: instance-layout-conflict

@disjoint_base
class G: ...

@disjoint_base
class H: ...
@disjoint_base  # snapshot: invalid-typed-dict-header
class Movie(TypedDict):
    name: str
@disjoint_base  # snapshot: invalid-protocol
class SupportsClose(Protocol):
    def close(self) -> None: ...
class I(  # snapshot: instance-layout-conflict
    G,
    H
): ...
# fmt: on
```

```snapshot
error[instance-layout-conflict]: Class will raise `TypeError` at runtime due to incompatible bases
 --> src/mdtest_snippet.py:5:7
  |
5 |   class A(  # snapshot: instance-layout-conflict
  |  _______^
6 | |     int,
7 | |     str
8 | | ): ...
  | |_^ Bases `int` and `str` cannot be combined in multiple inheritance
info: Two classes cannot coexist in a class's MRO if their instances have incompatible memory layouts
 --> src/mdtest_snippet.py:6:5
  |
6 |     int,
  |     --- `int` instances have a distinct memory layout because of the way `int` is implemented in a C extension
7 |     str
  |     --- `str` instances have a distinct memory layout because of the way `str` is implemented in a C extension


error[instance-layout-conflict]: Class will raise `TypeError` at runtime due to incompatible bases
  --> src/mdtest_snippet.py:13:7
   |
13 |   class C(  # snapshot: instance-layout-conflict
   |  _______^
14 | |     int,
15 | |     B,
16 | | ): ...
   | |_^ Bases `int` and `B` cannot be combined in multiple inheritance
info: Two classes cannot coexist in a class's MRO if their instances have incompatible memory layouts
  --> src/mdtest_snippet.py:14:5
   |
14 |     int,
   |     --- `int` instances have a distinct memory layout because of the way `int` is implemented in a C extension
15 |     B,
   |     - `B` instances have a distinct memory layout because `B` defines non-empty `__slots__`


error[instance-layout-conflict]: Class will raise `TypeError` at runtime due to incompatible bases
  --> src/mdtest_snippet.py:19:7
   |
19 |   class E(  # snapshot: instance-layout-conflict
   |  _______^
20 | |     D,
21 | |     str
22 | | ): ...
   | |_^ Bases `D` and `str` cannot be combined in multiple inheritance
info: Two classes cannot coexist in a class's MRO if their instances have incompatible memory layouts
  --> src/mdtest_snippet.py:20:5
   |
20 |     D,
   |     -
   |     |
   |     `D` instances have a distinct memory layout because `D` inherits from `int`
   |     `int` instances have a distinct memory layout because of the way `int` is implemented in a C extension
21 |     str
   |     --- `str` instances have a distinct memory layout because of the way `str` is implemented in a C extension


error[instance-layout-conflict]: Class will raise `TypeError` at runtime due to incompatible bases
  --> src/mdtest_snippet.py:24:7
   |
24 | class F(int, bytes, bytearray): ...  # snapshot: instance-layout-conflict
   |       ^^^^^^^^^^^^^^^^^^^^^^^^ Bases `int`, `bytes` and `bytearray` cannot be combined in multiple inheritance
info: Two classes cannot coexist in a class's MRO if their instances have incompatible memory layouts
  --> src/mdtest_snippet.py:24:9
   |
24 | class F(int, bytes, bytearray): ...  # snapshot: instance-layout-conflict
   |         ---  -----  --------- `bytearray` instances have a distinct memory layout because of the way `bytearray` is implemented in a C extension
   |         |    |
   |         |    `bytes` instances have a distinct memory layout because of the way `bytes` is implemented in a C extension
   |         `int` instances have a distinct memory layout because of the way `int` is implemented in a C extension


error[invalid-typed-dict-header]: `@disjoint_base` cannot be used with `TypedDict` class `Movie`
  --> src/mdtest_snippet.py:31:1
   |
31 | @disjoint_base  # snapshot: invalid-typed-dict-header
   | ^^^^^^^^^^^^^^


error[invalid-protocol]: `@disjoint_base` cannot be used with protocol class `SupportsClose`
  --> src/mdtest_snippet.py:34:1
   |
34 | @disjoint_base  # snapshot: invalid-protocol
   | ^^^^^^^^^^^^^^


error[instance-layout-conflict]: Class will raise `TypeError` at runtime due to incompatible bases
  --> src/mdtest_snippet.py:37:7
   |
37 |   class I(  # snapshot: instance-layout-conflict
   |  _______^
38 | |     G,
39 | |     H
40 | | ): ...
   | |_^ Bases `G` and `H` cannot be combined in multiple inheritance
info: Two classes cannot coexist in a class's MRO if their instances have incompatible memory layouts
  --> src/mdtest_snippet.py:38:5
   |
38 |     G,
   |     - `G` instances have a distinct memory layout because of the way `G` is implemented in a C extension
39 |     H
   |     - `H` instances have a distinct memory layout because of the way `H` is implemented in a C extension
```

We avoid emitting an `instance-layout-conflict` diagnostic for this class definition, because
`range` is `@final`, so we'll complain about the `class` statement anyway. (We also emit
`invalid-generic-class` here, as `Sequence[str]` and `Sequence[int]` coexist invalidly in this
class's MRO.)

```py
# snapshot: invalid-generic-class
class Foo(range, str): ...  # snapshot: subclass-of-final-class
```

```snapshot
error[invalid-generic-class]: Inconsistent type arguments for `Sequence` among class bases
  --> src/mdtest_snippet.py:43:7
   |
43 | class Foo(range, str): ...  # snapshot: subclass-of-final-class
   |       ^^^^-----^^---^
   |           |      |
   |           |      Later class base inherits from `Sequence[str]`
   |           Earlier class base inherits from `Sequence[int]`


error[subclass-of-final-class]: Class `Foo` cannot inherit from final class `range`
  --> src/mdtest_snippet.py:43:11
   |
43 | class Foo(range, str): ...  # snapshot: subclass-of-final-class
   |           ^^^^^
```

## Multiple "disjoint bases" where one is a subclass of the other

A class is permitted to multiple-inherit from multiple disjoint bases if one is a subclass of the
other:

```py
class A:
    __slots__ = ("a",)

class B(A):
    __slots__ = ("b",)

class C(B, A): ...  # fine
```

The same principle, but a more complex example:

```py
class AA:
    __slots__ = ("a",)

class BB(AA):
    __slots__ = ("b",)

class CC(BB): ...
class DD(AA): ...
class FF(CC, DD): ...  # fine
```

CPython's layout check operates on runtime classes, so type arguments in a generic disjoint base's
inheritance hierarchy do not affect whether the disjoint bases can coexist:

```py
import asyncio
from typing import Any

class Future(asyncio.Future[Any]): ...
class Task(asyncio.Task[Any]): ...
class SubClass(Task, Future): ...  # fine
```

## Disjoint bases with a common ancestor

Adding a base whose disjoint base is a common ancestor of two conflicting disjoint bases does not
resolve the conflict. Here, `Plain` contributes the disjoint base `object`, which is an ancestor of
both `int` and `str`:

```py
class Plain: ...
class A(Plain, int, str): ...  # error: [instance-layout-conflict]
class B(int, str, Plain): ...  # error: [instance-layout-conflict]
```

A shared ancestor with non-empty `__slots__` also does not resolve conflicts between its subclasses,
even when that ancestor appears directly in the bases list:

```py
class Base:
    __slots__ = ("base",)

class Left(Base):
    __slots__ = ("left",)

class Right(Base):
    __slots__ = ("right",)

# snapshot
class C(Left, Right, Base): ...
```

```snapshot
error[instance-layout-conflict]: Class will raise `TypeError` at runtime due to incompatible bases
  --> src/mdtest_snippet.py:14:7
   |
14 | class C(Left, Right, Base): ...
   |       ^^^^^^^^^^^^^^^^^^^^ Bases `Left` and `Right` cannot be combined in multiple inheritance
info: Two classes cannot coexist in a class's MRO if their instances have incompatible memory layouts
  --> src/mdtest_snippet.py:14:9
   |
14 | class C(Left, Right, Base): ...
   |         ----  ----- `Right` instances have a distinct memory layout because `Right` defines non-empty `__slots__`
   |         |
   |         `Left` instances have a distinct memory layout because `Left` defines non-empty `__slots__`
```

## Slot names declared in a list

A list of slot names restricts the instance layout just like a tuple.

```py
class A:
    __slots__ = ["a"]

class B:
    __slots__ = ("b",)

class C(A, B): ...  # error: [instance-layout-conflict]
```

## False negatives

### Possibly unbound `__slots__`

```py
def _(flag: bool):
    class A:
        if flag:
            __slots__ = ("a", "b")

    class B:
        __slots__ = ("c", "d")

    # Might or might not be fine at runtime
    class C(A, B): ...
```

### Bound `__slots__` but with different types

```py
def _(flag: bool):
    class A:
        if flag:
            __slots__ = ("a", "b")
        else:
            __slots__ = ()

    class B:
        __slots__ = ("c", "d")

    # Might or might not be fine at runtime
    class C(A, B): ...
```

### Diagnostic if `__slots__` is externally modified

We special-case type inference for `__slots__` and return the pure inferred type, even if the symbol
is not declared — a case in which we union with `Unknown` for other public symbols. The reason for
this is that `__slots__` has a special handling in the runtime. Modifying it externally is actually
allowed, but those changes do not take effect. If you have a class `C` with `__slots__ = ("foo",)`
and externally set `C.__slots__ = ("bar",)`, you still can't access `C.bar`. And you can still
access `C.foo`. We therefore issue a diagnostic for such assignments:

```py
class A:
    __slots__ = ("a",)

    # Modifying `__slots__` from within the class body is fine:
    __slots__ = ("a", "b")

# No `Unknown` here:
reveal_type(A.__slots__)  # revealed: tuple[Literal["a"], Literal["b"]]

# But modifying it externally is not:

# error: [invalid-assignment]
A.__slots__ = ("a",)

# error: [invalid-assignment]
A.__slots__ = ("a", "b_new")

# error: [invalid-assignment]
A.__slots__ = ("a", "b", "c")
```
