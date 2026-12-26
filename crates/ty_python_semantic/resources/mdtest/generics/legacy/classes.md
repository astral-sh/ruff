# Generic classes: Legacy syntax

## Defining a generic class

At its simplest, to define a generic class using the legacy syntax, you inherit from the
`typing.Generic` special form, which is "specialized" with the generic class's type variables.

```toml
[environment]
python-version = "3.11"
```

```py
from ty_extensions._internal import generic_context
from typing_extensions import Generic, TypeVar, TypeVarTuple, ParamSpec, Unpack

T = TypeVar("T")
S = TypeVar("S")
P = ParamSpec("P")
Ts = TypeVarTuple("Ts")

class SingleTypevar(Generic[T]): ...
class MultipleTypevars(Generic[T, S]): ...
class SingleParamSpec(Generic[P]): ...
class TypeVarAndParamSpec(Generic[P, T]): ...
class SingleTypeVarTuple(Generic[Unpack[Ts]]): ...
class StarredSingleTypeVarTuple(Generic[*Ts]): ...
class TypeVarAndTypeVarTuple(Generic[T, Unpack[Ts]]): ...
class StarredTypeVarAndTypeVarTuple(Generic[T, *Ts]): ...

# revealed: ty_extensions._internal.GenericContext[T@SingleTypevar]
reveal_type(generic_context(SingleTypevar))
# revealed: ty_extensions._internal.GenericContext[T@MultipleTypevars, S@MultipleTypevars]
reveal_type(generic_context(MultipleTypevars))

# revealed: ty_extensions._internal.GenericContext[P@SingleParamSpec]
reveal_type(generic_context(SingleParamSpec))
# revealed: ty_extensions._internal.GenericContext[P@TypeVarAndParamSpec, T@TypeVarAndParamSpec]
reveal_type(generic_context(TypeVarAndParamSpec))

# revealed: ty_extensions._internal.GenericContext[Ts@SingleTypeVarTuple]
reveal_type(generic_context(SingleTypeVarTuple))
# revealed: ty_extensions._internal.GenericContext[T@TypeVarAndTypeVarTuple, Ts@TypeVarAndTypeVarTuple]
reveal_type(generic_context(TypeVarAndTypeVarTuple))
# revealed: ty_extensions._internal.GenericContext[Ts@StarredSingleTypeVarTuple]
reveal_type(generic_context(StarredSingleTypeVarTuple))
# revealed: ty_extensions._internal.GenericContext[T@StarredTypeVarAndTypeVarTuple, Ts@StarredTypeVarAndTypeVarTuple]
reveal_type(generic_context(StarredTypeVarAndTypeVarTuple))
```

Inheriting from `Generic` multiple times yields a `duplicate-base` diagnostic, just like any other
class:

```py
class Bad(Generic[T], Generic[T]): ...  # error: [duplicate-base]
class AlsoBad(Generic[T], Generic[S]): ...  # error: [duplicate-base]
```

You cannot use the same typevar more than once.

```py
# error: [invalid-generic-class]
class RepeatedTypevar(Generic[T, T]): ...
```

You can only specialize `typing.Generic` with typevars, param specs, or typevar tuples.

```py
# error: [invalid-argument-type] "`<class 'int'>` is not a valid argument to `Generic`"
class GenericOfType(Generic[int]): ...

# error: [invalid-argument-type] "`<special-form 'typing.Unpack'>` is not a valid argument to `Generic`"
class GenericOfInvalidUnpack(Generic[T, Unpack[int]]): ...
```

You can also define a generic class by inheriting from some _other_ generic class, and specializing
it with typevars.

```py
class InheritedGeneric(MultipleTypevars[T, S]): ...
class InheritedGenericPartiallySpecialized(MultipleTypevars[T, int]): ...
class InheritedGenericFullySpecialized(MultipleTypevars[str, int]): ...

# revealed: ty_extensions._internal.GenericContext[T@InheritedGeneric, S@InheritedGeneric]
reveal_type(generic_context(InheritedGeneric))
# revealed: ty_extensions._internal.GenericContext[T@InheritedGenericPartiallySpecialized]
reveal_type(generic_context(InheritedGenericPartiallySpecialized))
# revealed: None
reveal_type(generic_context(InheritedGenericFullySpecialized))
```

In a nested class, references to typevars in an enclosing class are not allowed, but if they are
present, they are not included in the class's generic context.

```py
class OuterClass(Generic[T]):
    # error: [shadowed-type-variable] "Generic class `InnerClass` uses type variable `T` already bound by an enclosing scope"
    class InnerClass(list[T]): ...
    # revealed: None
    reveal_type(generic_context(InnerClass))

    def method(self):
        # error: [shadowed-type-variable] "Generic class `InnerClassInMethod` uses type variable `T` already bound by an enclosing scope"
        class InnerClassInMethod(list[T]): ...
        # revealed: None
        reveal_type(generic_context(InnerClassInMethod))

# revealed: ty_extensions._internal.GenericContext[T@OuterClass]
reveal_type(generic_context(OuterClass))

class ParamSpecOuterClass(Generic[P]):
    # snapshot: shadowed-type-variable
    class InnerClass(SingleParamSpec[P]): ...
    # revealed: None
    reveal_type(generic_context(InnerClass))
```

```snapshot
error[shadowed-type-variable]: Generic class `InnerClass` uses ParamSpec `P` already bound by an enclosing scope
  --> src/mdtest_snippet.py:72:11
   |
70 | class ParamSpecOuterClass(Generic[P]):
   |       ------------------------------- ParamSpec `P` is bound in this enclosing scope
71 |     # snapshot: shadowed-type-variable
72 |     class InnerClass(SingleParamSpec[P]): ...
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `P` used in class definition here
```

A `TypeVarTuple` must be unpacked when used as an argument to `Generic`. Even though the base is
invalid, ty still treats the `TypeVarTuple` as a type parameter of the class during error recovery,
so correctly unpacked uses within the class do not produce cascading errors.

```py
# error: [invalid-generic-class] "`TypeVarTuple` must be unpacked"
class BareTypeVarTuple(Generic[Ts]):
    values: tuple[*Ts]
```

If you don't specialize a generic base class, we use the default specialization, which maps each
typevar to its default value or `Any`. Since that base class is fully specialized, it does not make
the inheriting class generic.

```py
class InheritedGenericDefaultSpecialization(MultipleTypevars): ...  # error: [missing-type-argument]

reveal_type(generic_context(InheritedGenericDefaultSpecialization))  # revealed: None
```

When inheriting from a generic class, you can optionally inherit from `typing.Generic` as well. But
if you do, you have to mention all of the typevars that you use in your other base classes.

```py
class ExplicitInheritedGeneric(MultipleTypevars[T, S], Generic[T, S]): ...

# error: [invalid-generic-class] "`Generic` base class must include all type variables used in other base classes"
class ExplicitInheritedGenericMissingTypevar(MultipleTypevars[T, S], Generic[T]): ...
class ExplicitInheritedGenericPartiallySpecialized(MultipleTypevars[T, int], Generic[T]): ...
class ExplicitInheritedGenericPartiallySpecializedExtraTypevar(MultipleTypevars[T, int], Generic[T, S]): ...

# error: [invalid-generic-class] "`Generic` base class must include all type variables used in other base classes"
class ExplicitInheritedGenericPartiallySpecializedMissingTypevar(MultipleTypevars[T, int], Generic[S]): ...

# error: [invalid-generic-class] "`Generic` base class must include all type variables used in other base classes"
class ExplicitInheritedGenericEmpty(MultipleTypevars[T, S], Generic[()]): ...

reveal_type(generic_context(ExplicitInheritedGenericEmpty))  # revealed: None

# revealed: ty_extensions._internal.GenericContext[T@ExplicitInheritedGeneric, S@ExplicitInheritedGeneric]
reveal_type(generic_context(ExplicitInheritedGeneric))
# revealed: ty_extensions._internal.GenericContext[T@ExplicitInheritedGenericPartiallySpecialized]
reveal_type(generic_context(ExplicitInheritedGenericPartiallySpecialized))
# revealed: ty_extensions._internal.GenericContext[T@ExplicitInheritedGenericPartiallySpecializedExtraTypevar, S@ExplicitInheritedGenericPartiallySpecializedExtraTypevar]
reveal_type(generic_context(ExplicitInheritedGenericPartiallySpecializedExtraTypevar))
```

## Class-preserving decorators

A decorator that returns its class argument preserves the generic context of a base class. A
subclass can forward a type variable to the decorated base.

```py
import collections.abc
from typing import Generic, TypeVar
from ty_extensions._internal import generic_context

T = TypeVar("T")

@collections.abc.Mapping.register
class Base(Generic[T]): ...

reveal_type(generic_context(Base))  # revealed: ty_extensions._internal.GenericContext[T@Base]

class Child(Base[T]): ...

child: Child[int]
```

## Unknown decorators on generic bases

An unresolved decorator preserves the class binding and its generic context. A subclass can forward
a type variable to the decorated base and be specialized without a cascading error.

```py
from typing import Generic, TypeVar
from ty_extensions._internal import generic_context

T = TypeVar("T")

# error: [unresolved-reference] "Name `unknown_decorator` used when not defined"
@unknown_decorator
class Base(Generic[T]): ...

reveal_type(generic_context(Base))  # revealed: ty_extensions._internal.GenericContext[T@Base]

class Child(Base[T]): ...

child: Child[int]
```

## Protocol instances as generic arguments

`Generic` and `Protocol` expect type variables, not protocol instances. This also applies to a
specialized protocol whose methods use its type parameter:

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Generic, Protocol

class HasMethod[T](Protocol):
    def method(self) -> T: ...

def _(value: HasMethod[int]) -> None:
    Generic[value]  # error: [invalid-argument-type]
    Protocol[value]  # error: [invalid-argument-type]
    class C(Generic[value]): ...  # error: [invalid-argument-type]
    class D(Protocol[value]): ...  # error: [invalid-argument-type]
```

A method's own type parameter does not make the protocol instance a valid argument either. Here, `U`
appears in the method signature, but the returned protocol does not use its argument:

```py
class Q[T](Protocol):
    value: int

class HasGenericMethod[T](Protocol):
    def method[U](self, value: U) -> Q[U]: ...

def _(value: HasGenericMethod[int]) -> None:
    Generic[value]  # error: [invalid-argument-type]
    Protocol[value]  # error: [invalid-argument-type]
```

A nested specialization in a method return type is also invalid:

```py
def _(value: HasMethod[HasMethod[int]]) -> None:
    Generic[value]  # error: [invalid-argument-type]
```

The same applies to a nested specialization in an attribute:

```py
class P[T](Protocol):
    value: T

def _(value: P[P[int]]) -> None:
    Generic[value]  # error: [invalid-argument-type]
```

## Finite recursive protocols as generic arguments

`Generic` and `Protocol` reject protocol instances even when their methods are recursive:

```toml
[environment]
python-version = "3.12"
```

```py
from __future__ import annotations

from typing import Generic, Protocol

class P[T](Protocol):
    def method(self) -> P[int]: ...

def _(value: P[int]) -> None:
    Generic[value]  # error: [invalid-argument-type]
```

The same restriction applies when the method returns a different specialization of the protocol:

```py
def _(value: P[str]) -> None:
    Generic[value]  # error: [invalid-argument-type]
```

A property that swaps its type arguments returns to the original specialization after two steps.
This finite cycle does not change which arguments are valid:

```py
class Swapped[A, B](Protocol):
    @property
    def next(self) -> Swapped[B, A]: ...

def _(value: Swapped[int, str]) -> None:
    Generic[value]  # error: [invalid-argument-type]
```

## Runtime `TypeVarTuple` arguments

A list is not a valid argument to `Generic` or `Protocol`, even when it contains runtime
`TypeVarTuple` objects:

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Generic, Protocol, TypeVarTuple

def _(value: TypeVarTuple) -> None:
    Generic[[value]]  # error: [invalid-argument-type]
    Protocol[[value]]  # error: [invalid-argument-type]

    class GenericBase(Generic[[value]]): ...  # error: [invalid-argument-type]
    class ProtocolBase(Protocol[[value]]): ...  # error: [invalid-argument-type]
```

The `typing_extensions` variant has the same behavior:

```py
from typing_extensions import TypeVarTuple as TypeVarTupleExtensions

def _(value: TypeVarTupleExtensions) -> None:
    Generic[[value]]  # error: [invalid-argument-type]
    Protocol[[value]]  # error: [invalid-argument-type]
```

Naming the list type with an alias does not make the argument valid:

```py
type Alias = list[TypeVarTuple]

def _(alias: Alias) -> None:
    Generic[alias]  # error: [invalid-argument-type]
```

A `NewType` based on that list type is also invalid:

```py
from typing import NewType

X = NewType("X", list[TypeVarTuple])

def _(newtype: X) -> None:
    Generic[newtype]  # error: [invalid-argument-type]
```

Nor does a type variable's bound make the list a valid argument:

```py
from typing import TypeVar

T = TypeVar("T", bound=list[TypeVarTuple])

def _(bounded: T) -> None:
    Generic[bounded]  # error: [invalid-argument-type]
```

We reject protocol instances even when specialized with `TypeVarTuple`:

```py
class Unused[T](Protocol):
    value: int

def _(value: Unused[TypeVarTuple]) -> None:
    Generic[value]  # error: [invalid-argument-type]
```

The protocol remains invalid if one of its members uses that argument:

```py
class Used[T](Protocol):
    value: T

def _(value: Used[TypeVarTuple]) -> None:
    Generic[value]  # error: [invalid-argument-type]
```

A protocol parameter's bound does not make an instance a valid argument, even when the protocol is
specialized with `Any`:

```py
from typing import Any

class Bounded[T: list[TypeVarTuple]](Protocol):
    def method(self) -> T: ...

def _(value: Bounded[Any]) -> None:
    Generic[value]  # error: [invalid-argument-type]
```

## Type variable defaults in generic arguments

A type-variable default does not restrict values annotated with that type variable. A default
containing a `TypeVarTuple` therefore does not make these arguments valid:

```toml
[environment]
python-version = "3.13"
```

```py
from typing import Generic, Protocol, TypeVar, TypeVarTuple

T = TypeVar("T", default=list[TypeVarTuple])

def _(value: T) -> None:
    Generic[value]  # error: [invalid-argument-type]
    Protocol[value]  # error: [invalid-argument-type]
```

## Type parameter order in an unpacked generic base

When a class unpacks a tuple of bases, we report an invalid type parameter order on the `Generic`
base inside the tuple.

```toml
[environment]
python-version = "3.13"
```

```py
from typing import Generic, TypeVar

T = TypeVar("T", default=int)
U = TypeVar("U")

class C(*(
    int,
    Generic[T, U],  # error: [invalid-generic-class]
)): ...
```

## Recursive structural types in generic arguments

A recursive protocol instance is not a valid `Generic` argument, even when its members keep changing
specialization:

```toml
[environment]
python-version = "3.12"
```

```py
from __future__ import annotations

from typing import Generic, Protocol, TypedDict

class Recursive[T](Protocol):
    next: Recursive[list[T]]

def _(value: Recursive[int]) -> None:
    Generic[value]  # error: [invalid-argument-type]
```

The recursive reference can also appear in a method's return type:

```py
class RecursiveMethod[T](Protocol):
    def method(self) -> RecursiveMethod[list[T]]: ...

def _(value: RecursiveMethod[int]) -> None:
    Generic[value]  # error: [invalid-argument-type]
```

