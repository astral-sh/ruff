# Generic classes: PEP 695 syntax

```toml
[environment]
python-version = "3.13"
```

## Defining a generic class

At its simplest, to define a generic class using PEP 695 syntax, you add a list of `TypeVar`s,
`ParamSpec`s or `TypeVarTuple`s after the class name.

```py
from ty_extensions._internal import generic_context, reveal_mro

class SingleTypevar[T]: ...
class MultipleTypevars[T, S]: ...
class SingleParamSpec[**P]: ...
class TypeVarAndParamSpec[T, **P]: ...
class SingleTypeVarTuple[*Ts]: ...
class TypeVarAndTypeVarTuple[T, *Ts]: ...

# revealed: ty_extensions._internal.GenericContext[T@SingleTypevar]
reveal_type(generic_context(SingleTypevar))
# revealed: ty_extensions._internal.GenericContext[T@MultipleTypevars, S@MultipleTypevars]
reveal_type(generic_context(MultipleTypevars))

# revealed: ty_extensions._internal.GenericContext[P@SingleParamSpec]
reveal_type(generic_context(SingleParamSpec))
# revealed: ty_extensions._internal.GenericContext[T@TypeVarAndParamSpec, P@TypeVarAndParamSpec]
reveal_type(generic_context(TypeVarAndParamSpec))
# revealed: ty_extensions._internal.GenericContext[Ts@SingleTypeVarTuple]
reveal_type(generic_context(SingleTypeVarTuple))
# revealed: ty_extensions._internal.GenericContext[T@TypeVarAndTypeVarTuple, Ts@TypeVarAndTypeVarTuple]
reveal_type(generic_context(TypeVarAndTypeVarTuple))
```

Decorated generic classes still use the original class for their class-body generic context:

```py
class Wrap:
    def __init__(self, cls: type[object]) -> None: ...

@Wrap
class DecoratedGeneric[T]:
    value: T

    def get_value(self) -> T:
        return self.value

reveal_type(DecoratedGeneric)  # revealed: Wrap
```

You cannot use the same typevar more than once.

```py
# error: [invalid-syntax] "duplicate type parameter"
class RepeatedTypevar[T, T]: ...
```

You can also define a generic class by inheriting from some _other_ generic class, and specializing
it with typevars. With PEP 695 syntax, you must explicitly list all of the typevars that you use in
your base classes.

```py
class InheritedGeneric[U, V](MultipleTypevars[U, V]): ...
class InheritedGenericPartiallySpecialized[U](MultipleTypevars[U, int]): ...
class InheritedGenericFullySpecialized(MultipleTypevars[str, int]): ...

# revealed: ty_extensions._internal.GenericContext[U@InheritedGeneric, V@InheritedGeneric]
reveal_type(generic_context(InheritedGeneric))
# revealed: ty_extensions._internal.GenericContext[U@InheritedGenericPartiallySpecialized]
reveal_type(generic_context(InheritedGenericPartiallySpecialized))
# revealed: None
reveal_type(generic_context(InheritedGenericFullySpecialized))
```

If you don't specialize a generic base class, we use the default specialization, which maps each
typevar to its default value or `Any`. Since that base class is fully specialized, it does not make
the inheriting class generic.

```py
class InheritedGenericDefaultSpecialization(MultipleTypevars): ...  # error: [missing-type-argument]

# revealed: None
reveal_type(generic_context(InheritedGenericDefaultSpecialization))
```

You cannot use PEP-695 syntax and the legacy syntax in the same class definition.

```py
from typing import Generic, TypeVar

T = TypeVar("T")

# error: [invalid-generic-class] "Cannot both inherit from `typing.Generic` and use PEP 695 type variables"
class BothGenericSyntaxes[U](Generic[T]): ...

reveal_mro(BothGenericSyntaxes)  # revealed: (<class 'BothGenericSyntaxes[Unknown]'>, Unknown, <class 'object'>)

# error: [invalid-generic-class] "Cannot both inherit from `typing.Generic` and use PEP 695 type variables"
# error: [invalid-base] "Cannot inherit from plain `Generic`"
class DoublyInvalid[T](Generic): ...

reveal_mro(DoublyInvalid)  # revealed: (<class 'DoublyInvalid[Unknown]'>, Unknown, <class 'object'>)
```

Legacy type variables also cannot be used to specialize another base class when the class uses PEP
695 syntax. A PEP 695 type parameter with the same name shadows the legacy type variable.

```py
K = TypeVar("K")

# error: [invalid-generic-class] "Legacy type variable `K` cannot be used in a PEP 695 class base"
class Bad[V](dict[K, V]): ...
class Good[K, V](dict[K, V]): ...
class Base[T]: ...

# TODO: error: [invalid-generic-class] "Legacy type variable `K` cannot be used in a PEP 695 class base"
class NormalizedBad[V](Base[K | object]): ...

class Methods[V]:
    def method(self, value: V, legacy: K) -> V | K:
        raise NotImplementedError
```

Generic classes implicitly inherit from `Generic`:

```py
class Foo[T]: ...

# revealed: (<class 'Foo[Unknown]'>, typing.Generic, <class 'object'>)
reveal_mro(Foo)
# revealed: (<class 'Foo[int]'>, typing.Generic, <class 'object'>)
reveal_mro(Foo[int])

class A: ...
class Bar[T](A): ...

# revealed: (<class 'Bar[Unknown]'>, <class 'A'>, typing.Generic, <class 'object'>)
reveal_mro(Bar)
# revealed: (<class 'Bar[int]'>, <class 'A'>, typing.Generic, <class 'object'>)
reveal_mro(Bar[int])

class B: ...
class Baz[T](A, B): ...

# revealed: (<class 'Baz[Unknown]'>, <class 'A'>, <class 'B'>, typing.Generic, <class 'object'>)
reveal_mro(Baz)
# revealed: (<class 'Baz[int]'>, <class 'A'>, <class 'B'>, typing.Generic, <class 'object'>)
reveal_mro(Baz[int])
```

## Inconsistent type arguments through partially gradual ancestors

With three direct bases, the diagnostic identifies `First` and the third base as the sources of
conflicting arguments. `Second` leaves the first type argument unconstrained.

```py
from typing import Any

class Base[T, U]: ...
class First(Base[int, Any]): ...
class Second(Base[Any, str]): ...

# snapshot: invalid-generic-class
class Mixed(First, Second, Base[bytes, str]): ...
```

```snapshot
error[invalid-generic-class]: Inconsistent type arguments for `Base` among class bases
 --> src/mdtest_snippet.py:8:7
  |
8 | class Mixed(First, Second, Base[bytes, str]): ...
  |       ^^^^^^-----^^^^^^^^^^----------------^
  |             |              |
  |             |              Later class base is `Base[bytes, str]`
  |             Earlier class base inherits from `Base[int, Any]`
```

## Class keyword arguments

Class keyword arguments are evaluated inside the type-parameter scope, so they must be resolved
cross-scope when validating against `__init_subclass__`:

```py
from typing import TypedDict

class Base:
    def __init_subclass__(cls, *, setting: int) -> None: ...

class Valid[T](Base, setting=1): ...
class InvalidType[T](Base, setting="x"): ...  # error: [invalid-argument-type]
class Fine[T](TypedDict, total=True): ...
class NotFine[T](TypedDict, total=None): ...  # error: [invalid-argument-type]

def _(kwargs: dict[str, int], bad_kwargs: dict[str, str]):
    class AlsoFine[T](Base, **kwargs): ...
    class AlsoNotFine[T](Base, **bad_kwargs): ...  # error: [invalid-argument-type]
```

## Specializing generic classes explicitly

The type parameter can be specified explicitly:

```py
from typing import Literal

class C[T]:
    x: T

reveal_type(C[int]())  # revealed: C[int]
reveal_type(C[Literal[5]]())  # revealed: C[Literal[5]]
```

The specialization must match the generic types:

```py
# error: [invalid-type-arguments] "Too many type arguments to class `C`: expected 1, got 2"
reveal_type(C[int, int]())  # revealed: C[Unknown]
```

If the type variable has an upper bound, the specialized type must satisfy that bound:

```py
class Bounded[T: int]: ...
class BoundedByUnion[T: int | str]: ...
class IntSubclass(int): ...

reveal_type(Bounded[int]())  # revealed: Bounded[int]
reveal_type(Bounded[IntSubclass]())  # revealed: Bounded[IntSubclass]

# error: [invalid-type-arguments] "Type `str` is not assignable to upper bound `int` of type variable `T@Bounded`"
reveal_type(Bounded[str]())  # revealed: Bounded[Unknown]

# error: [invalid-type-arguments] "Type `int | str` is not assignable to upper bound `int` of type variable `T@Bounded`"
reveal_type(Bounded[int | str]())  # revealed: Bounded[Unknown]

reveal_type(BoundedByUnion[int]())  # revealed: BoundedByUnion[int]
reveal_type(BoundedByUnion[IntSubclass]())  # revealed: BoundedByUnion[IntSubclass]
reveal_type(BoundedByUnion[str]())  # revealed: BoundedByUnion[str]
reveal_type(BoundedByUnion[int | str]())  # revealed: BoundedByUnion[int | str]
```

If the type variable is constrained, the specialized type must satisfy those constraints:

```py
class Constrained[T: (int, str)]: ...

reveal_type(Constrained[int]())  # revealed: Constrained[int]

# error: [invalid-type-arguments] "Type `IntSubclass` does not satisfy constraints `int`, `str` of type variable `T@Constrained`"
reveal_type(Constrained[IntSubclass]())  # revealed: Constrained[Unknown]

reveal_type(Constrained[str]())  # revealed: Constrained[str]

# error: [invalid-type-arguments] "Type `int | str` does not satisfy constraints `int`, `str` of type variable `T@Constrained`"
reveal_type(Constrained[int | str]())  # revealed: Constrained[Unknown]

# error: [invalid-type-arguments] "Type `object` does not satisfy constraints `int`, `str` of type variable `T@Constrained`"
reveal_type(Constrained[object]())  # revealed: Constrained[Unknown]
```

A constrained type variable can only be specialized to exactly one of its constraints, not to a
subtype of one. In a call, an argument whose type is a subtype of a constraint is solved to that
constraint. An explicit specialization to the subtype would instead let it flow out of methods that
were only checked against the constraints themselves:

```py
class Exact[T: (int, str)]:
    def twice(self, value: T) -> T:
        return value + value

class StrSubclass(str):
    def shout(self) -> str:
        return self.upper()

# error: [invalid-type-arguments] "Type `StrSubclass` does not satisfy constraints `int`, `str` of type variable `T@Exact`"
result = Exact[StrSubclass]().twice(StrSubclass("x"))
# At runtime, `result` is a `str`, not a `StrSubclass`.
reveal_type(result)  # revealed: Unknown
```

Other subtypes of a constraint are rejected in the same way:

```py
from typing import Literal, Never, NewType

StrNewType = NewType("StrNewType", str)

# error: [invalid-type-arguments] "Type `bool` does not satisfy constraints `int`, `str` of type variable `T@Exact`"
reveal_type(Exact[bool]())  # revealed: Exact[Unknown]

# error: [invalid-type-arguments] "Type `StrNewType` does not satisfy constraints `int`, `str` of type variable `T@Exact`"
reveal_type(Exact[StrNewType]())  # revealed: Exact[Unknown]

# error: [invalid-type-arguments] "Type `Literal["a"]` does not satisfy constraints `int`, `str` of type variable `T@Exact`"
reveal_type(Exact[Literal["a"]]())  # revealed: Exact[Unknown]

# error: [invalid-type-arguments] "Type `Never` does not satisfy constraints `int`, `str` of type variable `T@Exact`"
reveal_type(Exact[Never]())  # revealed: Exact[Unknown]
```

A gradual type argument is accepted if a constraint is assignable to it and it is assignable to that
constraint. This also applies to gradual constraints: a subclass of `tuple[int, ...]` is not a valid
specialization of a type variable constrained to `tuple[Any, ...]`.

```py
from typing import Any

class GradualConstraint[T: (tuple[Any, ...], str)]: ...
class TupleSubclass(tuple[int, ...]): ...

reveal_type(Exact[Any]())  # revealed: Exact[Any]
reveal_type(GradualConstraint[tuple[int, ...]]())  # revealed: GradualConstraint[tuple[int, ...]]

# error: [invalid-type-arguments] "Type `TupleSubclass` does not satisfy constraints `tuple[Any, ...]`, `str` of type variable `T@GradualConstraint`"
reveal_type(GradualConstraint[TupleSubclass]())  # revealed: GradualConstraint[Unknown]
```

A type variable is a valid type argument if each of its own constraints is one of the constraints. A
bounded type variable is not, since it can be specialized to a subtype of its bound:

```py
def same_constraints[U: (str, int)](x: Exact[U]) -> None:
    reveal_type(x)  # revealed: Exact[U@same_constraints]

# error: [invalid-type-arguments] "Type `U@wider_constraints` does not satisfy constraints `int`, `str` of type variable `T@Exact`"
def wider_constraints[U: (int, str, bytes)](x: Exact[U]) -> None: ...

# error: [invalid-type-arguments] "Type `U@subtype_constraint` does not satisfy constraints `int`, `str` of type variable `T@Exact`"
def subtype_constraint[U: (bool, str)](x: Exact[U]) -> None: ...

# error: [invalid-type-arguments] "Type `U@bounded` does not satisfy constraints `int`, `str` of type variable `T@Exact`"
def bounded[U: str](x: Exact[U]) -> None: ...

class Wide[T: (int, str, bytes)]: ...

def fewer_constraints[U: (int, str)](x: Wide[U]) -> None:
    reveal_type(x)  # revealed: Wide[U@fewer_constraints]
```

In a `@final` class, `Self` can only be the class itself, so it is checked like the class. In other
classes, `Self` can be a subclass. A `@final` protocol can still be implemented structurally by
other classes, so its `Self` is not checked like the protocol:

```py
from typing import Protocol, Self, final

@final
class Closed:
    def method(self, x: "ClosedOrStr[Self]") -> None:
        reveal_type(x)  # revealed: ClosedOrStr[Self@method]

class Open:
    # error: [invalid-type-arguments] "Type `Self@method` does not satisfy constraints `Open`, `str` of type variable `T@OpenOrStr`"
    def method(self, x: "OpenOrStr[Self]") -> None: ...

@final
class ClosedProtocol(Protocol):
    # error: [invalid-type-arguments] "Type `Self@method` does not satisfy constraints `ClosedProtocol`, `str` of type variable `T@ClosedProtocolOrStr`"
    def method(self, x: "ClosedProtocolOrStr[Self]") -> None: ...

class ClosedOrStr[T: (Closed, str)]: ...
class OpenOrStr[T: (Open, str)]: ...
class ClosedProtocolOrStr[T: (ClosedProtocol, str)]: ...
```

A type variable passed through a transparent type alias is checked like the type variable itself,
and an alias that discards its argument is checked like the type it stands for:

```py
type Identity[X] = X
type AlwaysBool[X] = bool

def through_alias[U: (int, str)](x: Exact[Identity[U]]) -> None:
    reveal_type(x)  # revealed: Exact[Identity[U@through_alias]]

# error: [invalid-type-arguments]
def discards_argument[U: (int, str)](x: Exact[AlwaysBool[U]]) -> None: ...
```

A type argument that contains a type variable is currently only checked against the union of the
constraints:

```py
class TupleConstraint[T: (int, tuple[object, ...])]: ...

# TODO: error: [invalid-type-arguments]
def nested[U](x: TupleConstraint[tuple[U, U]]) -> None: ...

type Pair[X] = tuple[X, X]

# TODO: error: [invalid-type-arguments]
def nested_alias[U](x: TupleConstraint[Pair[U]]) -> None: ...

# TODO: error: [invalid-type-arguments]
def nested_inner_alias[U](x: TupleConstraint[tuple[Identity[U], Identity[U]]]) -> None: ...
```

