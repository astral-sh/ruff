# `typing.ClassVar`

[`typing.ClassVar`] is a type qualifier that is used to indicate that a class variable may not be
written to from instances of that class.

This test makes sure that we discover the type qualifier while inferring types from an annotation.
For more details on the semantics of pure class variables, see [this test](../attributes.md).

## Basic

```py
import typing
from typing import ClassVar, Annotated

class C:
    a: ClassVar[int] = 1
    b: Annotated[ClassVar[int], "the annotation for b"] = 1
    c: ClassVar[Annotated[int, "the annotation for c"]] = 1
    d: ClassVar = 1
    e: "ClassVar[int]" = 1
    f: typing.ClassVar = 1

reveal_type(C.a)  # revealed: int
reveal_type(C.b)  # revealed: int
reveal_type(C.c)  # revealed: int
reveal_type(C.d)  # revealed: int
reveal_type(C.e)  # revealed: int
reveal_type(C.f)  # revealed: int

c = C()

# error: [invalid-attribute-access]
c.a = 2
# error: [invalid-attribute-access]
c.b = 2
# error: [invalid-attribute-access]
c.c = 2
# error: [invalid-attribute-access]
c.d = 2
# error: [invalid-attribute-access]
c.e = 2
# error: [invalid-attribute-access]
c.f = 3
```

For a new class variable with no type argument, the initializer determines which values can be
assigned through the class.

```py
C.d = 2  # ok
C.d = "two"  # error: [invalid-assignment]
```

A `None` initializer widens as it does for other mutable class attributes. With no initializer, the
type is unknown.

```py
class Defaults:
    placeholder: ClassVar = None
    uninitialized: ClassVar

reveal_type(Defaults.placeholder)  # revealed: None | Unknown
reveal_type(Defaults.uninitialized)  # revealed: Unknown
```

## Inferring the type from a generic call

A bare `ClassVar` lets a generic call infer its return type from the receiver. The inferred type is
also visible outside the class body.

```py
from typing import ClassVar
from ty_extensions._internal import Unknown

class C:
    header: ClassVar = bytes.fromhex("fd")
    reveal_type(header)  # revealed: bytes

    other: ClassVar[Unknown]
    other = b""

reveal_type(C.header)  # revealed: bytes
reveal_type(C.other)  # revealed: Unknown
```

Inside the subclass, both assignments narrow the variable to `bytes`. Repeating the bare qualifier
on `other` preserves its inherited type of `Unknown` outside the class body.

```py
class Child(C):
    header = bytes.fromhex("ab")
    reveal_type(header)  # revealed: bytes

    other: ClassVar = "data".encode()
    reveal_type(other)  # revealed: bytes

reveal_type(Child.header)  # revealed: bytes
reveal_type(Child.other)  # revealed: Unknown
```

A subclass can replace the default with another value of the inferred type. An incompatible
assignment is rejected, including through an intermediate subclass.

```py
class TextHeader(Child):
    header = "header"  # error: [invalid-assignment]

reveal_type(TextHeader.header)  # revealed: bytes
TextHeader().header = b"new header"  # error: [invalid-attribute-access]
```

## Overriding a mutable class variable

The inferred public type also constrains subclass annotations. For a mutable class variable, an
override must support the reads and writes allowed by the base class.

```py
from typing import ClassVar

class Base:
    count: ClassVar = 0
    items: ClassVar = [1]

class Compatible(Base):
    count = 1  # ok
    items = []
    reveal_type(items)  # revealed: list[int]

class Redeclared(Compatible):
    count: ClassVar[int] = 2  # ok
    items: ClassVar = []
    reveal_type(items)  # revealed: list[int]

class Incompatible(Base):
    count: ClassVar = "one"  # error: [invalid-assignment]

class Narrower(Base):
    count: ClassVar[bool] = True  # error: [incompatible-mutable-override]
```

Without an initializer the base supplies only the qualifier. A subclass can supply the first value.

```py
class Uninitialized:
    items: ClassVar

class Initialized(Uninitialized):
    items = [1]

class Grandchild(Initialized):
    items = []
    reveal_type(items)  # revealed: list[int]
```

## Repeating `ClassVar` in a subclass

A subclass can repeat the qualifier while keeping the inherited value type.