The same restriction applies to properties whose return types keep changing specialization:

```py
class RecursiveProperty[T](Protocol):
    @property
    def next(self) -> RecursiveProperty[list[T]]: ...

def _(value: RecursiveProperty[int]) -> None:
    Generic[value]  # error: [invalid-argument-type]
```

Mutually recursive methods can keep changing specialization too. Each round below adds another
`list` around the argument:

```py
class Left[T](Protocol):
    def method(self) -> Right[list[T]]: ...

class Right[U](Protocol):
    def method(self) -> Left[U]: ...

def _(value: Left[int]) -> None:
    Generic[value]  # error: [invalid-argument-type]
```

We also reject a non-generic protocol instance whose method returns the growing type:

```py
class Root(Protocol):
    def method(self) -> Left[int]: ...

def _(value: Root) -> None:
    Generic[value]  # error: [invalid-argument-type]
```

A growing recursive `TypedDict` is also invalid:

```py
class Payload[T](TypedDict):
    child: Payload[list[T]]

def _(value: Payload[int]) -> None:
    Generic[value]  # error: [invalid-argument-type]
```

## Recursive bounds in generic arguments

A recursive bound on an unused protocol parameter does not make the protocol instance a valid
`Generic` argument:

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Any, Generic, Protocol

type Recursive[T] = list[Recursive[list[T]]]

class P[T: Recursive[int]](Protocol):
    def method(self) -> int: ...

def _(value: P[Any]) -> None:
    Generic[value]  # error: [invalid-argument-type]
```

## Specializing classes with unavailable generic context

When an earlier error prevents ty from determining a class's generic context, specializing the class
can emit a cascading `invalid-type-form` diagnostic.

### Conditional typing compatibility imports

Libraries support multiple Python versions by importing generic machinery from either
`typing_extensions` or `typing`. ty does not yet recognize the resulting union as the corresponding
typing special form.

```py
try:
    import typing_extensions as typing
except ImportError:
    import typing

T = typing.TypeVar("T")

# TODO: Fix the conditional typing import in https://github.com/astral-sh/ty/issues/1585.
# error: [invalid-argument-type] "`typing_extensions.TypeVar | typing.TypeVar` is not a valid argument to `Generic`"
class Parser(typing.Generic[T]): ...

# TODO: Remove this cascading error when https://github.com/astral-sh/ty/issues/1585 is fixed.
parser: Parser[int]  # error: [invalid-type-form] "Non-generic class `Parser` cannot be specialized in a type expression"
```

### Unresolved generic bases

```py
from typing import TypeVar

from missing import Base  # error: [import-not-found]

reveal_type(Base)  # revealed: Unknown

T = TypeVar("T")

class Child(Base[T]): ...

# error: [invalid-type-form] "Non-generic class `Child` cannot be specialized in a type expression"
child: Child[int]
```

### Conditional generic bases

`base1.py`:

```py
from typing import Generic, TypeVar

T = TypeVar("T")

class Base(Generic[T]): ...
```

`base2.py`:

```py
from typing import Generic, TypeVar

T = TypeVar("T")

class Base(Generic[T]): ...
```

```py
from typing import TypeVar

try:
    from base1 import Base
except ImportError:
    from base2 import Base

T = TypeVar("T")

# error: [unsupported-base]
class Child(Base[T]): ...

# error: [invalid-type-form] "Non-generic class `Child` cannot be specialized in a type expression"
child: Child[int]
```

## Errors for inconsistent type arguments

When inheriting from the same generic ancestor through multiple paths, the type argument ordering
must be consistent. It is an error for a class to explicitly inherit from a generic base class that
also appears elsewhere in the MRO with a different specialization:

```py
from typing import TypeVar, Generic, Any

T1 = TypeVar("T1")
T2 = TypeVar("T2")

class Grandparent(Generic[T1, T2]): ...
class Parent(Grandparent[T1, T2]): ...

# Consistent ordering is fine:
class GoodChild(Parent[T1, T2], Grandparent[T1, T2]): ...

# snapshot: invalid-generic-class
class BadChild(Parent[T1, T2], Grandparent[T2, T1]): ...
```

```snapshot
error[invalid-generic-class]: Inconsistent type arguments for `Grandparent` among class bases
  --> src/mdtest_snippet.py:13:7
   |
13 | class BadChild(Parent[T1, T2], Grandparent[T2, T1]): ...
   |       ^^^^^^^^^--------------^^-------------------^
   |                |               |
   |                |               Later class base is `Grandparent[T2@BadChild, T1@BadChild]`
   |                Earlier class base inherits from `Grandparent[T1@BadChild, T2@BadChild]`
```

```py
# The same applies when the explicit base is partially specialized differently:
class Parent2(Grandparent[T1, T2]): ...

# snapshot: invalid-generic-class
class BadChild2(Parent2[T1, T2], Grandparent[T2, int]): ...
```

```snapshot
error[invalid-generic-class]: Inconsistent type arguments for `Grandparent` among class bases
  --> src/mdtest_snippet.py:18:7
   |
18 | class BadChild2(Parent2[T1, T2], Grandparent[T2, int]): ...
   |       ^^^^^^^^^^---------------^^--------------------^
   |                 |                |
   |                 |                Later class base is `Grandparent[T2@BadChild2, int]`
   |                 Earlier class base inherits from `Grandparent[T1@BadChild2, T2@BadChild2]`
```

```py
# The inconsistency can also come through two intermediate classes (diamond):
class Parent3(Grandparent[T1, T2]): ...
class Parent4(Grandparent[T1, T2]): ...

# snapshot: invalid-generic-class
class BadChild3(Parent3[T1, T2], Parent4[T2, T1]): ...
```

```snapshot
error[invalid-generic-class]: Inconsistent type arguments for `Grandparent` among class bases
  --> src/mdtest_snippet.py:24:7
   |
24 | class BadChild3(Parent3[T1, T2], Parent4[T2, T1]): ...
   |       ^^^^^^^^^^---------------^^---------------^
   |                 |                |
   |                 |                Later class base inherits from `Grandparent[T2@BadChild3, T1@BadChild3]`
   |                 Earlier class base inherits from `Grandparent[T1@BadChild3, T2@BadChild3]`
```

```py
# Implicit specialization is fine:
class Fine(Parent, Grandparent[T1, T2]): ...  # snapshot: missing-type-argument
class AlsoFine(Parent3, Parent4[T1, T2]): ...  # snapshot: missing-type-argument
```

```snapshot
info[missing-type-argument]: Missing type arguments for generic class `Parent` (expected 2 type arguments)
  --> src/mdtest_snippet.py:26:12
   |
26 | class Fine(Parent, Grandparent[T1, T2]): ...  # snapshot: missing-type-argument
   |            ^^^^^^

info[missing-type-argument]: Missing type arguments for generic class `Parent3` (expected 2 type arguments)
  --> src/mdtest_snippet.py:27:16
   |
27 | class AlsoFine(Parent3, Parent4[T1, T2]): ...  # snapshot: missing-type-argument
   |                ^^^^^^^
```

```py
# snapshot: missing-type-argument
# snapshot: missing-type-argument
# snapshot: missing-type-argument
class Dandy(Parent, Parent3, Parent4): ...
```

```snapshot
info[missing-type-argument]: Missing type arguments for generic class `Parent` (expected 2 type arguments)
  --> src/mdtest_snippet.py:31:13
   |
31 | class Dandy(Parent, Parent3, Parent4): ...
   |             ^^^^^^

info[missing-type-argument]: Missing type arguments for generic class `Parent3` (expected 2 type arguments)
  --> src/mdtest_snippet.py:31:21
   |
31 | class Dandy(Parent, Parent3, Parent4): ...
   |                     ^^^^^^^

info[missing-type-argument]: Missing type arguments for generic class `Parent4` (expected 2 type arguments)
  --> src/mdtest_snippet.py:31:30
   |
31 | class Dandy(Parent, Parent3, Parent4): ...
   |                              ^^^^^^^
```

```py
# Edge cases: the first class is implicitly specialized
# (or explicitly specialized with `Any`s), but later classes are not:

# snapshot: missing-type-argument
# snapshot: invalid-generic-class
class BadChild4(Parent, Parent3[T1, T2], Parent4[T2, T1]): ...

# snapshot: invalid-generic-class
class BadChild5(Parent[Any, Any], Parent3[T1, T2], Parent4[T2, T1]): ...
```

```snapshot
error[invalid-generic-class]: Inconsistent type arguments for `Grandparent` among class bases
  --> src/mdtest_snippet.py:37:7
   |
37 | class BadChild4(Parent, Parent3[T1, T2], Parent4[T2, T1]): ...
   |       ^^^^^^^^^^^^^^^^^^---------------^^---------------^
   |                         |                |
   |                         |                Later class base inherits from `Grandparent[T2@BadChild4, T1@BadChild4]`
   |                         Earlier class base inherits from `Grandparent[T1@BadChild4, T2@BadChild4]`

info[missing-type-argument]: Missing type arguments for generic class `Parent` (expected 2 type arguments)
  --> src/mdtest_snippet.py:37:17
   |
37 | class BadChild4(Parent, Parent3[T1, T2], Parent4[T2, T1]): ...
   |                 ^^^^^^

error[invalid-generic-class]: Inconsistent type arguments for `Grandparent` among class bases
  --> src/mdtest_snippet.py:40:7
   |
40 | class BadChild5(Parent[Any, Any], Parent3[T1, T2], Parent4[T2, T1]): ...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^---------------^^---------------^
   |                                   |                |
   |                                   |                Later class base inherits from `Grandparent[T2@BadChild5, T1@BadChild5]`
   |                                   Earlier class base inherits from `Grandparent[T1@BadChild5, T2@BadChild5]`
```

```py
# snapshot: missing-type-argument
# snapshot: invalid-generic-class
class BadChild6(Parent[T1, T2], Parent3, Parent4[T2, T1]): ...

# snapshot: invalid-generic-class
class BadChild7(Parent[T1, T2], Parent3[Any, Any], Parent4[T2, T1]): ...
```

```snapshot
error[invalid-generic-class]: Inconsistent type arguments for `Grandparent` among class bases
  --> src/mdtest_snippet.py:43:7
   |
43 | class BadChild6(Parent[T1, T2], Parent3, Parent4[T2, T1]): ...
   |       ^^^^^^^^^^--------------^^^^^^^^^^^---------------^
   |                 |                        |
   |                 |                        Later class base inherits from `Grandparent[T2@BadChild6, T1@BadChild6]`
   |                 Earlier class base inherits from `Grandparent[T1@BadChild6, T2@BadChild6]`

info[missing-type-argument]: Missing type arguments for generic class `Parent3` (expected 2 type arguments)
  --> src/mdtest_snippet.py:43:33
   |
43 | class BadChild6(Parent[T1, T2], Parent3, Parent4[T2, T1]): ...
   |                                 ^^^^^^^

error[invalid-generic-class]: Inconsistent type arguments for `Grandparent` among class bases
  --> src/mdtest_snippet.py:46:7
   |
46 | class BadChild7(Parent[T1, T2], Parent3[Any, Any], Parent4[T2, T1]): ...
   |       ^^^^^^^^^^--------------^^^^^^^^^^^^^^^^^^^^^---------------^
   |                 |                                  |
   |                 |                                  Later class base inherits from `Grandparent[T2@BadChild7, T1@BadChild7]`
   |                 Earlier class base inherits from `Grandparent[T1@BadChild7, T2@BadChild7]`
```

```py
# snapshot: missing-type-argument
# snapshot: invalid-generic-class
class BadChild8(Parent[T1, T2], Parent3[T2, T1], Parent4): ...

# snapshot: invalid-generic-class
class BadChild9(Parent[T1, T2], Parent3[T2, T1], Parent4[Any, Any]): ...
```

```snapshot
error[invalid-generic-class]: Inconsistent type arguments for `Grandparent` among class bases
  --> src/mdtest_snippet.py:49:7
   |
49 | class BadChild8(Parent[T1, T2], Parent3[T2, T1], Parent4): ...
   |       ^^^^^^^^^^--------------^^---------------^^^^^^^^^^
   |                 |               |
   |                 |               Later class base inherits from `Grandparent[T2@BadChild8, T1@BadChild8]`
   |                 Earlier class base inherits from `Grandparent[T1@BadChild8, T2@BadChild8]`

info[missing-type-argument]: Missing type arguments for generic class `Parent4` (expected 2 type arguments)
  --> src/mdtest_snippet.py:49:50
   |
49 | class BadChild8(Parent[T1, T2], Parent3[T2, T1], Parent4): ...
   |                                                  ^^^^^^^

error[invalid-generic-class]: Inconsistent type arguments for `Grandparent` among class bases
  --> src/mdtest_snippet.py:52:7
   |
52 | class BadChild9(Parent[T1, T2], Parent3[T2, T1], Parent4[Any, Any]): ...
   |       ^^^^^^^^^^--------------^^---------------^^^^^^^^^^^^^^^^^^^^
   |                 |               |
   |                 |               Later class base inherits from `Grandparent[T2@BadChild9, T1@BadChild9]`
   |                 Earlier class base inherits from `Grandparent[T1@BadChild9, T2@BadChild9]`
```

## Inconsistent type arguments through an unspecified ancestor

A class can inherit the same generic ancestor through unspecified and specialized paths. The
specialized path still constrains its subclasses, even when the MRO retains the unspecified path's
type arguments.

```py
from typing import Generic, TypeVar

T = TypeVar("T")

class Base(Generic[T]): ...
class Unspecified(Base): ...  # error: [missing-type-argument]
class IntBase(Base[int]): ...
class Combined(Unspecified, IntBase): ...

# error: [invalid-generic-class] "Inconsistent type arguments: class cannot inherit from both `Base[str]` and `Base[int]`"
class Conflicting(Combined, Base[str]): ...
class Compatible(Combined, Base[int]): ...
class Inherited(Conflicting): ...
```

Classes constructed with `type()` also account for every inherited specialization.

```py
class StrBase(Base[str]): ...

# error: [invalid-generic-class] "Inconsistent type arguments: class cannot inherit from both `Base[str]` and `Base[int]`"
Dynamic = type("Dynamic", (Combined, StrBase), {})
```

## Inconsistent type arguments through partially gradual ancestors

Each non-dynamic type argument constrains later inheritance paths independently. An `Any` in one
position does not hide a conflict between concrete arguments contributed by other paths.

```py
from typing import Any, Generic, TypeVar

T = TypeVar("T")
U = TypeVar("U")

class Base(Generic[T, U]): ...
class First(Base[int, Any]): ...
class Second(Base[Any, str]): ...
class Combined(First, Second): ...
class Compatible(Combined, Base[int, str]): ...

# error: [invalid-generic-class] "Inconsistent type arguments: class cannot inherit from both `Base[int, bytes]` and `Base[Any, str]`"
class Conflicting(Combined, Base[int, bytes]): ...

# error: [invalid-generic-class] "Inconsistent type arguments: class cannot inherit from both `Base[bytes, str]` and `Base[int, Any]`"
class OtherConflict(Combined, Base[bytes, str]): ...
class Inherited(Conflicting): ...
```

With three direct bases, the diagnostic identifies `First` and the third base as the sources of
conflicting arguments. `Second` leaves the first type argument unconstrained.

```py
# snapshot: invalid-generic-class
class Mixed(First, Second, Base[bytes, str]): ...
```

```snapshot
error[invalid-generic-class]: Inconsistent type arguments for `Base` among class bases
  --> src/mdtest_snippet.py:19:7
   |