Type variables are found through aliases nested inside the argument, so these two arguments are
checked the same way. Whichever of its constraints `U` takes, `int | U` is `int` or `int | str`:

```py
class Overlap[T: (int, int | str)]: ...

def direct_union[U: (int, str)](x: Overlap[int | U]) -> None:
    reveal_type(x)  # revealed: Overlap[int | U@direct_union]

def aliased_union[U: (int, str)](x: Overlap[int | Identity[U]]) -> None:
    reveal_type(x)  # revealed: Overlap[int | Identity[U@aliased_union]]
```

An alias can also capture a type variable from an enclosing scope:

```py
class Outer[U: (int, str)]:
    type Captured = U

    def method(self, x: Overlap[int | Captured]) -> None:
        reveal_type(x)  # revealed: Overlap[int | Captured]

def outer[U: (int, str)]() -> None:
    type Captured = U

    def inner(x: Overlap[int | Captured]) -> None:
        reveal_type(x)  # revealed: Overlap[int | Captured]
```

So can the members of a protocol or a `TypedDict`. We don't infer these members to find out, so such
an argument is also only checked against the union of the constraints. Whichever of its constraints
`U` takes, `Captured` below is equivalent to `Readable[int]` or to `Readable[int | str]`:

```py
from typing import Protocol, TypedDict
from typing_extensions import ReadOnly

class Readable[V](Protocol):
    def get(self) -> V: ...

class ReadableDict[V](TypedDict):
    value: ReadOnly[V]

class ProtocolBox[T: (Readable[int], Readable[int | str])]: ...
class DictBox[T: (ReadableDict[int], ReadableDict[int | str])]: ...
class MetaBox[T: (type[Readable[int]], type[Readable[int | str]])]: ...

def members[U: (int, str)]() -> None:
    class CapturedProtocol(Protocol):
        def get(self) -> int | U: ...

    class CapturedDict(TypedDict):
        value: ReadOnly[int | U]

    def protocol(x: ProtocolBox[CapturedProtocol]) -> None:
        reveal_type(x)  # revealed: ProtocolBox[CapturedProtocol]

    def typed_dict(x: DictBox[CapturedDict]) -> None:
        reveal_type(x)  # revealed: DictBox[CapturedDict]

    def protocol_class(x: MetaBox[type[CapturedProtocol]]) -> None:
        reveal_type(x)  # revealed: MetaBox[type[CapturedProtocol]]
```

We don't expand aliases nested inside a type argument, since that can be exponential when aliases
are shared. An argument that contains an alias is therefore only checked against the union of the
constraints, even if the alias doesn't use its type parameter:

```py
# TODO: error: [invalid-type-arguments]
def discarded_in_union[U: (int, str)](x: Overlap[str | AlwaysBool[U]]) -> None: ...
```

If the type variable has a default, it can be omitted:

```py
class WithDefault[T, U = int]: ...

reveal_type(WithDefault[str, str]())  # revealed: WithDefault[str, str]
reveal_type(WithDefault[str]())  # revealed: WithDefault[str, int]

# error: [invalid-type-arguments] "Too many type arguments to class `WithDefault`: expected between 1 and 2, got 3"
reveal_type(WithDefault[str, str, str]())  # revealed: WithDefault[Unknown, Unknown]
```

## Specializing generic class objects from context

A `type[...]` annotation informs the specialization of a bare generic class, taking precedence over
any type variable defaults:

```py
class C[T = int]: ...

defaulted_factory: type[C[str]] = C
reveal_type(defaulted_factory())  # revealed: C[str]
```

The context can also refer to a type variable of an enclosing class:

```py
class Box[T = int]:
    value: T

    def factory(self) -> "type[Box[T]]":
        return Box  # ok

class Connection[T]:
    factory: type[Box[T]]

    def __init__(self) -> None:
        self.factory = Box  # ok

reveal_type(Box[str]().factory()())  # revealed: Box[str]
reveal_type(Connection[str]().factory())  # revealed: Box[str]
```

A declared union containing a class type is narrowed to provide useful type context:

```py
factory: type[Box[str]] | None = Box
reveal_type(factory())  # revealed: Box[str]
```

The bare class is also the runtime class of a `Box[str]`. Comparing with it preserves the
constructor's specialization.

```py
def construct(factory: type[Box[str]]):
    if factory == Box:
        reveal_type(factory())  # revealed: Box[str]
```

Without a concrete type context, the default still applies:

```py
def value[T](factory: type[Box[T]]) -> T:
    return factory().value

reveal_type(value(Box))  # revealed: int
```

## Aliases of unsubscripted generic classes

An implicit alias preserves the generic class object. A PEP 613 alias uses the class's default
specialization, including when that alias is assigned to another name:

```py
from typing import TypeAlias

class Box[T = str]: ...

BoxAlias = Box
DefaultBox: TypeAlias = Box
ForwardedDefault = DefaultBox

def inspect(generic: BoxAlias[int], default: DefaultBox):
    reveal_type(generic)  # revealed: Box[int]
    reveal_type(default)  # revealed: Box[str]

def invalid(forwarded: ForwardedDefault[int]): ...  # error: [not-subscriptable]
```

## Narrowing a protocol specialized with an enclosing `Self`

In `P[Self]`, `Self` refers to the receiver of `check`. When that receiver is a `C`, a `Named`
instance satisfies `P[C]` and can reach the `isinstance` branch.

```py
from typing import Protocol, Self

class P[T](Protocol):
    name: str
    values: list[T]

class C:
    values: list["C"]

    def check(self, x: P[Self]):
        if isinstance(x, C):
            reveal_type(x)  # revealed: P[Self@check] & C

class Named(C):
    name: str

C().check(Named())  # ok
```

## Narrowing class objects of final generic classes

A specialized alias is distinct from the bare class object, even when the specialization matches the
default type argument. Excluding the bare class with `is not` keeps the alias reachable, so we still
check the return type in that branch.

```py
from typing import final

@final
class P[U = str]: ...

def create[T: P[str]](cls: type[T]) -> int:
    if cls is not P:
        reveal_type(cls)  # revealed: type[T@create] & ~<class 'P'>
        return cls()  # error: [invalid-explicit-return]
    return 0

create(P[str])
```

## Narrowing class objects against a final protocol

A class can implement a final protocol without being the protocol class itself. Excluding the
protocol class leaves the implementing class reachable.

```py
from typing import Protocol, final

@final
class P(Protocol):
    value: int

class Impl:
    value: int

def create[T: Impl](cls: type[T]) -> int:
    if cls is not P:
        reveal_type(cls)  # revealed: type[T@create] & ~<class 'P'>
        return cls()  # error: [invalid-explicit-return]
    return 0

create(Impl)
```

## Class objects and specialized final protocols

Implementing a specialized protocol does not make the implementing class object the protocol's
specialized alias.

```py
from typing import Protocol, final
from ty_extensions._internal import TypeOf

@final
class P[U](Protocol):
    value: U

class Impl:
    value: int

def as_protocol_class[T: Impl](cls: type[T]) -> TypeOf[P[int]]:
    return cls  # error: [invalid-explicit-return]
```

## Narrowing class objects against a final TypedDict

Two TypedDicts can have compatible fields without being the same class object. Excluding one class
leaves the other reachable.

```py
from typing import TypedDict, final

@final
class Shape(TypedDict):
    value: int

class Other(TypedDict):
    value: int

def create[T: Other](cls: type[T]) -> int:
    if cls is not Shape:
        reveal_type(cls)  # revealed: type[T@create] & ~<class 'Shape'>
        return "wrong"  # error: [invalid-explicit-return]
    return 0

create(Other)
```

## Class objects and specialized final TypedDicts

Compatible TypedDict fields do not make another class object a specialized alias of the final
TypedDict.

```py
from typing import TypedDict, final
from ty_extensions._internal import TypeOf

@final
class Shape[U](TypedDict):
    value: U

class Other(TypedDict):
    value: int

def as_shape_class[T: Other](cls: type[T]) -> TypeOf[Shape[int]]:
    return cls  # error: [invalid-explicit-return]
```

## Diagnostics for bad specializations

We show the user where the type variable was defined if a specialization is given that doesn't
satisfy the type variable's upper bound or constraints:

`library.py`:

```py
class Bounded[T: str]:
    x: T

class Constrained[U: (int, bytes)]:
    x: U
```

`main.py`:

```py
from library import Bounded, Constrained

x: Bounded[int]  # snapshot: invalid-type-arguments
y: Constrained[str]  # snapshot: invalid-type-arguments
```

```snapshot
error[invalid-type-arguments]: Type `int` is not assignable to upper bound `str` of type variable `T@Bounded`
 --> src/main.py:3:12
  |
3 | x: Bounded[int]  # snapshot: invalid-type-arguments
  |            ^^^
  |
 ::: src/library.py:1:15
  |
1 | class Bounded[T: str]:
  |               - Type variable defined here

error[invalid-type-arguments]: Type `str` does not satisfy constraints `int`, `bytes` of type variable `U@Constrained`
 --> src/main.py:4:16
  |
4 | y: Constrained[str]  # snapshot: invalid-type-arguments
  |                ^^^
  |
 ::: src/library.py:4:19
  |
4 | class Constrained[U: (int, bytes)]:
  |                   - Type variable defined here
```

## Inferring generic class parameters

We can infer the type parameter from a type context:

```py
class C[T]:
    x: T

c: C[int] = C()
reveal_type(c)  # revealed: C[int]
```

The typevars of a fully specialized generic class should no longer be visible:

```py
reveal_type(c.x)  # revealed: int
```

If the type parameter is not specified explicitly, and there are no constraints that let us infer a
specific type, we infer the typevar's default type:

```py
class D[T = int]: ...

reveal_type(D())  # revealed: D[int]
```

If a typevar does not provide a default, we use `Unknown`:

```py
reveal_type(C())  # revealed: C[Unknown]
```

## Inferring generic class parameters from bounded receivers

The nominal specialization of a generic class can be inferred from the upper bound of `Self`:

```py
class Box[T = None]:
    def get(self) -> T:
        reveal_type(read(self))  # revealed: T@Box
        reveal_type(identity(self))  # revealed: Self@get
        return read(self)

def read[T = None](box: Box[T]) -> T:
    raise NotImplementedError

def identity[T](value: T) -> T:
    return value
```

The same applies to a type variable with an explicit upper bound:

```py
def _[S: Box[int]](box: S) -> None:
    reveal_type(read(box))  # revealed: int
    reveal_type(identity(box))  # revealed: S@_
```

The specialization inferred from the bound cannot violate the bounds of a constrained type variable:

```py
def combine[T: (int, str)](box: Box[T], value: T) -> T:
    return value

def _[S: Box[int]](box: S) -> None:
    reveal_type(combine(box, 1))  # revealed: int
    # error: [invalid-argument-type] "does not satisfy constraints"
    combine(box, "")
```

A type variable cannot be substituted for its bound in non-covariant position:

```py
class Consumer[T]:
    def consume(self, value: T) -> None: ...

def accept_list[T](boxes: list[Box[T]]) -> None: ...
def accept_consumer[T](consumer: Consumer[Box[T]]) -> None: ...
def _[S: Box[int]](boxes: list[S], consumer: Consumer[S]) -> None:
    accept_list(boxes)  # error: [invalid-argument-type]
    accept_consumer(consumer)  # error: [invalid-argument-type]
```

## Calls within the generic class

A call to a generic class from one of its own methods creates an independent generic occurrence. The
enclosing class's type variable does not constrain the new instance.

```py
class C[T]:
    def __init__(self) -> None: ...
    def method(self) -> None:
        reveal_type(C())  # revealed: C[Unknown]
        contextual: C[int] = C()
```

The same applies when an explicit `__new__` is followed by a downstream `__init__`. Both bound
receivers refer to the new generic occurrence.

```py
from typing import Self

class D[T]:
    def __new__(cls) -> Self:
        return super().__new__(cls)

    def __init__(self) -> None: ...
    def method(self) -> None:
        reveal_type(D())  # revealed: D[Unknown]
        contextual: D[int] = D()
```

## Constructor receivers preserve bounds and constraints

An empty call supplies no concrete type for `S`, but its upper bound still constrains the items.

```py
class Bucket[T]:
    items: tuple[T, ...]

    def __init__[S: int](self: "Bucket[S]", *items: S) -> None:
        self.items = items

empty = Bucket()
integers: tuple[int, ...] = empty.items
strings: tuple[str, ...] = empty.items  # error: [invalid-assignment]
reveal_type(Bucket(1, 2))  # revealed: Bucket[int]
```

The constructor narrows the class's three allowed types to `int` and `str`.

```py
class Choice[T: (int, str, bytes)]:
    value: T

    def __init__[S: (int, str)](self: "Choice[S]") -> None: ...

value = Choice().value
valid: int | str = value
invalid: bytes = value  # error: [invalid-assignment]
```

## Inferring a narrower type through a covariant constructor receiver

When a constructor's `self` annotation relates a class typevar to a method typevar, an upper bound
on the method typevar can also limit the class typevar. We should still infer a narrower type from
the arguments to the constructor.

```py
class Failure[S: BaseException]:
    def __init__[T: Exception](self: "Failure[T]", error: T) -> None: ...

# The receiver gives us S ≤ T, and T is bounded by Exception. Choosing Exception
# for S would force T = Exception too, even though the argument lets us choose
# ValueError for both.
# revealed: Failure[ValueError]
reveal_type(Failure(ValueError()))
```

The same applies when we infer the upper bound from a callback's parameter type.

```py
from collections.abc import Callable

class HandledFailure[S]:
    def __init__[T](self: "HandledFailure[T]", error: T, handle: Callable[[T], None]) -> None: ...

def handle(error: Exception) -> None: ...

# revealed: HandledFailure[ValueError]
reveal_type(HandledFailure(ValueError(), handle))
```

## Inferring generic class parameters from constructors

If the type of a constructor parameter is a class typevar, we can use that to infer the type
parameter. The types inferred from a type context and from a constructor parameter must be
consistent with each other.

### `__new__` only

```py
from ty_extensions._internal import generic_context, into_regular_callable

class C[T]:
    def __new__(cls, x: T) -> "C[T]":
        return object.__new__(cls)

# revealed: ty_extensions._internal.GenericContext[T@C]
reveal_type(generic_context(C))
# revealed: ty_extensions._internal.GenericContext[T@C]
reveal_type(generic_context(into_regular_callable(C)))

reveal_type(C(1))  # revealed: C[Literal[1]]

# error: [invalid-assignment] "Object of type `C[Literal["five"]]` is not assignable to `C[int]`"
wrong_innards: C[int] = C("five")
```

An explicit `cls: type[Self]` annotation does not affect the inferred type:

```py
from typing import Self

class Explicit[T]:
    def __new__(cls: type[Self], x: T) -> "Explicit[T]":
        return object.__new__(cls)

reveal_type(Explicit(1))  # revealed: Explicit[Literal[1]]
```

### `__init__` only

```py
from ty_extensions._internal import generic_context, into_regular_callable

class C[T]:
    def __init__(self, x: T) -> None: ...

# revealed: ty_extensions._internal.GenericContext[T@C]
reveal_type(generic_context(C))
# revealed: ty_extensions._internal.GenericContext[T@C]
reveal_type(generic_context(into_regular_callable(C)))

reveal_type(C(1))  # revealed: C[Literal[1]]

# error: [invalid-assignment] "Object of type `C[Literal["five"]]` is not assignable to `C[int]`"
wrong_innards: C[int] = C("five")
```

An explicit `self: Self` annotation does not affect the inferred type:

```py
from typing import Self

class Explicit[T]:
    def __init__(self: Self, x: T) -> None: ...

reveal_type(Explicit(1))  # revealed: Explicit[Literal[1]]
```

### Failed constructor inference

A failed constructor call reports an assignability error without exposing an unsolved class type
parameter or producing an additional argument error.

