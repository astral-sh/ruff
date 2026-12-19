# Disjointness relation

Two types `S` and `T` are disjoint if they have no overlap; that is, their intersection `S & T` is
empty (equivalent to `Never`).

## Basic builtin types

For basic builtin types, disjointness simply means that no runtime object can inhabit both types.

```pyi
from typing_extensions import LiteralString
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

# No object can be both a `bool` and a `str`.
static_assert(is_disjoint_from(bool, str))

# But the same object can be a `bool`, an `int`, and an `object`.
static_assert(not is_disjoint_from(bool, bool))
static_assert(not is_disjoint_from(bool, int))
static_assert(not is_disjoint_from(bool, object))

static_assert(not is_disjoint_from(LiteralString, LiteralString))
static_assert(not is_disjoint_from(str, LiteralString))
```

## Class hierarchies

Classes overlap through a common subclass unless finality or incompatible metaclasses prevent it.

```pyi
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from, is_subtype_of
from typing import final

class A: ...
class B1(A): ...
class B2(A): ...

# B1 and B2 are subclasses of A, so they are not disjoint from A:
static_assert(not is_disjoint_from(A, B1))
static_assert(not is_disjoint_from(A, B2))

# The two subclasses B1 and B2 are also not disjoint ...
static_assert(not is_disjoint_from(B1, B2))

# ... because they could share a common subclass ...
class C(B1, B2): ...

# ... which lies in their intersection:
static_assert(is_subtype_of(C, B1 & B2))

# However, if a class is marked final, it cannot be subclassed ...
@final
class FinalSubclass(A): ...

static_assert(not is_disjoint_from(FinalSubclass, A))

# ... which makes it disjoint from B1, B2:
static_assert(is_disjoint_from(B1, FinalSubclass))
static_assert(is_disjoint_from(B2, FinalSubclass))

# Instance types can also be disjoint if they have disjoint metaclasses.
# No possible subclass of `Meta1` and `Meta2` could exist, therefore
# no possible subclass of `UsesMeta1` and `UsesMeta2` can exist:
class Meta1(type): ...
class UsesMeta1(metaclass=Meta1): ...

@final
class Meta2(type): ...

class UsesMeta2(metaclass=Meta2): ...

static_assert(is_disjoint_from(UsesMeta1, UsesMeta2))
```

## `@final` builtin types

Some builtin types are declared as `@final`:

```py
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

class Foo: ...

# `range`, `slice` and `memoryview` are all declared as `@final`:
static_assert(is_disjoint_from(range, Foo))
static_assert(is_disjoint_from(type[range], type[Foo]))
static_assert(is_disjoint_from(slice, Foo))
static_assert(is_disjoint_from(type[slice], type[Foo]))
static_assert(is_disjoint_from(memoryview, Foo))
static_assert(is_disjoint_from(type[memoryview], type[Foo]))
```

## Gradual types

Gradual types are not disjoint if any possible materialization is not disjoint.

```pyi
from typing import Any
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

static_assert(not is_disjoint_from(Any, bool))
static_assert(not is_disjoint_from(Any, Any))
static_assert(not is_disjoint_from(Any, ~Any))
```

## Subclasses of `Any`

Instances of a class that explicitly inherits from `Any` are assignable even to unrelated final
classes and literal types. They can overlap those types without being subtypes of them.

```pyi
from typing import Any, Literal, final
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to, is_disjoint_from, is_subtype_of

class Proxy(Any): ...

@final
class Target: ...

static_assert(is_assignable_to(Proxy, Target))
static_assert(not is_subtype_of(Proxy, Target))
static_assert(not is_disjoint_from(Proxy, Target))
static_assert(not is_disjoint_from(Target, Proxy))
static_assert(not is_disjoint_from(Proxy, Literal[1]))
static_assert(not is_disjoint_from(Literal[1], Proxy))
```

An indirect subclass can also stand in for a type that is disjoint from another of its bases. We
still know that every `IntProxy` is a `Proxy`:

```pyi
class IntProxy(int, Proxy): ...

static_assert(is_disjoint_from(int, str))
static_assert(is_assignable_to(IntProxy, str))
static_assert(not is_disjoint_from(IntProxy, str))
static_assert(is_disjoint_from(IntProxy, ~Proxy))
```

In contrast, an unresolved base or a base expression of type `Any` stands for an unknown class. It
cannot be `Target` because `Target` is final:

```pyi
from missing import UnknownBase  # error: [import-not-found]

base: Any

class FromUnknown(UnknownBase): ...
class FromDynamic(base): ...

static_assert(is_disjoint_from(FromUnknown, Target))
static_assert(is_disjoint_from(FromDynamic, Target))
```

## "Disjoint base" builtin types

Most other builtins can be subclassed and can even be used in multiple inheritance. However, builtin
classes *cannot* generally be used in multiple inheritance with other builtin types. This is because
the CPython interpreter considers these classes "solid bases": due to the way they are implemented
in C, they have atypical instance memory layouts. No class can ever have more than one "solid base"
in its MRO.