19 | class Mixed(First, Second, Base[bytes, str]): ...
   |       ^^^^^^-----^^^^^^^^^^----------------^
   |             |              |
   |             |              Later class base is `Base[bytes, str]`
   |             Earlier class base inherits from `Base[int, Any]`
```

Reversing the paths preserves both constraints. Each diagnostic identifies the base that supplied
the conflicting argument.

```py
class Reversed(Second, First): ...
class ReversedCompatible(Reversed, Base[int, str]): ...

# error: [invalid-generic-class] "Inconsistent type arguments: class cannot inherit from both `Base[bytes, str]` and `Base[int, Any]`"
class ReversedConflict(Reversed, Base[bytes, str]): ...
```

The same constraints apply when another path contributes a more specialized version of an ancestor.

```py
class Specific(Base[int, str]): ...
class Right(Specific, Base[int, Any]): ...
class Diamond(First, Right): ...

# error: [invalid-generic-class] "Inconsistent type arguments: class cannot inherit from both `Base[int, bytes]` and `Base[int, str]`"
class DiamondConflict(Diamond, Base[int, bytes]): ...
```

Classes constructed with `type()` also preserve constraints from partially gradual ancestors.

```py
class BytesBase(Base[int, bytes]): ...

# error: [invalid-generic-class] "Inconsistent type arguments: class cannot inherit from both `Base[int, bytes]` and `Base[Any, str]`"
Dynamic = type("Dynamic", (Combined, BytesBase), {})
```

## Specializing generic classes explicitly

The type parameter can be specified explicitly:

```py
from typing_extensions import Generic, Literal, TypeVar

T = TypeVar("T")

class C(Generic[T]):
    x: T

reveal_type(C[int]())  # revealed: C[int]
reveal_type(C[Literal[5]]())  # revealed: C[Literal[5]]
```

The specialization must match the generic types:

```py
# snapshot: invalid-type-arguments
reveal_type(C[int, int]())  # revealed: C[Unknown]
```

```snapshot
error[invalid-type-arguments]: Too many type arguments to class `C`: expected 1, got 2
  --> src/mdtest_snippet.py:11:20
   |
11 | reveal_type(C[int, int]())  # revealed: C[Unknown]
   |                    ^^^
```

If the type variable has an upper bound, the specialized type must satisfy that bound:

```py
from typing import Union

BoundedT = TypeVar("BoundedT", bound=int)
BoundedByUnionT = TypeVar("BoundedByUnionT", bound=Union[int, str])

class Bounded(Generic[BoundedT]): ...
class BoundedByUnion(Generic[BoundedByUnionT]): ...
class IntSubclass(int): ...

reveal_type(Bounded[int]())  # revealed: Bounded[int]
reveal_type(Bounded[IntSubclass]())  # revealed: Bounded[IntSubclass]

# snapshot: invalid-type-arguments
reveal_type(Bounded[str]())  # revealed: Bounded[Unknown]

# snapshot: invalid-type-arguments
reveal_type(Bounded[int | str]())  # revealed: Bounded[Unknown]

reveal_type(BoundedByUnion[int]())  # revealed: BoundedByUnion[int]
reveal_type(BoundedByUnion[IntSubclass]())  # revealed: BoundedByUnion[IntSubclass]
reveal_type(BoundedByUnion[str]())  # revealed: BoundedByUnion[str]
reveal_type(BoundedByUnion[int | str]())  # revealed: BoundedByUnion[int | str]
```

```snapshot
error[invalid-type-arguments]: Type `str` is not assignable to upper bound `int` of type variable `BoundedT@Bounded`
  --> src/mdtest_snippet.py:25:21
   |
25 | reveal_type(Bounded[str]())  # revealed: Bounded[Unknown]
   |                     ^^^
   |
  ::: src/mdtest_snippet.py:14:1
   |
14 | BoundedT = TypeVar("BoundedT", bound=int)
   | -------- Type variable defined here

error[invalid-type-arguments]: Type `int | str` is not assignable to upper bound `int` of type variable `BoundedT@Bounded`
  --> src/mdtest_snippet.py:28:21
   |
28 | reveal_type(Bounded[int | str]())  # revealed: Bounded[Unknown]
   |                     ^^^^^^^^^
   |
  ::: src/mdtest_snippet.py:14:1
   |
14 | BoundedT = TypeVar("BoundedT", bound=int)
   | -------- Type variable defined here
info: element `str` of union `int | str` is not assignable to `int`
```

If the type variable is constrained, the specialized type must satisfy those constraints:

```py
ConstrainedT = TypeVar("ConstrainedT", int, str)

class Constrained(Generic[ConstrainedT]): ...

reveal_type(Constrained[int]())  # revealed: Constrained[int]

# snapshot: invalid-type-arguments
reveal_type(Constrained[IntSubclass]())  # revealed: Constrained[Unknown]

reveal_type(Constrained[str]())  # revealed: Constrained[str]

# error: [invalid-type-arguments] "Type `int | str` does not satisfy constraints `int`, `str` of type variable `ConstrainedT@Constrained`"
reveal_type(Constrained[int | str]())  # revealed: Constrained[Unknown]

# snapshot: invalid-type-arguments
reveal_type(Constrained[object]())  # revealed: Constrained[Unknown]
```

```snapshot
error[invalid-type-arguments]: Type `IntSubclass` does not satisfy constraints `int`, `str` of type variable `ConstrainedT@Constrained`
  --> src/mdtest_snippet.py:41:25
   |
41 | reveal_type(Constrained[IntSubclass]())  # revealed: Constrained[Unknown]
   |                         ^^^^^^^^^^^
   |
  ::: src/mdtest_snippet.py:34:1
   |
34 | ConstrainedT = TypeVar("ConstrainedT", int, str)
   | ------------ Type variable defined here
info: A constrained type variable must be specialized to exactly one of its constraints, not to a subtype or a union of them

error[invalid-type-arguments]: Type `object` does not satisfy constraints `int`, `str` of type variable `ConstrainedT@Constrained`
  --> src/mdtest_snippet.py:49:25
   |
49 | reveal_type(Constrained[object]())  # revealed: Constrained[Unknown]
   |                         ^^^^^^
   |
  ::: src/mdtest_snippet.py:34:1
   |
34 | ConstrainedT = TypeVar("ConstrainedT", int, str)
   | ------------ Type variable defined here
```

A constrained type variable can only be specialized to exactly one of its constraints, not to a
subtype of one. A gradual type argument is accepted if a constraint is assignable to it and it is
assignable to that constraint:

```py
from typing import Any, Literal, NewType
from typing_extensions import Never

ExactT = TypeVar("ExactT", int, str)
GradualT = TypeVar("GradualT", tuple[Any, ...], str)

class Exact(Generic[ExactT]): ...
class GradualConstraint(Generic[GradualT]): ...
class TupleSubclass(tuple[int, ...]): ...

# error: [invalid-type-arguments] "Type `bool` does not satisfy constraints `int`, `str` of type variable `ExactT@Exact`"
reveal_type(Exact[bool]())  # revealed: Exact[Unknown]

StrNewType = NewType("StrNewType", str)

# error: [invalid-type-arguments] "Type `StrNewType` does not satisfy constraints `int`, `str` of type variable `ExactT@Exact`"
reveal_type(Exact[StrNewType]())  # revealed: Exact[Unknown]

# error: [invalid-type-arguments] "Type `Literal["a"]` does not satisfy constraints `int`, `str` of type variable `ExactT@Exact`"
reveal_type(Exact[Literal["a"]]())  # revealed: Exact[Unknown]

# error: [invalid-type-arguments] "Type `Never` does not satisfy constraints `int`, `str` of type variable `ExactT@Exact`"
reveal_type(Exact[Never]())  # revealed: Exact[Unknown]

reveal_type(Exact[Any]())  # revealed: Exact[Any]
reveal_type(GradualConstraint[tuple[int, ...]]())  # revealed: GradualConstraint[tuple[int, ...]]

# error: [invalid-type-arguments] "Type `TupleSubclass` does not satisfy constraints `tuple[Any, ...]`, `str` of type variable `GradualT@GradualConstraint`"
reveal_type(GradualConstraint[TupleSubclass]())  # revealed: GradualConstraint[Unknown]
```

A type variable is a valid type argument if each of its own constraints is one of the constraints. A
bounded type variable is not, since it can be specialized to a subtype of its bound:

```py
SameConstraintsT = TypeVar("SameConstraintsT", str, int)
SubtypeConstraintT = TypeVar("SubtypeConstraintT", bool, str)
BoundedStrT = TypeVar("BoundedStrT", bound=str)

def same_constraints(x: Exact[SameConstraintsT]) -> None:
    reveal_type(x)  # revealed: Exact[SameConstraintsT@same_constraints]

# error: [invalid-type-arguments] "Type `SubtypeConstraintT@subtype_constraint` does not satisfy constraints `int`, `str` of type variable `ExactT@Exact`"
def subtype_constraint(x: Exact[SubtypeConstraintT]) -> None: ...

# error: [invalid-type-arguments] "Type `BoundedStrT@bounded` does not satisfy constraints `int`, `str` of type variable `ExactT@Exact`"
def bounded(x: Exact[BoundedStrT]) -> None: ...

WiderConstraintsT = TypeVar("WiderConstraintsT", int, str, bytes)

# error: [invalid-type-arguments] "Type `WiderConstraintsT@wider_constraints` does not satisfy constraints `int`, `str` of type variable `ExactT@Exact`"
def wider_constraints(x: Exact[WiderConstraintsT]) -> None: ...

WideT = TypeVar("WideT", int, str, bytes)

class Wide(Generic[WideT]): ...

def fewer_constraints(x: Wide[SameConstraintsT]) -> None:
    reveal_type(x)  # revealed: Wide[SameConstraintsT@fewer_constraints]
```

In a `@final` class, `Self` can only be the class itself, so it is checked like the class. In other
classes, `Self` can be a subclass:

```py
from typing import Self, final

@final
class Closed:
    def method(self, x: "ClosedOrStr[Self]") -> None:
        reveal_type(x)  # revealed: ClosedOrStr[Self@method]

class Open:
    # error: [invalid-type-arguments] "Type `Self@method` does not satisfy constraints `Open`, `str` of type variable `OpenOrStrT@OpenOrStr`"
    def method(self, x: "OpenOrStr[Self]") -> None: ...

ClosedOrStrT = TypeVar("ClosedOrStrT", Closed, str)
OpenOrStrT = TypeVar("OpenOrStrT", Open, str)

class ClosedOrStr(Generic[ClosedOrStrT]): ...
class OpenOrStr(Generic[OpenOrStrT]): ...
```

A type variable passed through a transparent type alias is checked like the type variable itself:

```py
from typing_extensions import TypeAliasType

X = TypeVar("X")
Identity = TypeAliasType("Identity", X, type_params=(X,))

def through_alias(x: Exact[Identity[SameConstraintsT]]) -> None:
    reveal_type(x)  # revealed: Exact[Identity[SameConstraintsT@through_alias]]
```

Type variables are also found through aliases nested inside the argument:

```py
OverlapT = TypeVar("OverlapT", int, int | str)

class Overlap(Generic[OverlapT]): ...

def aliased_union(x: Overlap[int | Identity[SameConstraintsT]]) -> None:
    reveal_type(x)  # revealed: Overlap[int | Identity[SameConstraintsT@aliased_union]]

class Outer(Generic[SameConstraintsT]):
    Captured = TypeAliasType("Captured", SameConstraintsT)

    def method(self, x: Overlap[int | Captured]) -> None:
        reveal_type(x)  # revealed: Overlap[int | Captured]
```

So can the members of a protocol or a `TypedDict`, which are only checked against the union of the
constraints:

```py
from typing import Protocol, TypedDict
from typing_extensions import ReadOnly

V = TypeVar("V")
VCo = TypeVar("VCo", covariant=True)

class Readable(Protocol[VCo]):
    def get(self) -> VCo: ...

class ReadableDict(TypedDict, Generic[V]):
    value: ReadOnly[V]

ProtocolBoxT = TypeVar("ProtocolBoxT", Readable[int], Readable[int | str])
DictBoxT = TypeVar("DictBoxT", ReadableDict[int], ReadableDict[int | str])
MetaBoxT = TypeVar("MetaBoxT", type[Readable[int]], type[Readable[int | str]])

class ProtocolBox(Generic[ProtocolBoxT]): ...
class DictBox(Generic[DictBoxT]): ...
class MetaBox(Generic[MetaBoxT]): ...

def members(u: SameConstraintsT) -> None:
    class CapturedProtocol(Protocol):
        def get(self) -> int | SameConstraintsT: ...

    class CapturedDict(TypedDict):
        value: ReadOnly[int | SameConstraintsT]

    def protocol(x: ProtocolBox[CapturedProtocol]) -> None:
        reveal_type(x)  # revealed: ProtocolBox[CapturedProtocol]

    def typed_dict(x: DictBox[CapturedDict]) -> None:
        reveal_type(x)  # revealed: DictBox[CapturedDict]

    def protocol_class(x: MetaBox[type[CapturedProtocol]]) -> None:
        reveal_type(x)  # revealed: MetaBox[type[CapturedProtocol]]
```

If the type variable has a default, it can be omitted:

```py
WithDefaultU = TypeVar("WithDefaultU", default=int)

class WithDefault(Generic[T, WithDefaultU]): ...

reveal_type(WithDefault[str, str]())  # revealed: WithDefault[str, str]
reveal_type(WithDefault[str]())  # revealed: WithDefault[str, int]

# snapshot: invalid-type-arguments
reveal_type(WithDefault[str, str, str]())  # revealed: WithDefault[Unknown, Unknown]
```

```snapshot
error[invalid-type-arguments]: Too many type arguments to class `WithDefault`: expected between 1 and 2, got 3
   --> src/mdtest_snippet.py:181:35
    |
181 | reveal_type(WithDefault[str, str, str]())  # revealed: WithDefault[Unknown, Unknown]
    |                                   ^^^
```

Type variable defaults can reference earlier type variables, but not later ones:

```py
from typing_extensions import TypeVar, Generic

WithDefaultT1 = TypeVar("WithDefaultT1", default=int)
WithDefaultT2 = TypeVar("WithDefaultT2", default=WithDefaultT1)

# This is fine: WithDefaultT2's default references WithDefaultT1, which comes before it
class GoodOrder(Generic[WithDefaultT1, WithDefaultT2]): ...

# snapshot: invalid-generic-class
class BadOrder(Generic[WithDefaultT2, WithDefaultT1]): ...

WithDefaultU2 = TypeVar("WithDefaultU2", default=int)

# snapshot: invalid-generic-class
class AlsoBadOrder(Generic[WithDefaultT2, WithDefaultT1, WithDefaultU2]): ...
```

```snapshot
error[invalid-generic-class]: Default of `WithDefaultT2` cannot reference later type parameter `WithDefaultT1`
   --> src/mdtest_snippet.py:191:7
    |
191 | class BadOrder(Generic[WithDefaultT2, WithDefaultT1]): ...
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
   ::: src/mdtest_snippet.py:184:1
    |
184 | WithDefaultT1 = TypeVar("WithDefaultT1", default=int)
    | ----------------------------------------------------- `WithDefaultT1` defined here