```py
from collections.abc import Callable

class Animal: ...
class Dog(Animal): ...

class Consumer[T]:
    def __init__(self, callback: Callable[[T], None]) -> None:
        self.callback = callback

def accepts_dog(value: Dog) -> None: ...

# error: [invalid-assignment] "Object of type `Consumer[Dog]` is not assignable to `Consumer[Animal]`"
consumer: Consumer[Animal] = Consumer(accepts_dog)
```

### Constrained constructor inference uses argument evidence

Constructor arguments should select the narrowest compatible declared constraint. A string argument
therefore specializes `NameAttribute` to `str`, not the broader `object` constraint.

```py
class NameAttribute[T: (object, str)]:
    def __init__(self, value: T) -> None:
        self._value = value

    @property
    def value(self) -> T:
        return self._value

attribute: NameAttribute[str] = NameAttribute("Alice")
```

### Constructing the class from its own type variable

A constructor call inside a generic class can use a value whose type is one of the class's type
variables. The constructed instance keeps that type variable instead of falling back to `Unknown`,
so an incompatible type context is rejected.

```py
class C[T]:
    def __init__(self, value: T) -> None:
        reveal_type(C(value))  # revealed: C[T@C]

        # error: [invalid-assignment] "Object of type `C[T@C]` is not assignable to `C[int]`"
        invalid: C[int] = C(value)

    def from_union(self, value: T | list[T]) -> None:
        reveal_type(C(value))  # revealed: C[T@C | list[T@C]]

        # error: [invalid-assignment] "Object of type `C[T@C | list[T@C]]` is not assignable to `C[list[T@C]]`"
        invalid_union: C[list[T]] = C(value)
```

A method's own type variable is independent of the class type variable and is preserved in the same
way.

```py
class D[T]:
    def __init__(self, value: T) -> None: ...
    def method[S](self, value: S) -> None:
        reveal_type(D(value))  # revealed: D[S@method]
```

### Constructing with an intersection-bounded type variable

A constructor call preserves an enclosing type variable even when its upper bound is an
intersection, including when passing `self` to a parameter annotated with `Self`. Constructor
arguments must still satisfy their bounds.

```py
from typing import Self
from ty_extensions import Intersection

class A: ...
class B: ...

class Box[T: Intersection[A, B]]:
    def __init__(self, value: T, other: Self | None = None) -> None:
        reveal_type(Box(value))  # revealed: Box[T@Box]
        reveal_type(Box(value, self))  # revealed: Box[T@Box]
        Box(A())  # error: [invalid-argument-type]
        Box(value, A())  # error: [invalid-argument-type]
```

### Constructing from callbacks with a NamedTuple bound