```py
from typing import ClassVar

class Message:
    group_by: ClassVar[tuple[str, ...]] = ()

class Record(Message):
    group_by: ClassVar = ("record",)

    # Inside the class body, we can use the locally inferred type.
    reveal_type(group_by)  # revealed: tuple[Literal["record"]]

# But externally, the inherited declared type governs the attribute.
reveal_type(Record.group_by)  # revealed: tuple[str, ...]
reveal_type(Record().group_by)  # revealed: tuple[str, ...]
Record.group_by = ()  # ok
Record().group_by = ()  # error: [invalid-attribute-access]
```

The inherited type constrains the initializer.

```py
class InvalidDefault(Message):
    group_by: ClassVar = (1,)  # snapshot: invalid-assignment
```

```snapshot
error[invalid-assignment]: Object of type `tuple[Literal[1]]` is not assignable to `tuple[str, ...]`
  --> src/mdtest_snippet.py:18:26
   |
18 |     group_by: ClassVar = (1,)  # snapshot: invalid-assignment
   |               --------   ^^^^ Incompatible value of type `tuple[Literal[1]]`
   |               |
   |               Class variable inherits type `tuple[str, ...]`
```

An explicit type argument redeclares the variable and must support all writes allowed by the base
class.

```py
class Narrower(Message):
    group_by: ClassVar[tuple[str]] = ("record",)  # error: [incompatible-mutable-override]
```

## From stubs

This is a regression test for a bug where we did not properly keep track of type qualifiers when
accessed from stub files.

`module.pyi`:

```pyi
from typing import ClassVar

class C:
    a: ClassVar[int]
    untyped: ClassVar
    placeholder: ClassVar = ...
```

`main.py`:

```py
from module import C

c = C()
c.a = 2  # error: [invalid-attribute-access]
reveal_type(C.a)  # revealed: int
reveal_type(C.untyped)  # revealed: Unknown
reveal_type(C.placeholder)  # revealed: Unknown
C.untyped = 2  # ok
c.untyped = 2  # error: [invalid-attribute-access]

class Child(C):
    untyped = 1
    placeholder = "ready"

reveal_type(Child.untyped)  # revealed: int
reveal_type(Child.placeholder)  # revealed: str
```

## Conflicting type qualifiers

We currently ignore conflicting qualifiers and simply union them, which is more conservative than
intersecting them. This means that we consider `a` to be a `ClassVar` here:

```py
from typing import ClassVar

def flag() -> bool:
    return True

class C:
    if flag():
        a: ClassVar[int] = 1
    else:
        a: str

reveal_type(C.a)  # revealed: int | str

c = C()

# error: [invalid-attribute-access]
c.a = 2
```

## Conditional type argument

A bare `ClassVar` can appear on one branch and an explicit type on another. A read through the class
includes the value inferred on the bare branch and the type declared on the other.

```py
from typing import ClassVar

def flag() -> bool:
    return True

class C:
    if flag():
        x: ClassVar = "a"
    else:
        x: ClassVar[int] = 0

reveal_type(C.x)  # revealed: Literal["a"] | int
C.x = 3.14  # error: [invalid-assignment]

class Child(C):
    x = "a"  # ok

reveal_type(Child.x)  # revealed: Literal["a"] | int
```

## Too many arguments

```py
from typing import ClassVar

class C:
    # error: [invalid-type-form] "Type qualifier `typing.ClassVar` expected exactly 1 argument, got 2"
    x: ClassVar[int, str] = 1
```

## Trailing comma creates a tuple