185 | WithDefaultT2 = TypeVar("WithDefaultT2", default=WithDefaultT1)
    | --------------------------------------------------------------- `WithDefaultT2` defined here

error[invalid-generic-class]: Default of `WithDefaultT2` cannot reference later type parameter `WithDefaultT1`
   --> src/mdtest_snippet.py:196:7
    |
196 | class AlsoBadOrder(Generic[WithDefaultT2, WithDefaultT1, WithDefaultU2]): ...
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
   ::: src/mdtest_snippet.py:184:1
    |
184 | WithDefaultT1 = TypeVar("WithDefaultT1", default=int)
    | ----------------------------------------------------- `WithDefaultT1` defined here
185 | WithDefaultT2 = TypeVar("WithDefaultT2", default=WithDefaultT1)
    | --------------------------------------------------------------- `WithDefaultT2` defined here
```

A type variable default cannot reference a type variable that is not a type parameter of the class:

```py
from typing_extensions import TypeVar, Generic

StartT = TypeVar("StartT", default=int)
StopT = TypeVar("StopT", default=StartT)
StepT = TypeVar("StepT", default=int | None)
Start2T = TypeVar("Start2T", default="StopT")
Stop2T = TypeVar("Stop2T", default=int)

# snapshot: invalid-generic-class
class Bad(Generic[Start2T, Stop2T, StepT]): ...
```

```snapshot
error[invalid-generic-class]: Default of `Start2T` cannot reference out-of-scope type variable `StopT`
   --> src/mdtest_snippet.py:206:7
    |
206 | class Bad(Generic[Start2T, Stop2T, StepT]): ...
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
   ::: src/mdtest_snippet.py:202:1
    |
202 | Start2T = TypeVar("Start2T", default="StopT")
    | --------------------------------------------- `Start2T` defined here
```

## Specializing generic class objects from context

A `type[...]` annotation informs the specialization of a bare generic class, taking precedence over
any type variable defaults:

```py
from typing_extensions import Generic, TypeVar

T = TypeVar("T", default=int)

class C(Generic[T]): ...

defaulted_factory: type[C[str]] = C
reveal_type(defaulted_factory())  # revealed: C[str]
```

The context can also refer to a type variable of an enclosing class:

```py
class Box(Generic[T]):
    value: T

    def factory(self) -> "type[Box[T]]":
        return Box  # ok

class Connection(Generic[T]):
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
def value(factory: type[Box[T]]) -> T:
    return factory().value

reveal_type(value(Box))  # revealed: int
```

## Aliases of unsubscripted generic classes

An implicit alias preserves the generic class object. A PEP 613 alias uses the class's default
specialization, including when that alias is assigned to another name:

```py
from typing_extensions import Generic, TypeAlias, TypeVar

T = TypeVar("T", default=str)

class Box(Generic[T]): ...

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
from typing_extensions import Protocol, Self, TypeVar

T = TypeVar("T")

class P(Protocol[T]):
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
from typing_extensions import Generic, TypeVar

U = TypeVar("U", default=str)

@final
class P(Generic[U]): ...

T = TypeVar("T", bound=P[str])

def create(cls: type[T]) -> int:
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
from typing import Protocol, TypeVar, final

@final
class P(Protocol):
    value: int

class Impl:
    value: int

T = TypeVar("T", bound=Impl)

def create(cls: type[T]) -> int:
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
from typing import Protocol, TypeVar, final
from ty_extensions._internal import TypeOf

U = TypeVar("U")

@final
class P(Protocol[U]):
    value: U

class Impl:
    value: int

T = TypeVar("T", bound=Impl)

def as_protocol_class(cls: type[T]) -> TypeOf[P[int]]:
    return cls  # error: [invalid-explicit-return]
```

## Narrowing class objects against a final TypedDict

Two TypedDicts can have compatible fields without being the same class object. Excluding one class
leaves the other reachable.

```py
from typing import TypeVar, TypedDict, final

@final
class Shape(TypedDict):
    value: int

class Other(TypedDict):
    value: int

T = TypeVar("T", bound=Other)

def create(cls: type[T]) -> int:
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
from typing import Generic, TypeVar, TypedDict, final
from ty_extensions._internal import TypeOf

U = TypeVar("U")

@final
class Shape(TypedDict, Generic[U]):
    value: U

class Other(TypedDict):
    value: int

T = TypeVar("T", bound=Other)

def as_shape_class(cls: type[T]) -> TypeOf[Shape[int]]:
    return cls  # error: [invalid-explicit-return]
```

## A subclass of a fully specialized generic is not generic

A subclass is generic only if its bases leave at least one type variable unspecialized. Omitting a
type variable that has a default fully specializes the base, so the subclass cannot be specialized
again.

```py
from typing_extensions import Generic, TypeVar

T = TypeVar("T")
DefaultT = TypeVar("DefaultT", default=str)

class Base(Generic[T, DefaultT]): ...
class GenericSubclass(Base[int, DefaultT]): ...
class NonGenericSubclass(Base[int]): ...

reveal_type(GenericSubclass[bytes]())  # revealed: GenericSubclass[bytes]

# error: [not-subscriptable] "Cannot specialize non-generic class `NonGenericSubclass`"
NonGenericSubclass[bytes]
```

## Diagnostics for bad specializations

We show the user where the type variable was defined if a specialization is given that doesn't
satisfy the type variable's upper bound or constraints:

`library.py`:

```py
from typing import TypeVar, Generic

T = TypeVar("T", bound=str)
U = TypeVar("U", int, bytes)

class Bounded(Generic[T]):
    x: T

class Constrained(Generic[U]):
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
 ::: src/library.py:3:1
  |
3 | T = TypeVar("T", bound=str)
  | - Type variable defined here

error[invalid-type-arguments]: Type `str` does not satisfy constraints `int`, `bytes` of type variable `U@Constrained`
 --> src/main.py:4:16
  |
4 | y: Constrained[str]  # snapshot: invalid-type-arguments
  |                ^^^
  |
 ::: src/library.py:4:1
  |
4 | U = TypeVar("U", int, bytes)
  | - Type variable defined here
```

## Inferring generic class parameters

We can infer the type parameter from a type context:

```py
from typing_extensions import Generic, TypeVar

T = TypeVar("T")

class C(Generic[T]):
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
DefaultT = TypeVar("DefaultT", default=int)

class D(Generic[DefaultT]): ...

reveal_type(D())  # revealed: D[int]
```

If a typevar does not provide a default, we use `Unknown`:

```py
reveal_type(C())  # revealed: C[Unknown]
```

## Inferring generic class parameters from bounded receivers

The nominal specialization of a generic class can be inferred from the upper bound of `Self`:

```py
from typing_extensions import Generic, TypeVar

T = TypeVar("T", default=None, covariant=True)

class Box(Generic[T]):
    def get(self) -> T:
        reveal_type(read(self))  # revealed: T@Box
        reveal_type(identity(self))  # revealed: Self@get
        return read(self)

def read(box: Box[T]) -> T:
    raise NotImplementedError

def identity(value: T) -> T:
    return value
```

The same applies to a type variable with an explicit upper bound:

```py
S = TypeVar("S", bound=Box[int])

def _(box: S) -> None:
    reveal_type(read(box))  # revealed: int
    reveal_type(identity(box))  # revealed: S@_
```

The specialization inferred from the bound cannot violate the bounds of a constrained type variable:

```py
ConstrainedT = TypeVar("ConstrainedT", int, str)

def combine(box: Box[ConstrainedT], value: ConstrainedT) -> ConstrainedT:
    return value

def _(box: S) -> None:
    reveal_type(combine(box, 1))  # revealed: int
    # error: [invalid-argument-type] "does not satisfy constraints"
    combine(box, "")
```

A type variable cannot be substituted for its bound in non-covariant position:

```py
ContravariantT = TypeVar("ContravariantT", contravariant=True)

class Consumer(Generic[ContravariantT]):
    def consume(self, value: ContravariantT) -> None: ...

def accept_list(boxes: list[Box[T]]) -> None: ...
def accept_consumer(consumer: Consumer[Box[T]]) -> None: ...
def _(boxes: list[S], consumer: Consumer[S]) -> None:
    accept_list(boxes)  # error: [invalid-argument-type]
    accept_consumer(consumer)  # error: [invalid-argument-type]
```

## Constructor receivers preserve bounds and constraints

An empty call supplies no concrete type for `S`, but its upper bound still constrains the items.

```py
from typing import Generic, TypeVar

T = TypeVar("T")
S = TypeVar("S", bound=int)

class Bucket(Generic[T]):
    items: tuple[T, ...]

    def __init__(self: "Bucket[S]", *items: S) -> None:
        self.items = items

empty = Bucket()
integers: tuple[int, ...] = empty.items
strings: tuple[str, ...] = empty.items  # error: [invalid-assignment]
reveal_type(Bucket(1, 2))  # revealed: Bucket[int]
```

The constructor narrows the class's three allowed types to `int` and `str`.

```py
Allowed = TypeVar("Allowed", int, str, bytes)
Accepted = TypeVar("Accepted", int, str)

class Choice(Generic[Allowed]):
    value: Allowed

    def __init__(self: "Choice[Accepted]") -> None: ...

value = Choice().value
valid: int | str = value
invalid: bytes = value  # error: [invalid-assignment]
```

## Inferring a narrower type through a covariant constructor receiver

When a constructor's `self` annotation relates a class typevar to a method typevar, an upper bound
on the method typevar can also limit the class typevar. We should still infer a narrower type from
the arguments to the constructor.

```py
from typing import Generic, TypeVar

S = TypeVar("S", bound=BaseException, covariant=True)
T = TypeVar("T", bound=Exception)

class Failure(Generic[S]):
    def __init__(self: "Failure[T]", error: T) -> None: ...

# The receiver gives us S ≤ T, and T is bounded by Exception. Choosing Exception
# for S would force T = Exception too, even though the argument lets us choose
# ValueError for both.
# revealed: Failure[ValueError]
reveal_type(Failure(ValueError()))
```

The same applies when we infer the upper bound from a callback's parameter type.

```py
from collections.abc import Callable

V = TypeVar("V", covariant=True)
U = TypeVar("U")

class HandledFailure(Generic[V]):
    def __init__(self: "HandledFailure[U]", error: U, handle: Callable[[U], None]) -> None: ...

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
from typing_extensions import Generic, TypeVar
from ty_extensions._internal import generic_context, into_regular_callable

T = TypeVar("T")

class C(Generic[T]):
    def __new__(cls, x: T) -> "C[T]":
        return object.__new__(cls)

# revealed: ty_extensions._internal.GenericContext[T@C]
reveal_type(generic_context(C))
# revealed: ty_extensions._internal.GenericContext[T@C]
reveal_type(generic_context(into_regular_callable(C)))

reveal_type(C(1))  # revealed: C[int]

# error: [invalid-assignment] "Object of type `C[str]` is not assignable to `C[int]`"
wrong_innards: C[int] = C("five")
```

An explicit `cls: type[Self]` annotation does not affect the inferred type:

```py
from typing_extensions import Self

class Explicit(Generic[T]):
    def __new__(cls: type[Self], x: T) -> "Explicit[T]":
        return object.__new__(cls)

reveal_type(Explicit(1))  # revealed: Explicit[int]
```

### `__init__` only

```py
from typing_extensions import Generic, TypeVar
from ty_extensions._internal import generic_context, into_regular_callable

T = TypeVar("T")

class C(Generic[T]):
    def __init__(self, x: T) -> None: ...

# revealed: ty_extensions._internal.GenericContext[T@C]
reveal_type(generic_context(C))
# revealed: ty_extensions._internal.GenericContext[T@C]
reveal_type(generic_context(into_regular_callable(C)))

reveal_type(C(1))  # revealed: C[int]

# error: [invalid-assignment] "Object of type `C[str]` is not assignable to `C[int]`"
wrong_innards: C[int] = C("five")
```

An explicit `self: Self` annotation does not affect the inferred type:

```py
from typing_extensions import Self

class Explicit(Generic[T]):
    def __init__(self: Self, x: T) -> None: ...

reveal_type(Explicit(1))  # revealed: Explicit[int]
```

### Constrained constructor inference uses argument evidence

Constructor arguments should select the narrowest compatible declared constraint. A string argument
therefore specializes `NameAttribute` to `str`, not the broader `object` constraint.

```py
from typing_extensions import Generic, TypeVar

T = TypeVar("T", object, str, covariant=True)

class NameAttribute(Generic[T]):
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
from typing_extensions import Generic, TypeVar

T = TypeVar("T")

class C(Generic[T]):
    def __init__(self, value: T) -> None:
        reveal_type(C(value))  # revealed: C[T@C]

        # error: [invalid-assignment] "Object of type `C[T@C]` is not assignable to `C[int]`"
        invalid: C[int] = C(value)
```

### Constructing with an intersection-bounded type variable

A constructor call preserves an enclosing type variable even when its upper bound is an
intersection, including when passing `self` to a parameter annotated with `Self`. Constructor
arguments must still satisfy their bounds.

```py
from typing_extensions import Generic, Self, TypeVar
from ty_extensions import Intersection

class A: ...
class B: ...

T = TypeVar("T", bound=Intersection[A, B])

class Box(Generic[T]):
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
from typing_extensions import Generic, NamedTuple, TypeVar

T = TypeVar("T", bound=NamedTuple)

class Box(Generic[T]):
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
from typing_extensions import Generic, NamedTuple, Self, TypeVar

T = TypeVar("T", bound=NamedTuple)

class Box(Generic[T]):
    def __init__(self, value: T, other: Self | None = None) -> None:
        if other is None:
            reveal_type(Box(value, self))  # revealed: Box[T@Box]
```

### Inferring through a `Self`-annotated constructor parameter

When ty accepts arguments that require different specializations of an invariant class, it should
infer a specialization covering both. The `Self`-annotated template contributes `int` alongside the
direct argument, whether that argument is gradual or static.

```py
from typing import Any
from typing_extensions import Generic, Self, TypeVar

T = TypeVar("T")

class Box(Generic[T]):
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
from typing_extensions import Generic, Self, TypeVar

T = TypeVar("T")

class Box(Generic[T]):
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
from typing_extensions import Generic, Self, TypeVar

T = TypeVar("T")
U = TypeVar("U")

class Box(Generic[T, U]):
    def __init__(self, value: T, receiver: U) -> None:
        reveal_type(Box[T, Self](value, self))  # revealed: Box[T@Box, Self@__init__]

    def wrap(self, value: T) -> "Box[T, Self]":
        result = Box[T, Self](value, self)
        reveal_type(result)  # revealed: Box[T@Box, Self@wrap]
        return result

    def wrong_wrap(self, value: T) -> "Box[T, T]":
        return Box[T, Self](value, self)  # error: [invalid-explicit-return]
```

### Constructing through a classmethod receiver

A constructor call through a classmethod receiver keeps an enclosing `TypeVarTuple` when checking
the constructor arguments. In particular, freshening the constructor must not replace the
`TypeVarTuple` in the receiver with `Unknown`.

```toml
[environment]
python-version = "3.11"
```

```py
from __future__ import annotations

from typing import Generic, TypeVarTuple

Ts = TypeVarTuple("Ts")

class Thunk(Generic[*Ts]):
    def __init__(self, state: Unresolved[*Ts] | None) -> None: ...
    @classmethod
    def make(cls, *values: *Ts) -> Thunk[*Ts]:
        return cls(Unresolved(values))