Regression test for [ty#4526](https://github.com/astral-sh/ty/issues/4526): combining callbacks with
a `NamedTuple` bound preserves `Box[T]`.

```py
from collections.abc import Callable
from typing import NamedTuple

class Box[T: NamedTuple]:
    def __init__(self, *callbacks: Callable[[T], int]) -> None:
        self.callbacks = callbacks

    def combine(self, other: "Box[T]") -> "Box[T]":
        result = Box(*self.callbacks, *other.callbacks)
        reveal_type(result)  # revealed: Box[T@Box]
        return result
```

### Passing Self to a NamedTuple-bounded constructor

A `NamedTuple` bound also allows passing `self` to a constructor parameter annotated with `Self`.

```py
from typing import NamedTuple, Self

class Box[T: NamedTuple]:
    def __init__(self, value: T, other: Self | None = None) -> None:
        if other is None:
            reveal_type(Box(value, self))  # revealed: Box[T@Box]
```

### Inferring through a `Self`-annotated constructor parameter

When ty accepts arguments that require different specializations of an invariant class, it should
infer a specialization covering both. The `Self`-annotated template contributes `int` alongside the
direct argument, whether that argument is gradual or static.

```py
from typing import Any, Self

class Box[T]:
    def __init__(self, value: T, template: Self | None = None) -> None:
        self.value = value

def construct_from_any(value: Any) -> None:
    # revealed: Box[Any | int]
    reveal_type(Box(value, Box(1)))

def construct_from_str(value: str) -> None:
    # revealed: Box[str | int]
    reveal_type(Box(value, Box(1)))
```

### Constructing through `type(self)`

Calling a constructor through `type(self)` preserves the current `Self` specialization. The class's
type variable is fixed by that specialization and cannot be inferred from a different constructor
argument.

```py
from typing import Self

class Box[T]:
    def __init__(self, value: T) -> None:
        self.value = value

    def reset(self) -> Self:
        # error: [invalid-argument-type]
        return type(self)("hello")
```

### Constructing with an enclosing Self type

The recursive call in `__init__` shares a source-level `Self` binding with the constructor it calls,
while `wrap` has a different `Self` binding. In both cases, freshening the constructor's type
variables preserves the caller's `Self` argument. The result cannot be returned as `Box[T, T]`.

```py
from typing import Self

class Box[T, U]:
    def __init__(self, value: T, receiver: U) -> None:
        reveal_type(Box[T, Self](value, self))  # revealed: Box[T@Box, Self@__init__]

    def wrap(self, value: T) -> "Box[T, Self]":
        result = Box[T, Self](value, self)
        reveal_type(result)  # revealed: Box[T@Box, Self@wrap]
        return result

    def wrong_wrap(self, value: T) -> "Box[T, T]":
        return Box[T, Self](value, self)  # error: [invalid-explicit-return]
```

### Identical `__new__` and `__init__` signatures

```py
from ty_extensions._internal import generic_context, into_regular_callable

class C[T]:
    x: T

    def __new__(cls, x: T) -> "C[T]":
        return object.__new__(cls)

    def __init__(self, x: T) -> None: ...

# revealed: ty_extensions._internal.GenericContext[T@C]
reveal_type(generic_context(C))
# revealed: ty_extensions._internal.GenericContext[T@C]
reveal_type(generic_context(into_regular_callable(C)))

reveal_type(C(1))  # revealed: C[int]

# error: [invalid-assignment] "Object of type `C[str]` is not assignable to `C[int]`"
wrong_innards: C[int] = C("five")
```

### Compatible `__new__` and `__init__` signatures

```py
from ty_extensions._internal import generic_context, into_regular_callable

class C[T]:
    x: T

    def __new__(cls, *args, **kwargs) -> "C[T]":
        return object.__new__(cls)

    def __init__(self, x: T) -> None: ...

# revealed: ty_extensions._internal.GenericContext[T@C]
reveal_type(generic_context(C))
# revealed: ty_extensions._internal.GenericContext[T@C]
reveal_type(generic_context(into_regular_callable(C)))

reveal_type(C(1))  # revealed: C[int]

# TODO: The revealed type in the error message should be `C[str]`.
# error: [invalid-assignment] "Object of type `C[int | str]` is not assignable to `C[int]`"
wrong_innards: C[int] = C("five")

class D[T]:
    x: T

    def __new__(cls, x: T) -> "D[T]":
        return object.__new__(cls)

    def __init__(self, *args, **kwargs) -> None: ...

# revealed: ty_extensions._internal.GenericContext[T@D]
reveal_type(generic_context(D))
# revealed: ty_extensions._internal.GenericContext[T@D]
reveal_type(generic_context(into_regular_callable(D)))

reveal_type(D(1))  # revealed: D[int]

# TODO: The revealed type in the error message should be `D[str]`.
# error: [invalid-assignment] "Object of type `D[str | int]` is not assignable to `D[int]`"
wrong_innards: D[int] = D("five")
```

### Reordered type arguments in `__new__`

```py
class Pair[T, U]:
    first: T

    def __new__(cls, x: T, y: U) -> "Pair[U, T]":
        raise NotImplementedError

    def check(self, x: int, y: str) -> int:
        # revealed: Pair[str, int]
        reveal_type(Pair(x, y))
        return Pair(x, y).first  # error: [invalid-explicit-return]

def check(x: int, y: str) -> None:
    # revealed: Pair[str, int]
    reveal_type(Pair(x, y))
```

### Type variable defaults across `__new__` and `__init__`

A type variable left unsolved by `__new__` can still be inferred from `__init__`. Its default
applies only when neither method solves it, including when `__new__` is inherited.

```py
from typing import Any, Self

class Base:
    def __new__(cls, *args: Any, **kwargs: Any) -> Self:
        return super().__new__(cls)

class C[T = str](Base):
    def __init__(self, value: T | None = None) -> None: ...

reveal_type(C(int()))  # revealed: C[int]
reveal_type(C())  # revealed: C[str]
reveal_type(C[float](float()))  # revealed: C[float]
C[str](int())  # error: [invalid-argument-type]
```

Inferring a gradual type from an argument also takes precedence over the default:

```py
from ty_extensions._internal import Unknown

def gradual(unknown: Unknown, dynamic: Any):
    reveal_type(C(unknown))  # revealed: C[Unknown]
    reveal_type(C(dynamic))  # revealed: C[Any]
```

The same applies when `__new__` is defined directly and returns the generic class instead of `Self`:

```py
class Direct[T = str]:
    def __new__(cls, *args: Any, **kwargs: Any) -> "Direct[T]":
        return super().__new__(cls)

    def __init__(self, value: T | None = None) -> None: ...

reveal_type(Direct(int()))  # revealed: Direct[int]
reveal_type(Direct())  # revealed: Direct[str]
```

An explicitly annotated `self` can infer the class's type argument through a method type variable:

```py
class ExplicitSelf[T = str](Base):
    def __init__[V](self: "ExplicitSelf[V]", value: V) -> None: ...

reveal_type(ExplicitSelf(int()))  # revealed: ExplicitSelf[int]
```

Each method can solve different type variables. A default that references another type variable uses
that variable's inferred type:

```py
class Pair[T = str, U = T]:
    def __new__(cls, first: T, second: object = None) -> Self:
        return super().__new__(cls)

    def __init__(self, first: object, second: U | None = None) -> None: ...

reveal_type(Pair(int(), bytes()))  # revealed: Pair[int, bytes]
reveal_type(Pair(int()))  # revealed: Pair[int, int]
```

When both methods infer a type, we combine their results even if one happens to equal the default:

```py
class Both[T = str]:
    def __new__(cls, first: T, second: object) -> Self:
        return super().__new__(cls)

    def __init__(self, first: object, second: T) -> None: ...

reveal_type(Both(str(), int()))  # revealed: Both[str | int]

def inferred_unknown(unknown: Unknown):
    reveal_type(Both(unknown, int()))  # revealed: Both[Unknown | int]
    reveal_type(Both(int(), unknown))  # revealed: Both[int | Unknown]
```

### Both present, `__new__` inherited from a generic base class

```py
from ty_extensions._internal import generic_context, into_regular_callable

class C[T, U]:
    def __new__(cls, *args, **kwargs) -> "C[T, U]":
        return object.__new__(cls)

class D[V](C[V, int]):
    def __init__(self, x: V) -> None: ...

# revealed: ty_extensions._internal.GenericContext[V@D]
reveal_type(generic_context(D))
# revealed: ty_extensions._internal.GenericContext[V@D]
reveal_type(generic_context(into_regular_callable(D)))

# Because `C[T, U]` is not an instance of `D`, we never hit `D.__init__` at all.
reveal_type(D(1))  # revealed: C[Unknown, int]
```

Through `super(D, D)`, the inherited `__new__` infers the specialization from its `cls` argument.

```py
reveal_type(super(D, D).__new__(D[str]))  # revealed: C[str, int]
```

### Explicit access to constructors of bare generic classes

Bare `__new__` and `__init__` members retain the class type variables in their generic contexts.
Each call can infer an owner specialization, while an explicit class specialization remains
authoritative.

```py
from typing import Self
from ty_extensions._internal import generic_context

class C[T = int]:
    def __new__(cls, value: T) -> Self:
        return super().__new__(cls)

    def __init__(self, value: T) -> None: ...

# revealed: ty_extensions._internal.GenericContext[Self@__new__, T@C]
reveal_type(generic_context(C.__new__))
# revealed: ty_extensions._internal.GenericContext[Self@__init__, T@C]
reveal_type(generic_context(C.__init__))

reveal_type(C.__new__(C[str], "value"))  # revealed: C[str]

def calls(c_str: C[str], c_int: C[int]) -> None:
    C.__init__(c_str, "value")
    C.__init__(c_int, 1)

    C[int].__init__(c_int, 1)

    # error: [invalid-argument-type]
    C[int].__init__(c_str, 1)
```

### Generic class inherits `__init__` from generic base class

```py
from ty_extensions._internal import generic_context, into_regular_callable

class C[T, U]:
    def __init__(self, t: T, u: U) -> None: ...

class D[T, U](C[T, U]):
    pass

# revealed: ty_extensions._internal.GenericContext[T@D, U@D]
reveal_type(generic_context(D))
# revealed: ty_extensions._internal.GenericContext[T@D, U@D]
reveal_type(generic_context(into_regular_callable(D)))

reveal_type(C(1, "str"))  # revealed: C[Literal[1], Literal["str"]]
reveal_type(D(1, "str"))  # revealed: D[Literal[1], Literal["str"]]
```

Passing the bare class to `super` leaves the initializer unbound, so each call can infer its type
arguments.

```py
def initialize(child: D[int, str]) -> None:
    super(D, D).__init__(child, 1, "value")  # ok
```

Inside a class method, `super()` uses the specialization of `cls`. The initializer's `t` parameter
expects `T`, which could be a type other than `int`.

```py
class Child[T](D[T, str]):
    @classmethod
    def initialize(cls, child: "Child[T]") -> None:
        super().__init__(child, 1, "value")  # error: [invalid-argument-type] "Expected `T@Child`"
```

### Generic class inherits `__init__` from `dict`

This is a specific example of the above, since it was reported specifically by a user.

```py
from ty_extensions._internal import generic_context, into_regular_callable

class D[T, U](dict[T, U]):
    pass

# revealed: ty_extensions._internal.GenericContext[T@D, U@D]
reveal_type(generic_context(D))
# revealed: ty_extensions._internal.GenericContext[T@D, U@D]
reveal_type(generic_context(into_regular_callable(D)))

reveal_type(D(key=1))  # revealed: D[str, int]
```

### Generic class inherits `__new__` from `tuple`

(Technically, we synthesize a `__new__` method that is more precise than the one defined in typeshed
for `tuple`, so we use a different mechanism to make sure it has the right inherited generic
context. But from the user's point of view, this is another example of the above.)

```py
from ty_extensions._internal import generic_context, into_regular_callable

class C[T, U](tuple[T, U]): ...

# revealed: ty_extensions._internal.GenericContext[T@C, U@C]
reveal_type(generic_context(C))
# revealed: ty_extensions._internal.GenericContext[T@C, U@C]
reveal_type(generic_context(into_regular_callable(C)))

reveal_type(C((1, 2)))  # revealed: C[Literal[1], Literal[2]]
```

### Upcasting a `tuple` to its `Sequence` supertype

This test is taken from the
[typing spec conformance suite](https://github.com/python/typing/blob/c141cdfb9d7085c1aafa76726c8ce08362837e8b/conformance/tests/tuples_type_compat.py#L133-L153)

```py
from typing import Sequence, Never

def test_seq[T](x: Sequence[T]) -> Sequence[T]:
    return x

def func8(t1: tuple[complex, list[int]], t2: tuple[int, *tuple[str, ...]], t3: tuple[()]):
    reveal_type(test_seq(t1))  # revealed: Sequence[complex | list[int]]
    reveal_type(test_seq(t2))  # revealed: Sequence[int | str]
    reveal_type(test_seq(t3))  # revealed: Sequence[Never]
```

### `__init__` is itself generic

```py
from ty_extensions._internal import generic_context, into_regular_callable

class C[T]:
    x: T

    def __init__[S](self, x: T, y: S) -> None: ...

# revealed: ty_extensions._internal.GenericContext[T@C]
reveal_type(generic_context(C))
# revealed: ty_extensions._internal.GenericContext[T@C, S@__init__]
reveal_type(generic_context(into_regular_callable(C)))

reveal_type(C(1, 1))  # revealed: C[int]
reveal_type(C(1, "string"))  # revealed: C[int]
reveal_type(C(1, True))  # revealed: C[int]

# error: [invalid-assignment] "Object of type `C[str]` is not assignable to `C[int]`"
wrong_innards: C[int] = C("five", 1)
```

### Inferring a union from the initializer's receiver

The arguments fix `A` to `bool` and `B` to `int`. The initializer's `self` annotation then gives the
new box the element type `int`, since `bool` is a subtype of `int`.

```py
class Box[T]:
    value: T

    def __init__[A, B](self: "Box[A | B]", left: "Box[A]", right: "Box[B]") -> None: ...

def combine(left: Box[bool], right: Box[int]):
    reveal_type(Box(left, right))  # revealed: Box[int]
```

The right box can contribute both `str` and `None` to the result without widening the left
parameter.

```py
def combine_union(left: Box[int], right: Box[str | None]) -> Box[int | str | None]:
    # revealed: Box[None | str | int]
    result = reveal_type(Box(left, right))
    return result
```

If the left box contains a union of string literals, each literal already belongs to `A`. We can
infer `Box[str]` without exploring whether each literal also belongs to `B`.

```py
from typing import Literal

Letters = Literal["a", "b", "c", "d", "e", "f", "g", "h", "i"]

def combine_literals(left: Box[Letters], right: Box[str]):
    # revealed: Box[str]
    reveal_type(Box(left, right))
```

If the left box carries a caller's type variable, the result keeps it in the union.

```py
def forward[U](left: Box[U], right: Box[int]):
    reveal_type(Box(left, right))  # revealed: Box[U@forward | int]
```

### Calling a generic initializer on an existing instance

An inherited initializer can infer its own type parameters from the arguments. Its explicit `self`
annotation must also match the specialization of the receiver.

```py
from collections.abc import Callable

type Factory[T] = Callable[[], T]

class Either[T]:
    value: T

    def __init__[A, B](
        self: "Either[A | B]",
        first: type[A],
        second: type[B],
        default: A | B | Factory[A | B],
    ) -> None: ...

class TextOrNumber[T: str | int](Either[str | int]):
    def initialize(self, default: T | Factory[T]) -> None:
        super().__init__(str, int, default)  # ok
        super().__init__(str, bytes, default)  # error: [invalid-argument-type] "found `Self@initialize`"
```

An instance of `Either[T]` can accept values of type `T`. Even with the upper bound `str | int`, `T`
could be `str` alone, so the initializer cannot assume it accepts both types.

```py
class Child[T: str | int](Either[T]):
    def initialize(self, cls: type[T], default: T | Factory[T]) -> None:
        super().__init__(cls, cls, default)  # ok
        super().__init__(str, int, default)  # error: [invalid-argument-type] "found `Self@initialize`"
```

For `Either[bytes]`, the receiver is incompatible whether it is bound implicitly or passed
explicitly to the inherited method.

```py
class Bytes[T: str | int](Either[bytes]):
    def initialize(self, default: T | Factory[T]) -> None:
        super().__init__(str, int, default)  # error: [invalid-argument-type] "found `Self@initialize`"
        self.__init__(str, int, default)  # error: [invalid-argument-type] "found `Self@initialize`"
        Bytes.__init__(self, str, int, default)  # error: [invalid-argument-type] "found `Self@initialize`"
```

### Class-scoped type variables in `__init__` receiver annotations

The `invalid-init-type-variable` rule rejects class-scoped type variables in explicit `__init__`
receiver annotations, including when the variables occur inside another type. Ordinary methods can
use those variables in their receiver annotations.

```toml
[environment]
python-version = "3.13"
```

```py
from __future__ import annotations

class Swapped[T, U]:
    # error: [invalid-init-type-variable] "First parameter of `__init__` cannot use type variable `U` from an outer scope"
    # error: [invalid-init-type-variable] "First parameter of `__init__` cannot use type variable `T` from an outer scope"
    def __init__(self: Swapped[U, T]) -> None: ...

class Identity[T]:
    def __init__(self: Identity[T], value: T) -> None: ...  # error: [invalid-init-type-variable]
    def method(self: Identity[T]) -> None: ...

class Nested[T]:
    # snapshot: invalid-init-type-variable
    def __init__(self: Nested[list[T]]) -> None: ...
```

```snapshot
error[invalid-init-type-variable]: First parameter of `__init__` cannot use type variable `T` from an outer scope
  --> src/mdtest_snippet.py:14:36
   |
12 | class Nested[T]:
   |       ------ `T` is bound to this enclosing scope
13 |     # snapshot: invalid-init-type-variable
14 |     def __init__(self: Nested[list[T]]) -> None: ...
   |                                    ^ `T` used in the first parameter's annotation here
info: Using type variables from an outer scope can make the constructed type ambiguous
help: Use a type variable scoped to `__init__`, or omit the first parameter's annotation
info: See https://typing.python.org/en/latest/spec/constructors.html#init-method
```

The same restriction applies through a type alias.

```py
type Alias[T] = T

class Aliased[T]:
    def __init__(self: Alias[Aliased[T]]) -> None: ...  # error: [invalid-init-type-variable]
```

Reporting the diagnostic does not change the inferred type.

```py
reveal_type(Identity(1))  # revealed: Identity[Literal[1]]
```

The restriction also applies to `ParamSpec` and `TypeVarTuple` parameters.

```py
class WithParamSpec[**P]:
    def __init__(self: WithParamSpec[P]) -> None: ...  # error: [invalid-init-type-variable]

class WithTuple[*Ts]:
    def __init__(self: WithTuple[*Ts]) -> None: ...  # error: [invalid-init-type-variable]
```

Type variables scoped to `__init__` can determine the constructed type without referencing the
class's own type variables.

```py
class Remapped[T]:
    def __init__[V](self: "Remapped[list[V]]", value: V) -> None: ...

reveal_type(Remapped(1))  # revealed: Remapped[list[Literal[1]]]
```

### Type variables from enclosing scopes in `__init__` receiver annotations

A nested class can reference an enclosing class's type parameters, but cannot use them in an
explicit `__init__` receiver annotation. Type variables in that annotation must be scoped to
`__init__`.

```py
class Outer[T]:
    class Inner[S]:
        # snapshot: invalid-init-type-variable
        def __init__(self: "Outer.Inner[T]") -> None: ...
```

```snapshot
error[invalid-init-type-variable]: First parameter of `__init__` cannot use type variable `T` from an outer scope
 --> src/mdtest_snippet.py:4:41
  |
1 | class Outer[T]:
  |       ----- `T` is bound to this enclosing scope
2 |     class Inner[S]:
3 |         # snapshot: invalid-init-type-variable
4 |         def __init__(self: "Outer.Inner[T]") -> None: ...
  |                                         ^ `T` used in the first parameter's annotation here
info: Using type variables from an outer scope can make the constructed type ambiguous
help: Use a type variable scoped to `__init__`, or omit the first parameter's annotation
info: See https://typing.python.org/en/latest/spec/constructors.html#init-method
```

The same restriction applies to type variables bound to an enclosing function.

```py
def outer[T](value: T) -> T:
    class Inner[S]:
        # snapshot: invalid-init-type-variable
        def __init__(self: "Inner[T]") -> None: ...

    return value
```

```snapshot
error[invalid-init-type-variable]: First parameter of `__init__` cannot use type variable `T` from an outer scope
 --> src/mdtest_snippet.py:8:35
  |
5 | def outer[T](value: T) -> T:
  |     ----------------------- `T` is bound to this enclosing scope
6 |     class Inner[S]:
7 |         # snapshot: invalid-init-type-variable
8 |         def __init__(self: "Inner[T]") -> None: ...
  |                                   ^ `T` used in the first parameter's annotation here
info: Using type variables from an outer scope can make the constructed type ambiguous
help: Use a type variable scoped to `__init__`, or omit the first parameter's annotation
info: See https://typing.python.org/en/latest/spec/constructors.html#init-method
```

This includes `ParamSpec` and `TypeVarTuple` parameters from enclosing scopes.

```py
def with_paramspec[**P]():
    class Inner[**Q]:
        def __init__(self: "Inner[P]") -> None: ...  # error: [invalid-init-type-variable]

def with_tuple[*Ts]():
    class Inner[*Us]:
        def __init__(self: "Inner[*Ts]") -> None: ...  # error: [invalid-init-type-variable]
```

### Some `__init__` overloads only apply to certain specializations

An overload can specialize the receiver. Retaining other class-scoped type variables is rejected,
but the receiver annotation still participates in overload resolution.

```toml
[environment]
python-version = "3.13"
```

```py
from __future__ import annotations
from typing import overload
from ty_extensions._internal import generic_context, into_regular_callable

class C[T]:
    @overload
    def __init__(self: C[str], x: str) -> None: ...
    @overload
    def __init__(self: C[bytes], x: bytes) -> None: ...
    @overload
    def __init__(self: C[int], x: bytes) -> None: ...
    @overload
    def __init__(self, x: int) -> None: ...
    def __init__(self, x: str | bytes | int) -> None: ...

# revealed: ty_extensions._internal.GenericContext[T@C]
reveal_type(generic_context(C))
# revealed: ty_extensions._internal.GenericContext[T@C]
reveal_type(generic_context(into_regular_callable(C)))

reveal_type(C("string"))  # revealed: C[str]
reveal_type(C(b"bytes"))  # revealed: C[bytes]
reveal_type(C(12))  # revealed: C[Unknown]

C[str]("string")
C[str](b"bytes")  # error: [no-matching-overload]
C[str](12)

C[bytes]("string")  # error: [no-matching-overload]
C[bytes](b"bytes")
C[bytes](12)

C[int]("string")  # error: [no-matching-overload]
C[int](b"bytes")
C[int](12)

C[None]("string")  # error: [no-matching-overload]
C[None](b"bytes")  # error: [no-matching-overload]
C[None](12)

class D[T, U]:
    @overload
    # error: [invalid-init-type-variable]
    def __init__(self: "D[str, U]", u: U) -> None: ...
    @overload
    def __init__(self, t: T, u: U) -> None: ...
    def __init__(self, *args) -> None: ...

# revealed: ty_extensions._internal.GenericContext[T@D, U@D]
reveal_type(generic_context(D))
# revealed: ty_extensions._internal.GenericContext[T@D, U@D]
reveal_type(generic_context(into_regular_callable(D)))

reveal_type(D("string"))  # revealed: D[str, Literal["string"]]
reveal_type(D(1))  # revealed: D[str, Literal[1]]
reveal_type(D(1, "string"))  # revealed: D[Literal[1], Literal["string"]]
```

### Synthesized methods with dataclasses

```py
from dataclasses import dataclass
from typing import Never
from ty_extensions._internal import generic_context, into_regular_callable

@dataclass
class A[T]:
    x: T

    def reset(self, x: T) -> None:
        self.__init__(x)  # ok
        self.__init__(42)  # error: [invalid-argument-type]

# revealed: ty_extensions._internal.GenericContext[T@A]
reveal_type(generic_context(A))
# revealed: ty_extensions._internal.GenericContext[T@A]
reveal_type(generic_context(into_regular_callable(A)))

reveal_type(A(x=1))  # revealed: A[int]
A[Never](x=1)  # error: [invalid-argument-type]
```

### Self fields in generic dataclasses

A dataclass constructor infers the class type parameter alongside the `Self` used in its fields.

```py
from dataclasses import dataclass
from typing import Self

@dataclass
class Node[T]:
    value: T
    parent: Self | None = None

class IntNode(Node[int]): ...

reveal_type(Node(1, Node(2)))  # revealed: Node[int]
reveal_type(IntNode(1, IntNode(2)))  # revealed: IntNode
IntNode("wrong")  # error: [invalid-argument-type]
reveal_type(IntNode(1, Node(2)))  # revealed: IntNode
```

### Inherited dataclass converters

A subclass specializes an inherited converter's input type for its synthesized methods and attribute
assignments.

```py
from typing import Any, Callable, dataclass_transform

def field(*, converter: Callable[..., Any]) -> Any: ...
@dataclass_transform(field_specifiers=(field,))
def model[T](cls: type[T]) -> type[T]:
    return cls

@model
class Base[T]:
    @staticmethod
    def convert(value: T) -> T:
        return value

    value: T = field(converter=convert)

@model
class Child(Base[str]): ...

reveal_type(Child.__init__)  # revealed: (self: Child, /, value: str) -> None
child = Child("a")
reveal_type(child.value)  # revealed: str
Child(1)  # error: [invalid-argument-type]

child.value = "b"  # ok
child.value = 1  # error: [invalid-assignment]

reveal_type(Child.__replace__)  # revealed: (self: Child, /, *, value: str = ...) -> Child
child.__replace__(value="b")  # ok
child.__replace__(value=1)  # error: [invalid-argument-type]
```

Specialization also propagates through an intermediate generic subclass with a nested field type.

```py
@model
class Nested[U](Base[list[U]]): ...

@model
class Indirect(Nested[str]): ...

reveal_type(Indirect.__init__)  # revealed: (self: Indirect, /, value: list[str]) -> None
indirect = Indirect(["a"])
Indirect([1])  # error: [invalid-argument-type]
indirect.value = ["b"]  # ok
indirect.value = [1]  # error: [invalid-assignment]
```

### Class typevar has another typevar as a default

```py
from ty_extensions._internal import generic_context, into_regular_callable

class C[T, U = T]: ...

# revealed: ty_extensions._internal.GenericContext[T@C, U@C]
reveal_type(generic_context(C))
# revealed: ty_extensions._internal.GenericContext[T@C, U@C]
reveal_type(generic_context(into_regular_callable(C)))

reveal_type(C())  # revealed: C[Unknown, Unknown]

class D[T, U = T]:
    def __init__(self) -> None: ...

# revealed: ty_extensions._internal.GenericContext[T@D, U@D]
reveal_type(generic_context(D))
# revealed: ty_extensions._internal.GenericContext[T@D, U@D]
reveal_type(generic_context(into_regular_callable(D)))

reveal_type(D())  # revealed: D[Unknown, Unknown]
```

## Generic subclass

When a generic subclass fills its superclass's type parameter with one of its own, the actual types
propagate through:

```py
class Parent[T]:
    x: T

    @staticmethod
    def static(value: T) -> T:
        return value

class Child[U](Parent[U]): ...
class Grandchild[V](Child[V]): ...
class Greatgrandchild[W](Child[W]): ...

reveal_type(Parent[int]().x)  # revealed: int
reveal_type(Child[int]().x)  # revealed: int
reveal_type(Grandchild[int]().x)  # revealed: int
reveal_type(Greatgrandchild[int]().x)  # revealed: int
```

Attributes and static methods inherited by an unspecialized generic subclass use its default type
arguments instead of exposing its class-scoped type variables. Class access to generic instance
attributes is invalid, but the recovery types still use those defaults.

```py
# error: [invalid-attribute-access]
reveal_type(Parent.x)  # revealed: Unknown
# error: [invalid-attribute-access]
reveal_type(Child.x)  # revealed: Unknown
# error: [invalid-attribute-access]
reveal_type(Grandchild.x)  # revealed: Unknown

# revealed: def static(value: Unknown) -> Unknown
reveal_type(Child.static)
Child.static(1)
reveal_type(Child[int].static(1))  # revealed: int
```

Declared defaults must be preserved, and concrete arguments in partially specialized bases must not
be replaced with `Unknown`.

```py
class DefaultChild[T = int](Parent[T]): ...

class PairParent[T, U]:
    fixed: T
    unresolved: U

class PartiallyFixed[T](PairParent[int, T]): ...

# error: [invalid-attribute-access]
reveal_type(DefaultChild.x)  # revealed: int
# error: [invalid-attribute-access]
reveal_type(DefaultChild[str].x)  # revealed: str
reveal_type(PartiallyFixed.fixed)  # revealed: int
# error: [invalid-attribute-access]
reveal_type(PartiallyFixed.unresolved)  # revealed: Unknown
```

## Unions of generic intersections

Sharing one class constraint does not make two intersections interchangeable. Neither of these
alternatives covers the other:

```py
from ty_extensions import Intersection

class Cell[T]:
    value: T

class Other[T]: ...
class Marker: ...

def different_classes(value: Intersection[Cell[int], Marker] | Intersection[Marker, Other[int]]):
    reveal_type(value)  # revealed: (Cell[int] & Marker) | (Marker & Other[int])
```

An alternative with an additional constraint is redundant when the other constraints match. However,
the writable `Cell.value` makes `Cell` invariant, so `Cell[bool]` is not a subtype of `Cell[int]`:

```py
def specializations(
    narrower: Intersection[Other[int], Marker, Cell[int]] | Intersection[Cell[int], Marker],
    incompatible: Intersection[Cell[bool], Marker] | Intersection[Cell[int], Marker],
):
    reveal_type(narrower)  # revealed: Cell[int] & Marker
    reveal_type(incompatible)  # revealed: (Cell[bool] & Marker) | (Cell[int] & Marker)
```

An inherited specialization can also make an intersection redundant:

```py
class Child(Cell[int]): ...

def inherited(value: Intersection[Child, Marker] | Intersection[Cell[int], Marker]):
    reveal_type(value)  # revealed: Cell[int] & Marker
```

## Fallback MROs preserve generic class identity

Putting `Base` before its subclass makes the MRO inconsistent. During error recovery, the fallback
MRO includes each class once, retaining its first specialization and placing `object` last.

```py
from ty_extensions._internal import reveal_mro

class Base[T]: ...
class IntBase(Base[int]): ...

# error: [inconsistent-mro]
Broken = type("Broken", (Base, IntBase), {})

# revealed: (<class 'Broken'>, <class 'Base[Unknown]'>, typing.Generic, <class 'IntBase'>, <class 'object'>)
reveal_mro(Broken)
```

## Assignability through gradual and concrete inheritance paths

A concrete inheritance path makes `Child` a subtype of `Base[int]` even when an earlier path
inherits `Base[Any]`. Assigning it to `Base[int]` is sound; assigning it to the invariant
`Base[str]` is not.

```toml
[environment]
python-version = "3.13"

[rules]
unsound-assignment = "error"
```

```py
from typing import Any

class Base[T]:
    value: T

class Gradual(Base[Any]): ...
class Concrete(Base[int]): ...
class Child(Gradual, Concrete): ...

as_concrete: Concrete = Child()
as_base: Base[int] = Child()
incompatible: Base[str] = Child()  # error: [unsound-assignment]
```

The relationship is preserved when the bases are reversed, through another subclass, and for classes
constructed with `type()`.

```py
class Reversed(Concrete, Gradual): ...
class Grandchild(Child): ...

as_reversed: Base[int] = Reversed()
as_grandchild: Base[int] = Grandchild()

Dynamic = type("Dynamic", (Gradual, Concrete), {})
as_dynamic: Base[int] = Dynamic()
```

Specializing a generic subclass also specializes the concrete inheritance path.

```py
class GenericChild[T](Gradual, Base[list[T]]): ...

as_specialized: Base[list[int]] = GenericChild[int]()
incompatible_specialization: Base[list[str]] = GenericChild[int]()  # error: [unsound-assignment]
```

Both `Child` and `Reversed` inherit `Base[int]`, so a value stored in either must be assignable to
`int`.

```py
def store[T](value: T, box: Base[T]) -> None:
    box.value = value

def check[U](value: U, child: Child, reversed_child: Reversed, concrete: Concrete):
    # TODO: error: [invalid-argument-type]
    store("wrong", child)
    # TODO: error: [invalid-argument-type]
    store(value, child)

    # TODO: error: [invalid-argument-type]
    store("wrong", reversed_child)
    # TODO: error: [invalid-argument-type]
    store(value, reversed_child)

    store("wrong", concrete)  # error: [invalid-argument-type]
    store(value, concrete)  # error: [invalid-argument-type]
```

## Overriding a method that returns its receiver type

The base method promises a `Base` at minimum. An override that can return `None` violates that
promise even when the receiver satisfies the bound on `T`.

```pyi
class Base:
    def clone[T: Base](self: T) -> T: ...

class Child(Base):
    def clone(self) -> Child: ...

class OptionalChild(Base):
    def clone(self) -> OptionalChild | None: ...  # error: [incompatible-method-override]

class Sibling(Base):
    # TODO: Reject this override. The bound permits a Child, but the receiver is a Sibling.
    def clone(self) -> Child: ...
```

## Invariant parameter and return types with a bounded receiver type variable

The override of `get` returns `list[int]` where the base method promises `list[T]`. The override of
`put` accepts `list[T]` where the base method accepts `list[int]`. Since `list` is invariant, both
overrides would require `T` to be `int`, which exceeds its bound of `bool`.

```pyi
class Buffer[K: bool]:
    def get[T: bool](self: Buffer[T]) -> list[T]: ...
    def put(self, values: list[int]) -> None: ...

class Child[K: bool](Buffer[K]):
    def get(self) -> list[int]: ...  # error: [incompatible-method-override]
    # error: [incompatible-method-override]
    def put[T: bool](self: Child[T], values: list[T]) -> None: ...
```

## Parameter and return types with a constrained receiver type variable

The base methods restrict the receiver's key type to `bool` or `str`. Neither choice allows
`first_key` to return an arbitrary `int` or `remove` to narrow its parameter from `int` to `T`.
Returning `K` is valid for every receiver the base method accepts, even though `K` is unbounded.

```pyi
from typing import Any

class Map[K, V]:
    def first_key[T: (bool, str)](self: Map[T, Any]) -> T: ...
    def remove[T: (bool, str)](self: Map[T, Any], key: int) -> None: ...

class ChildMap[K, V](Map[K, V]):
    def first_key(self) -> int: ...  # error: [incompatible-method-override]
    # error: [incompatible-method-override]
    def remove[T: (bool, str)](self: ChildMap[T, Any], key: T) -> None: ...

class KeyMap[K, V](Map[K, V]):
    def first_key(self) -> K: ...  # ok
```

## An override with the same receiver restriction as the base method

Although `K` is unbounded, `Box.read` only accepts receivers whose element type satisfies the bound
on `T`. The override accepts every `Child` for which the base method is defined.

```pyi
class Box[K]:
    value: K

    def read[T: int](self: Box[T]) -> T: ...

class Child[K](Box[K]):
    def read[T: int](self: Child[T]) -> T: ...  # ok
```

## Method overrides through gradual and concrete inheritance paths

An override must satisfy the concrete return type inherited through `Concrete`, even when the MRO
retains `Base[Any]` from `Gradual`.

```py
from typing import Any

class Base[T]:
    def method(self) -> T:
        raise NotImplementedError

class Gradual(Base[Any]): ...
class Concrete(Base[int]): ...

class Invalid(Gradual, Concrete):
    # snapshot: incompatible-method-override
    def method(self) -> str:
        return ""

class Valid(Gradual, Concrete):
    def method(self) -> int:
        return 0
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
  --> src/mdtest_snippet.py:12:9
   |
12 |     def method(self) -> str:
   |         ^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Base.method`
   |
  ::: src/mdtest_snippet.py:4:9
   |
 4 |     def method(self) -> T:
   |         ----------------- `Base.method` defined here
info: incompatible return types: `str` is not assignable to `int`
info: This violates the Liskov Substitution Principle
```

The same contract applies when the bases are reversed or another subclass inherits the diamond. Each
invalid override produces one diagnostic.

```py
class Reversed(Concrete, Gradual):
    # error: [incompatible-method-override]
    def method(self) -> str:
        return ""

class Combined(Gradual, Concrete): ...

reveal_type(Combined().method())  # revealed: Any

class Indirect(Combined):
    # error: [incompatible-method-override]
    def method(self) -> str:
        return ""
```

An override that preserves its parent's signature does not repeat an existing violation in the
parent's inheritance hierarchy.

```py
class PreservesInvalid(Invalid):
    def method(self) -> str:
        return ""
```

A parent that inherits only `Base[Any]` can validly return `str`. Adding `Concrete` introduces a new
`int` return contract, so preserving that parent's signature is an invalid override. Further
descendants do not repeat the violation.

```py
class Strings(Gradual):
    def method(self) -> str:
        return ""

class Child(Strings, Concrete):
    # error: [incompatible-method-override]
    def method(self) -> str:
        return ""

class Grandchild(Child):
    def method(self) -> str:
        return ""
```

The same new conflict is reported when the first base inherits the selected method from an
intermediate class.

```py
class Intermediate(Strings): ...

class IndirectChild(Intermediate, Concrete):
    # error: [incompatible-method-override]
    def method(self) -> str:
        return ""
```

Specializing a generic intermediate class also specializes the inherited method's return type.

```py
class GenericDiamond[T](Gradual, Base[T]): ...

class Specialized(GenericDiamond[int]):
    # error: [incompatible-method-override]
    def method(self) -> str:
        return ""
```

## Existing method violations through gradual generic bases

A parent can already have an invalid override of `Base[Any]` because its parameter is too narrow.
Adding a `Base[int]` inheritance path does not repeat that violation on an override with the same
signature. The parent's original `Base[Any]` specialization determines whether the violation already
exists.

```py
from typing import Any

class Base[T]:
    def method(self, value: object) -> T:
        raise NotImplementedError

class Invalid(Base[Any]):
    # error: [incompatible-method-override]
    def method(self, value: str) -> Any:
        return value

class Concrete(Base[int]): ...

class Child(Invalid, Concrete):
    def method(self, value: str) -> Any:
        return value
```

## Unbound inherited methods

An inherited method can be called through the subclass, passing the instance explicitly. Without
type arguments, `Child.get` uses `Unknown` for `U`; it does not infer `U` from the instance.

```py
class Parent[T]:
    def get(self) -> T:
        raise NotImplementedError

class Child[U](Parent[U]): ...

def _(child: Child[int]):
    reveal_type(Child.get(child))  # revealed: Unknown
```

An explicit default also determines which instances the method accepts. `DefaultChild.get` uses
`int` for `U`, so it accepts a `DefaultChild[int]` but rejects a `DefaultChild[str]`.

```py
class DefaultChild[U = int](Parent[U]): ...

def _(int_child: DefaultChild[int], str_child: DefaultChild[str]):
    reveal_type(DefaultChild.get(int_child))  # revealed: int
    DefaultChild.get(str_child)  # error: [invalid-argument-type]
```

Defaults also apply when a type parameter appears inside a base class's type argument. Only `U`
becomes `Unknown` below; the `int` in `tuple[int, U]` is unchanged.

```py
class NestedChild[U](Parent[tuple[int, U]]): ...

def _(child: NestedChild[str]):
    reveal_type(NestedChild.get(child))  # revealed: tuple[int, Unknown]
```

## Generic methods

Generic classes can contain methods that are themselves generic. The generic methods can refer to
the typevars of the enclosing generic class, and introduce new (distinct) typevars that are only in
scope for the method.

```py
from ty_extensions._internal import generic_context

class C[T]:
    def method(self, u: int) -> int:
        return u

    def generic_method[U](self, t: T, u: U) -> U:
        return u
    # error: [unresolved-reference]
    def cannot_use_outside_of_method(self, u: U): ...

    # error: [shadowed-type-variable]
    def cannot_shadow_class_typevar[T](self, t: T): ...

# revealed: ty_extensions._internal.GenericContext[T@C]
reveal_type(generic_context(C))
# revealed: ty_extensions._internal.GenericContext[Self@method]
reveal_type(generic_context(C.method))
# revealed: ty_extensions._internal.GenericContext[Self@generic_method, U@generic_method]
reveal_type(generic_context(C.generic_method))
# revealed: None
reveal_type(generic_context(C[int]))
# revealed: ty_extensions._internal.GenericContext[Self@method]
reveal_type(generic_context(C[int].method))
# revealed: ty_extensions._internal.GenericContext[Self@generic_method, U@generic_method]
reveal_type(generic_context(C[int].generic_method))

c: C[int] = C[int]()
reveal_type(c.generic_method(1, "string"))  # revealed: Literal["string"]
# revealed: None
reveal_type(generic_context(c))
# revealed: ty_extensions._internal.GenericContext[Self@method]
reveal_type(generic_context(c.method))
# revealed: ty_extensions._internal.GenericContext[Self@generic_method, U@generic_method]
reveal_type(generic_context(c.generic_method))
```

A class TypeVar remains fixed when a method is called from an enclosing generic function. The call
cannot specialize that enclosing occurrence merely because it also appears in synthetic `Self`'s
upper bound.

```py
class Container[T]:
    def replace(self, value: T) -> T:
        return value

def preserve[T](container: Container[T], value: T) -> T:
    return container.replace(value)

def cannot_choose_outer[T](container: Container[T]) -> T:
    # error: [invalid-argument-type]
    return container.replace(1)
```

## Generic instance attributes accessed through classes

Class access cannot select a specialization of an instance attribute. This restriction applies to
native type parameters just as it does to legacy `TypeVar` declarations.

```py
class Box[T]:
    value: T

# error: [invalid-attribute-access]
Box[int].value = 1
# error: [invalid-attribute-access]
Box[int].value
# error: [invalid-attribute-access]
Box.value = 1
# error: [invalid-attribute-access]
Box.value

box = Box[int]()
box.value = 1
reveal_type(box.value)  # revealed: Literal[1]
```

## Inferred `ClassVar` types in generic classes

`Cache[int]` and `Cache[str]` share the same list, so its element type cannot depend on the `T`
bound by `Cache`. For a stored function, the same check allows a type parameter bound by the
function and rejects a signature that depends on `Cache`'s parameter.

```py
from typing import ClassVar, Self

def identity[T](value: T) -> T:
    return value

class Cache[T]:
    values: ClassVar = list[T]()  # error: [invalid-type-form]
    pending: ClassVar
    pending = list[T]()  # error: [invalid-type-form]
    transform: ClassVar = identity  # ok
    peers: ClassVar = list[Self]()  # ok

    def echo(self, value: T) -> T:
        return value

    echo_again: ClassVar = echo  # error: [invalid-type-form]
```

The same restriction applies when the `ClassVar` declaration follows the assignment or comes from a
base class.

```py
class Base:
    inherited: ClassVar

class OtherCache[T](Base):
    values = list[T]()  # error: [invalid-type-form]
    values: ClassVar
    inherited = list[T]()  # error: [invalid-type-form]
```

## Generic attributes accessed through subclass methods

The `cls` receiver in a classmethod, `__new__`, or `__init_subclass__` can refer to a concrete
subclass. We allow these methods to access generic attributes through their receiver.

```py
from typing import Self

class Box[T]:
    value: T

    @classmethod
    def get(cls) -> T:
        return cls.value

    def __new__(cls) -> Self:
        cls.value
        return super().__new__(cls)

    def __init_subclass__(cls, *, value: T) -> None:
        cls.value = value
        reveal_type(cls.value)  # revealed: T@Box

class Concrete(Box[int], value=1): ...

reveal_type(Concrete.get())  # revealed: int
```

## Generic attributes using type aliases

An alias can hide a dependency on a class type parameter, including inside a recursive alias. An
unused alias argument does not make the attribute depend on that type parameter.

```py
type Identity[T] = T
type Discard[T] = int
type Recursive[T] = T | list[Recursive[list[T]]]
type FixedRecursive = int | list[FixedRecursive]

class Box[T]:
    value: Identity[T]
    recursive: Recursive[T]
    constant: Discard[T]
    fixed_recursive: FixedRecursive

# error: [invalid-attribute-access]
Box[int].value
# error: [invalid-attribute-access]
Box[int].recursive
reveal_type(Box.constant)  # revealed: int
Box.fixed_recursive
```

Aliases can also contain a union of descriptor and non-descriptor types. Only the non-descriptor
alternatives are subject to the restriction on generic instance attributes.

```py
class Descriptor[T]:
    def __get__(self, instance: object, owner: type) -> int:
        return 0

type DescriptorOrList[T] = Descriptor[T] | list[T]
type Nested[T] = DescriptorOrList[T] | str
type DescriptorOrInt[T] = Descriptor[T] | int

class Aliased[T]:
    value: DescriptorOrList[T]
    nested: Nested[T]
    constant: DescriptorOrInt[T]

# error: [invalid-attribute-access]
Aliased[int].value = [1]
# error: [invalid-attribute-access]
reveal_type(Aliased[str].value)  # revealed: int | list[str]
# error: [invalid-attribute-access]
Aliased[int].nested
reveal_type(Aliased[str].constant)  # revealed: int
Aliased[int].constant = 1
```

## Members of type variables with union upper bounds

Unlike constraints, a union upper bound does not enumerate the possible assignments of a type
variable. Member lookup can still use the upper bound to prove that a common member is available.

```py
class Base[T]:
    @property
    def value(self) -> T:
        raise NotImplementedError

class A(Base[int]): ...
class B(Base[str]): ...

def use_union(value: A | B):
    # revealed: int | str
    reveal_type(value.value)

def use_typevar[U: A | B](value: U):
    # revealed: int | str
    reveal_type(value.value)
```

## Self methods on narrowed union-bounded type variables

Narrowing a union-bounded type variable preserves both the type variable and the narrowing when
binding `Self` to each member of the upper bound.

```py
from typing_extensions import Self

class A:
    def f(self) -> list[Self]:
        return [self]

class B:
    def f(self) -> set[Self]:
        return {self}

class Marker: ...

def f[T: A | B](obj: T):
    if isinstance(obj, Marker):
        reveal_type(obj)  # revealed: T@f & Marker
        reveal_type(obj.f())  # revealed: list[T@f & Marker & A] | set[T@f & Marker & B]
```

## Metaclasses of specialized classes

Specializing a class preserves its valid metaclass. Without an explicit metaclass, conflicting
inherited metaclasses leave the metaclass and its attributes unknown after specialization.

```py
class Meta[T](type):
    value: T

class OtherMeta(type): ...
class Base(metaclass=OtherMeta): ...
class MetaBase(metaclass=Meta[str]): ...
class Valid[T](metaclass=Meta[str]): ...
class Invalid[T](Base, MetaBase): ...  # error: [conflicting-metaclass]

reveal_type(Valid[int].__class__)  # revealed: <class 'Meta[str]'>
reveal_type(type(Valid[int]))  # revealed: <class 'Meta[str]'>
reveal_type(Invalid[int].__class__)  # revealed: type[Unknown]
reveal_type(type(Invalid[int]))  # revealed: type[Unknown]
reveal_type(Invalid[int].value)  # revealed: Unknown
```

The specialized class remains a class object, so it cannot be assigned to `None`:

```py
meta: OtherMeta = Invalid[int]
none: None = Invalid[int]  # error: [invalid-assignment]
```

The metaclass also remains unknown when the invalid class is reached through type-variable bounds or
constraints:

```py
def bounded[T: Invalid[int]](cls: type[T]):
    reveal_type(cls.__class__)  # revealed: type[Unknown]
    reveal_type(type(cls))  # revealed: type[Unknown]
    none: None = cls  # error: [invalid-assignment]

def constrained[T: (Invalid[int], Invalid[str])](cls: type[T]):
    reveal_type(cls.__class__)  # revealed: type[Unknown]
    reveal_type(type(cls))  # revealed: type[Unknown]
    none: None = cls  # error: [invalid-assignment]
```

An explicit metaclass is retained after a conflict, including its specialization:

```py
class Explicit[T](Base, metaclass=Meta[str]): ...  # error: [conflicting-metaclass]

reveal_type(Explicit[int].__class__)  # revealed: <class 'Meta[str]'>
reveal_type(type(Explicit[int]))  # revealed: <class 'Meta[str]'>
reveal_type(Explicit[int].value)  # revealed: str
```

## Specializations propagate

In a specialized generic alias, the specialization is applied to the attributes and methods of the
class.

```py
class LinkedList[T]: ...

class C[T, U]:
    x: T
    y: U

    def method1(self) -> T:
        return self.x

    def method2(self) -> U:
        return self.y

    def method3(self) -> LinkedList[T]:
        return LinkedList[T]()

c = C[int, str]()
reveal_type(c.x)  # revealed: int
reveal_type(c.y)  # revealed: str
reveal_type(c.method1())  # revealed: int
reveal_type(c.method2())  # revealed: str
reveal_type(c.method3())  # revealed: LinkedList[int]
```

When a method is overloaded, the specialization is applied to all overloads.

```py
from typing import overload

class WithOverloadedMethod[T]:
    @overload
    def method(self, x: T) -> T: ...
    @overload
    def method[S](self, x: S) -> S | T: ...
    def method[S](self, x: S | T) -> S | T:
        return x

# revealed: Overload[(self, x: int) -> int, [S](self, x: S) -> S | int]
reveal_type(WithOverloadedMethod[int].method)
```

## Ambiguous overloads preserve generic return types

Here, a `Series[Any]` receiver matches both `__add__` overloads, whose return types are
`Series[int]` and `Series[str]`. We preserve the common `Series` class and replace only its
differing type argument with `Unknown`, so the result is `Series[Unknown]` instead of `Unknown`.

Regression test for [#4055](https://github.com/astral-sh/ty/issues/4055).

```py
from __future__ import annotations

from typing import Any, overload
from ty_extensions._internal import Unknown

class Series[T]:
    @overload
    def __add__(self: Series[int], other: int) -> Series[int]: ...
    @overload
    def __add__(self: Series[str], other: int) -> Series[str]: ...
    def __add__(self, other: int): ...
    def count(self) -> int:
        return 0

def gradual(series: Series[Any]):
    reveal_type(series + 1)  # revealed: Series[Unknown]
    reveal_type(series.__add__(1))  # revealed: Series[Unknown]
    reveal_type(Series.__add__(series, 1))  # revealed: Series[Unknown]

def unknown(series: Series[Unknown]):
    reveal_type(series + 1)  # revealed: Series[Unknown]
```

Concrete receivers select the matching overload:

```py
def _(integers: Series[int], strings: Series[str]):
    reveal_type(integers + 1)  # revealed: Series[int]
    reveal_type(strings + 1)  # revealed: Series[str]
```

The returned instance supports known methods, and ty still rejects missing attributes:

```py
def _(series: Series[Any]):
    result = series + 1
    reveal_type(result.count())  # revealed: int
    result.missing()  # error: [missing-attribute]
```

## Ambiguous overloads returning generic protocols

Specializations of a single protocol preserve the protocol while differing type arguments become
unknown.

```py
from typing import Any, Protocol, overload

class P[T](Protocol):
    @property
    def value(self) -> T: ...

@overload
def same_protocol(x: int) -> P[int]: ...
@overload
def same_protocol(x: str) -> P[str]: ...
def same_protocol(x): ...
def _(x: Any):
    reveal_type(same_protocol(x))  # revealed: P[Unknown]
```

The return types `P[int]` and `Q[int]` are equivalent, but neither is equivalent to `P[str]`. The
returns do not all specialize the same protocol, so their ambiguous result is `Unknown` regardless
of declaration order.

```py
class Q[T](Protocol):
    @property
    def value(self) -> T: ...

@overload
def p_first(x: int) -> P[int]: ...
@overload
def p_first(x: str) -> Q[int]: ...
@overload
def p_first(x: bytes) -> P[str]: ...
def p_first(x): ...
@overload
def q_first(x: str) -> Q[int]: ...
@overload
def q_first(x: int) -> P[int]: ...
@overload
def q_first(x: bytes) -> P[str]: ...
def q_first(x): ...
def _(x: Any):
    reveal_type(p_first(x))  # revealed: Unknown
    reveal_type(q_first(x))  # revealed: Unknown
```

## Parameter packs in ambiguous overload returns

Equivalent `ParamSpec` arguments are preserved while other type arguments are merged. Differing
parameter packs currently make the entire ambiguous return type unknown:

```py
from typing import Any, overload

class WithParams[T, **P]: ...

@overload
def same_parameters(x: int) -> WithParams[int, [bytes]]: ...
@overload
def same_parameters(x: str) -> WithParams[str, [bytes]]: ...
def same_parameters(x): ...
@overload
def parameters(x: int) -> WithParams[int, [int]]: ...
@overload
def parameters(x: str) -> WithParams[int, [str]]: ...
def parameters(x): ...
def _(x: Any):
    reveal_type(same_parameters(x))  # revealed: WithParams[Unknown, (bytes, /)]
    reveal_type(parameters(x))  # revealed: Unknown
```

The same applies to `TypeVarTuple` arguments:

```py
class WithItems[T, *Ts]: ...

@overload
def same_items(x: int) -> WithItems[int, bytes, float]: ...
@overload
def same_items(x: str) -> WithItems[str, bytes, float]: ...
def same_items(x): ...
@overload
def items(x: int) -> WithItems[int, bytes]: ...
@overload
def items(x: str) -> WithItems[int, float]: ...
def items(x): ...
def _(x: Any):
    reveal_type(same_items(x))  # revealed: WithItems[Unknown, bytes, float]
    reveal_type(items(x))  # revealed: Unknown
```

## Instance attributes with substituted type variables

Instance attributes are specialized once, even when the type arguments refer to the class's own type
parameters.

```py
class Pair[T, U]:
    def __init__(self, first: T, second: U):
        self.first: T = first
        self.second: U = second
        self.values: list[T] = [first]

    def swapped(self, other: "Pair[U, T]"):
        reveal_type(other.first)  # revealed: U@Pair
        reveal_type(other.second)  # revealed: T@Pair
        # revealed: list[U@Pair]
        reveal_type(other.values)

    def nested(self, other: "Pair[list[T], U]"):
        reveal_type(other.first)  # revealed: list[T@Pair]
        # revealed: list[list[T@Pair]]
        reveal_type(other.values)
```

## Inferred attributes preserve captured type variables

Specializing a local generic class replaces its own type variables in inferred attributes. Type
variables captured from the enclosing function retain that function's binding.

```py
def outer[T](captured: T) -> None:
    class Local[U]:
        def __init__(self, value: U) -> None:
            self.value = (value,)
            self.captured = (captured,)

    local = Local[int](1)
    # revealed: tuple[int]
    reveal_type(local.value)
    unchanged: tuple[T] = local.captured  # ok
```

## Annotated attributes preserve captured type variables

A local class's attribute and method annotations capture the enclosing function's type variables.
The class's own parameters remain available for specialization.

```py
def outer[T](captured: T) -> None:
    class Local[U]:
        value: U
        captured: T

        def __init__(self, value: U, captured: T) -> None:
            self.value = value  # ok
            self.captured = captured  # ok

    local = Local[int](1, captured)
    # revealed: int
    reveal_type(local.value)
    unchanged: T = local.captured  # ok
    Local[int]("wrong", captured)  # error: [invalid-argument-type]
    Local[int](1, "wrong")  # error: [invalid-argument-type]
```

## Materialized `TypeIs` return types

A generic `TypeIs` in the return type of a class method is materialized along with the outer class:

```py
from typing import Any, TypeIs
from ty_extensions import Bottom, Top

class Predicate[T]:
    def matches(self, value: object) -> TypeIs[T]:
        return True

    def unrelated(self, value: object) -> TypeIs[Any]:
        return True

def _(concrete: Predicate[int], gradual: Predicate[Any], value: object) -> None:
    reveal_type(concrete.matches(value))  # revealed: TypeIs[int @ value]
    reveal_type(gradual.matches(value))  # revealed: TypeIs[Any @ value]

def _(top: Top[Predicate[Any]], bottom: Bottom[Predicate[Any]], value: object) -> None:
    reveal_type(top.matches(value))  # revealed: Top[TypeIs[Any @ value]]
    reveal_type(bottom.matches(value))  # revealed: Bottom[TypeIs[Any @ value]]
```

An explicit `TypeIs[Any]` return type remains unmaterialized:

```py
def _(top: Top[Predicate[Any]], bottom: Bottom[Predicate[Any]], value: object) -> None:
    reveal_type(top.unrelated(value))  # revealed: TypeIs[Any @ value]
    reveal_type(bottom.unrelated(value))  # revealed: TypeIs[Any @ value]
```

## Materialized recursive generic protocols

Materialization leaves recursive return types unchanged when a receiver annotation names a fixed
specialization:

```py
from __future__ import annotations

from typing import Protocol
from ty_extensions import Bottom, Top, static_assert
from ty_extensions._internal import is_equivalent_to

class Fixed[T](Protocol):
    def read(self: Fixed[int]) -> Fixed[tuple[T, T]]: ...

static_assert(is_equivalent_to(Fixed[int], Top[Fixed[int]]))
static_assert(is_equivalent_to(Fixed[int], Bottom[Fixed[int]]))
```

The receiver itself can name a growing specialization:

```py
class Growing[T](Protocol):
    def child(self) -> Growing[tuple[T, T]]: ...
    def read(self: Growing[tuple[T, T]]) -> T: ...

static_assert(is_equivalent_to(Growing[int], Top[Growing[int]]))
```

Overloads can require different receiver specializations:

```py
from typing import overload

class Overloaded[T](Protocol):
    def child(self) -> Overloaded[tuple[T, T]]: ...
    @overload
    def read(self: Overloaded[int]) -> int: ...
    @overload
    def read(self: Overloaded[str]) -> str: ...

static_assert(is_equivalent_to(Overloaded[int], Top[Overloaded[int]]))
```

Static bounds and constraints also leave materialization unchanged, including when the receiver's
type argument grows:

```py
class Bounded[T: object](Protocol):
    def read(self: Bounded[tuple[T, T]]) -> int: ...

static_assert(is_equivalent_to(Bounded[int], Top[Bounded[int]]))
static_assert(is_equivalent_to(Bounded[int], Bottom[Bounded[int]]))

class Constrained[T: (int, tuple[object, ...])](Protocol):
    def read(self: Constrained[tuple[T, T]]) -> int: ...

static_assert(is_equivalent_to(Constrained[int], Top[Constrained[int]]))
```

## `Callable` return annotations preserve enclosing generic context

When a method annotation contains a `Callable[P, T]` return type, where `P`/`T` are bound by an
enclosing generic class or protocol, those typevars must remain tied to the enclosing context.

```py
from typing import Callable, Protocol, cast

class GenericClass[**P, T]:
    def hint(self) -> Callable[P, T]:
        raise NotImplementedError

class GenericProtocol[**P, T](Protocol):
    def hint(self) -> Callable[P, T]: ...

def class_case(x: GenericClass[[int], str]) -> None:
    # revealed: bound method GenericClass[(int, /), str].hint() -> ((int, /) -> str)
    reveal_type(x.hint)
    # revealed: (int, /) -> str
    reveal_type(x.hint())

def protocol_case(x: GenericProtocol[[int], str]) -> None:
    # revealed: bound method GenericProtocol[(int, /), str].hint() -> ((int, /) -> str)
    reveal_type(x.hint)
    # revealed: (int, /) -> str
    reveal_type(x.hint())
```

## Scoping of typevars

### No back-references

Typevar bounds/constraints/defaults are lazy, but cannot refer to later typevars. Furthermore,
bounds/constraints cannot refer to other type variables, i.e. they must be non-generic.

```py
# snapshot: invalid-type-variable-bound
class C[S: T, T]:
    pass

# snapshot: invalid-type-variable-bound
class D[S, T: S]:
    pass

# snapshot: invalid-type-variable-constraints
class E[S: (int, T), T]:
    pass

class F[S: X]:
    pass

X = int
```

```snapshot
error[invalid-type-variable-bound]: TypeVar upper bound cannot be generic
 --> src/mdtest_snippet.py:2:12
  |
2 | class C[S: T, T]:
  |            ^

error[invalid-type-variable-bound]: TypeVar upper bound cannot be generic
 --> src/mdtest_snippet.py:6:15
  |
6 | class D[S, T: S]:
  |               ^

error[invalid-type-variable-constraints]: TypeVar constraint cannot be generic
  --> src/mdtest_snippet.py:10:18
   |
10 | class E[S: (int, T), T]:
   |                  ^
```

Type variable defaults can reference earlier type variables, but not later ones:

```py
# This is fine: U's default references T, which comes before U
class Good[T, U = T]: ...

# snapshot: invalid-generic-class
class Bad[S = T, T = int]: ...

# snapshot: invalid-generic-class
class AlsoBad[S = list[T], T = int]: ...
```

```snapshot
error[invalid-generic-class]: Default of `S` cannot reference later type parameter `T`
  --> src/mdtest_snippet.py:21:7
   |
21 | class Bad[S = T, T = int]: ...
   |       ^^^ -----  ------- `T` defined here
   |           |
   |           `S` defined here

error[invalid-generic-class]: Default of `S` cannot reference later type parameter `T`
  --> src/mdtest_snippet.py:24:7
   |
24 | class AlsoBad[S = list[T], T = int]: ...
   |       ^^^^^^^ -----------  ------- `T` defined here
   |               |
   |               `S` defined here
```

## Cyclic class definitions

### F-bounded quantification

A class can use itself as the type parameter of one of its superclasses. (This is also known as the
[curiously recurring template pattern][crtp] or [F-bounded quantification][f-bound].)

#### In a stub file

Here, `Sub` is not a generic class, since it fills its superclass's type parameter (with itself).

```pyi
class Base[T]: ...
class Sub(Base[Sub]): ...

reveal_type(Sub)  # revealed: <class 'Sub'>
```

#### With string forward references

A similar case can work in a non-stub file, if forward references are stringified:

```py
class Base[T]: ...
class Sub(Base["Sub"]): ...

reveal_type(Sub)  # revealed: <class 'Sub'>
```

#### Without string forward references

In a non-stub file, without stringified forward references, this raises a `NameError`:

```py
class Base[T]: ...

# error: [unresolved-reference]
class Sub(Base[Sub]): ...
```

### Cyclic inheritance as a generic parameter

```pyi
class Derived[T](list[Derived[T]]): ...
```

### Related class objects in a recursive list base

`Child[int]` inherits from `Parent[int]`, so the list element type simplifies to `type[Parent[int]]`
even when the type parameter constraints refer to the same union.

```py
type Kind = type[Parent[int]] | type[Child[int]]

class Parent[T: (int, Kind)](list["type[Parent[int]] | type[Child[int]]"]):
    value: T

class Child[T: (int, Kind)](Parent[T]): ...

def check(cls: type[Parent[int]]):
    items = cls([cls])
    reveal_type(items[0])  # revealed: type[Parent[int]]
    items.append(1)  # error: [invalid-argument-type]
```

### Inherited class methods in a recursive list base

`bind` returns the same class method bound to different receivers. Since `B[int]` inherits from
`A[int]`, the method bound to `type[A[int]]` covers both cases, even while resolving the recursive
constraint on `T`.

```py
from __future__ import annotations
from typing import cast
from ty_extensions._internal import TypeOf

class Base:
    @classmethod
    def hook(cls) -> None: ...

def bind[U: Base](cls: type[U]) -> TypeOf[cast(type[U], Base).hook]:
    return cls.hook

class A[T: (int, TypeOf[bind(A[int])] | TypeOf[bind(B[int])])](
    Base,
    list["TypeOf[bind(A[int])] | TypeOf[bind(B[int])]"],
):
    value: T

class B[T: (int, TypeOf[bind(A[int])] | TypeOf[bind(B[int])])](A[T]):
    extra: T

def check(items: A[int]):
    reveal_type(items[0])  # revealed: bound method type[A[int]].hook() -> None
    items.append(0)  # error: [invalid-argument-type]
```

### Direct cyclic inheritance

Inheritance that would result in a cyclic MRO is detected as an error.

```pyi
# error: [cyclic-class-definition]
class C[T](C): ...

# error: [cyclic-class-definition]
class D[T](D[int]): ...
```

### Cyclic inheritance in a stub file combined with constrained type variables

This is a regression test for <https://github.com/astral-sh/ty/issues/1390>; we used to panic on
this:

`stub.pyi`:

```pyi
class A(B): ...
class G: ...
class C[T: (G, A)]: ...
class B(C[A]): ...
class D(C[G]): ...

def func(x: D): ...

func(G())  # error: [invalid-argument-type]
```

### Self-referential protocol with different specialization

This is a minimal reproduction for [ty#1874](https://github.com/astral-sh/ty/issues/1874).

```py
from __future__ import annotations
from typing import Protocol
from ty_extensions._internal import generic_context

class A[S, R](Protocol):
    def get(self, s: S) -> R: ...
    def set(self, s: S, r: R) -> S: ...
    def merge[R2](self, other: A[S, R2]) -> A[S, tuple[R, R2]]: ...

class Impl[S, R](A[S, R]):
    def foo(self, s: S) -> S:
        return self.set(s, self.get(s))

reveal_type(generic_context(A.get))  # revealed: ty_extensions._internal.GenericContext[Self@get]
reveal_type(generic_context(A.merge))  # revealed: ty_extensions._internal.GenericContext[Self@merge, R2@merge]
reveal_type(generic_context(Impl.foo))  # revealed: ty_extensions._internal.GenericContext[Self@foo]
```

## Writable `__class__` protocol specializations

Specializing a writable `__class__` property to `object` still requires the exact class.

```py
from typing import Protocol

class Just[T](Protocol):
    @property
    def __class__(self) -> type[T]: ...
    @__class__.setter
    def __class__(self, value: type[T]) -> None: ...

class Custom: ...

exact: Just[object] = object()  # ok
subclass: Just[object] = Custom()  # error: [invalid-assignment]
exact_class: type[Just[object]] = object  # ok
subclass_class: type[Just[object]] = Custom  # error: [invalid-assignment]
```

## Subscripting non-generic classes

Subscripting a non-generic class in a type expression is an error. The invalid type expression
recovers to `Unknown`.

```py
class NonGeneric: ...

# error: [invalid-type-form] "Non-generic class `NonGeneric` cannot be specialized in a type expression"
def direct(value: NonGeneric[int]) -> None:
    reveal_type(value)  # revealed: Unknown
```

The same diagnostic applies when the specialization is nested inside `type[...]`.

```py
# error: [invalid-type-form] "Non-generic class `NonGeneric` cannot be specialized in a type expression"
def nested(value: type[NonGeneric[int]]) -> None:
    reveal_type(value)  # revealed: Unknown
```

Inheriting from a non-generic class, or from a specialization of a generic class, does not make the
subclass generic.

```py
class Child(NonGeneric): ...
class Generic[T, U = str]: ...
class SpecializedChild(Generic[int]): ...

# error: [invalid-type-form] "Non-generic class `Child` cannot be specialized in a type expression"
def child(value: Child[str]) -> None:
    reveal_type(value)  # revealed: Unknown

# error: [invalid-type-form] "Non-generic class `SpecializedChild` cannot be specialized in a type expression"
def specialized_child(value: SpecializedChild[bytes]) -> None:
    reveal_type(value)  # revealed: Unknown
```

## Custom class subscriptions in type expressions

Defining `__class_getitem__` makes a class subscriptable at runtime, but does not make it generic.
Its return type is used for value expressions, not for interpreting type expressions.

```py
class U:
    def __class_getitem__(cls, value: int) -> "type[U]":
        return U

reveal_type(U[0])  # revealed: type[U]
reveal_type(U.__class_getitem__(0))  # revealed: type[U]

# snapshot: invalid-type-form
def direct(value: U[0]) -> None:
    reveal_type(value)  # revealed: Unknown

# error: [invalid-type-form] "Non-generic class `U` cannot be specialized in a type expression"
def nested(value: type[U[0]]) -> None:
    reveal_type(value)  # revealed: Unknown
```

```snapshot
error[invalid-type-form]: Non-generic class `U` cannot be specialized in a type expression
 --> src/mdtest_snippet.py:9:19
  |
9 | def direct(value: U[0]) -> None:
  |                   ^^^^
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

## Custom class subscriptions with future annotations

Postponing annotation evaluation does not make a non-generic class a valid generic type. The error
concerns the type expression, not runtime subscription.

```py
from __future__ import annotations

class U:
    def __class_getitem__(cls, value: int) -> type[U]:
        return U

# error: [invalid-type-form]
def direct(value: U[0]) -> None:
    reveal_type(value)  # revealed: Unknown

# error: [invalid-type-form]
def nested(value: type[U[0]]) -> None:
    reveal_type(value)  # revealed: Unknown
```

## Custom class subscriptions with Python 3.14 annotations

The same type-expression error applies when Python defers annotation evaluation by default.

```toml
[environment]
python-version = "3.14"
```

```py
class U:
    def __class_getitem__(cls, value: int) -> type[U]:
        return U

# error: [invalid-type-form]
def direct(value: U[0]) -> None:
    reveal_type(value)  # revealed: Unknown

# error: [invalid-type-form]
def nested(value: type[U[0]]) -> None:
    reveal_type(value)  # revealed: Unknown
```

## Tuple as a PEP-695 generic class

Our special handling for `tuple` does not break if `tuple` is defined as a PEP-695 generic class in
typeshed:

```toml
[environment]
python-version = "3.12"
typeshed = "/typeshed"
```

`/typeshed/stdlib/builtins.pyi`:

```pyi
class tuple[T]: ...
```

`/typeshed/stdlib/typing_extensions.pyi`:

```pyi
def reveal_type(obj, /): ...
```

`main.py`:

```py
reveal_type((1, 2, 3))  # revealed: tuple[Literal[1], Literal[2], Literal[3]]
```

## Default type parameter after `TypeVarTuple`

A `TypeVar` with a default cannot follow a `TypeVarTuple`, even if a required `TypeVar` comes
between them. A specialization could use the default and bind one more argument to the pack.

```py
# snapshot: invalid-type-variable-default
class Foo[*Ts, T = int]: ...

# snapshot: invalid-type-variable-default
class Bar[T1, *Ts, T2 = int]: ...

# snapshot: invalid-type-variable-default
class Baz[*Ts, T1 = int, T2 = str]: ...
```

```snapshot
error[invalid-type-variable-default]: TypeVars with defaults cannot follow a TypeVarTuple
 --> src/mdtest_snippet.py:2:16
  |
2 | class Foo[*Ts, T = int]: ...
  |           ---  ^^^^^^^ `T` has a default
  |           |
  |           `Ts` is a TypeVarTuple
info: Using the default would let the TypeVarTuple consume an extra positional type argument

error[invalid-type-variable-default]: TypeVars with defaults cannot follow a TypeVarTuple
 --> src/mdtest_snippet.py:5:20
  |
5 | class Bar[T1, *Ts, T2 = int]: ...
  |               ---  ^^^^^^^^ `T2` has a default
  |               |
  |               `Ts` is a TypeVarTuple
info: Using the default would let the TypeVarTuple consume an extra positional type argument

error[invalid-type-variable-default]: TypeVars with defaults cannot follow a TypeVarTuple
 --> src/mdtest_snippet.py:8:16
  |
8 | class Baz[*Ts, T1 = int, T2 = str]: ...
  |           ---  ^^^^^^^^  -------- `T2` also has a default
  |           |    |
  |           |    `T1` has a default
  |           `Ts` is a TypeVarTuple
info: Using the default would let the TypeVarTuple consume an extra positional type argument
```

```py
# snapshot: invalid-type-variable-default
class Separated[*Ts, U, T = int]: ...
```

```snapshot
error[invalid-type-variable-default]: TypeVars with defaults cannot follow a TypeVarTuple
  --> src/mdtest_snippet.py:10:25
   |
10 | class Separated[*Ts, U, T = int]: ...
   |                 ---     ^^^^^^^ `T` has a default
   |                 |
   |                 `Ts` is a TypeVarTuple
info: Using the default would let the TypeVarTuple consume an extra positional type argument
```

```py
# A parameter list for a ParamSpec is distinguishable from the types that fill the pack.
# CPython raises TypeError here (https://github.com/python/typing/issues/2211).
class Qux[*Ts, **P = [int, str]]: ...

# snapshot: invalid-type-variable-default
class Quux[*Ts, T1 = int, **P = [int, str]]: ...

# snapshot: invalid-type-variable-default
class Corge[*Ts, T1 = int, T2 = str, **P = [int, str]]: ...
```

```snapshot
error[invalid-type-variable-default]: TypeVars with defaults cannot follow a TypeVarTuple
  --> src/mdtest_snippet.py:16:17
   |
16 | class Quux[*Ts, T1 = int, **P = [int, str]]: ...
   |            ---  ^^^^^^^^ `T1` has a default
   |            |
   |            `Ts` is a TypeVarTuple
info: Using the default would let the TypeVarTuple consume an extra positional type argument

error[invalid-type-variable-default]: TypeVars with defaults cannot follow a TypeVarTuple
  --> src/mdtest_snippet.py:19:18
   |
19 | class Corge[*Ts, T1 = int, T2 = str, **P = [int, str]]: ...
   |             ---  ^^^^^^^^  -------- `T2` also has a default
   |             |    |
   |             |    `T1` has a default
   |             `Ts` is a TypeVarTuple
info: Using the default would let the TypeVarTuple consume an extra positional type argument
```

```py
# snapshot: invalid-type-form
class Grault[*Us, *Ts = *tuple[int, str]]: ...

# These are fine:
class Ok1[T, *Ts]: ...
class Ok3[*Ts]: ...
```

```snapshot
error[invalid-type-form]: Generic class `Grault` cannot have multiple `TypeVarTuple` type parameters
  --> src/mdtest_snippet.py:21:19
   |
21 | class Grault[*Us, *Ts = *tuple[int, str]]: ...
   |              ---  ^^^^^^^^^^^^^^^^^^^^^^ `Ts` is an additional TypeVarTuple
   |              |
   |              `Us` is the first TypeVarTuple
info: See https://typing.python.org/en/latest/spec/generics.html#multiple-type-variable-tuples-not-allowed
```

## Decorated methods on generic classes

A decorator can wrap a method in a callable object that retains its return type. An outer
`classmethod` supplies the class argument and permits access through the generic class.

```py
from collections.abc import Callable

class Wrapper[R]:
    def __init__(self, function: Callable[..., R]) -> None:
        self.function = function

    def __call__(self, argument: object) -> R:
        return self.function(argument)

class Box[T]:
    @classmethod
    @Wrapper
    def make(cls) -> "Box[T]":
        return cls()

reveal_type(Box.make())  # revealed: Box[Unknown]
reveal_type(Box[int].make())  # revealed: Box[int]
```

A `staticmethod` permits access without supplying a receiver. The wrapper's parameter accepts
`object`, so an unspecialized class does not infer its type argument from the call's argument.

```py
class C[T]:
    @staticmethod
    @Wrapper
    def identity(value: T) -> T:
        return value

reveal_type(C.identity(1))  # revealed: Unknown
reveal_type(C[int].identity(1))  # revealed: int
```

## Inferring a descriptor's wrapped signature

A nominal `staticmethod` annotation can infer its parameter specification and return type from the
precise callable retained by a method wrapper.

```py
from collections.abc import Callable

def unwrap[**P, R](method: staticmethod[P, R]) -> Callable[P, R]:
    return method.__func__

def stringify(value: int) -> str:
    return str(value)

function = unwrap(staticmethod(stringify))
reveal_type(function(1))  # revealed: str
function("wrong")  # error: [invalid-argument-type]
```

## Inferring constructor type arguments through growing recursive aliases

A constructor infers its type argument from an already-annotated recursive value. Each level of
children wraps the leaf type in another list, but the root's leaf type determines the
specialization.

```py
type Growing[T] = tuple[T, list[Growing[list[T]]]]

class Root[U]:
    def __init__(self, value: Growing[U]) -> None:
        self.value = value[0]

def probe(value: Growing[int]):
    root = Root(value)
    reveal_type(root)  # revealed: Root[int]
    reveal_type(root.value)  # revealed: int
```

## Inferring constructor type arguments from recursive children

Each child swaps the two payload types and wraps its new payload in a sequence. A constructor that
reads a child's payload infers its type argument from beyond the root, even as the payload types
become increasingly nested.

```py
from collections.abc import Sequence

type Tree[T, U] = tuple[T, Sequence[Tree[Sequence[U], T]]]

class FirstChild[V]:
    def __init__(self, value: Tree[int, V]) -> None:
        self.value = value[1][0][0][0]

def probe(value: Tree[int, str]):
    child = FirstChild(value)
    reveal_type(child)  # revealed: FirstChild[str]
    reveal_type(child.value)  # revealed: str
```

## Recursive constructor type context

An invariant constructor can use a recursive type alias as context, including when its `__new__`
method returns `Self`.

```py
from typing import Self

class Box[T]:
    value: T

    def __new__(cls, value: T) -> Self:
        return super().__new__(cls)

type Nested = Box[Nested | int]

def copy(value: Nested) -> Nested:
    return Box(value.value)

def invalid() -> Nested:
    return Box("wrong")  # error: [invalid-explicit-return]
```

## Inferring a recursive alias in a constructor receiver

The element type inferred from the argument also specializes recursive references to `Tree`.

```py
type Tree[T] = T | list[Tree[T]]

class Box[T]:
    value: T

    def __init__[A](self: "Box[Tree[A]]", values: list[A]) -> None: ...

def from_values(values: list[int]) -> Tree[int]:
    return Box(values).value
```

## Multiple inherited recursive protocol methods

A subclass with several inherited recursive methods satisfies the matching protocol specialization.
An arbitrary type argument does not satisfy `Chain[int]`.

```py
from __future__ import annotations
from collections.abc import Callable
from typing import Protocol

class Chain[T](Protocol):
    def value(self) -> T:
        raise NotImplementedError
    def first[A](self: Chain[tuple[A]], callback: Callable[[A], T]) -> Chain[T]:
        raise NotImplementedError
    def second[A](self: Chain[tuple[A]], callback: Callable[[A], T]) -> Chain[T]:
        raise NotImplementedError
    def third[A](self: Chain[tuple[A]], callback: Callable[[A], T]) -> Chain[T]:
        raise NotImplementedError

class Concrete[T](Chain[T]): ...

def check[T](value: Concrete[T]) -> None:
    matching: Chain[T] = value  # ok
    incompatible: Chain[int] = value  # snapshot: invalid-assignment
```

```snapshot
error[invalid-assignment]: Object of type `Concrete[T@check]` is not assignable to `Chain[int]`
  --> src/mdtest_snippet.py:19:32
   |
19 |     incompatible: Chain[int] = value  # snapshot: invalid-assignment
   |                   ----------   ^^^^^ Incompatible value of type `Concrete[T@check]`
   |                   |
   |                   Declared type
info: type `Concrete[T@check]` is not assignable to protocol `Chain[int]`
info: └── protocol member `value` is incompatible
info:     └── incompatible return types: `T@check` is not assignable to `int`
```

## Recursive protocol receiver restrictions

An implementation can use the same receiver restriction as a generic protocol. Its other parameters
and return types must still match.

```py
from __future__ import annotations
from collections.abc import Callable, Iterable
from typing import Protocol

class Chain[T](Protocol):
    def value(self) -> T:
        raise RuntimeError
    def step[S](self: Chain[tuple[S]], callback: Callable[[S], T]) -> None:
        raise RuntimeError

class Inherited[T](Chain[T]):
    def __init__(self, values: Iterable[T]) -> None: ...

class Structural[T]:
    def value(self) -> T:
        raise NotImplementedError
    def step[S](self: Chain[tuple[S]], callback: Callable[[S], T]) -> None:
        raise NotImplementedError

class Invalid[T]:
    def value(self) -> T:
        raise NotImplementedError
    def step[S](self: Chain[tuple[S]], callback: Callable[[S], str]) -> None:
        raise NotImplementedError

def accepts(value: Chain[int]) -> None: ...
def check(inherited: Inherited[int], structural: Structural[int], wrong: Structural[str], invalid: Invalid[int]):
    accepts(inherited)  # ok
    accepts(structural)  # ok
    accepts(wrong)  # error: [invalid-argument-type]
    accepts(invalid)  # error: [invalid-argument-type]
```

A subprotocol must pass the same assignability check.

```py
class StructuralProtocol[T](Protocol):
    def value(self) -> T: ...
    def step[S](self: Chain[tuple[S]], callback: Callable[[S], T]) -> None: ...

def check_protocol(valid: StructuralProtocol[int], invalid: StructuralProtocol[str]):
    accepts(valid)  # ok
    accepts(invalid)  # error: [invalid-argument-type]
```

The expected protocol also supplies the inherited constructor's type argument.

```py
contextual: Chain[int] = Inherited(())  # ok
reveal_type(contextual)  # revealed: Inherited[int]
```

## Variance of protocol receiver restrictions

An implementation can accept a broader receiver than a protocol requires.

```py
from __future__ import annotations
from typing import Protocol

class Reader[T](Protocol):
    def read(self) -> T: ...

class Required(Protocol):
    def method(self: Reader[bool]) -> None: ...

class Broad:
    def method(self: Reader[int]) -> None: ...

class Incompatible:
    def method(self: Reader[str]) -> None: ...

def accepts(value: Required) -> None: ...
def check(broad: Broad, incompatible: Incompatible):
    accepts(broad)  # ok
    accepts(incompatible)  # error: [invalid-argument-type]
```

## Receiver requirements in constructor overloads

Each constructor overload checks its receiver restriction together with its arguments. The receiver
restriction also applies when every explicit argument has a default.

```py
from typing import overload

class Required[T]:
    @overload
    def __init__(self: "Required[int]", value: int = 0) -> None: ...
    @overload
    def __init__(self: "Required[str]", value: str = "") -> None: ...
    def __init__(self, value: object = 0) -> None: ...

Required[int]()  # ok
Required[str]()  # ok
Required[bytes]()  # error: [no-matching-overload]
Required[int]("wrong")  # error: [no-matching-overload]
```

## Aliased `Self` in explicit receivers

Specializing a generic class also specializes the upper bound of `Self` inside type alias arguments.

```py
from typing import Self

type Identity[T] = T

class Box[T]:
    def mutate(self: Identity[Self], value: T) -> None: ...

def check(box: Box[int]) -> None:
    box.mutate(1)
```

## Unannotated subclass defaults inherit specialized declarations

An inherited annotation is specialized using the subclass's base arguments before it provides
context for an initializer. A further generic subclass retains its own type variables.

```py
class Base[T]:
    items: list[T]

class Integers(Base[int]):
    items = []

reveal_type(Integers.items)  # revealed: list[int]
reveal_type(Integers().items)  # revealed: list[int]

class Invalid(Base[int]):
    items = ["wrong"]  # error: [invalid-assignment]

class Child[U](Base[U]):
    items = []

def check(child: Child[str]) -> None:
    reveal_type(child.items)  # revealed: list[str]
    child.items.append(1)  # error: [invalid-argument-type]
```

## Calling differently specialized bound methods

Each arm retains the relationship between its receiver and the class's type argument, whether the
union is formed before or after accessing the method.

```py
from typing import Self

class Box[T]:
    value: T

    def pair(self) -> tuple[Self, T]:
        return self, self.value

    def pair_with_values(self, values: list[T]) -> tuple[Self, T]:
        return self, self.value

def pairs[T](a: Box[str], b: Box[T], cond: bool):
    box = a if cond else b
    # revealed: tuple[Box[str], str] | tuple[Box[T@pairs], T@pairs]
    reveal_type(box.pair())

def pairs_reversed[T](a: Box[str], b: Box[T], cond: bool):
    box = b if cond else a
    # revealed: tuple[Box[T@pairs_reversed], T@pairs_reversed] | tuple[Box[str], str]
    reveal_type(box.pair())

def bound_pairs[T](a: Box[str], b: Box[T], cond: bool):
    pair = a.pair if cond else b.pair
    # revealed: tuple[Box[str], str] | tuple[Box[T@bound_pairs], T@bound_pairs]
    reveal_type(pair())

def bound_pairs_reversed[T](a: Box[str], b: Box[T], cond: bool):
    pair = b.pair if cond else a.pair
    # revealed: tuple[Box[T@bound_pairs_reversed], T@bound_pairs_reversed] | tuple[Box[str], str]
    reveal_type(pair())
```

An expected return type also provides context for the call:

```py
def contextual_argument[T](a: Box[str], b: Box[T], cond: bool) -> tuple[Box[str], str] | tuple[Box[T], T]:
    box = a if cond else b
    return box.pair_with_values([])  # ok

def inferred_result[T](a: Box[str], b: Box[T], cond: bool):
    box = a if cond else b
    # revealed: tuple[Box[str], str] | tuple[Box[T@inferred_result], T@inferred_result]
    reveal_type(box.pair_with_values([]))

def wrong_return[T](a: Box[str], b: Box[T], cond: bool) -> tuple[Box[str], str]:
    box = a if cond else b
    return box.pair()  # error: [invalid-explicit-return]
```

## Calling a union of generic methods

A method's type parameter is inferred from the argument without changing the caller's type
parameters or the receiver's specialization.

```py
from typing import Self

class Box[T]:
    value: T

    def pair[U](self, value: U) -> tuple[Self, T, U]:
        return self, self.value, value

def call[T, U](a: Box[str], b: Box[T], cond: bool, value: U):
    pair = a.pair if cond else b.pair
    # revealed: tuple[Box[str], str, U@call] | tuple[Box[T@call], T@call, U@call]
    reveal_type(pair(value))

def wrong_return[T, U](a: Box[str], b: Box[T], cond: bool, value: U) -> tuple[Box[str], str, int]:
    pair = a.pair if cond else b.pair
    return pair(value)  # error: [invalid-explicit-return]
```

## Dictionary methods on unions

Methods on differently specialized dictionaries accept the shared key type and retain the value
types from both alternatives.

```toml
[environment]
python-version = "3.12"
```

```py
def compare[T](first: dict[str, T], second: dict[str, int]) -> None:
    for current in (first, second):
        for key, data in current.items():  # ok
            reveal_type(data)  # revealed: T@compare | int
            reveal_type(current.get(key))  # revealed: T@compare | None | int
```

## Attribute override specialization

Inherited attribute and property contracts use the superclass specialization. A mutable attribute
cannot narrow that specialized type, while a read-only property can.

```py
class Base[T]:
    value: T

    @property
    def readonly(self) -> T:
        raise NotImplementedError

class Same(Base[int]):
    value: int

    @property
    def readonly(self) -> bool:
        return True

class Narrow(Base[int]):
    value: bool  # error: [incompatible-mutable-override]

class Incompatible(Base[int]):
    value: str  # error: [incompatible-attribute-override]

    @property
    def readonly(self) -> str:  # error: [incompatible-property-override]
        return ""
```

An initialized attribute must satisfy the same specialized contract. Further subclasses do not
repeat an incompatibility already introduced by the parent.

```py
class WithDefault(Base[int]):
    value: str = ""  # error: [incompatible-attribute-override]

class Grandchild(WithDefault):
    value: str = ""  # ok
```

A new concrete inheritance path can introduce a conflict absent from a parent's gradual
specialization. That conflict must still be reported.

```py
from typing import Any

class Gradual(Base[Any]):
    value: str

class Concrete(Base[int]): ...

class NewConflict(Gradual, Concrete):
    value: str  # error: [incompatible-attribute-override]
```

## Attribute annotations in generic constructors

For a subclass of `Base[int]`, the constructor annotation gives `value` the type `int`. A subclass
can repeat that annotation.

```py
class Base[T]:
    def __init__(self, value: T) -> None:
        self.value: T = value

class Same(Base[int]):
    def __init__(self) -> None:
        self.value: int = 0  # ok
```

Narrowing to `bool` would prevent writes of other integers. An unrelated type such as `str` also
fails to preserve the inherited type.

```py
class Narrow(Base[int]):
    def __init__(self) -> None:
        self.value: bool = True  # error: [incompatible-mutable-override]

class Incompatible(Base[int]):
    value: str  # error: [incompatible-attribute-override]
```

## Specialized declarations after a dynamic base

An annotation from a generic base is specialized even when the subclass has an earlier dynamic base.

```py
from typing import Any

class Base[T]:
    items: list[T]

class Integers(Any, Base[int]):
    items = []

reveal_type(Integers.items)  # revealed: list[int]
```

An incompatible default is rejected:

```py
class Invalid(Any, Base[int]):
    items = ["wrong"]  # error: [invalid-assignment]
```

A generic subclass retains its type parameter in the inherited annotation:

```py
class Child[T](Any, Base[T]):
    items = []

def check(child: Child[str]) -> None:
    reveal_type(child.items)  # revealed: list[str]
    child.items.append(1)  # error: [invalid-argument-type]
```

## Narrowing a bounded generic subclass

An unrestricted type variable `S` cannot be used to specialize `Child`, whose type parameter is
bounded by `str`. Specializing `Child` with `S & str` would also be incorrect: `Parent` is
invariant, so `Parent[S]` does not imply `Parent[S & str]`. The runtime check therefore retains the
original `Parent[S]` and narrows to `Child[Unknown]`. Member types can consequently become gradual.

TODO: If we tracked `S <= str` as a flow-sensitive constraint in the branch, we could infer
`Child[S]`.

```py
class Parent[T]:
    def get(self) -> T:
        raise NotImplementedError

    def put(self, value: T) -> None:
        pass

class Child[T: str](Parent[T]): ...

def narrow[S](value: Parent[S]) -> None:
    if isinstance(value, Child):
        reveal_type(value)  # revealed: Parent[S@narrow] & Child[Unknown]
        reveal_type(value.get())  # revealed: S@narrow & Unknown
        # TODO: `Parent[S]` still requires the argument to be assignable to `S`.
        value.put(42)

def narrow_bounded[S: str](value: Parent[S]) -> None:
    if isinstance(value, Child):
        reveal_type(value)  # revealed: Child[S@narrow_bounded]
```

The same applies when narrowing an intersection of two invariant generic bases.

```py
from ty_extensions import Intersection

class Other[T]:
    value: list[T]

class ChildBoth[T: str](Parent[T], Other[T]): ...

def narrow_intersection[S](value: Intersection[Parent[S], Other[S]]) -> None:
    if isinstance(value, ChildBoth):
        reveal_type(value)  # revealed: Parent[S@narrow_intersection] & Other[S@narrow_intersection] & ChildBoth[Unknown]

def narrow_intersection_bounded[S: str](value: Intersection[Parent[S], Other[S]]) -> None:
    if isinstance(value, ChildBoth):
        reveal_type(value)  # revealed: ChildBoth[S@narrow_intersection_bounded]
```

## Inheriting different specializations of a property

`String` can return `str` for the property inherited from `Base[Any]`. Combining it with `Integer`
also requires the property to return `int`, so the new subclass is invalid.

```py
from typing import Any

class Base[T]:
    @property
    def value(self) -> T:
        raise NotImplementedError

class String(Base[Any]):  # ok
    @property
    def value(self) -> str:
        return ""

class Integer(Base[int]): ...
class Conflict(String, Integer): ...  # error: [incompatible-property-override]
```

An explicit override is also checked against `Base[int]`, and the error is reported only at the
override.

```py
class Explicit(String, Integer):
    @property
    def value(self) -> str:  # error: [incompatible-property-override]
        return ""
```

[crtp]: https://en.wikipedia.org/wiki/Curiously_recurring_template_pattern
[f-bound]: https://en.wikipedia.org/wiki/Bounded_quantification#F-bounded_quantification