A trailing comma in a subscript creates a single-element tuple. We need to handle this gracefully
and emit a proper error rather than crashing (see
[ty#1793](https://github.com/astral-sh/ty/issues/1793)).

```py
from typing import ClassVar

class C:
    # error: [invalid-type-form] "Tuple literals are not allowed in this context in a type expression: Did you mean `tuple[()]`?"
    x: ClassVar[(),]

# error: [invalid-attribute-access] "Cannot assign to ClassVar `x` from an instance of type `C`"
C().x = 42
reveal_type(C.x)  # revealed: Unknown
```

This also applies when the trailing comma is inside the brackets (see
[ty#1768](https://github.com/astral-sh/ty/issues/1768)):

```py
from typing import ClassVar

class D:
    # A trailing comma here doesn't change the meaning; it's still one argument.
    a: ClassVar[int,] = 1

reveal_type(D.a)  # revealed: int
```

## `ClassVar` cannot contain non-self type variables

`ClassVar` cannot include type variables at any level of nesting.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import ClassVar, TypeVar, ParamSpec, Generic

T = TypeVar("T")
P = ParamSpec("P")

class C(Generic[T, P]):
    # error: [invalid-type-form] "`ClassVar` cannot contain type variables"
    a: ClassVar[T]

    # error: [invalid-type-form] "`ClassVar` cannot contain type variables"
    b: ClassVar[list[T]]

    # error: [invalid-type-form] "`ClassVar` cannot contain type variables"
    c: ClassVar[int | T]

    # error: [invalid-type-form] "Bare ParamSpec `P` is not valid in this context"
    d: ClassVar[P]

    # No error: no type variables
    e: ClassVar[int] = 1

# PEP 695 syntax
class D[T]:
    # error: [invalid-type-form] "`ClassVar` cannot contain type variables"
    x: ClassVar[T]

    # error: [invalid-type-form] "`ClassVar` cannot contain type variables"
    y: ClassVar[dict[str, T]]
```

## Type variables inside aliases

`ClassVar` rejects type variables in an alias's value, whether they appear directly or inside
another type.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import ClassVar, Generic, TypeVar

type DirectAlias[T] = T
type Items[T] = list[T]

class Holder[T]:
    # error: [invalid-type-form]
    direct: ClassVar[DirectAlias[T]]
    # error: [invalid-type-form]
    nested: ClassVar[Items[T]]
```

The same restriction applies to legacy type variables.

```py
T = TypeVar("T")

class LegacyHolder(Generic[T]):
    # error: [invalid-type-form]
    nested: ClassVar[Items[T]]
```

Arguments that do not appear in the alias's value are allowed. This includes `T` in `object | T`,
which simplifies to `object`.

```py
type Ignored[T] = int
type Either[T, U] = T | U

class Unused[T]:
    ignored: ClassVar[Ignored[T]]  # no diagnostic
    simplified: ClassVar[Either[object, T]]  # no diagnostic

class LegacyUnused(Generic[T]):
    ignored: ClassVar[Ignored[T]]  # no diagnostic
    simplified: ClassVar[Either[object, T]]  # no diagnostic
```

## Alias objects and their values

An alias object stores its type arguments. An annotation using the same alias depends on its
expanded value instead. `TypeOf` lets us name the type of the object itself.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import ClassVar
from ty_extensions._internal import TypeOf

type Ignored[T] = int

def outer[T]():
    type Captured = list[T]

    class Holder:
        alias: ClassVar[TypeOf[Captured]]  # ok
        value: ClassVar[Captured]  # error: [invalid-type-form]
        specialized_alias: ClassVar[TypeOf[Ignored[T]]]  # error: [invalid-type-form]
        specialized_value: ClassVar[Ignored[T]]  # ok
```

## Independent nested aliases

A series of independent uses of the same alias should leave the result unchanged, whichever tuple
element contains the type variable.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import ClassVar

type Items[T] = list[T]
type Prefix = tuple[
    Items[Items[int]],
    Items[Items[str]],
    Items[Items[float]],
    Items[Items[bytes]],
    Items[Items[bool]],
    Items[Items[complex]],
    Items[Items[object]],
    Items[Items[None]],
]

class Holder[T]:
    # error: [invalid-type-form]
    first: ClassVar[tuple[Items[Items[T]], Prefix]]
    # error: [invalid-type-form]
    last: ClassVar[tuple[Prefix, Items[Items[T]]]]
```

## Type variables inside recursive aliases

Recursive aliases can expose an argument only after passing it to a different parameter. Parameters
that remain unused throughout the recursion are allowed.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import ClassVar

type Shift[A, B] = A | list[Shift[B, int]]
type RecursiveIgnored[A, B] = B | list[RecursiveIgnored[A, int]]

class RecursiveHolder[T]:
    # error: [invalid-type-form]
    exposed: ClassVar[Shift[int, T]]
    ignored: ClassVar[RecursiveIgnored[T, int]]  # no diagnostic
    simplified: ClassVar[Shift[object, T]]  # no diagnostic
```

## Recursive aliases with changing type arguments

An unused argument remains valid when each recursive reference wraps it in another `list`. It can be
unused because it appears only in recursive references, or because a union simplifies to `object`.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import ClassVar

type Absorbed[A, B] = tuple[A | B, Absorbed[A, list[B]]]
type Recursive[T] = list[Recursive[list[T]]]

class Holder[T]:
    simplified: ClassVar[Absorbed[object, T]]  # no diagnostic
    recursive: ClassVar[Recursive[T]]  # no diagnostic
```

In `Shift[int, T]`, the first recursive reference exposes `T` as a tuple element.

```py
type Shift[A, B] = tuple[A, Shift[B, list[A]]]

class Invalid[T]:
    # error: [invalid-type-form]
    exposed: ClassVar[Shift[int, T]]
```

Expanding one recursive alias must also leave room to inspect an independent alias.

```py
class Independent[T]:
    # error: [invalid-type-form]
    first: ClassVar[tuple[Shift[int, T], Recursive[int]]]
    # error: [invalid-type-form]
    last: ClassVar[tuple[Recursive[int], Shift[int, T]]]
```

A separate path can expose a variable even after recursive expansion stops. Here the first tuple
element keeps growing. Following `Back[T]` independently reaches `Root[T, int]`, where `T` is the
first tuple element. The earlier cycle through `Link` must not hide that occurrence.

```py
type Root[A, B] = tuple[A, Root[list[A], B], Link[B]]
type Link[B] = tuple[Back[B], Root[B, int]]
type Back[B] = tuple[Link[B]]

class AlsoInvalid[T]:
    # error: [invalid-type-form]
    exposed: ClassVar[tuple[Root[int, T], Back[T]]]
```

## `ClassVar` can contain `Self`

`Self` is allowed inside `ClassVar`.

```toml
[environment]
python-version = "3.11"
```

```py
from typing import ClassVar, Self

class Base:
    all_instances: ClassVar[list[Self]]

    def method(self):
        reveal_type(self.all_instances)  # revealed: list[Self@method]

    @classmethod
    def cls_method(cls):
        reveal_type(cls.all_instances)  # revealed: list[Self@cls_method]

reveal_type(Base.all_instances)  # revealed: list[Base]

class Sub(Base): ...

reveal_type(Sub.all_instances)  # revealed: list[Sub]
```

The type parameters in `Self`'s bound do not make `Self` invalid in a generic class.

```py
from typing import Generic, TypeVar

U = TypeVar("U")

class GenericBase(Generic[U]):
    direct: ClassVar[Self]  # no diagnostic
    nested: ClassVar[list[Self]]  # no diagnostic
```

Assignments through class objects should bind `Self` when writing a `ClassVar`, matching read-side
behavior. This remains permissive for `type[Base]` values even though `ClassVar[Self]` in non-final
classes is unsound.

```py
from typing import ClassVar, Self, TypeVar

class Saved:
    latest: ClassVar[Self]

    def save(self) -> None:
        type(self).latest = self

Saved.latest = Saved()

reveal_type(Saved.latest)  # revealed: Saved

class SavedSub(Saved): ...

reveal_type(SavedSub.latest)  # revealed: SavedSub

SavedSub.latest = SavedSub()

SavedSub.latest = Saved()  # error: [invalid-assignment]

def store_saved(cls: type[Saved]) -> None:
    cls.latest = Saved()

T = TypeVar("T", bound=Saved)

def store_generic(cls: type[T], value: T) -> None:
    cls.latest = value
```

Assignments through gradual class objects remain permissive.

```py
from typing import Any, ClassVar, reveal_type

class DynamicSaved:
    count: ClassVar[int]

def store_any(cls: type[Any], value: Any) -> None:
    cls.count = value
    reveal_type(cls.count)  # revealed: Any
```

## `Self` in PEP 695 generic classes

`Self` is also valid in generic classes declared with PEP 695 syntax.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import ClassVar, Self

class GenericBase[U]:
    direct: ClassVar[Self]  # no diagnostic
    nested: ClassVar[list[Self]]  # no diagnostic
```

## Generic callable signatures

Type variables bound by a callable's own signature are allowed in `ClassVar`. `CallableTypeOf`
preserves a function's generic signature without specializing it.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import ClassVar, TypeVar
from ty_extensions._internal import CallableTypeOf, TypeOf

def identity[T](value: T) -> T:
    return value

class Holder:
    callback: ClassVar[CallableTypeOf[identity]]  # no diagnostic
    function: ClassVar[TypeOf[identity]]  # no diagnostic
```

The same applies to a function that uses a legacy type variable.

```py
U = TypeVar("U")

def legacy_identity(value: U) -> U:
    return value

class LegacyHolder:
    callback: ClassVar[CallableTypeOf[legacy_identity]]  # no diagnostic
```

## Unbound method receivers

An unbound method still requires a receiver of the right specialization. The implicit `Self`
parameter binds the receiver type, but the `T` in its bound `Box[T]` remains free.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import ClassVar, Self
from ty_extensions._internal import CallableTypeOf

class Box[T]:
    def get(self) -> int:
        return 0

    def copy(self) -> Self:
        return self

class Holder[T]:
    # error: [invalid-type-form]
    get: ClassVar[CallableTypeOf[Box[T].get]]
    # error: [invalid-type-form]
    copy: ClassVar[CallableTypeOf[Box[T].copy]]
    concrete: ClassVar[CallableTypeOf[Box[int].copy]]
```

The same restriction applies to legacy generics.

```py
from typing import Generic, TypeVar

U = TypeVar("U")

class LegacyBox(Generic[U]):
    def get(self) -> int:
        return 0

class LegacyHolder(Generic[U]):
    # error: [invalid-type-form]
    get: ClassVar[CallableTypeOf[LegacyBox[U].get]]
    concrete: ClassVar[CallableTypeOf[LegacyBox[int].get]]
```

## Captured type variables in callables

A callable can still capture a type variable from an enclosing scope. Its own type parameters do not
bind that captured variable.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import ClassVar
from ty_extensions._internal import CallableTypeOf, TypeOf

def outer[T]():
    def callback[U](value: T, other: U) -> U:
        return other

    class Holder:
        # error: [invalid-type-form]
        value: ClassVar[CallableTypeOf[callback]]
        # error: [invalid-type-form]
        function: ClassVar[TypeOf[callback]]
```

## Protocols with generic methods

A protocol method binds its own type parameters, so the protocol is valid in a `ClassVar`
annotation.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import ClassVar, Protocol

class Callback(Protocol):
    def __call__[T](self, value: T) -> T: ...

class Holder:
    callback: ClassVar[Callback]  # no diagnostic
```

This remains valid when the protocol is local to a function.

```py
def outer():
    class Callback(Protocol):
        def __call__[T](self, value: T) -> T: ...

    class Holder:
        callback: ClassVar[Callback]  # no diagnostic
```

## Generic property accessors

A property's getter and setter bind their own type parameters, just like other methods. Those
parameters do not make the protocol invalid in `ClassVar`.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import ClassVar, Protocol, TypeVar

class GenericProperties(Protocol):
    @property
    def getter[T](self) -> tuple[T, T]: ...
    @property
    def setter(self) -> object: ...
    @setter.setter
    def setter[T](self, value: tuple[T, T]) -> None: ...

class Holder:
    value: ClassVar[GenericProperties]  # no diagnostic
```

The same applies to accessors that use legacy type variables.

```py
T = TypeVar("T")

class LegacyProperties(Protocol):
    @property
    def getter(self) -> tuple[T, T]: ...
    @property
    def setter(self) -> object: ...
    @setter.setter
    def setter(self, value: tuple[T, T]) -> None: ...

class LegacyHolder:
    value: ClassVar[LegacyProperties]  # no diagnostic
```

## Captured type variables in property accessors

An accessor's own type parameters do not bind variables captured from an enclosing function.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import ClassVar, Protocol, TypeVar

def outer[T]():
    class Getter(Protocol):
        @property
        def value[U](self) -> tuple[U, T]: ...

    class Setter(Protocol):
        @property
        def value(self) -> object: ...
        @value.setter
        def value[U](self, value: tuple[U, T]) -> None: ...

    class Holder:
        # error: [invalid-type-form]
        getter: ClassVar[Getter]
        # error: [invalid-type-form]
        setter: ClassVar[Setter]
```

Legacy accessors also retain the distinction between their own type variables and captured
variables.

```py
T = TypeVar("T")
U = TypeVar("U")

def legacy_outer(value: T):
    class Getter(Protocol):
        @property
        def value(self) -> tuple[U, T]: ...

    class Setter(Protocol):
        @property
        def value(self) -> object: ...
        @value.setter
        def value(self, value: tuple[U, T]) -> None: ...

    class Holder:
        # error: [invalid-type-form]
        getter: ClassVar[Getter]
        # error: [invalid-type-form]
        setter: ClassVar[Setter]
```

## Extra parameters in property accessors

Only the getter's return type and the setter's value type are exposed by a property. Captures in
optional extra parameters do not affect its use in `ClassVar`.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import ClassVar, Protocol

def extra_parameters[T]():
    class Property(Protocol):
        @property
        def value(self, fallback: T | None = None) -> int: ...
        @value.setter
        def value(self, value: int, fallback: T | None = None) -> None: ...

    class Holder:
        value: ClassVar[Property]  # no diagnostic
```

## Captured type variables in protocols

A local protocol can use a type variable from an enclosing function in an attribute or method.
`ClassVar` rejects these uses, even when the method also has type parameters of its own.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import ClassVar, Protocol

def outer[T]():
    class Captured(Protocol):
        value: T

    class Callback(Protocol):
        def method[U](self, value: U) -> tuple[T, U]: ...

    class Holder:
        # error: [invalid-type-form]
        attribute: ClassVar[Captured]
        # error: [invalid-type-form]
        method: ClassVar[Callback]
```

A class-local alias is itself a protocol member. Its value matters when a member annotation uses it,
and the declaring class supplies the specialization even when the member is inherited.

```py
class WithAlias[T](Protocol):
    type Item = T
    value: int

class Reader[T](Protocol):
    type Item = T
    def read(self) -> Item: ...

class IntReader(Reader[int], Protocol): ...

class Concrete:
    unused: ClassVar[WithAlias[int]]  # ok
    direct: ClassVar[Reader[int]]  # ok
    inherited: ClassVar[IntReader]  # ok
```

Specializing a protocol leaves captures from an enclosing function free.

```py
def captured[U]():
    class ReaderWithCapture[T](Protocol):
        type Pair[V] = tuple[T, U, V]
        def read(self) -> Pair[str]: ...

    class Holder:
        value: ClassVar[ReaderWithCapture[int]]  # error: [invalid-type-form]
```

When different subclasses specialize the same inherited alias, simplification can remove a captured
variable for just one subclass. Checking that subclass first must preserve the error for the other
one.

```py
def shared[U]():
    class Base[T](Protocol):
        type Item = T | U
        def read(self) -> Item: ...

    class Erased(Base[object], Protocol): ...
    class Retained(Base[int], Protocol): ...

    class Holder:
        erased: ClassVar[Erased]  # ok
        retained: ClassVar[tuple[Erased, Retained]]  # error: [invalid-type-form]
```

The same alias can also recur under a different specialization before the first visit finishes.

```py
def recursive[U]():
    class Base[T](Protocol):
        type Item = tuple[T | U, Next]
        def read(self) -> Item: ...

    class Next(Base[int], Protocol): ...

    class Holder:
        value: ClassVar[Base[object]]  # error: [invalid-type-form]
```

## Captured type variables in `TypedDict` fields

`ClassVar` also rejects a local `TypedDict` whose fields use an outer type variable.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import ClassVar, TypedDict

def outer[T]() -> None:
    class Payload(TypedDict):
        value: T

    class Holder:
        # error: [invalid-type-form]
        payload: ClassVar[Payload]
```

## Recursive protocols

Recursive protocols are valid when they contain no free type variables. A method's inferred `self`
type and its own type parameters do not make the protocol invalid.

```toml
[environment]
python-version = "3.12"
```

```py
from __future__ import annotations

from typing import ClassVar, Protocol

class Recursive[T](Protocol):
    def method[U](self, value: U) -> tuple[Recursive[int], U]: ...

class Holder:
    protocol: ClassVar[Recursive[int]]  # no diagnostic
```

This remains true when each recursive reference adds a `list` around the type argument, starting
from `int`.

```py
def outer():
    class Recursive[T](Protocol):
        next: Recursive[list[T]]

    class Holder:
        protocol: ClassVar[Recursive[int]]  # no diagnostic
```

A protocol can have many distinct specializations even when none of its arguments grow. Rotating and
swapping these six arguments can reach every permutation. All of them are valid in `ClassVar`.

```py
class Permutations[A, B, C, D, E, F](Protocol):
    def rotate(self) -> Permutations[B, C, D, E, F, A]: ...
    def swap(self) -> Permutations[B, A, C, D, E, F]: ...

class PermutationHolder:
    value: ClassVar[Permutations[int, str, bytes, bool, float, complex]]  # ok
```

## Recursive protocols with different specializations

The `value` field of `Value[object]` simplifies to `object`. Both tuple elements can reach
`Value[int]` through recursive references, where the field still contains the outer type variable
`T`. The `nested` member keeps adding lists to the type argument.

```toml
[environment]
python-version = "3.12"
```

```py
from __future__ import annotations

from typing import ClassVar, Protocol

def outer[T]():
    class Value[U](Protocol):
        cycle: Link
        value: U | T
        nested: Value[list[U]]

    class Link(Protocol):
        cycle: BackLink
        value: Value[int]

    class BackLink(Protocol):
        cycle: Link

    class Holder:
        # error: [invalid-type-form]
        value: ClassVar[tuple[Value[object], BackLink]]
```

The same applies to a protocol declared with legacy type variables.

```py
from typing import TypeVar

T = TypeVar("T")
U = TypeVar("U")

def legacy_outer(value: T):
    class Value(Protocol[U]):
        cycle: Link
        value: U | T
        nested: Value[list[U]]

    class Link(Protocol):
        cycle: BackLink
        value: Value[int]

    class BackLink(Protocol):
        cycle: Link

    class Holder:
        # error: [invalid-type-form]
        value: ClassVar[tuple[Value[object], BackLink]]
```

## Recursive `TypedDict`s

A recursive `TypedDict` is valid when its fields contain no free type variables.

```toml
[environment]
python-version = "3.12"
```

```py
from __future__ import annotations

from typing import ClassVar, TypedDict

class RecursivePayload(TypedDict):
    next: RecursivePayload

class PayloadHolder:
    payload: ClassVar[RecursivePayload]  # no diagnostic
```

This remains true when each recursive reference wraps the type argument in another `list`.

```py
def outer():
    class Payload[T](TypedDict):
        next: Payload[list[T]]

    class Holder:
        payload: ClassVar[Payload[int]]  # no diagnostic
```

## Assignments through generic aliases

Assignments through generic aliases still resolve class variables.

```py
from typing import ClassVar, Generic, TypeVar
from typing_extensions import reveal_type

T = TypeVar("T")

class Box(Generic[T]):
    count: ClassVar[int]

Box[int].count = 1
reveal_type(Box[int].count)  # revealed: int
```

## Combining `ClassVar` and `Final` in normal classes

An attribute on a class body that is annotated as `Final` is implicitly treated as a class variable.
The error message is different, but these attributes cannot be written to from instances of the
class:

```py
from typing import Final

class C:
    a: Final[int] = 1

reveal_type(C.a)  # revealed: int

c = C()
c.a = 2  # error: [invalid-assignment] "Cannot assign to final attribute `a` on type `C`"
```

In this sense, it is redundant to combine `ClassVar` and `Final`. We issue a warning in these cases:

```py
from typing import Annotated, ClassVar

class D:
    # error: [redundant-final-classvar] "Combining `ClassVar` and `Final` is redundant"
    a: ClassVar[Final[int]] = 1

    # error: [redundant-final-classvar] "Combining `ClassVar` and `Final` is redundant"
    b: Final[ClassVar[int]] = 1

    # error: [redundant-final-classvar] "Combining `ClassVar` and `Final` is redundant"
    c: Final[ClassVar] = 1

    # error: [redundant-final-classvar] "Combining `ClassVar` and `Final` is redundant"
    d: Annotated[Final[ClassVar[int]], "metadata"] = 1

    # error: [redundant-final-classvar] "Combining `ClassVar` and `Final` is redundant"
    e: ClassVar[Final] = 1

    # error: [redundant-final-classvar] "Combining `ClassVar` and `Final` is redundant"
    f: Annotated[Final[Annotated[Annotated[ClassVar[int], "a"], "b"]], "c"] = 1

reveal_type(D.a)  # revealed: int
reveal_type(D.b)  # revealed: int
reveal_type(D.c)  # revealed: Literal[1]
reveal_type(D.d)  # revealed: int
reveal_type(D.e)  # revealed: Literal[1]
reveal_type(D.f)  # revealed: int

d = D()
d.a = 2  # error: [invalid-attribute-access] "Cannot assign to ClassVar `a` from an instance of type `D`"
d.b = 2  # error: [invalid-attribute-access] "Cannot assign to ClassVar `b` from an instance of type `D`"
d.c = 2  # error: [invalid-attribute-access] "Cannot assign to ClassVar `c` from an instance of type `D`"
d.d = 2  # error: [invalid-attribute-access] "Cannot assign to ClassVar `d` from an instance of type `D`"
d.e = 2  # error: [invalid-attribute-access] "Cannot assign to ClassVar `e` from an instance of type `D`"
d.f = 2  # error: [invalid-attribute-access] "Cannot assign to ClassVar `f` from an instance of type `D`"
```

## Combining `ClassVar` and `Final` in dataclasses

In dataclasses, `ClassVar[Final[int]]` has a distinct meaning from `Final[int]`. The former is a
final class variable, the latter is a final instance attribute. The warning is therefore not emitted
when combining `ClassVar[Final[...]]` in dataclasses:

```py
from dataclasses import dataclass
from typing import ClassVar, Final

@dataclass
class D:
    # No warning:
    class_attr: ClassVar[Final[int]] = 1

    instance_attr: Final[int] = 1
```

Note that `class_attr` does not appear in the signature of `__init__`:

```py
# revealed: (self: D, /, instance_attr: int = 1) -> None
reveal_type(D.__init__)
```

```py
def _(d: D):
    reveal_type(d.class_attr)  # revealed: int
    reveal_type(d.instance_attr)  # revealed: int

    d.class_attr = 2  # error: [invalid-attribute-access]
```

The reverse direction `Final[ClassVar[...]]` is not recognized by the runtime implementation of
dataclasses. We could consider emitting a warning in these cases, but for now, we treat is just like
`ClassVar[Final[...]]` and allow it in dataclasses:

```py
from dataclasses import dataclass

@dataclass
class E:
    class_attr: Final[ClassVar[int]] = 1

# revealed: (self: E, /) -> None
reveal_type(E.__init__)

def _(e: E):
    reveal_type(e.class_attr)  # revealed: int

    e.class_attr = 2  # error: [invalid-attribute-access]
```

## Illegal `ClassVar` in type expression

```py
from typing import ClassVar

class C:
    # error: [invalid-type-form] "Type qualifier `typing.ClassVar` is not allowed in type expressions (only in annotation expressions)"
    x: ClassVar | int

    # error: [invalid-type-form] "Type qualifier `typing.ClassVar` is not allowed in type expressions (only in annotation expressions)"
    y: int | ClassVar[str]
```

## Illegal positions

```toml
[environment]
python-version = "3.12"
```

```py
from typing import ClassVar, TypedDict
from ty_extensions._internal import reveal_mro

# error: [invalid-type-form] "`ClassVar` is only allowed in class bodies"
x: ClassVar[int] = 1

class C:
    def __init__(self) -> None:
        # error: [invalid-type-form] "`ClassVar` annotations are not allowed for non-name targets"
        self.x: ClassVar[int] = 1

        # error: [invalid-type-form] "`ClassVar` is only allowed in class bodies"
        y: ClassVar[int] = 1

# error: [invalid-type-form] "Type qualifier `typing.ClassVar` is not allowed in parameter annotations"
def f(x: ClassVar[int]) -> None:
    pass

# error: [invalid-type-form] "Type qualifier `typing.ClassVar` is not allowed in parameter annotations"
def f[T](x: ClassVar[T]) -> T:
    return x

# error: [invalid-type-form] "Type qualifier `typing.ClassVar` is not allowed in return type annotations"
def f() -> ClassVar[int]:
    return 1

# error: [invalid-type-form] "Type qualifier `typing.ClassVar` is not allowed in return type annotations"
def f[T](x: T) -> ClassVar[T]:
    return x

# TODO: this should be an error
class Foo(ClassVar[tuple[int]]): ...

# TODO: Show `Unknown` instead of `@Todo` type in the MRO; or ignore `ClassVar` and show the MRO as if `ClassVar` was not there
# revealed: (<class 'Foo'>, @Todo(Inference of subscript on special form), <class 'object'>)
reveal_mro(Foo)

class Foo(TypedDict):
    # error: [invalid-type-form] "`ClassVar` is not allowed in TypedDict fields"
    x: ClassVar[int]
    # error: [invalid-type-form] "`ClassVar` is not allowed in TypedDict fields"
    y: ClassVar
```

[`typing.classvar`]: https://docs.python.org/3/library/typing.html#typing.ClassVar