class Unresolved(Generic[*Ts]):
    def __init__(self, values: tuple[*Ts]) -> None: ...
```

### Many invariant parameters with dynamic bounds

Treating unrelated classes with `Any` in their MRO as transitive pivots caused inference time to
grow combinatorially in [ty#3607](https://github.com/astral-sh/ty/issues/3607).

```py
from typing import Any, Generic, TypeVar

T1 = TypeVar("T1")
T2 = TypeVar("T2")
T3 = TypeVar("T3")
T4 = TypeVar("T4")
T5 = TypeVar("T5")
T6 = TypeVar("T6")

class C(Generic[T1, T2, T3, T4, T5, T6]): ...

class W(Generic[T1, T2, T3, T4, T5, T6]):
    def __init__(self, value: C[T1, T2, T3, T4, T5, T6]) -> None: ...

class A1(Any): ...
class A2(Any): ...
class A3(Any): ...
class A4(Any): ...
class A5(Any): ...
class A6(Any): ...

reveal_type(W(C[A1, A2, A3, A4, A5, A6]()))  # revealed: W[A1, A2, A3, A4, A5, A6]
```

### Identical `__new__` and `__init__` signatures

```py
from typing_extensions import Generic, TypeVar
from ty_extensions._internal import generic_context, into_regular_callable

T = TypeVar("T")

class C(Generic[T]):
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
from typing_extensions import Generic, TypeVar
from ty_extensions._internal import generic_context, into_regular_callable

T = TypeVar("T")

class C(Generic[T]):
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

class D(Generic[T]):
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
from typing import Generic, TypeVar

T = TypeVar("T")
U = TypeVar("U")

class Pair(Generic[T, U]):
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
from typing_extensions import Any, Generic, Self, TypeVar

T = TypeVar("T", default=str)

class Base:
    def __new__(cls, *args: Any, **kwargs: Any) -> Self:
        return super().__new__(cls)

class C(Base, Generic[T]):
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
class Direct(Generic[T]):
    def __new__(cls, *args: Any, **kwargs: Any) -> "Direct[T]":
        return super().__new__(cls)

    def __init__(self, value: T | None = None) -> None: ...

reveal_type(Direct(int()))  # revealed: Direct[int]
reveal_type(Direct())  # revealed: Direct[str]
```

An explicitly annotated `self` can infer the class's type argument through a method type variable:

```py
V = TypeVar("V")

class ExplicitSelf(Base, Generic[T]):
    def __init__(self: "ExplicitSelf[V]", value: V) -> None: ...

reveal_type(ExplicitSelf(int()))  # revealed: ExplicitSelf[int]
```

Each method can solve different type variables. A default that references another type variable uses
that variable's inferred type:

```py
U = TypeVar("U", default=T)

class Pair(Generic[T, U]):
    def __new__(cls, first: T, second: object = None) -> Self:
        return super().__new__(cls)

    def __init__(self, first: object, second: U | None = None) -> None: ...

reveal_type(Pair(int(), bytes()))  # revealed: Pair[int, bytes]
reveal_type(Pair(int()))  # revealed: Pair[int, int]
```

When both methods infer a type, we combine their results even if one happens to equal the default:

```py
class Both(Generic[T]):
    def __new__(cls, first: T, second: object) -> Self:
        return super().__new__(cls)

    def __init__(self, first: object, second: T) -> None: ...

reveal_type(Both(str(), int()))  # revealed: Both[str | int]

def inferred_unknown(unknown: Unknown):
    reveal_type(Both(unknown, int()))  # revealed: Both[Unknown | int]
    reveal_type(Both(int(), unknown))  # revealed: Both[int | Unknown]
```

### Both present, `__new__` inherited from a generic base class

If either method comes from a generic base class, we don't currently use its inferred specialization
to specialize the class.

```py
from typing_extensions import Generic, TypeVar, Self
from ty_extensions._internal import generic_context, into_regular_callable

T = TypeVar("T")
U = TypeVar("U")
V = TypeVar("V")

class C(Generic[T, U]):
    def __new__(cls, *args, **kwargs) -> Self:
        return object.__new__(cls)

class D(C[V, int]):
    def __init__(self, x: V) -> None: ...

# revealed: ty_extensions._internal.GenericContext[V@D]
reveal_type(generic_context(D))
# revealed: ty_extensions._internal.GenericContext[V@D]
reveal_type(generic_context(into_regular_callable(D)))

reveal_type(D(1))  # revealed: D[int]
```

Through `super(D, D)`, the inherited `__new__` infers the specialization from its `cls` argument.

```py
reveal_type(super(D, D).__new__(D[str]))  # revealed: D[str]
```

### Generic class inherits `__init__` from generic base class

```py
from typing_extensions import Generic, TypeVar
from ty_extensions._internal import generic_context, into_regular_callable

T = TypeVar("T")
U = TypeVar("U")

class C(Generic[T, U]):
    def __init__(self, t: T, u: U) -> None: ...

class D(C[T, U]):
    pass

# revealed: ty_extensions._internal.GenericContext[T@D, U@D]
reveal_type(generic_context(D))
# revealed: ty_extensions._internal.GenericContext[T@D, U@D]
reveal_type(generic_context(into_regular_callable(D)))

reveal_type(C(1, "str"))  # revealed: C[int, str]
reveal_type(D(1, "str"))  # revealed: D[int, str]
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
class Child(D[T, str]):
    @classmethod
    def initialize(cls, child: "Child[T]") -> None:
        super().__init__(child, 1, "value")  # error: [invalid-argument-type] "Expected `T@Child`"
```

### Generic class inherits `__init__` from `dict`

This is a specific example of the above, since it was reported specifically by a user.

```py
from typing_extensions import Generic, TypeVar
from ty_extensions._internal import generic_context, into_regular_callable

T = TypeVar("T")
U = TypeVar("U")

class D(dict[T, U]):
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
from typing_extensions import Generic, TypeVar
from ty_extensions._internal import generic_context, into_regular_callable

T = TypeVar("T")
U = TypeVar("U")

class C(tuple[T, U]): ...

# revealed: ty_extensions._internal.GenericContext[T@C, U@C]
reveal_type(generic_context(C))
# revealed: ty_extensions._internal.GenericContext[T@C, U@C]
reveal_type(generic_context(into_regular_callable(C)))

reveal_type(C((1, 2)))  # revealed: C[int, int]
```

### Upcasting a `tuple` to its `Sequence` supertype

This test is taken from the
[typing spec conformance suite](https://github.com/python/typing/blob/c141cdfb9d7085c1aafa76726c8ce08362837e8b/conformance/tests/tuples_type_compat.py#L133-L153)

```toml
[environment]
python-version = "3.11"
```

```py
from typing_extensions import TypeVar, Sequence, Never

T = TypeVar("T")

def test_seq(x: Sequence[T]) -> Sequence[T]:
    return x

def func8(t1: tuple[complex, list[int]], t2: tuple[int, *tuple[str, ...]], t3: tuple[()]):
    reveal_type(test_seq(t1))  # revealed: Sequence[complex | list[int]]
    reveal_type(test_seq(t2))  # revealed: Sequence[int | str]
    reveal_type(test_seq(t3))  # revealed: Sequence[Never]
```

### `__init__` is itself generic

```py
from typing_extensions import Generic, TypeVar
from ty_extensions._internal import generic_context, into_regular_callable

S = TypeVar("S")
T = TypeVar("T")

class C(Generic[T]):
    def __init__(self, x: T, y: S) -> None: ...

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
from typing import Generic, TypeVar

T = TypeVar("T")
A = TypeVar("A")
B = TypeVar("B")

class Box(Generic[T]):
    value: T

    def __init__(self: "Box[A | B]", left: "Box[A]", right: "Box[B]") -> None: ...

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
U = TypeVar("U")

def forward(left: Box[U], right: Box[int]):
    reveal_type(Box(left, right))  # revealed: Box[U@forward | int]
```

### Calling a generic initializer on an existing instance

An inherited initializer can infer its own type parameters from the arguments. Its explicit `self`
annotation must also match the specialization of the receiver.

```py
from collections.abc import Callable
from typing import Generic, TypeVar

E = TypeVar("E")
A = TypeVar("A")
B = TypeVar("B")
T = TypeVar("T", bound=str | int)

class Either(Generic[E]):
    value: E

    def __init__(
        self: "Either[A | B]",
        first: type[A],
        second: type[B],
        default: A | B | Callable[[], A | B],
    ) -> None: ...

class TextOrNumber(Either[str | int], Generic[T]):
    def initialize(self, default: T | Callable[[], T]) -> None:
        super().__init__(str, int, default)  # ok
        super().__init__(str, bytes, default)  # error: [invalid-argument-type] "found `Self@initialize`"
```

An instance of `Either[T]` can accept values of type `T`. Even with the upper bound `str | int`, `T`
could be `str` alone, so the initializer cannot assume it accepts both types.

```py
class Child(Either[T]):
    def initialize(self, cls: type[T], default: T | Callable[[], T]) -> None:
        super().__init__(cls, cls, default)  # ok
        super().__init__(str, int, default)  # error: [invalid-argument-type] "found `Self@initialize`"
```

For `Either[bytes]`, the receiver is incompatible whether it is bound implicitly or passed
explicitly to the inherited method.

```py
class Bytes(Either[bytes], Generic[T]):
    def initialize(self, default: T | Callable[[], T]) -> None:
        super().__init__(str, int, default)  # error: [invalid-argument-type] "found `Self@initialize`"
        self.__init__(str, int, default)  # error: [invalid-argument-type] "found `Self@initialize`"
        Bytes.__init__(self, str, int, default)  # error: [invalid-argument-type] "found `Self@initialize`"
```

### Class-scoped type variables in `__init__` receiver annotations

The `invalid-init-type-variable` rule rejects class-scoped type variables in explicit `__init__`
receiver annotations, including when the variables occur inside another type. Ordinary methods can
use those variables in their receiver annotations.

```py
from typing_extensions import Generic, TypeVar

T = TypeVar("T")
U = TypeVar("U")
V = TypeVar("V")

class Swapped(Generic[T, U]):
    # error: [invalid-init-type-variable] "First parameter of `__init__` cannot use type variable `U` from an outer scope"
    # error: [invalid-init-type-variable] "First parameter of `__init__` cannot use type variable `T` from an outer scope"
    def __init__(self: "Swapped[U, T]") -> None: ...

class Identity(Generic[T]):
    def __init__(self: "Identity[T]", value: T) -> None: ...  # error: [invalid-init-type-variable]
    def method(self: "Identity[T]") -> None: ...

class Nested(Generic[T]):
    # snapshot: invalid-init-type-variable
    def __init__(self: "Nested[list[T]]") -> None: ...
```

```snapshot
error[invalid-init-type-variable]: First parameter of `__init__` cannot use type variable `T` from an outer scope
  --> src/mdtest_snippet.py:18:37
   |
16 | class Nested(Generic[T]):
   |       ------------------ `T` is bound to this enclosing scope
17 |     # snapshot: invalid-init-type-variable
18 |     def __init__(self: "Nested[list[T]]") -> None: ...
   |                                     ^ `T` used in the first parameter's annotation here
info: Using type variables from an outer scope can make the constructed type ambiguous
help: Use a type variable scoped to `__init__`, or omit the first parameter's annotation
info: See https://typing.python.org/en/latest/spec/constructors.html#init-method
```

Reporting the diagnostic does not change the inferred type.

```py
reveal_type(Identity(1))  # revealed: Identity[int]
```

The restriction also applies to `ParamSpec` and `TypeVarTuple` parameters.

```py
from typing_extensions import ParamSpec, TypeVarTuple, Unpack

P = ParamSpec("P")
Ts = TypeVarTuple("Ts")

class WithParamSpec(Generic[P]):
    def __init__(self: "WithParamSpec[P]") -> None: ...  # error: [invalid-init-type-variable]

class WithTuple(Generic[Unpack[Ts]]):
    def __init__(self: "WithTuple[Unpack[Ts]]") -> None: ...  # error: [invalid-init-type-variable]
```

Type variables scoped to `__init__` can determine the constructed type without referencing the
class's own type variables.

```py
class Remapped(Generic[T]):
    def __init__(self: "Remapped[list[V]]", value: V) -> None: ...

reveal_type(Remapped(1))  # revealed: Remapped[list[Literal[1]]]
```

### Type variables from enclosing scopes in `__init__` receiver annotations

Type variables bound to an enclosing function cannot be used in an explicit `__init__` receiver
annotation. Type variables in that annotation must be scoped to `__init__`.

```py
from typing_extensions import Generic, TypeVar

T = TypeVar("T")
S = TypeVar("S")

def outer(value: T) -> T:
    class Inner(Generic[S]):
        # snapshot: invalid-init-type-variable
        def __init__(self: "Inner[T]") -> None: ...

    return value
```

```snapshot
error[invalid-init-type-variable]: First parameter of `__init__` cannot use type variable `T` from an outer scope
 --> src/mdtest_snippet.py:9:35
  |
6 | def outer(value: T) -> T:
  |     -------------------- `T` is bound to this enclosing scope
7 |     class Inner(Generic[S]):
8 |         # snapshot: invalid-init-type-variable
9 |         def __init__(self: "Inner[T]") -> None: ...
  |                                   ^ `T` used in the first parameter's annotation here
info: Using type variables from an outer scope can make the constructed type ambiguous
help: Use a type variable scoped to `__init__`, or omit the first parameter's annotation
info: See https://typing.python.org/en/latest/spec/constructors.html#init-method
```

This includes `ParamSpec` and `TypeVarTuple` parameters from enclosing functions.

```py
from typing_extensions import Callable, ParamSpec, TypeVarTuple, Unpack

P = ParamSpec("P")
Q = ParamSpec("Q")
Ts = TypeVarTuple("Ts")
Us = TypeVarTuple("Us")

def with_paramspec(callback: Callable[P, None]):
    class Inner(Generic[Q]):
        def __init__(self: "Inner[P]") -> None: ...  # error: [invalid-init-type-variable]

def with_tuple(value: tuple[Unpack[Ts]]):
    class Inner(Generic[Unpack[Us]]):
        def __init__(self: "Inner[Unpack[Ts]]") -> None: ...  # error: [invalid-init-type-variable]
```

### Some `__init__` overloads only apply to certain specializations

An overload can specialize the receiver. Retaining other class-scoped type variables is rejected,
but the receiver annotation still participates in overload resolution.

```py
from typing_extensions import overload, Generic, TypeVar
from ty_extensions._internal import generic_context, into_regular_callable

T = TypeVar("T")
U = TypeVar("U", covariant=True)

class C(Generic[T]):
    @overload
    def __init__(self: "C[str]", x: str) -> None: ...
    @overload
    def __init__(self: "C[bytes]", x: bytes) -> None: ...
    @overload
    def __init__(self: "C[int]", x: bytes) -> None: ...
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

class D(Generic[T, U]):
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
reveal_type(D(1, "string"))  # revealed: D[int, Literal["string"]]
```

### Synthesized methods with dataclasses

```py
from dataclasses import dataclass
from typing_extensions import Generic, Never, TypeVar
from ty_extensions._internal import generic_context, into_regular_callable

T = TypeVar("T")

@dataclass
class A(Generic[T]):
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
from typing_extensions import Generic, Self, TypeVar

T = TypeVar("T")