[PEP 800](https://peps.python.org/pep-0800/) provides a generalised way for type checkers to know
whether a class has an atypical instance memory layout via the `@disjoint_base` decorator; we
generally use the term "disjoint base" for these classes.

```py
import asyncio
from typing import Any
from typing_extensions import disjoint_base
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

class Foo: ...

# error: [missing-type-argument]
static_assert(is_disjoint_from(list, dict))  # error: [missing-type-argument]
static_assert(is_disjoint_from(list[Foo], dict))  # error: [missing-type-argument]
static_assert(is_disjoint_from(list[Any], dict))  # error: [missing-type-argument]
static_assert(is_disjoint_from(list, dict[Foo, Foo]))  # error: [missing-type-argument]
static_assert(is_disjoint_from(list[Foo], dict[Foo, Foo]))
static_assert(is_disjoint_from(list[Any], dict[Foo, Foo]))
static_assert(is_disjoint_from(list, dict[Any, Any]))  # error: [missing-type-argument]
static_assert(is_disjoint_from(list[Foo], dict[Any, Any]))
static_assert(is_disjoint_from(list[Any], dict[Any, Any]))
# error: [missing-type-argument]
static_assert(is_disjoint_from(type[list], type[dict]))  # error: [missing-type-argument]

# error: [missing-type-argument]
static_assert(is_disjoint_from(asyncio.Task, dict))  # error: [missing-type-argument]
# error: [missing-type-argument]
static_assert(not is_disjoint_from(asyncio.Task, asyncio.Future))  # error: [missing-type-argument]
# error: [missing-type-argument]
static_assert(not is_disjoint_from(type[asyncio.Task], type[asyncio.Future]))  # error: [missing-type-argument]

@disjoint_base
class A: ...

@disjoint_base
class B: ...

static_assert(is_disjoint_from(A, B))
```

## Other disjoint bases

As well as certain classes that are implemented in C extensions, any class that declares non-empty
`__slots__` is also considered a "disjoint base"; these types are also considered to be disjoint by
ty:

```py
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

class A:
    __slots__ = ("a",)

class B:
    __slots__ = ("a",)

class C:
    __slots__ = ()

static_assert(is_disjoint_from(A, B))
static_assert(is_disjoint_from(type[A], type[B]))
static_assert(not is_disjoint_from(A, C))
static_assert(not is_disjoint_from(type[A], type[C]))
static_assert(not is_disjoint_from(B, C))
static_assert(not is_disjoint_from(type[B], type[C]))
```

Two disjoint bases are not disjoint if one inherits from the other, however:

```py
class D(A):
    __slots__ = ("d",)

static_assert(is_disjoint_from(D, B))
static_assert(not is_disjoint_from(D, A))
```

## Dataclasses

Dataclasses with incompatible non-empty slots are disjoint; those with empty slots can overlap.

```py
from dataclasses import dataclass
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

@dataclass(slots=True)
class F: ...

@dataclass(slots=True)
class G: ...

@dataclass(slots=True)
class I:
    x: int

@dataclass(slots=True)
class J:
    y: int

# A dataclass with empty `__slots__` is not disjoint from another dataclass with `__slots__`
static_assert(not is_disjoint_from(F, G))
static_assert(not is_disjoint_from(F, I))
static_assert(not is_disjoint_from(G, I))
static_assert(not is_disjoint_from(F, J))
static_assert(not is_disjoint_from(G, J))

# But two dataclasses with non-empty `__slots__` are disjoint
static_assert(is_disjoint_from(I, J))
```

## Tuple types

Tuple types are disjoint when their lengths or corresponding element types cannot overlap.

```py
from typing_extensions import Literal, Never
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_disjoint_from

static_assert(is_disjoint_from(tuple[()], TypeOf[object]))
static_assert(is_disjoint_from(tuple[()], TypeOf[Literal]))

static_assert(is_disjoint_from(tuple[None], None))
static_assert(is_disjoint_from(tuple[None], Literal[b"a"]))
static_assert(is_disjoint_from(tuple[None], Literal["a"]))
static_assert(is_disjoint_from(tuple[None], Literal[1]))
static_assert(is_disjoint_from(tuple[None], Literal[True]))

static_assert(is_disjoint_from(tuple[Literal[1]], tuple[Literal[2]]))
static_assert(is_disjoint_from(tuple[Literal[1], Literal[2]], tuple[Literal[1]]))
static_assert(is_disjoint_from(tuple[Literal[1], Literal[2]], tuple[Literal[1], Literal[3]]))

static_assert(not is_disjoint_from(tuple[Literal[1], Literal[2]], tuple[Literal[1], int]))
static_assert(not is_disjoint_from(tuple[Literal[1], Literal[2]], tuple[int, ...]))

# TODO: should pass
static_assert(is_disjoint_from(tuple[int, int], tuple[None, ...]))  # error: [static-assert-error]
```

## Unions

A union is disjoint from another type when none of its alternatives overlap that type.

```py
from typing_extensions import Literal
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

static_assert(is_disjoint_from(Literal[1, 2], Literal[3]))
static_assert(is_disjoint_from(Literal[1, 2], Literal[3, 4]))

static_assert(not is_disjoint_from(Literal[1, 2], Literal[2]))
static_assert(not is_disjoint_from(Literal[1, 2], Literal[2, 3]))
```

## Intersections

Positive requirements and negations can make an intersection disjoint from another type.

```pyi
from typing_extensions import Literal, final, Any, LiteralString
from ty_extensions import static_assert, AlwaysFalsy
from ty_extensions._internal import is_disjoint_from

@final
class P: ...

@final
class Q: ...

@final
class R: ...

# For three pairwise disjoint classes ...
static_assert(is_disjoint_from(P, Q))
static_assert(is_disjoint_from(P, R))
static_assert(is_disjoint_from(Q, R))

# ... their intersections are also disjoint:
static_assert(is_disjoint_from(P & Q, R))
static_assert(is_disjoint_from(P & R, Q))
static_assert(is_disjoint_from(Q & R, P))

# On the other hand, for non-disjoint classes ...
class X: ...
class Y: ...
class Z: ...

static_assert(not is_disjoint_from(X, Y))
static_assert(not is_disjoint_from(X, Z))
static_assert(not is_disjoint_from(Y, Z))

# ... their intersections are also not disjoint:
static_assert(not is_disjoint_from(X & Y, Z))
static_assert(not is_disjoint_from(X & Z, Y))
static_assert(not is_disjoint_from(Y & Z, X))

# If one side has a positive fully-static element and the other side has a negative of that element, they are disjoint
static_assert(is_disjoint_from(int, ~int))
static_assert(is_disjoint_from(X & Y & ~Z, X & Z))
static_assert(is_disjoint_from(X & ~Literal[1], Literal[1]))

class Parent: ...
class Child(Parent): ...

static_assert(not is_disjoint_from(Parent, Child))
static_assert(not is_disjoint_from(Parent, ~Child))
static_assert(not is_disjoint_from(~Parent, ~Child))
static_assert(is_disjoint_from(~Parent, Child))
static_assert(is_disjoint_from(X & ~Parent, Child))
static_assert(is_disjoint_from(X & ~Parent, X & Child))

static_assert(not is_disjoint_from(Any & X, Any & ~Y))
static_assert(not is_disjoint_from(Any & ~Y, Any & X))

static_assert(is_disjoint_from(int & Any, ~int))
static_assert(is_disjoint_from(~int, int & Any))

# TODO https://github.com/astral-sh/ty/issues/216
static_assert(is_disjoint_from(AlwaysFalsy, LiteralString & ~Literal[""]))  # error: [static-assert-error]
```

## Special types

Some typing constructs and precisely described runtime values have their own disjointness rules.

### `Never`

`Never` is disjoint from every type, including itself.

```py
from typing_extensions import Never
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

static_assert(is_disjoint_from(Never, Never))
static_assert(is_disjoint_from(Never, None))
static_assert(is_disjoint_from(Never, int))
static_assert(is_disjoint_from(Never, object))
```

### `None`

`None` overlaps only with types that can contain the `None` object.

```pyi
from typing_extensions import Literal, LiteralString
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

static_assert(is_disjoint_from(None, Literal[True]))
static_assert(is_disjoint_from(None, Literal[1]))
static_assert(is_disjoint_from(None, Literal["test"]))
static_assert(is_disjoint_from(None, Literal[b"test"]))
static_assert(is_disjoint_from(None, LiteralString))
static_assert(is_disjoint_from(None, int))
static_assert(is_disjoint_from(None, type[object]))

static_assert(not is_disjoint_from(None, None))
static_assert(not is_disjoint_from(None, int | None))
static_assert(not is_disjoint_from(None, object))

static_assert(is_disjoint_from(int & ~str, None))
static_assert(is_disjoint_from(None, int & ~str))
```

### Literals

Literal types are disjoint when their values or runtime types cannot overlap.

```pyi
from typing_extensions import Literal, LiteralString
from ty_extensions import static_assert, AlwaysFalsy, AlwaysTruthy
from ty_extensions._internal import TypeOf, is_disjoint_from
from enum import Enum

class Answer(Enum):
    NO = 0
    YES = 1

static_assert(is_disjoint_from(Literal[True], Literal[False]))
static_assert(is_disjoint_from(Literal[True], Literal[1]))
static_assert(is_disjoint_from(Literal[False], Literal[0]))

static_assert(is_disjoint_from(Literal[1], Literal[2]))

static_assert(is_disjoint_from(Literal["a"], Literal["b"]))

static_assert(is_disjoint_from(Literal[b"a"], LiteralString))
static_assert(is_disjoint_from(Literal[b"a"], Literal[b"b"]))
static_assert(is_disjoint_from(Literal[b"a"], Literal["a"]))

static_assert(is_disjoint_from(Literal[Answer.YES], Literal[Answer.NO]))
static_assert(is_disjoint_from(Literal[Answer.YES], int))
static_assert(not is_disjoint_from(Literal[Answer.YES], Answer))

static_assert(is_disjoint_from(type[object], TypeOf[Literal]))
static_assert(is_disjoint_from(type[str], LiteralString))

static_assert(not is_disjoint_from(Literal[True], Literal[True]))
static_assert(not is_disjoint_from(Literal[False], Literal[False]))
static_assert(not is_disjoint_from(Literal[True], bool))
static_assert(not is_disjoint_from(Literal[True], int))

static_assert(not is_disjoint_from(Literal[1], Literal[1]))

static_assert(not is_disjoint_from(Literal["a"], Literal["a"]))
static_assert(not is_disjoint_from(Literal["a"], LiteralString))
static_assert(not is_disjoint_from(Literal["a"], str))

# TODO: No errors
# error: [static-assert-error]
static_assert(is_disjoint_from(AlwaysFalsy, LiteralString & ~Literal[""]))
# error: [static-assert-error]
static_assert(is_disjoint_from(~Literal[True] & ~Literal[False], bool))
# error: [static-assert-error]
static_assert(is_disjoint_from(AlwaysFalsy & ~Literal[False], bool))
# error: [static-assert-error]
static_assert(is_disjoint_from(AlwaysTruthy & ~Literal[True], bool))

# TODO: No errors
# The condition `is_disjoint(T, ~T)` must still be satisfied after the following transformations:
# `LiteralString & AlwaysTruthy` -> `LiteralString & ~Literal[""]`
# error: [static-assert-error]
static_assert(is_disjoint_from(LiteralString & AlwaysTruthy, ~LiteralString | AlwaysFalsy))
# `LiteralString & ~AlwaysFalsy`  -> `LiteralString & ~Literal[""]`
# error: [static-assert-error]
static_assert(is_disjoint_from(LiteralString & ~AlwaysFalsy, ~LiteralString | AlwaysFalsy))
```

### Class, module and function literals

Class, module, and function literal types for distinct runtime objects are disjoint.

```toml
[environment]
python-version = "3.12"
```

```py
from types import ModuleType, FunctionType
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_disjoint_from

class A: ...
class B: ...

type LiteralA = TypeOf[A]
type LiteralB = TypeOf[B]

# Class literals for different classes are always disjoint.
# They are singleton types that only contain the class object itself.
static_assert(is_disjoint_from(LiteralA, LiteralB))

# The class A is a subclass of A, so A is not disjoint from type[A]:
static_assert(not is_disjoint_from(LiteralA, type[A]))

# The class A is disjoint from type[B] because it's not a subclass of B:
static_assert(is_disjoint_from(LiteralA, type[B]))

# However, type[A] is not disjoint from type[B], as there could be
# classes that inherit from both A and B:
static_assert(not is_disjoint_from(type[A], type[B]))

import random
import math

static_assert(is_disjoint_from(TypeOf[random], TypeOf[math]))
static_assert(not is_disjoint_from(TypeOf[random], ModuleType))
static_assert(not is_disjoint_from(TypeOf[random], object))

def f(): ...
def g(): ...

static_assert(is_disjoint_from(TypeOf[f], TypeOf[g]))
static_assert(not is_disjoint_from(TypeOf[f], FunctionType))
static_assert(not is_disjoint_from(TypeOf[f], object))
```

### Specialized function literals

Different specializations of an unbound method have incompatible signatures and are considered to
inhabit disjoint types, even if the two different specializations occupy the same memory address at
runtime:

```toml
[environment]
python-version = "3.12"
```

```py
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_disjoint_from

class C[T]:
    def method(self, value: T) -> T:
        return value

int_method = C[int].method
str_method = C[str].method
static_assert(is_disjoint_from(TypeOf[int_method], TypeOf[str_method]))
reveal_type(int_method(C[int](), 1))  # revealed: int
reveal_type(str_method(C[str](), "a"))  # revealed: str
```

### Partial functions

Partials of distinct function literals are disjoint because their read-only `func` attributes cannot
refer to the same function. The same applies to their `__call__` methods:

```py
from collections.abc import Callable
from functools import partial
from typing import Any
from ty_extensions import Top, static_assert
from ty_extensions._internal import TypeOf, is_disjoint_from

def f() -> int:
    return 0

def g() -> int:
    return 0

partial_f = partial(f)
partial_g = partial(g)

static_assert(not is_disjoint_from(TypeOf[partial_f], partial[int]))
static_assert(is_disjoint_from(TypeOf[partial_f], partial[str]))

static_assert(is_disjoint_from(TypeOf[partial_f], TypeOf[partial_g]))
static_assert(is_disjoint_from(TypeOf[partial_g], TypeOf[partial_f]))
static_assert(is_disjoint_from(TypeOf[partial_f.__call__], TypeOf[partial_g.__call__]))
static_assert(is_disjoint_from(TypeOf[partial_g.__call__], TypeOf[partial_f.__call__]))
```

The partial of a function literal is not disjoint from the partial of a callable type with the same
signature:

```py
def _(h: Callable[[], int]):
    partial_h = partial(h)

    static_assert(not is_disjoint_from(TypeOf[partial_f], TypeOf[partial_h]))
    static_assert(not is_disjoint_from(TypeOf[partial_h], TypeOf[partial_f]))
    static_assert(not is_disjoint_from(TypeOf[partial_f.__call__], TypeOf[partial_h.__call__]))
    static_assert(not is_disjoint_from(TypeOf[partial_h.__call__], TypeOf[partial_f.__call__]))
```

A partial is also not disjoint from its top materialization:

```py
def _(h: Callable[[], Any]):
    partial_h = partial(h)

    static_assert(not is_disjoint_from(TypeOf[partial_h], Top[TypeOf[partial_h]]))
    static_assert(not is_disjoint_from(Top[TypeOf[partial_h]], TypeOf[partial_h]))
    static_assert(not is_disjoint_from(TypeOf[partial_h.__call__], Top[TypeOf[partial_h.__call__]]))
    static_assert(not is_disjoint_from(Top[TypeOf[partial_h.__call__]], TypeOf[partial_h.__call__]))
```

### Bound methods

Bound methods are disjoint when their names or possible receiver types cannot overlap.

```py
from typing import final
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_disjoint_from

class A:
    def foo(self) -> None: ...
    def bar(self) -> None: ...

class B:
    def foo(self) -> None: ...

# Bound methods with different names are disjoint.
static_assert(is_disjoint_from(TypeOf[A().foo], TypeOf[A().bar]))

# Bound methods with the same name but different self types are not disjoint, because a subclass
# could inherit from both...
static_assert(not is_disjoint_from(TypeOf[A().foo], TypeOf[B().foo]))

@final
class F1:
    def foo(self) -> None: ...

@final
class F2:
    def foo(self) -> None: ...

# ...unless one or both of those classes are `@final`.
static_assert(is_disjoint_from(TypeOf[A().foo], TypeOf[F2().foo]))
static_assert(is_disjoint_from(TypeOf[B().foo], TypeOf[F2().foo]))
static_assert(is_disjoint_from(TypeOf[F1().foo], TypeOf[F2().foo]))
```

### Bound `@final` methods

Two different `@final` methods are disjoint, even if they share the same name and neither class is
`@final`, because no subclass could satisfy both without overriding one:

```py
from typing import final
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_disjoint_from

class C:
    @final
    def foo(self) -> None: ...

class D:
    @final
    def foo(self) -> None: ...

static_assert(is_disjoint_from(TypeOf[C().foo], TypeOf[D().foo]))
```

We do have to be careful not to get confused when the same `@final` method has different (but
compatible) bound self types:

```py
class E(C): ...

# `E.foo` and `C.foo` are the same method, so `E().foo` satisfies both `BoundMethod` types.
static_assert(not is_disjoint_from(TypeOf[E().foo], TypeOf[C().foo]))
static_assert(is_disjoint_from(TypeOf[E().foo], TypeOf[D().foo]))
```

Also, we can't establish disjointness when only one of the methods is `@final`. Consider this tricky
multiple inheritance case:

```py
class F:
    def foo(self) -> None: ...

static_assert(not is_disjoint_from(TypeOf[C().foo], TypeOf[F().foo]))
static_assert(not is_disjoint_from(TypeOf[D().foo], TypeOf[F().foo]))

class G(C, F): ...

static_assert(not is_disjoint_from(TypeOf[C().foo], TypeOf[G().foo]))
static_assert(is_disjoint_from(TypeOf[D().foo], TypeOf[G().foo]))
static_assert(not is_disjoint_from(TypeOf[F().foo], TypeOf[G().foo]))
```

### `AlwaysTruthy` and `AlwaysFalsy`

`AlwaysTruthy` and `AlwaysFalsy` are disjoint from types with incompatible truthiness.

```py
from ty_extensions import AlwaysFalsy, AlwaysTruthy, static_assert
from ty_extensions._internal import is_disjoint_from
from typing import Literal

static_assert(is_disjoint_from(None, AlwaysTruthy))
static_assert(not is_disjoint_from(None, AlwaysFalsy))

static_assert(is_disjoint_from(AlwaysFalsy, AlwaysTruthy))
static_assert(not is_disjoint_from(str, AlwaysFalsy))
static_assert(not is_disjoint_from(str, AlwaysTruthy))

static_assert(is_disjoint_from(Literal[1, 2], AlwaysFalsy))
static_assert(not is_disjoint_from(Literal[0, 1], AlwaysTruthy))
```

### Instance types versus `type[T]` types

An instance type is disjoint from a `type[T]` type if the instance type is `@final` and the class of
the instance type is not a subclass of `T`'s metaclass.

```py
from typing import final
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

@final
class Foo: ...

static_assert(is_disjoint_from(Foo, type[int]))
static_assert(is_disjoint_from(type[object], Foo))
static_assert(is_disjoint_from(type[dict], Foo))  # error: [missing-type-argument]

# Instance types can be disjoint from `type[]` types
# even if the instance type is a subtype of `type`

@final
class Meta1(type): ...

class UsesMeta1(metaclass=Meta1): ...

static_assert(not is_disjoint_from(Meta1, type[UsesMeta1]))

class Meta2(type): ...
class UsesMeta2(metaclass=Meta2): ...

static_assert(not is_disjoint_from(Meta2, type[UsesMeta2]))
static_assert(is_disjoint_from(Meta1, type[UsesMeta2]))
```

### `type[T]` versus `type[S]`

By the same token, `type[T]` is disjoint from `type[S]` if `T` is `@final`, `S` is `@final`, or the
metaclass of `T` is disjoint from the metaclass of `S`.

```py
from typing import final
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

@final
class Meta1(type): ...

class Meta2(type): ...

static_assert(is_disjoint_from(type[Meta1], type[Meta2]))

class UsesMeta1(metaclass=Meta1): ...
class UsesMeta2(metaclass=Meta2): ...

static_assert(is_disjoint_from(type[UsesMeta1], type[UsesMeta2]))
```

### Generic class types versus `object`

`type[T]` overlaps `object`, whether the type variable is unbounded, bounded, or constrained.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Never, TypeVar
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

T = TypeVar("T")

def unbounded_legacy(cls: type[T]):
    static_assert(not is_disjoint_from(object, type[T]))
    static_assert(not is_disjoint_from(type[T], object))

def unbounded_pep695[T](cls: type[T]):
    static_assert(not is_disjoint_from(object, type[T]))
    static_assert(not is_disjoint_from(type[T], object))

Bound = TypeVar("Bound", bound=int)

def bounded_legacy(cls: type[Bound]):
    static_assert(not is_disjoint_from(object, type[Bound]))
    static_assert(not is_disjoint_from(type[Bound], object))

def bounded_pep695[T: int](cls: type[T]):
    static_assert(not is_disjoint_from(object, type[T]))
    static_assert(not is_disjoint_from(type[T], object))

Constrained = TypeVar("Constrained", int, str)

def constrained_legacy(cls: type[Constrained]):
    static_assert(not is_disjoint_from(object, type[Constrained]))
    static_assert(not is_disjoint_from(type[Constrained], object))

def constrained_pep695[T: (int, str)](cls: type[T]):
    static_assert(not is_disjoint_from(object, type[T]))
    static_assert(not is_disjoint_from(type[T], object))
```

If `T` is bounded by `Never`, `type[T]` is uninhabited and disjoint from `object`.

```py
Bottom = TypeVar("Bottom", bound=Never)

def bottom_legacy(cls: type[Bottom]):
    static_assert(is_disjoint_from(object, type[Bottom]))
    static_assert(is_disjoint_from(type[Bottom], object))

def bottom_pep695[T: Never](cls: type[T]):
    static_assert(is_disjoint_from(object, type[T]))
    static_assert(is_disjoint_from(type[T], object))
```

### Generic class types versus metaclass base classes

A class described by `type[T]` is an instance of its metaclass's base classes.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import TypeVar
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

class Base: ...
class Meta(type, Base): ...
class C(metaclass=Meta): ...

T = TypeVar("T", bound=C)

def check_legacy(cls: type[T]):
    static_assert(not is_disjoint_from(type[T], Base))
    static_assert(not is_disjoint_from(Base, type[T]))
    static_assert(is_disjoint_from(type[T], int))
    static_assert(is_disjoint_from(int, type[T]))

def check_pep695[T: C](cls: type[T]):
    static_assert(not is_disjoint_from(type[T], Base))
    static_assert(not is_disjoint_from(Base, type[T]))
    static_assert(is_disjoint_from(type[T], int))
    static_assert(is_disjoint_from(int, type[T]))
```

### Protocol-bounded class types

Classes that implement a protocol can have metaclasses unrelated to the protocol's own metaclass.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import NewType, Protocol, TypeVar, final
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

@final
class Meta(type): ...

class P(Protocol):
    def f(self) -> int: ...

T = TypeVar("T", bound=P)

def check_legacy(cls: type[T]):
    static_assert(not is_disjoint_from(type[T], Meta))
    static_assert(not is_disjoint_from(Meta, type[T]))

def check_pep695[T: P](cls: type[T]):
    static_assert(not is_disjoint_from(type[T], Meta))
    static_assert(not is_disjoint_from(Meta, type[T]))
```

The same applies to a `NewType` based on such a metaclass.

```py
TaggedMeta = NewType("TaggedMeta", Meta)

def check_newtype_legacy(cls: type[T]):
    static_assert(not is_disjoint_from(type[T], TaggedMeta))
    static_assert(not is_disjoint_from(TaggedMeta, type[T]))

def check_newtype_pep695[T: P](cls: type[T]):
    static_assert(not is_disjoint_from(type[T], TaggedMeta))
    static_assert(not is_disjoint_from(TaggedMeta, type[T]))
```

### Final-bounded class types versus protocols

A class bounded by a final class cannot gain a missing protocol member through subclassing.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Protocol, TypeVar, final
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

@final
class C: ...

class HasValue(Protocol):
    value: int

T = TypeVar("T", bound=C)

def check_legacy(cls: type[T]):
    static_assert(is_disjoint_from(type[T], HasValue))
    static_assert(is_disjoint_from(HasValue, type[T]))

def check_pep695[T: C](cls: type[T]):
    static_assert(is_disjoint_from(type[T], HasValue))
    static_assert(is_disjoint_from(HasValue, type[T]))
```

### Generic class types versus their negations

```toml
[environment]
python-version = "3.12"
```

```py
from typing import TypeVar
from ty_extensions import Not, static_assert
from ty_extensions._internal import is_disjoint_from

T = TypeVar("T")

def check_legacy(cls: type[T]):
    static_assert(is_disjoint_from(type[T], Not[type[T]]))
    static_assert(is_disjoint_from(Not[type[T]], type[T]))

def check_pep695[T](cls: type[T]):
    static_assert(is_disjoint_from(type[T], Not[type[T]]))
    static_assert(is_disjoint_from(Not[type[T]], type[T]))
```

The types remain disjoint when the negation is combined with another disjoint type in a union.

```py
def check_union_legacy(cls: type[T]):
    static_assert(is_disjoint_from(type[T], Not[type[T]] | int))
    static_assert(is_disjoint_from(Not[type[T]] | int, type[T]))

def check_union_pep695[T](cls: type[T]):
    static_assert(is_disjoint_from(type[T], Not[type[T]] | int))
    static_assert(is_disjoint_from(Not[type[T]] | int, type[T]))
```

### `property`

Property descriptors and property-bearing classes are disjoint from incompatible final classes or
protocol requirements.

```py
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_disjoint_from
from typing import final, Protocol, Literal

class C:
    @property
    def prop(self) -> int:
        return 1

reveal_type(C.prop)  # revealed: property

@final
class D:
    pass

class Whatever: ...

static_assert(not is_disjoint_from(Whatever, TypeOf[C.prop]))
static_assert(not is_disjoint_from(TypeOf[C.prop], Whatever))
static_assert(is_disjoint_from(TypeOf[C.prop], D))
static_assert(is_disjoint_from(D, TypeOf[C.prop]))

@final
class E:
    @property
    def prop(self) -> int:
        return 1

class F:
    prop: Literal["a"]

class HasIntProp(Protocol):
    @property
    def prop(self) -> int: ...

class HasReadWriteIntProp(Protocol):
    @property
    def prop(self) -> int: ...
    @prop.setter
    def prop(self, value: int) -> None: ...

static_assert(not is_disjoint_from(HasIntProp, E))
static_assert(is_disjoint_from(HasIntProp, F))
static_assert(is_disjoint_from(HasReadWriteIntProp, E))
```

### `TypeGuard` and `TypeIs`

`TypeGuard` and `TypeIs` represent boolean return values, so they overlap `bool` but not `str`.

```py
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from
from typing_extensions import TypeGuard, TypeIs

static_assert(not is_disjoint_from(bool, TypeGuard[str]))
static_assert(not is_disjoint_from(bool, TypeIs[str]))

static_assert(is_disjoint_from(str, TypeGuard[str]))
static_assert(is_disjoint_from(str, TypeIs[str]))
```

Either kind of type guard can return `True` or `False`, so both overlap with each boolean literal.

```py
from typing import Literal

static_assert(not is_disjoint_from(TypeGuard[str], Literal[True]))
static_assert(not is_disjoint_from(TypeGuard[str], Literal[False]))
static_assert(not is_disjoint_from(TypeIs[str], Literal[True]))
static_assert(not is_disjoint_from(TypeIs[str], Literal[False]))

static_assert(not is_disjoint_from(Literal[True], TypeGuard[str]))
static_assert(not is_disjoint_from(Literal[False], TypeGuard[str]))
static_assert(not is_disjoint_from(Literal[True], TypeIs[str]))
static_assert(not is_disjoint_from(Literal[False], TypeIs[str]))
```

The integer literals `0` and `1` are distinct from boolean literals, so they remain disjoint from
type guard return types.

```py
static_assert(is_disjoint_from(TypeGuard[str], Literal[0]))
static_assert(is_disjoint_from(TypeIs[str], Literal[1]))
static_assert(is_disjoint_from(Literal[1], TypeGuard[str]))
static_assert(is_disjoint_from(Literal[0], TypeIs[str]))
```

Guards with overlapping narrowed types are not disjoint, including when neither narrowed type is a
subtype of the other.

```py
static_assert(not is_disjoint_from(TypeGuard[int], TypeGuard[int]))
static_assert(not is_disjoint_from(TypeIs[int], TypeIs[int]))
static_assert(not is_disjoint_from(TypeGuard[int | str], TypeGuard[int | bytes]))
static_assert(not is_disjoint_from(TypeIs[int | str], TypeIs[int | bytes]))
```

Even disjoint narrowed types do not make guard return types disjoint: their boolean results can
still overlap. This also applies when the two wrappers differ.

```py
static_assert(not is_disjoint_from(TypeGuard[int], TypeGuard[str]))
static_assert(not is_disjoint_from(TypeIs[int], TypeIs[str]))
static_assert(not is_disjoint_from(TypeGuard[int], TypeIs[str]))
static_assert(not is_disjoint_from(TypeIs[str], TypeGuard[int]))
```

### `Protocol`

A protocol is disjoint from another type if any of the protocol's members are available as an
attribute on the other type *but* the type of the attribute on the other type is disjoint from the
type of the protocol's member.

```py
from typing_extensions import Protocol, Literal, final, ClassVar
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

class HasAttrA(Protocol):
    attr: Literal["a"]

class SupportsInt(Protocol):
    def __int__(self) -> int: ...

class A:
    attr: Literal["a"]

class B:
    attr: Literal["b"]

class C:
    foo: int

class D:
    attr: int

@final
class E:
    pass

@final
class F:
    def __int__(self) -> int:
        return 1

static_assert(not is_disjoint_from(HasAttrA, A))
static_assert(is_disjoint_from(HasAttrA, B))
# A subclass of E may satisfy HasAttrA
static_assert(not is_disjoint_from(HasAttrA, C))
static_assert(is_disjoint_from(HasAttrA, D))
static_assert(is_disjoint_from(HasAttrA, E))

static_assert(is_disjoint_from(SupportsInt, E))
static_assert(not is_disjoint_from(SupportsInt, F))

class NotIterable(Protocol):
    __iter__: ClassVar[None]

static_assert(is_disjoint_from(tuple[int, int], NotIterable))

class Foo:
    BAR: ClassVar[int]

class BarNone(Protocol):
    BAR: None

static_assert(is_disjoint_from(type[Foo], BarNone))
```

### `NamedTuple`

`NamedTuple`s overlap matching tuple shapes, but not different lengths or distinct final classes.

```py
from __future__ import annotations

from typing import NamedTuple, final
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

@final
class Path(NamedTuple):
    prev: Path | None
    key: str

@final
class Path2(NamedTuple):
    prev: Path2 | None
    key: str

static_assert(not is_disjoint_from(Path, Path))
static_assert(not is_disjoint_from(Path, tuple[Path | None, str]))
static_assert(is_disjoint_from(Path, tuple[Path | None]))
static_assert(is_disjoint_from(Path, tuple[Path | None, str, int]))
static_assert(is_disjoint_from(Path, Path2))
```

## Callables

No two callable types are disjoint because there exists a non-empty callable type
`(*args: object, **kwargs: object) -> Never` that is a subtype of all fully static callable types.
As such, for any two callable types, it is possible to conceive of a runtime callable object that
would inhabit both types simultaneously.

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_disjoint_from
from typing_extensions import Callable, Literal, Never

def mixed(a: int, /, b: str, *args: int, c: int = 2, **kwargs: int) -> None: ...

static_assert(not is_disjoint_from(Callable[[], Never], RegularCallableTypeOf[mixed]))
static_assert(not is_disjoint_from(Callable[[int, str], float], RegularCallableTypeOf[mixed]))

# Using gradual form
static_assert(not is_disjoint_from(Callable[..., None], Callable[[], None]))
static_assert(not is_disjoint_from(Callable[..., None], Callable[..., None]))
static_assert(not is_disjoint_from(Callable[..., None], Callable[[Literal[1]], None]))

# Using `Never`
static_assert(not is_disjoint_from(Callable[[], Never], Callable[[], Never]))
static_assert(not is_disjoint_from(Callable[[Never], str], Callable[[Never], int]))
```

A callable type is disjoint from all literal types.

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_disjoint_from
from typing_extensions import Callable, Literal, Never

static_assert(is_disjoint_from(Callable[[], None], Literal[""]))
static_assert(is_disjoint_from(Callable[[], None], Literal[b""]))
static_assert(is_disjoint_from(Callable[[], None], Literal[1]))
static_assert(is_disjoint_from(Callable[[], None], Literal[True]))
```

A callable type is disjoint from nominal instance types where the classes are final and whose
`__call__` is not callable.

```py
from ty_extensions import static_assert
from ty_extensions._internal import RegularCallableTypeOf, is_disjoint_from
from typing_extensions import Any, Callable, final

@final
class C: ...

static_assert(is_disjoint_from(bool, Callable[..., Any]))
static_assert(is_disjoint_from(C, Callable[..., Any]))
static_assert(is_disjoint_from(bool | C, Callable[..., Any]))

static_assert(is_disjoint_from(Callable[..., Any], bool))
static_assert(is_disjoint_from(Callable[..., Any], C))
static_assert(is_disjoint_from(Callable[..., Any], bool | C))

static_assert(not is_disjoint_from(str, Callable[..., Any]))
static_assert(not is_disjoint_from(bool | str, Callable[..., Any]))

static_assert(not is_disjoint_from(Callable[..., Any], str))
static_assert(not is_disjoint_from(Callable[..., Any], bool | str))

def bound_with_valid_type():
    @final
    class D:
        def __call__(self, *args: Any, **kwargs: Any) -> Any: ...

    static_assert(not is_disjoint_from(D, Callable[..., Any]))
    static_assert(not is_disjoint_from(Callable[..., Any], D))

def possibly_unbound_with_valid_type(flag: bool):
    @final
    class E:
        if flag:
            def __call__(self, *args: Any, **kwargs: Any) -> Any: ...

    static_assert(not is_disjoint_from(E, Callable[..., Any]))
    static_assert(not is_disjoint_from(Callable[..., Any], E))

def bound_with_invalid_type():
    @final
    class F:
        __call__: int = 1

    static_assert(is_disjoint_from(F, Callable[..., Any]))
    static_assert(is_disjoint_from(Callable[..., Any], F))

def possibly_unbound_with_invalid_type(flag: bool):
    @final
    class G:
        if flag:
            __call__: int = 1

    static_assert(is_disjoint_from(G, Callable[..., Any]))
    static_assert(is_disjoint_from(Callable[..., Any], G))
```

A callable type is disjoint from special form types, except for callable special forms.

```py
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_disjoint_from
from typing_extensions import Any, Callable, TypedDict
from typing import Literal, Union, Optional, Final, Type, ChainMap, Counter, OrderedDict, DefaultDict, Deque
from collections.abc import Callable as CollectionsAbcCallable

# Most special forms are disjoint from callable types because they are
# type constructors/annotations that are subscripted, not called.
static_assert(is_disjoint_from(Callable[..., Any], TypeOf[Literal]))
static_assert(is_disjoint_from(TypeOf[Literal], Callable[..., Any]))

static_assert(is_disjoint_from(Callable[[], None], TypeOf[Union]))
static_assert(is_disjoint_from(TypeOf[Union], Callable[[], None]))

static_assert(is_disjoint_from(Callable[[int], str], TypeOf[Optional]))
static_assert(is_disjoint_from(TypeOf[Optional], Callable[[int], str]))

static_assert(is_disjoint_from(Callable[..., Any], TypeOf[Type]))
static_assert(is_disjoint_from(TypeOf[Type], Callable[..., Any]))

static_assert(is_disjoint_from(Callable[..., Any], TypeOf[Final]))
static_assert(is_disjoint_from(TypeOf[Final], Callable[..., Any]))

static_assert(is_disjoint_from(Callable[..., Any], TypeOf[Callable]))
static_assert(is_disjoint_from(TypeOf[Callable], Callable[..., Any]))

static_assert(is_disjoint_from(Callable[..., Any], TypeOf[CollectionsAbcCallable]))
static_assert(is_disjoint_from(TypeOf[CollectionsAbcCallable], Callable[..., Any]))

# However, some special forms are callable (TypedDict and collection constructors)
static_assert(not is_disjoint_from(Callable[..., Any], TypeOf[TypedDict]))
static_assert(not is_disjoint_from(TypeOf[TypedDict], Callable[..., Any]))

static_assert(not is_disjoint_from(Callable[..., Any], TypeOf[ChainMap]))
static_assert(not is_disjoint_from(TypeOf[ChainMap], Callable[..., Any]))

static_assert(not is_disjoint_from(Callable[..., Any], TypeOf[Counter]))
static_assert(not is_disjoint_from(TypeOf[Counter], Callable[..., Any]))

static_assert(not is_disjoint_from(Callable[..., Any], TypeOf[DefaultDict]))
static_assert(not is_disjoint_from(TypeOf[DefaultDict], Callable[..., Any]))

static_assert(not is_disjoint_from(Callable[..., Any], TypeOf[Deque]))
static_assert(not is_disjoint_from(TypeOf[Deque], Callable[..., Any]))

static_assert(not is_disjoint_from(Callable[..., Any], TypeOf[OrderedDict]))
static_assert(not is_disjoint_from(TypeOf[OrderedDict], Callable[..., Any]))
```

## Statically empty and non-empty ranges

Empty and non-empty ranges are disjoint, but both overlap the general `range` type.

```py
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_disjoint_from

static_assert(is_disjoint_from(TypeOf[range(0)], TypeOf[range(1)]))
static_assert(is_disjoint_from(TypeOf[range(1)], TypeOf[range(0)]))
static_assert(not is_disjoint_from(TypeOf[range(0)], range))
static_assert(not is_disjoint_from(TypeOf[range(1)], range))
```

## Custom enum classes

Enum members overlap their enum class and its ancestors, but not other members or unrelated classes.

```py
from enum import Enum
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from
from typing_extensions import Literal

class MyEnum(Enum):
    def special_method(self):
        pass

class MyAnswer(MyEnum):
    NO = 0
    YES = 1

class UnrelatedClass:
    pass

static_assert(is_disjoint_from(Literal[MyAnswer.NO], Literal[MyAnswer.YES]))
static_assert(is_disjoint_from(Literal[MyAnswer.NO], UnrelatedClass))

static_assert(not is_disjoint_from(Literal[MyAnswer.NO], MyAnswer))
static_assert(not is_disjoint_from(Literal[MyAnswer.NO], MyEnum))
```

## Enum complements

Enum types with complementary negations are disjoint when no enum member satisfies both.

```pyi
from enum import Enum
from typing import Literal
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

class Color(Enum):
    RED = 1
    GREEN = 2
    BLUE = 3

static_assert(
    is_disjoint_from(
        Color & ~Literal[Color.RED],
        Color & ~Literal[Color.GREEN, Color.BLUE],
    )
)
static_assert(
    is_disjoint_from(
        Color & ~Literal[Color.GREEN, Color.BLUE],
        Color & ~Literal[Color.RED],
    )
)
```

## Static tags and typed inhabitants

An inhabitant of a type can be more than a bare runtime object: it can also include static type
information, not present at runtime, which can be understood as an invisible "tag". For example, a
generic tag records the type arguments of a specialization such as `list[int]`, while a `NewType`
tag identifies the `NewType` applied to a value. Neither kind of tag is visible on the runtime
object itself, but both affect which types an inhabitant belongs to.

Generic tags carry guarantees about how an object can be used. The invariant types `list[int]` and
`list[str]` are disjoint because one reference could append a string that the other would then
incorrectly read as an integer. These incompatible generic tags cannot describe the same object
simultaneously in soundly typed code.

Unlike incompatible invariant generic tags, distinct `NewType` tags can describe different typed
inhabitants of the same runtime object. If `UserId` and `OrderId` are distinct integer `NewType`s,
both `UserId(value)` and `OrderId(value)` return the same integer unchanged at runtime, but their
tags are incompatible. The two `NewType`s are disjoint even though their values can identify the
same runtime object. Both types still overlap `int`, which does not require either specific tag.

### Invariant and covariant generic specializations

Incompatible invariant arguments make generic specializations disjoint. Covariant specializations
can still overlap when a common empty or bottom specialization satisfies both.

```pyi
from collections.abc import Sequence
from typing import Any, Generic, TypeVar
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

static_assert(is_disjoint_from(list[int], list[str]))

T = TypeVar("T")
U = TypeVar("U")
T_co = TypeVar("T_co", covariant=True)

class A: ...
class B: ...

class Invariant(Generic[T]):
    x: T

class InvariantPair(Generic[T, U]):
    x: T
    y: U

class Covariant(Generic[T_co]):
    def get(self) -> T_co:
        raise NotImplementedError()

class InvSubA(Invariant[A]):
    pass

class CoSubB(Covariant[B]):
    pass

static_assert(is_disjoint_from(Invariant[A], Invariant[B]))
static_assert(is_disjoint_from(InvSubA, Invariant[B]))
static_assert(not is_disjoint_from(Invariant[A], Invariant[A]))
static_assert(not is_disjoint_from(Invariant[Any], Invariant[B]))
static_assert(not is_disjoint_from(Invariant[B], Invariant[Any]))
# `A | Any` cannot materialize to be equivalent to `B`.
static_assert(is_disjoint_from(Invariant[A | Any], Invariant[B]))
static_assert(is_disjoint_from(Invariant[B], Invariant[A | Any]))
static_assert(is_disjoint_from(Invariant[A & Any], Invariant[B]))
static_assert(is_disjoint_from(Invariant[B], Invariant[A & Any]))
static_assert(is_disjoint_from(InvariantPair[A, A], InvariantPair[A, B]))
static_assert(not is_disjoint_from(Covariant[A], Covariant[B]))
static_assert(not is_disjoint_from(Covariant[A], CoSubB))
static_assert(not is_disjoint_from(Sequence[int], Sequence[str]))
```

### Specialized `@final` types

Final generic specializations can overlap through a shared subtype such as `Foo[Never]`.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Any, final
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

@final
class Foo[T]:
    def get(self) -> T:
        raise NotImplementedError

class A: ...
class B: ...

static_assert(not is_disjoint_from(A, B))
static_assert(not is_disjoint_from(Foo[A], Foo[B]))
static_assert(not is_disjoint_from(Foo[A], Foo[Any]))
static_assert(not is_disjoint_from(Foo[Any], Foo[B]))

# `Foo[Never]` is inhabited (`get` can raise) and is a subtype of both `Foo[int]` and `Foo[str]`.
static_assert(not is_disjoint_from(Foo[int], Foo[str]))
```

### Type-variable aliases and empty invariant arguments

Type-variable aliases preserve potentially compatible generic arguments. Empty or irrelevant type
arguments do not make otherwise compatible subclasses disjoint.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Generic, Never, TypeVar
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

T = TypeVar("T")

class Invariant(Generic[T]):
    x: T

type Id[V] = V

def _[U]():
    static_assert(not is_disjoint_from(Invariant[U], Invariant[int]))
    static_assert(not is_disjoint_from(Invariant[Id[U]], Invariant[int]))

static_assert(not is_disjoint_from(Invariant[Id[int]], Invariant[int]))
static_assert(is_disjoint_from(Invariant[Id[int]], Invariant[str]))

class Mixed[T, U]:
    x: T

# `Mixed` is bivariant in `U`, so the differing second argument cannot make these disjoint.
static_assert(not is_disjoint_from(Mixed[Never, int], Mixed[Never, str]))

class Left(Invariant[Never]): ...
class Right(Invariant[Never]): ...
class Both(Left, Right): ...

static_assert(not is_disjoint_from(Left, Right))
```

### Nested type variables in invariant arguments

An invariant argument can contain a type variable and still be incompatible with another argument.
For example, `list[T]` cannot equal `int`, regardless of the specialization of `T`.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Never
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

def incompatible[T]():
    static_assert(is_disjoint_from(list[list[T]], list[int]))
    static_assert(is_disjoint_from(list[int], list[list[T]]))
    static_assert(is_disjoint_from(list[tuple[T, int]], list[tuple[T, str]]))
    static_assert(is_disjoint_from(list[tuple[T, str]], list[tuple[T, int]]))
```

When the surrounding structure matches, the arguments can instead be equal for some specialization.
Aliases preserve that possibility, including aliases nested inside the argument.

```py
type Id[T] = T

def compatible[T]():
    static_assert(not is_disjoint_from(list[list[T]], list[list[int]]))
    static_assert(not is_disjoint_from(list[list[Id[T]]], list[list[int]]))
    static_assert(not is_disjoint_from(list[list[T]], list[list[Never]]))
```

An upper bound can rule out equality even when the surrounding structure matches. A type variable
bounded by `str` cannot specialize to `int`, but it can specialize to `str` or `Never`.

```py
def bounded[T: str]():
    static_assert(is_disjoint_from(list[list[T]], list[list[int]]))
    static_assert(is_disjoint_from(list[list[int]], list[list[T]]))
    static_assert(not is_disjoint_from(list[list[T]], list[list[str]]))
    static_assert(not is_disjoint_from(list[list[T]], list[list[Never]]))
```

A constrained type variable can only specialize to one of its constraints. Neither `int` nor `Never`
is a valid specialization, while matching either `str` or `bytes` preserves a possible overlap.

```py
def constrained[T: (str, bytes)]():
    static_assert(is_disjoint_from(list[list[T]], list[list[int]]))
    static_assert(is_disjoint_from(list[list[int]], list[list[T]]))
    static_assert(is_disjoint_from(list[list[T]], list[list[Never]]))
    static_assert(not is_disjoint_from(list[list[T]], list[list[str]]))
    static_assert(not is_disjoint_from(list[list[T]], list[list[bytes]]))
```

Two variables with disjoint upper bounds can both specialize to `Never`. A variable with a finite
set of constraints must take one of its listed types.

```py
def upper_bounds[T: int, U: str]():
    static_assert(not is_disjoint_from(list[T], list[U]))
    static_assert(not is_disjoint_from(list[U], list[T]))
    static_assert(is_disjoint_from(dict[T, int], dict[U, str]))

def finite_choices[T: (str, bytes), U: int]():
    static_assert(is_disjoint_from(list[T], list[U]))
    static_assert(is_disjoint_from(list[U], list[T]))
```

### Gradual bounds in invariant arguments

A gradual upper bound admits fully static specializations. Invariant types overlap when their
arguments can be equal for one of those specializations, including inside another invariant type.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Any
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

def any_bound[T: Any]():
    static_assert(not is_disjoint_from(list[T], list[str]))
    static_assert(not is_disjoint_from(list[str], list[T]))
    static_assert(not is_disjoint_from(list[list[T]], list[list[str]]))
    static_assert(not is_disjoint_from(list[list[str]], list[list[T]]))
    static_assert(is_disjoint_from(list[T], int))
    static_assert(is_disjoint_from(int, list[T]))

def bounded[T: list[Any]]():
    static_assert(not is_disjoint_from(list[T], list[list[str]]))
    static_assert(not is_disjoint_from(list[list[str]], list[T]))
    static_assert(is_disjoint_from(list[T], list[str]))
    static_assert(is_disjoint_from(list[str], list[T]))
```

### Overlapping invariant materialization ranges

Invariant types are not disjoint when their arguments have a common materialization. For every `T`
bounded by `int`, the left argument can materialize to `int | str`, which is also a materialization
of the right argument.

```toml
[environment]
python-version = "3.12"
```

```pyi
from typing import Any
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

type Left[T] = list[(T | Any) & (int | str | bytes)]
type Right = list[(str | Any) & (int | str | float)]

def overlap[T: int]():
    static_assert(not is_disjoint_from(Left[T], Right))
    static_assert(not is_disjoint_from(Right, Left[T]))

static_assert(not is_disjoint_from(Left[int], Right))
static_assert(not is_disjoint_from(Right, Left[int]))
```

If the left argument must include `bytes`, the ranges have no common materialization.

```pyi
static_assert(is_disjoint_from(Left[bytes], Right))
static_assert(is_disjoint_from(Right, Left[bytes]))
```

### NewTypes and overlapping types

A `NewType` overlaps with its concrete base, its supertypes and subclasses, and protocols whose
members remain compatible with the `NewType`.

```py
from typing import NewType, Protocol, final
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

UserId = NewType("UserId", int)

@final
class FinalInt(int): ...

class OrdinaryInt(int): ...

class SupportsInt(Protocol):
    def __int__(self) -> int: ...

FinalIntId = NewType("FinalIntId", FinalInt)

static_assert(not is_disjoint_from(UserId, int))
static_assert(not is_disjoint_from(UserId, object))
static_assert(not is_disjoint_from(UserId, FinalInt))
static_assert(not is_disjoint_from(UserId, OrdinaryInt))
static_assert(not is_disjoint_from(UserId, SupportsInt))
static_assert(is_disjoint_from(UserId, str))
static_assert(not is_disjoint_from(FinalIntId, FinalInt))
static_assert(not is_disjoint_from(FinalIntId, int))
```

### NewType receivers and inherited `Self`

An inherited member returning `Self` resolves to the existing `NewType` of its receiver. A protocol
requiring an unrelated `NewType` can therefore be disjoint even when it overlaps the concrete base.

```py
from typing import NewType, Protocol
from typing_extensions import Self
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

class Base:
    @property
    def me(self) -> Self:
        return self

First = NewType("First", Base)
Second = NewType("Second", Base)

class ReturnsSecond(Protocol):
    @property
    def me(self) -> Second: ...

static_assert(is_disjoint_from(First, ReturnsSecond))
static_assert(is_disjoint_from(ReturnsSecond, First))
static_assert(not is_disjoint_from(Base, ReturnsSecond))
static_assert(not is_disjoint_from(ReturnsSecond, Base))
```

### NewTypes and literal types

The same overlap rule applies to literal types: a `NewType` overlaps with any literal type that
overlaps with its concrete base. Because `bool` is a subtype of `int`, type checkers correctly
accept `UserId(True)`, and an integer-based `NewType` also overlaps boolean literals.

```py
from typing import Literal, NewType
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

UserId = NewType("UserId", int)
StringId = NewType("StringId", str)
BytesId = NewType("BytesId", bytes)

UserId(True)

static_assert(not is_disjoint_from(UserId, Literal[True]))
static_assert(not is_disjoint_from(Literal[True], UserId))
static_assert(not is_disjoint_from(UserId, Literal[False]))
static_assert(not is_disjoint_from(UserId, Literal[1]))
static_assert(not is_disjoint_from(UserId, bool))
static_assert(not is_disjoint_from(bool, UserId))
static_assert(is_disjoint_from(UserId, Literal["user"]))

static_assert(not is_disjoint_from(StringId, Literal["user"]))
static_assert(not is_disjoint_from(BytesId, Literal[b"user"]))
```

An `IntEnum` and its members also overlap with an integer-based `NewType`.

```py
from enum import IntEnum

class Choice(IntEnum):
    FIRST = 1
    SECOND = 2

static_assert(not is_disjoint_from(UserId, Choice))
static_assert(not is_disjoint_from(UserId, Literal[Choice.FIRST]))
```

Nested NewTypes retain the overlap, and a float-based NewType also accepts `int` and `bool` through
the `int`/`float` special case.

```py
NestedUserId = NewType("NestedUserId", UserId)
FloatId = NewType("FloatId", float)
BoolId = NewType("BoolId", bool)

static_assert(not is_disjoint_from(NestedUserId, bool))
static_assert(not is_disjoint_from(NestedUserId, Literal[True]))
static_assert(not is_disjoint_from(FloatId, bool))
static_assert(not is_disjoint_from(FloatId, Literal[True]))
static_assert(not is_disjoint_from(FloatId, Literal[1]))
static_assert(not is_disjoint_from(FloatId, int))
static_assert(not is_disjoint_from(BoolId, bool))
```

### NewTypes and type guards

`TypeGuard` and `TypeIs` represent boolean return values, so they overlap with `NewType`s whose
concrete bases accept booleans, including `int` and `float`. A `NewType` with an incompatible base
remains disjoint.

```py
from typing import NewType
from typing_extensions import TypeGuard, TypeIs
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

Boolean = NewType("Boolean", bool)
Integer = NewType("Integer", int)
Numeric = NewType("Numeric", float)
Text = NewType("Text", str)

static_assert(not is_disjoint_from(Boolean, TypeGuard[str]))
static_assert(not is_disjoint_from(TypeIs[str], Boolean))

static_assert(not is_disjoint_from(Integer, TypeGuard[str]))

static_assert(not is_disjoint_from(Numeric, TypeIs[str]))

static_assert(is_disjoint_from(Text, TypeGuard[str]))
static_assert(is_disjoint_from(TypeIs[str], Text))
```

### Distinct NewTypes

Unrelated `NewType` tags are mutually exclusive, even when their constructors return the same
runtime object. For the runtime object `True`, `(bool, First)` and `(bool, Second)` are different
(runtime type, tag) pairs. Both inhabit `int`, `bool`, and `Literal[True]`, but only the first
inhabits `First` and only the second inhabits `Second`. No pair inhabits both `NewType`s, so those
types are disjoint even though each overlaps the same ordinary types.

```py
from typing import Literal, NewType
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to, is_disjoint_from, is_subtype_of

First = NewType("First", int)
Second = NewType("Second", int)
Numeric = NewType("Numeric", float)
Text = NewType("Text", str)

static_assert(is_disjoint_from(First, Second))
static_assert(is_disjoint_from(Second, First))
static_assert(is_disjoint_from(First, Numeric))
static_assert(is_disjoint_from(First, Text))

static_assert(not is_disjoint_from(First, int))
static_assert(not is_disjoint_from(Second, int))
static_assert(not is_disjoint_from(First, bool))
static_assert(not is_disjoint_from(Second, bool))
static_assert(not is_disjoint_from(First, Literal[True]))
static_assert(not is_disjoint_from(Second, Literal[True]))

static_assert(not is_subtype_of(First, Second))
static_assert(not is_assignable_to(First, Second))
```

### Nested NewTypes

A nested `NewType` remains a subtype of its parent, so their types overlap. Independently nested
`NewType`s remain disjoint, as do a nested `NewType` and an unrelated tag.

```py
from typing import NewType
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to, is_disjoint_from, is_subtype_of

First = NewType("First", int)
Second = NewType("Second", int)
NestedFirst = NewType("NestedFirst", First)
OtherNestedFirst = NewType("OtherNestedFirst", First)

static_assert(is_disjoint_from(NestedFirst, Second))
static_assert(is_disjoint_from(NestedFirst, OtherNestedFirst))
static_assert(not is_disjoint_from(NestedFirst, First))
static_assert(not is_disjoint_from(First, NestedFirst))
static_assert(is_subtype_of(NestedFirst, First))
static_assert(is_assignable_to(NestedFirst, First))
static_assert(not is_assignable_to(First, NestedFirst))
```

### NewTypes and generic classes

A `NewType` based on a covariant generic specialization overlaps with its generic supertypes and
subclasses. Two differently specialized covariant types can also overlap through a common, more
specific specialization.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Any, NewType
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from, is_subtype_of

class Base[T]:
    def get(self) -> T:
        raise NotImplementedError

class Child[T](Base[T]): ...

BaseId = NewType("BaseId", Base[int])

static_assert(not is_disjoint_from(BaseId, Base[int]))
static_assert(not is_disjoint_from(BaseId, Base[object]))
# `Base[Never]` is inhabited (`get` can raise) and is a subtype of both `Base[int]` and `Base[str]`.
static_assert(not is_disjoint_from(BaseId, Base[str]))
static_assert(not is_disjoint_from(BaseId, Child[object]))
```

An ordinary gradual specialization can overlap a `NewType` even when strict subtyping does not hold.
Independently defined `NewType`s remain disjoint.

```py
AnyListId = NewType("AnyListId", list[Any])
IntListId = NewType("IntListId", list[int])

static_assert(not is_subtype_of(AnyListId, list[int]))
static_assert(not is_disjoint_from(AnyListId, list[int]))
static_assert(not is_disjoint_from(IntListId, list[Any]))
static_assert(is_disjoint_from(IntListId, list[str]))
static_assert(is_disjoint_from(IntListId, AnyListId))
```

A generic type variable must not make a potentially compatible specialization appear disjoint.
Compatible constraints and bounds also preserve the overlap.

```py
def unconstrained[T]() -> None:
    static_assert(not is_disjoint_from(IntListId, list[T]))
    static_assert(not is_disjoint_from(list[T], IntListId))

def compatible_constraints[T: (int, str)]() -> None:
    static_assert(not is_disjoint_from(IntListId, list[T]))

def compatible_bound[T: int]() -> None:
    static_assert(not is_disjoint_from(IntListId, list[T]))
```

## Generic aliases

Generic class objects and aliases overlap compatible `type[...]` types; incompatible invariant
specializations make them disjoint.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Any, final
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_disjoint_from

class GenericClass[T]:
    x: T  # invariant

static_assert(not is_disjoint_from(TypeOf[GenericClass], type[GenericClass[Any]]))
static_assert(not is_disjoint_from(TypeOf[GenericClass[int]], type[GenericClass[Any]]))
static_assert(not is_disjoint_from(TypeOf[GenericClass], type[GenericClass[int]]))
static_assert(not is_disjoint_from(TypeOf[GenericClass[int]], type[GenericClass[int]]))
static_assert(is_disjoint_from(TypeOf[GenericClass[str]], type[GenericClass[int]]))

class GenericClassIntBound[T: int]:
    x: T  # invariant

static_assert(not is_disjoint_from(TypeOf[GenericClassIntBound], type[GenericClassIntBound[Any]]))
static_assert(not is_disjoint_from(TypeOf[GenericClassIntBound[int]], type[GenericClassIntBound[Any]]))
static_assert(not is_disjoint_from(TypeOf[GenericClassIntBound], type[GenericClassIntBound[int]]))
static_assert(not is_disjoint_from(TypeOf[GenericClassIntBound[int]], type[GenericClassIntBound[int]]))

@final
class GenericFinalClass[T]:
    x: T  # invariant

static_assert(not is_disjoint_from(TypeOf[GenericFinalClass], type[GenericFinalClass[Any]]))
static_assert(not is_disjoint_from(TypeOf[GenericFinalClass[int]], type[GenericFinalClass[Any]]))
static_assert(not is_disjoint_from(TypeOf[GenericFinalClass], type[GenericFinalClass[int]]))
static_assert(not is_disjoint_from(TypeOf[GenericFinalClass[int]], type[GenericFinalClass[int]]))
static_assert(is_disjoint_from(TypeOf[GenericFinalClass[str]], type[GenericFinalClass[int]]))
```