@dataclass
class Node(Generic[T]):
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

```toml
[environment]
python-version = "3.13"
```

```py
from typing import Any, Callable, Generic, TypeVar, dataclass_transform

T = TypeVar("T")
U = TypeVar("U")

def field(*, converter: Callable[..., Any]) -> Any: ...
@dataclass_transform(field_specifiers=(field,))
def model(cls: type[T]) -> type[T]:
    return cls

@model
class Base(Generic[T]):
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
class Nested(Base[list[U]]): ...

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
from typing_extensions import Generic, TypeVar
from ty_extensions._internal import generic_context, into_regular_callable

T = TypeVar("T")
U = TypeVar("U", default=T)

class C(Generic[T, U]): ...

# revealed: ty_extensions._internal.GenericContext[T@C, U@C]
reveal_type(generic_context(C))
# revealed: ty_extensions._internal.GenericContext[T@C, U@C]
reveal_type(generic_context(into_regular_callable(C)))

reveal_type(C())  # revealed: C[Unknown, Unknown]

class D(Generic[T, U]):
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
from typing_extensions import Generic, Self, TypeVar

T = TypeVar("T")
U = TypeVar("U")
V = TypeVar("V")
W = TypeVar("W")

class Parent(Generic[T]):
    x: T

    @staticmethod
    def static(value: T) -> T:
        return value

    @classmethod
    def class_method(cls, value: T) -> T:
        return value

    def method(self, value: T, other: U) -> U:
        return other

class ExplicitlyGenericChild(Parent[U], Generic[U]): ...
class ExplicitlyGenericGrandchild(ExplicitlyGenericChild[V], Generic[V]): ...
class ExplicitlyGenericGreatgrandchild(ExplicitlyGenericGrandchild[W], Generic[W]): ...
class ImplicitlyGenericChild(Parent[U]): ...
class ImplicitlyGenericGrandchild(ImplicitlyGenericChild[V]): ...
class ImplicitlyGenericGreatgrandchild(ImplicitlyGenericGrandchild[W]): ...

reveal_type(Parent[int]().x)  # revealed: int
reveal_type(ExplicitlyGenericChild[int]().x)  # revealed: int
reveal_type(ImplicitlyGenericChild[int]().x)  # revealed: int
reveal_type(ExplicitlyGenericGrandchild[int]().x)  # revealed: int
reveal_type(ImplicitlyGenericGrandchild[int]().x)  # revealed: int
reveal_type(ExplicitlyGenericGreatgrandchild[int]().x)  # revealed: int
reveal_type(ImplicitlyGenericGreatgrandchild[int]().x)  # revealed: int
```

Implicitly generic subclasses, explicitly generic subclasses, and longer inheritance chains all
replace an unresolved class type variable with `Unknown`. Accessing a generic instance attribute
through a class is invalid, but its recovery type still uses this specialization.

```py
# error: [invalid-attribute-access]
reveal_type(Parent.x)  # revealed: Unknown
# error: [invalid-attribute-access]
reveal_type(ExplicitlyGenericChild.x)  # revealed: Unknown
# error: [invalid-attribute-access]
reveal_type(ImplicitlyGenericChild.x)  # revealed: Unknown
# error: [invalid-attribute-access]
reveal_type(ImplicitlyGenericGrandchild.x)  # revealed: Unknown
```

The same specialization applies to inherited static methods, class methods, and ordinary methods.
Type variables belonging to a method remain generic.

```py
# revealed: def static(value: Unknown) -> Unknown
reveal_type(ImplicitlyGenericChild.static)
# revealed: bound method <class 'ImplicitlyGenericChild'>.class_method(value: Unknown) -> Unknown
reveal_type(ImplicitlyGenericChild.class_method)
# revealed: def method[U](self, value: Unknown, other: U) -> U
reveal_type(ImplicitlyGenericChild.method)

ImplicitlyGenericChild.static(1)
ImplicitlyGenericChild.class_method(1)
reveal_type(ImplicitlyGenericChild[int].static(1))  # revealed: int
```

Constructor methods inherit their class's type variables into their own generic contexts, so they
remain generic when accessed explicitly. Calling the class itself also infers its type arguments.

```py
class ConstructorParent(Generic[T]):
    def __new__(cls, value: T) -> Self:
        return super().__new__(cls)

    def __init__(self, value: T) -> None: ...

class ConstructorChild(ConstructorParent[T]): ...

# revealed: def __new__[Self, T](cls, value: T) -> Self
reveal_type(ConstructorChild.__new__)
# revealed: def __init__[T](self, value: T) -> None
reveal_type(ConstructorChild.__init__)
reveal_type(ConstructorChild(1))  # revealed: ConstructorChild[int]
```

A generic descriptor inherited from the parent also receives the receiver's specialization before
its `__get__` method is called.

```py
class Descriptor(Generic[T]):
    def __get__(self, instance: object | None, owner: type[object]) -> T:
        raise NotImplementedError

class DescriptorParent(Generic[T]):
    descriptor: Descriptor[T] = Descriptor()

class DescriptorChild(DescriptorParent[T]): ...

reveal_type(DescriptorChild.descriptor)  # revealed: Unknown
reveal_type(DescriptorChild[int].descriptor)  # revealed: int
```

## Unions of generic intersections

Sharing one class constraint does not make two intersections interchangeable. Neither of these
alternatives covers the other:

```py
from typing import Generic, TypeVar
from ty_extensions import Intersection

T = TypeVar("T")

class Cell(Generic[T]):
    value: T

class Other(Generic[T]): ...
class Marker: ...

def different_classes(value: Intersection[Cell[int], Marker] | Intersection[Marker, Other[int]]):
    reveal_type(value)  # revealed: (Cell[int] & Marker) | (Marker & Other[int])
```

An alternative with an additional constraint is redundant when the other constraints match. Here,
`T` is invariant by default, so `Cell[bool]` is not a subtype of `Cell[int]`:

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
from typing import Generic, TypeVar
from ty_extensions._internal import reveal_mro

T = TypeVar("T")

class Base(Generic[T]): ...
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
[rules]
unsound-assignment = "error"
```

```py
from typing import Any, Generic, TypeVar

T = TypeVar("T")

class Base(Generic[T]):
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
class GenericChild(Gradual, Base[list[T]]): ...

as_specialized: Base[list[int]] = GenericChild[int]()
incompatible_specialization: Base[list[str]] = GenericChild[int]()  # error: [unsound-assignment]
```

Both `Child` and `Reversed` inherit `Base[int]`, so a value stored in either must be assignable to
`int`, even though they both also inherit `Base[Any]`.

```py
U = TypeVar("U")

def store(value: T, box: Base[T]) -> None:
    box.value = value

def check(value: U, child: Child, reversed_child: Reversed, concrete: Concrete):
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
from typing import TypeVar

T = TypeVar("T", bound="Base")

class Base:
    def clone(self: T) -> T: ...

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
from typing import Generic, TypeVar

K = TypeVar("K", bound=bool, covariant=True)
T = TypeVar("T", bound=bool)

class Buffer(Generic[K]):
    def get(self: Buffer[T]) -> list[T]: ...
    def put(self, values: list[int]) -> None: ...

class Child(Buffer[K]):
    def get(self) -> list[int]: ...  # error: [incompatible-method-override]
    # error: [incompatible-method-override]
    def put(self: Child[T], values: list[T]) -> None: ...
```

## Parameter and return types with a constrained receiver type variable

The base methods restrict the receiver's key type to `bool` or `str`. Neither choice allows
`first_key` to return an arbitrary `int` or `remove` to narrow its parameter from `int` to `T`.
Returning `K` is valid for every receiver the base method accepts, even though `K` is unbounded.

```pyi
from typing import Any, Generic, TypeVar

K = TypeVar("K", covariant=True)
V = TypeVar("V")
T = TypeVar("T", bool, str)

class Map(Generic[K, V]):
    def first_key(self: Map[T, Any]) -> T: ...
    def remove(self: Map[T, Any], key: int) -> None: ...

class ChildMap(Map[K, V]):
    def first_key(self) -> int: ...  # error: [incompatible-method-override]
    # error: [incompatible-method-override]
    def remove(self: ChildMap[T, Any], key: T) -> None: ...

class KeyMap(Map[K, V]):
    def first_key(self) -> K: ...  # ok
```

## An override with the same receiver restriction as the base method

Although `K` is unbounded, `Box.read` only accepts receivers whose element type satisfies the bound
on `T`. The override accepts every `Child` for which the base method is defined.

```pyi
from typing import Generic, TypeVar

K = TypeVar("K")
T = TypeVar("T", bound=int)

class Box(Generic[K]):
    value: K

    def read(self: Box[T]) -> T: ...

class Child(Box[K]):
    def read(self: Child[T]) -> T: ...  # ok
```

## Method overrides through gradual and concrete inheritance paths

An override must satisfy the concrete return type inherited through `Concrete`, even when the MRO
retains `Base[Any]` from `Gradual`.

```py
from typing import Any, Generic, TypeVar

T = TypeVar("T")

class Base(Generic[T]):
    def method(self) -> T:
        raise NotImplementedError

class Gradual(Base[Any]): ...
class Concrete(Base[int]): ...

class Invalid(Gradual, Concrete):
    # error: [incompatible-method-override]
    def method(self) -> str:
        return ""

class Valid(Gradual, Concrete):
    def method(self) -> int:
        return 0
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
class GenericDiamond(Gradual, Base[T]): ...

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
from typing import Any, Generic, TypeVar

T = TypeVar("T")

class Base(Generic[T]):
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

## Generic methods

Generic classes can contain methods that are themselves generic. The generic methods can refer to
the typevars of the enclosing generic class, and introduce new (distinct) typevars that are only in
scope for the method.

```py
from ty_extensions._internal import generic_context
from typing_extensions import Generic, TypeVar

T = TypeVar("T")
U = TypeVar("U")

class C(Generic[T]):
    def method(self, u: int) -> int:
        return u

    def generic_method(self, t: T, u: U) -> U:
        return u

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

## Members of constrained type variables

Member lookup distributes over the constraints of a non-inferable type variable. Each member is
bound to its matching receiver alternative, while `Self` continues to refer to the original type
variable.

```py
from typing_extensions import Self, TypeVar

class TextStream:
    @property
    def closed(self) -> bool:
        return False

    def close(self) -> None: ...
    def clone(self) -> Self:
        raise NotImplementedError

class BinaryStream:
    @property
    def closed(self) -> bool:
        return False

    def close(self) -> None: ...
    def clone(self) -> Self:
        raise NotImplementedError

Stream = TypeVar("Stream", TextStream, BinaryStream)

def use_stream(stream: Stream) -> Stream:
    # revealed: bool
    reveal_type(stream.closed)
    # revealed: (bound method Stream@use_stream when TextStream.close() -> None) | (bound method Stream@use_stream when BinaryStream.close() -> None)
    reveal_type(stream.close)
    if not stream.closed:
        stream.close()
    return stream.clone()
```

## Members of type variables with union upper bounds

Unlike constraints, a union upper bound does not enumerate the possible assignments of a type
variable. Member lookup can still use the upper bound to prove that a common member is available.

```py
from typing_extensions import Generic, TypeVar

T = TypeVar("T")

class Base(Generic[T]):
    @property
    def value(self) -> T:
        raise NotImplementedError

class A(Base[int]): ...
class B(Base[str]): ...

U = TypeVar("U", bound=A | B)

def use_union(value: A | B):
    # revealed: int | str
    reveal_type(value.value)

def use_typevar(value: U):
    # revealed: int | str
    reveal_type(value.value)
```

## Self methods on narrowed union-bounded type variables

Narrowing a union-bounded type variable preserves both the type variable and the narrowing when
binding `Self` to each member of the upper bound.

```py
from typing_extensions import Self, TypeVar

class A:
    def f(self) -> list[Self]:
        return [self]

class B:
    def f(self) -> set[Self]:
        return {self}

class Marker: ...

T = TypeVar("T", bound=A | B)

def f(obj: T):
    if isinstance(obj, Marker):
        reveal_type(obj)  # revealed: T@f & Marker
        reveal_type(obj.f())  # revealed: list[T@f & Marker & A] | set[T@f & Marker & B]
```

## Correlated constrained receiver calls

Multiple occurrences of the same constrained type variable have the same assignment. Distributing
member lookup over the receiver's constraints must preserve that correlation when checking method
arguments.

```py
from typing_extensions import TypeVar

class A:
    def combine(self, other: "A") -> None: ...

class B:
    def combine(self, other: "B") -> None: ...

T = TypeVar("T", A, B)

def combine(left: T, right: T) -> None:
    # revealed: (bound method T@combine when A.combine(other: A) -> None) | (bound method T@combine when B.combine(other: B) -> None)
    reveal_type(left.combine)
    # TODO: This should not error once callable binding preserves the receiver branch correlation.
    # error: [invalid-argument-type] "Argument to bound method `A.combine` is incorrect"
    # error: [invalid-argument-type] "Argument to bound method `B.combine` is incorrect"
    left.combine(right)
```

## Generic instance attributes accessed through classes

An attribute whose type depends on a class type variable belongs to instances, not to a particular
specialization of the class. We reject reading or writing it through either the unspecialized class
or a generic alias, but retain its type for error recovery.

```py
from typing import Generic, TypeVar

T = TypeVar("T")

class Node(Generic[T]):
    label: T

    def __init__(self, label: T) -> None:
        self.label = label

# error: [invalid-attribute-access] "Cannot access generic instance attribute `label` through a class"
Node[int].label = 1
# error: [invalid-attribute-access]
reveal_type(Node[int].label)  # revealed: int
# error: [invalid-attribute-access]
Node.label = 1
# error: [invalid-attribute-access]
Node.label

node = Node(1)
reveal_type(node.label)  # revealed: int
node.label = 2
reveal_type(Node[int](1).label)  # revealed: int
```

Callable instance attributes follow the same restriction. Neither a `Callable` annotation nor a
`__call__` method makes an attribute a descriptor.

```py
from collections.abc import Callable

class CallableObject(Generic[T]):
    def __call__(self) -> T:
        raise NotImplementedError

class Callables(Generic[T]):
    function: Callable[[], T]
    instance: CallableObject[T]

# error: [invalid-attribute-access]
Callables[int].function
# error: [invalid-attribute-access]
Callables[int].instance
```

## Class attributes independent of type variables

Generic classes can expose class variables, ordinary attributes whose types do not depend on their
type parameters, and methods. A generic instance attribute remains restricted even when it has a
default value in the class body.

```py
from typing import ClassVar, Generic, TypeVar

T = TypeVar("T")

class Box(Generic[T]):
    value: T | None = None
    count: int = 0
    shared: ClassVar[int] = 0

    def get(self) -> T | None:
        return self.value

# error: [invalid-attribute-access]
Box[int].value
# error: [invalid-attribute-access]
Box.value = None

Box[int].count = 1
reveal_type(Box.count)  # revealed: int
Box.shared = 2
reveal_type(Box[int].shared)  # revealed: int
reveal_type(Box[int].get)  # revealed: def get(self) -> int | None
```

## Inferred `ClassVar` types in generic classes

`Cache[int]` and `Cache[str]` share the same list, so its element type cannot depend on the `T`
bound by `Cache`. A function stored on the class can bind its own `T`.

```py
from typing import ClassVar, Generic, TypeVar

T = TypeVar("T")

def identity(value: T) -> T:
    return value

class Cache(Generic[T]):
    values: ClassVar = list[T]()  # error: [invalid-type-form]
    pending: ClassVar
    pending = list[T]()  # error: [invalid-type-form]
    transform: ClassVar = identity  # ok
```

## Inherited generic instance attributes

The restriction also applies to inherited attributes. A subclass that fixes the type argument can
expose the inherited attribute without ambiguity.

```py
from typing import Generic, TypeVar

T = TypeVar("T")

class Parent(Generic[T]):
    value: list[T]

class Child(Parent[T]): ...
class Concrete(Parent[int]): ...

# error: [invalid-attribute-access]
Child.value
# error: [invalid-attribute-access]
Child[int].value = [1]
reveal_type(Concrete.value)  # revealed: list[int]
```

Augmented assignments report the invalid access once. Deleting a generic instance attribute through
the generic class or alias is also invalid.

```py
# error: [invalid-attribute-access]
Child[int].value += [1]
# error: [invalid-attribute-access]
del Child[int].value
```

## Generic attributes accessed through subclass receivers

A `type[Parent[int]]` receiver can refer to a concrete subclass with its own class attributes. We
allow reads, writes, and deletion through these receivers, while still checking assignment types.

```py
from typing import Generic, TypeVar

T = TypeVar("T")

class Parent(Generic[T]):
    value: list[T]

class Concrete(Parent[int]):
    value = [1]

def access(cls: type[Parent[int]], instance: Parent[int]) -> None:
    reveal_type(cls.value)  # revealed: list[int]
    reveal_type(type(instance).value)  # revealed: list[int]
    cls.value = [1]
    cls.value += [1]
    del cls.value

    # error: [invalid-assignment]
    cls.value = ["wrong"]

access(Concrete, Concrete())
```

The receiver can also retain an enclosing type variable, so the attribute has the specialization
supplied by the caller.

```py
def generic_access(cls: type[Parent[T]]) -> list[T]:
    return cls.value

reveal_type(generic_access(Concrete))  # revealed: list[int]
```

## Descriptors on generic classes

Descriptors define their own behavior for class access. A type variable in the descriptor's type
does not make accessing its result an ambiguous read of instance storage.

```py
from typing import Generic, TypeVar

T = TypeVar("T")

class Descriptor(Generic[T]):
    def __get__(self, instance: object, owner: type) -> int:
        return 1

class Box(Generic[T]):
    field: Descriptor[T] = Descriptor()

    @property
    def value(self) -> T:
        raise NotImplementedError

reveal_type(Box.field)  # revealed: int
reveal_type(Box[int].field)  # revealed: int
reveal_type(Box.value)  # revealed: property
reveal_type(Box[int].value)  # revealed: property
```

When an attribute can be either a descriptor or an ordinary value, each alternative is checked
separately. A descriptor does not make class access to a generic list safe.

```py
class Mixed(Generic[T]):
    value: list[T] | Descriptor[T] = []

# error: [invalid-attribute-access]
Mixed[int].value = [1]
# error: [invalid-attribute-access]
reveal_type(Mixed[str].value)  # revealed: list[str] | int
```

If only the descriptor depends on the type variable, class access is still valid. The ordinary value
has the same type for every specialization.

```py
class DescriptorOrInt(Generic[T]):
    value: int | Descriptor[T] = 0

reveal_type(DescriptorOrInt[str].value)  # revealed: int
DescriptorOrInt[int].value = 1
```

## Decorated methods on generic classes

A decorator can wrap a method in a callable object whose type depends on the enclosing class's type
parameter. This wrapper preserves the function's return type but has no `__get__` method of its own.

```py
from collections.abc import Callable
from typing import Generic, TypeVar

T = TypeVar("T")
R = TypeVar("R")

class Wrapper(Generic[R]):
    def __init__(self, function: Callable[..., R]) -> None:
        self.function = function

    def __call__(self, argument: object) -> R:
        return self.function(argument)
```

An outer `classmethod` supplies descriptor behavior, making the method accessible through the
generic class. The method's return type uses any type argument supplied to the class.

```py
class Box(Generic[T]):
    @classmethod
    @Wrapper
    def make(cls) -> "Box[T]":
        return cls()

reveal_type(Box.make())  # revealed: Box[Unknown]
reveal_type(Box[int].make())  # revealed: Box[int]
```

A `staticmethod` also permits access through the generic class, without supplying a class or
instance argument to the wrapper.

```py
class C(Generic[T]):
    @staticmethod
    @Wrapper
    def identity(value: T) -> T:
        return value

reveal_type(C.identity(1))  # revealed: Unknown
reveal_type(C[int].identity(1))  # revealed: int
```

## Decorators returning `Callable` on generic classes

We retain classmethod binding when an outer decorator returns a `Callable`. The method remains
accessible through the generic class and uses any supplied type argument in its return type.

```py
from collections.abc import Callable
from typing import Generic, TypeVar

T = TypeVar("T")
R = TypeVar("R")

def preserve_return(function: Callable[..., R]) -> Callable[..., R]:
    return function

class Box(Generic[T]):
    @preserve_return
    @classmethod
    def make(cls) -> "Box[T]":
        return cls()

Box.make()
reveal_type(Box[int].make())  # revealed: Box[int]
```

## Cached classmethods

`functools.lru_cache` returns a callable wrapper. An outer `classmethod` makes it accessible through
the generic class, and the cached method retains its return type.

```py
from functools import lru_cache
from typing import Generic, TypeVar

T = TypeVar("T")

class Box(Generic[T]):
    @classmethod
    @lru_cache
    def make(cls) -> "Box[T]":
        return cls()

Box.make()
reveal_type(Box[int].make())  # revealed: Box[int]
```

The cache's `cache_clear` and `cache_info` methods remain accessible through the bound classmethod.

```py
Box.make.cache_clear()
Box[int].make.cache_info()
```

## Inferring a descriptor's wrapped signature

A nominal `staticmethod` annotation can infer its parameter specification and return type from the
precise callable retained by a method wrapper.

```py
from collections.abc import Callable
from typing import ParamSpec, TypeVar

P = ParamSpec("P")
R = TypeVar("R")

def unwrap(method: staticmethod[P, R]) -> Callable[P, R]:
    return method.__func__

def stringify(value: int) -> str:
    return str(value)

function = unwrap(staticmethod(stringify))
reveal_type(function(1))  # revealed: str
function("wrong")  # error: [invalid-argument-type]
```

## Metaclass descriptors shadow generic instance attributes

A data descriptor on the metaclass governs class access even when instances have an attribute of the
same name whose type depends on a type variable.

```py
from typing import Generic, TypeVar

T = TypeVar("T")

class Meta(type):
    @property
    def value(cls) -> int:
        return 1

    @value.setter
    def value(cls, value: int) -> None: ...

class Box(Generic[T], metaclass=Meta):
    value: T

reveal_type(Box.value)  # revealed: int
reveal_type(Box[str].value)  # revealed: int
Box.value = 2
reveal_type(Box[str]().value)  # revealed: str
```

## Metaclasses of specialized classes

Specializing a class preserves its valid metaclass. Without an explicit metaclass, conflicting
inherited metaclasses leave the metaclass and its attributes unknown after specialization.

```py
from typing import Generic, TypeVar

T = TypeVar("T")

class Meta(type, Generic[T]):
    value: T

class OtherMeta(type): ...
class Base(metaclass=OtherMeta): ...
class MetaBase(metaclass=Meta[str]): ...
class Valid(Generic[T], metaclass=Meta[str]): ...
class Invalid(Base, MetaBase, Generic[T]): ...  # error: [conflicting-metaclass]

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
Bounded = TypeVar("Bounded", bound=Invalid[int])
Constrained = TypeVar("Constrained", Invalid[int], Invalid[str])

def bounded(cls: type[Bounded]):
    reveal_type(cls.__class__)  # revealed: type[Unknown]
    reveal_type(type(cls))  # revealed: type[Unknown]
    none: None = cls  # error: [invalid-assignment]

def constrained(cls: type[Constrained]):
    reveal_type(cls.__class__)  # revealed: type[Unknown]
    reveal_type(type(cls))  # revealed: type[Unknown]
    none: None = cls  # error: [invalid-assignment]
```

An explicit metaclass is retained after a conflict, including its specialization:

```py
class Explicit(Generic[T], Base, metaclass=Meta[str]): ...  # error: [conflicting-metaclass]

reveal_type(Explicit[int].__class__)  # revealed: <class 'Meta[str]'>
reveal_type(type(Explicit[int]))  # revealed: <class 'Meta[str]'>
reveal_type(Explicit[int].value)  # revealed: str
```

## Specializations propagate

In a specialized generic alias, the specialization is applied to the attributes and methods of the
class.

```py
from typing_extensions import Generic, TypeVar, Protocol

T = TypeVar("T")
U = TypeVar("U")

class LinkedList(Generic[T]): ...

class C(Generic[T, U]):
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

class SomeProtocol(Protocol[T]):
    x: T

class Foo(Generic[T]):
    x: T

class D(Generic[T, U]):
    x: T
    y: U

    def method1(self) -> T:
        return self.x

    def method2(self) -> U:
        return self.y

    def method3(self) -> SomeProtocol[T]:
        return Foo()

d = D[int, str]()
reveal_type(d.x)  # revealed: int
reveal_type(d.y)  # revealed: str
reveal_type(d.method1())  # revealed: int
reveal_type(d.method2())  # revealed: str
reveal_type(d.method3())  # revealed: SomeProtocol[int]
reveal_type(d.method3().x)  # revealed: int
```

When a method is overloaded, the specialization is applied to all overloads.

```py
from typing_extensions import overload, Generic, TypeVar

S = TypeVar("S")

class WithOverloadedMethod(Generic[T]):
    @overload
    def method(self, x: T) -> T: ...
    @overload
    def method(self, x: S) -> S | T: ...
    def method(self, x: S | T) -> S | T:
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

from typing import Any, Generic, TypeVar, overload
from ty_extensions._internal import Unknown

T = TypeVar("T")

class Series(Generic[T]):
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
from typing import Any, Protocol, TypeVar, overload

T = TypeVar("T", covariant=True)

class P(Protocol[T]):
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
class Q(Protocol[T]):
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
from typing import Any, Generic, TypeVar, overload
from typing_extensions import ParamSpec, TypeVarTuple, Unpack

T = TypeVar("T")
P = ParamSpec("P")

class WithParams(Generic[T, P]): ...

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
Ts = TypeVarTuple("Ts")

class WithItems(Generic[T, Unpack[Ts]]): ...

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
from typing import Generic, TypeVar

T = TypeVar("T")
U = TypeVar("U")

class Pair(Generic[T, U]):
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
from typing import Generic, TypeVar

T = TypeVar("T")
U = TypeVar("U")

def outer(captured: T) -> None:
    class Local(Generic[U]):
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
from typing import Generic, TypeVar

T = TypeVar("T")
U = TypeVar("U")

def outer(captured: T) -> None:
    class Local(Generic[U]):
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
from typing import Any, Generic, TypeVar
from typing_extensions import TypeIs
from ty_extensions import Bottom, Top

T = TypeVar("T")

class Predicate(Generic[T]):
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

from typing import Protocol, TypeVar
from ty_extensions import Bottom, Top, static_assert
from ty_extensions._internal import is_equivalent_to

T_co = TypeVar("T_co", covariant=True)

class Fixed(Protocol[T_co]):
    def read(self: Fixed[int]) -> Fixed[tuple[T_co, T_co]]: ...

static_assert(is_equivalent_to(Fixed[int], Top[Fixed[int]]))
static_assert(is_equivalent_to(Fixed[int], Bottom[Fixed[int]]))
```

The receiver itself can name a growing specialization:

```py
class Growing(Protocol[T_co]):
    def child(self) -> Growing[tuple[T_co, T_co]]: ...
    def read(self: Growing[tuple[T_co, T_co]]) -> T_co: ...

static_assert(is_equivalent_to(Growing[int], Top[Growing[int]]))
```

Overloads can require different receiver specializations:

```py
from typing import overload

class Overloaded(Protocol[T_co]):
    def child(self) -> Overloaded[tuple[T_co, T_co]]: ...
    @overload
    def read(self: Overloaded[int]) -> int: ...
    @overload
    def read(self: Overloaded[str]) -> str: ...

static_assert(is_equivalent_to(Overloaded[int], Top[Overloaded[int]]))
```

Static bounds and constraints also leave materialization unchanged, including when the receiver's
type argument grows:

```py
BoundedT = TypeVar("BoundedT", bound=object, covariant=True)

class Bounded(Protocol[BoundedT]):
    def read(self: Bounded[tuple[BoundedT, BoundedT]]) -> int: ...

static_assert(is_equivalent_to(Bounded[int], Top[Bounded[int]]))
static_assert(is_equivalent_to(Bounded[int], Bottom[Bounded[int]]))

ConstrainedT = TypeVar("ConstrainedT", int, tuple[object, ...], covariant=True)

class Constrained(Protocol[ConstrainedT]):
    def read(self: Constrained[tuple[ConstrainedT, ConstrainedT]]) -> int: ...

static_assert(is_equivalent_to(Constrained[int], Top[Constrained[int]]))
```

## `Callable` return annotations preserve enclosing generic context

When a method annotation contains a `Callable[P, T]` return type, where `P`/`T` are bound by an
enclosing generic class or protocol, those typevars must remain tied to the enclosing context.

```py
from typing import Callable, cast
from typing_extensions import Generic, ParamSpec, Protocol, TypeVar

P = ParamSpec("P")
T = TypeVar("T")
T_co = TypeVar("T_co", covariant=True)

class GenericClass(Generic[P, T]):
    def hint(self) -> Callable[P, T]:
        raise NotImplementedError

class GenericProtocol(Protocol[P, T_co]):
    def hint(self) -> Callable[P, T_co]: ...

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

## Cyclic class definitions

### F-bounded quantification

A class can use itself as the type parameter of one of its superclasses. (This is also known as the
[curiously recurring template pattern][crtp] or [F-bounded quantification][f-bound].)

#### In a stub file

Here, `Sub` is not a generic class, since it fills its superclass's type parameter (with itself).

```pyi
from typing_extensions import Generic, TypeVar

T = TypeVar("T")

class Base(Generic[T]): ...
class Sub(Base[Sub]): ...

reveal_type(Sub)  # revealed: <class 'Sub'>
```

#### With string forward references

A similar case can work in a non-stub file, if forward references are stringified:

```py
from typing_extensions import Generic, TypeVar

T = TypeVar("T")

class Base(Generic[T]): ...
class Sub(Base["Sub"]): ...

reveal_type(Sub)  # revealed: <class 'Sub'>

U = TypeVar("U")

class Base2(Generic[T, U]): ...
class Sub2(Base2["Sub2", U]): ...  # error: [missing-type-argument]
```

#### Without string forward references

In a non-stub file, without stringified forward references, this raises a `NameError`:

```py
from typing_extensions import Generic, TypeVar

T = TypeVar("T")

class Base(Generic[T]): ...

# error: [unresolved-reference]
class Sub(Base[Sub]): ...
```

### Cyclic inheritance as a generic parameter

```pyi
from typing_extensions import Generic, TypeVar

T = TypeVar("T")

class Derived(list[Derived[T]], Generic[T]): ...
```

### Related class objects in a recursive list base

`Child[int]` inherits from `Parent[int]`, so the list element type simplifies to `type[Parent[int]]`
even when the type parameter constraints refer to the same union.

```py
from typing import Generic, TypeVar

T = TypeVar("T", int, "type[Parent[int]] | type[Child[int]]")

class Parent(list["type[Parent[int]] | type[Child[int]]"], Generic[T]):
    value: T

class Child(Parent[T]): ...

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
from typing import Generic, TypeVar, cast
from ty_extensions._internal import TypeOf

class Base:
    @classmethod
    def hook(cls) -> None: ...

U = TypeVar("U", bound=Base)

def bind(cls: type[U]) -> TypeOf[cast(type[U], Base).hook]:
    return cls.hook

T = TypeVar("T", int, "TypeOf[bind(A[int])] | TypeOf[bind(B[int])]")

class A(Base, list["TypeOf[bind(A[int])] | TypeOf[bind(B[int])]"], Generic[T]):
    value: T

class B(A[T]):
    extra: T

def check(items: A[int]):
    reveal_type(items[0])  # revealed: bound method type[A[int]].hook() -> None
    items.append(0)  # error: [invalid-argument-type]
```

### Direct cyclic inheritance

Inheritance that would result in a cyclic MRO is detected as an error.

```py
from typing_extensions import Generic, TypeVar

T = TypeVar("T")

# error: [unresolved-reference]
class C(C, Generic[T]): ...

# error: [unresolved-reference]
class D(D[int], Generic[T]): ...
```

### Cyclic inheritance in a stub file combined with constrained type variables

This is a regression test for <https://github.com/astral-sh/ty/issues/1390>; we used to panic on
this:

`stub.pyi`:

```pyi
from typing import Generic, TypeVar

class A(B): ...
class G: ...

T = TypeVar("T", G, A)

class C(Generic[T]): ...
class B(C[A]): ...
class D(C[G]): ...

def func(x: D): ...

func(G())  # error: [invalid-argument-type]
```

## Default type parameter after `TypeVarTuple`

A `TypeVar` with a default cannot follow a `TypeVarTuple` in a legacy `Generic[...]` or
`Protocol[...]` base. A specialization could bind the last type argument to the `TypeVar` or use its
default and bind one more argument to the pack.

```toml
[environment]
python-version = "3.13"
```

```py
from typing import ParamSpec, TypeVar, TypeVarTuple, Unpack, Generic, Protocol

T = TypeVar("T", default=int)
T2 = TypeVar("T2", default=str)
U = TypeVar("U")
Ts = TypeVarTuple("Ts")
Ts2 = TypeVarTuple("Ts2", default=Unpack[tuple[int, str]])
Us = TypeVarTuple("Us")
P = ParamSpec("P", default=[int, str])

# error: [invalid-type-variable-default] "Type parameter `T` with a default follows TypeVarTuple `Ts`"
class Foo(Generic[*Ts, T]): ...

# error: [invalid-type-variable-default]
class Bar(Generic[U, *Ts, T]): ...

# error: [invalid-type-variable-default]
class Baz(Protocol[*Ts, T]): ...

# error: [invalid-type-variable-default]
class Qux(Generic[*Ts, T, T2]): ...

# error: [invalid-type-variable-default]
class Quux(Generic[Unpack[Ts], T]): ...

# A parameter list for a ParamSpec is distinguishable from the types that fill the pack.
class Corge(Generic[Unpack[Us], P]): ...  # ok

# error: [invalid-generic-class] "Only one `TypeVarTuple` parameter is allowed in a `Generic` subscription"
class Grault(Generic[Unpack[Us], Unpack[Ts2]]): ...

# These are fine:
class Ok1(Generic[U, *Ts]): ...
class Ok2(Generic[U, Unpack[Ts]]): ...
```

A required `TypeVar` between the pack and the defaulted `TypeVar` leaves the same ambiguity.

```py
# snapshot: invalid-type-variable-default
class Separated(Generic[*Ts, U, T]): ...
```

```snapshot
error[invalid-type-variable-default]: TypeVars with defaults cannot follow a TypeVarTuple
  --> src/mdtest_snippet.py:36:33
   |
36 | class Separated(Generic[*Ts, U, T]): ...
   |                         ---     ^ `T` has a default
   |                         |
   |                         `Ts` is a TypeVarTuple
info: Using the default would let the TypeVarTuple consume an extra positional type argument
```

## Inferring constructor type arguments through growing recursive aliases

A constructor infers its type argument from an already-annotated recursive value. Each level of
children wraps the leaf type in another list, but the root's leaf type determines the
specialization.

```py
from typing import Generic, TypeVar

T = TypeVar("T")
U = TypeVar("U")
Growing = tuple[T, list["Growing[list[T]]"]]

class Root(Generic[U]):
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
from typing import Generic, TypeVar

T = TypeVar("T")
U = TypeVar("U")
V = TypeVar("V")
Tree = tuple[T, Sequence["Tree[Sequence[U], T]"]]

class FirstChild(Generic[V]):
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
from typing import Generic, TypeAlias, TypeVar
from typing_extensions import Self

T = TypeVar("T")

class Box(Generic[T]):
    value: T

    def __new__(cls, value: T) -> Self:
        return super().__new__(cls)

Nested: TypeAlias = Box["Nested | int"]

def copy(value: Nested) -> Nested:
    return Box(value.value)

def invalid() -> Nested:
    return Box("wrong")  # error: [invalid-explicit-return]
```

## Writable `__class__` protocol specializations

Specializing a writable `__class__` property to `object` still requires the exact class.

```py
from typing import Protocol, TypeVar

T = TypeVar("T")

class Just(Protocol[T]):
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

## Multiple inherited recursive protocol methods

A subclass with several inherited recursive methods satisfies the matching protocol specialization.
An arbitrary type argument does not satisfy `Chain[int]`.

```py
from __future__ import annotations
from collections.abc import Callable
from typing import Protocol, TypeVar

T = TypeVar("T")
A = TypeVar("A")

class Chain(Protocol[T]):
    def value(self) -> T:
        raise NotImplementedError
    def first(self: Chain[tuple[A]], callback: Callable[[A], T]) -> Chain[T]:
        raise NotImplementedError
    def second(self: Chain[tuple[A]], callback: Callable[[A], T]) -> Chain[T]:
        raise NotImplementedError
    def third(self: Chain[tuple[A]], callback: Callable[[A], T]) -> Chain[T]:
        raise NotImplementedError

class Concrete(Chain[T]): ...

def check(value: Concrete[T]) -> None:
    matching: Chain[T] = value  # ok
    incompatible: Chain[int] = value  # snapshot: invalid-assignment
```

```snapshot
error[invalid-assignment]: Object of type `Concrete[T@check]` is not assignable to `Chain[int]`
  --> src/mdtest_snippet.py:22:32
   |
22 |     incompatible: Chain[int] = value  # snapshot: invalid-assignment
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
from typing import Generic, Protocol, TypeVar

T = TypeVar("T")
S = TypeVar("S")

class Chain(Protocol[T]):
    def value(self) -> T:
        raise RuntimeError
    def step(self: Chain[tuple[S]], callback: Callable[[S], T]) -> None:
        raise RuntimeError

class Inherited(Chain[T]):
    def __init__(self, values: Iterable[T]) -> None: ...

class Structural(Generic[T]):
    def value(self) -> T:
        raise NotImplementedError
    def step(self: Chain[tuple[S]], callback: Callable[[S], T]) -> None:
        raise NotImplementedError

class Invalid(Generic[T]):
    def value(self) -> T:
        raise NotImplementedError
    def step(self: Chain[tuple[S]], callback: Callable[[S], str]) -> None:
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
class StructuralProtocol(Protocol[T]):
    def value(self) -> T: ...
    def step(self: Chain[tuple[S]], callback: Callable[[S], T]) -> None: ...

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
from typing import Protocol, TypeVar

T_co = TypeVar("T_co", covariant=True)

class Reader(Protocol[T_co]):
    def read(self) -> T_co: ...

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

## Structurally equivalent protocol receiver restrictions

Receiver annotations can match structurally even when their type arguments do not satisfy the
protocol's declared variance.

```py
from __future__ import annotations
from typing import Protocol, TypeVar

T_co = TypeVar("T_co", covariant=True)

class Recursive(Protocol[T_co]):
    def child(self) -> Recursive[T_co]: ...

class Required(Protocol):
    def method(self: Recursive[int]) -> None: ...

class Implementation:
    def child(self) -> Implementation:
        return self
    def method(self: Recursive[str]) -> None: ...

def accepts(value: Required) -> None: ...
def check(value: Implementation):
    accepts(value)  # ok
```

## Receiver requirements in constructor overloads

Each constructor overload checks its receiver restriction together with its arguments. The receiver
restriction also applies when every explicit argument has a default.

```py
from typing import Generic, TypeVar, overload

T = TypeVar("T")

class Required(Generic[T]):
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
from typing_extensions import Generic, Self, TypeAlias, TypeVar

T = TypeVar("T")
Identity: TypeAlias = T

class Box(Generic[T]):
    def mutate(self: Identity[Self], value: T) -> None: ...

def check(box: Box[int]) -> None:
    box.mutate(1)
```

## Unannotated subclass defaults inherit specialized declarations

An inherited annotation is specialized using the subclass's base arguments before it provides
context for an initializer. A further generic subclass retains its own type variables.

```py
from typing import Generic, TypeVar

T = TypeVar("T")
U = TypeVar("U")

class Base(Generic[T]):
    items: list[T]

class Integers(Base[int]):
    items = []

reveal_type(Integers.items)  # revealed: list[int]
reveal_type(Integers().items)  # revealed: list[int]

class Invalid(Base[int]):
    items = ["wrong"]  # error: [invalid-assignment]

class Child(Base[U]):
    items = []

def check(child: Child[str]) -> None:
    reveal_type(child.items)  # revealed: list[str]
    child.items.append(1)  # error: [invalid-argument-type]
```

## Calling differently specialized bound methods

Each arm retains the relationship between its receiver and the class's type argument, whether the
union is formed before or after accessing the method.

```py
from typing import Generic, TypeVar
from typing_extensions import Self

T = TypeVar("T")

class Box(Generic[T]):
    value: T

    def pair(self) -> tuple[Self, T]:
        return self, self.value

    def pair_with_values(self, values: list[T]) -> tuple[Self, T]:
        return self, self.value

def pairs(a: Box[str], b: Box[T], cond: bool):
    box = a if cond else b
    # revealed: tuple[Box[str], str] | tuple[Box[T@pairs], T@pairs]
    reveal_type(box.pair())

def pairs_reversed(a: Box[str], b: Box[T], cond: bool):
    box = b if cond else a
    # revealed: tuple[Box[T@pairs_reversed], T@pairs_reversed] | tuple[Box[str], str]
    reveal_type(box.pair())

def bound_pairs(a: Box[str], b: Box[T], cond: bool):
    pair = a.pair if cond else b.pair
    # revealed: tuple[Box[str], str] | tuple[Box[T@bound_pairs], T@bound_pairs]
    reveal_type(pair())

def bound_pairs_reversed(a: Box[str], b: Box[T], cond: bool):
    pair = b.pair if cond else a.pair
    # revealed: tuple[Box[T@bound_pairs_reversed], T@bound_pairs_reversed] | tuple[Box[str], str]
    reveal_type(pair())
```

An expected return type also provides context for the call:

```py
def contextual_argument(a: Box[str], b: Box[T], cond: bool) -> tuple[Box[str], str] | tuple[Box[T], T]:
    box = a if cond else b
    return box.pair_with_values([])  # ok

def inferred_result(a: Box[str], b: Box[T], cond: bool):
    box = a if cond else b
    # revealed: tuple[Box[str], str] | tuple[Box[T@inferred_result], T@inferred_result]
    reveal_type(box.pair_with_values([]))

def wrong_return(a: Box[str], b: Box[T], cond: bool) -> tuple[Box[str], str]:
    box = a if cond else b
    return box.pair()  # error: [invalid-explicit-return]
```

## Calling a union of generic methods

A method's type parameter is inferred from the argument without changing the caller's type
parameters or the receiver's specialization.

```py
from typing import Generic, TypeVar
from typing_extensions import Self

T = TypeVar("T")
U = TypeVar("U")

class Box(Generic[T]):
    value: T

    def pair(self, value: U) -> tuple[Self, T, U]:
        return self, self.value, value

def call(a: Box[str], b: Box[T], cond: bool, value: U):
    pair = a.pair if cond else b.pair
    # revealed: tuple[Box[str], str, U@call] | tuple[Box[T@call], T@call, U@call]
    reveal_type(pair(value))

def wrong_return(a: Box[str], b: Box[T], cond: bool, value: U) -> tuple[Box[str], str, int]:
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
from typing import TypeVar

T = TypeVar("T")

def compare(first: dict[str, T], second: dict[str, int]) -> None:
    for current in (first, second):
        for key, data in current.items():  # ok
            reveal_type(data)  # revealed: T@compare | int
            reveal_type(current.get(key))  # revealed: T@compare | None | int
```

## Attribute override specialization

Inherited attribute and property contracts use the superclass specialization. A mutable attribute
cannot narrow that specialized type, while a read-only property can.

```py
from typing import Generic, TypeVar

T = TypeVar("T")

class Base(Generic[T]):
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
from typing import Generic, TypeVar

T = TypeVar("T")

class Base(Generic[T]):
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
from typing import Any, Generic, TypeVar

T = TypeVar("T")

class Base(Generic[T]):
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
class Child(Any, Base[T]):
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
from typing import Generic, TypeVar

T = TypeVar("T")
BoundedT = TypeVar("BoundedT", bound=str)
S = TypeVar("S")
BoundedS = TypeVar("BoundedS", bound=str)

class Parent(Generic[T]):
    def get(self) -> T:
        raise NotImplementedError

    def put(self, value: T) -> None:
        pass

class Child(Parent[BoundedT]): ...

def narrow(value: Parent[S]) -> None:
    if isinstance(value, Child):
        reveal_type(value)  # revealed: Parent[S@narrow] & Child[Unknown]
        reveal_type(value.get())  # revealed: S@narrow & Unknown
        # TODO: `Parent[S]` still requires the argument to be assignable to `S`.
        value.put(42)

def narrow_bounded(value: Parent[BoundedS]) -> None:
    if isinstance(value, Child):
        reveal_type(value)  # revealed: Child[BoundedS@narrow_bounded]
```

The same applies when narrowing an intersection of two invariant generic bases.

```py
from ty_extensions import Intersection

class Other(Generic[T]):
    value: list[T]

class ChildBoth(Parent[BoundedT], Other[BoundedT]): ...

def narrow_intersection(value: Intersection[Parent[S], Other[S]]) -> None:
    if isinstance(value, ChildBoth):
        reveal_type(value)  # revealed: Parent[S@narrow_intersection] & Other[S@narrow_intersection] & ChildBoth[Unknown]

def narrow_intersection_bounded(value: Intersection[Parent[BoundedS], Other[BoundedS]]) -> None:
    if isinstance(value, ChildBoth):
        reveal_type(value)  # revealed: ChildBoth[BoundedS@narrow_intersection_bounded]
```

## Inheriting different specializations of a property

`String` can return `str` for the property inherited from `Base[Any]`. Combining it with `Integer`
also requires the property to return `int`, so the new subclass is invalid.

```py
from typing import Any, Generic, TypeVar

T = TypeVar("T")

class Base(Generic[T]):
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
