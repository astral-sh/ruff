# Method Resolution Order tests

Tests that assert that we can infer the correct MRO for a class.

It's extremely important for us to know the precise possible values of a class's Method Resolution
Order, or we won't be able to infer the correct type of attributes accessed from instances.

For documentation on method resolution orders, see:

- <https://docs.python.org/3/glossary.html#term-method-resolution-order>
- <https://docs.python.org/3/howto/mro.html#python-2-3-mro>

At runtime, the MRO for a class can be inspected using the `__mro__` attribute. However, rather than
special-casing inference of that attribute, we allow our inferred MRO of a class to be introspected
using the `ty_extensions._internal.reveal_mro` function. This is because the MRO ty infers for a
class will often be different than a class's "real MRO" at runtime. This is often deliberate and
desirable, but would be confusing to users. For example, typeshed pretends that builtin sequences
such as `tuple` and `list` inherit from `collections.abc.Sequence`, resulting in a much longer
inferred MRO for these classes than what they actually have at runtime. Other differences to "real
MROs" at runtime include the facts that ty's inferred MRO will often include non-class elements,
such as generic aliases, `Any` and `Unknown`.

## No bases

```py
from ty_extensions._internal import reveal_mro

class C: ...

reveal_mro(C)  # revealed: (<class 'C'>, <class 'object'>)
```

## The special case: `object` itself

```py
from ty_extensions._internal import reveal_mro

reveal_mro(object)  # revealed: (<class 'object'>,)
```

## Explicit inheritance from `object`

```py
from ty_extensions._internal import reveal_mro

class C(object): ...

reveal_mro(C)  # revealed: (<class 'C'>, <class 'object'>)
```

## Explicit inheritance from non-`object` single base

```py
from ty_extensions._internal import reveal_mro

class A: ...
class B(A): ...

reveal_mro(B)  # revealed: (<class 'B'>, <class 'A'>, <class 'object'>)
```

## Linearization of multiple bases

```py
from ty_extensions._internal import reveal_mro

class A: ...
class B: ...
class C(A, B): ...

reveal_mro(C)  # revealed: (<class 'C'>, <class 'A'>, <class 'B'>, <class 'object'>)
```

## Complex diamond inheritance (1)

This is "ex_2" from <https://docs.python.org/3/howto/mro.html#the-end>

```py
from ty_extensions._internal import reveal_mro

class O: ...
class X(O): ...
class Y(O): ...
class A(X, Y): ...
class B(Y, X): ...

reveal_mro(A)  # revealed: (<class 'A'>, <class 'X'>, <class 'Y'>, <class 'O'>, <class 'object'>)
reveal_mro(B)  # revealed: (<class 'B'>, <class 'Y'>, <class 'X'>, <class 'O'>, <class 'object'>)
```

## Complex diamond inheritance (2)

This is "ex_5" from <https://docs.python.org/3/howto/mro.html#the-end>

```py
from ty_extensions._internal import reveal_mro

class O: ...
class F(O): ...
class E(O): ...
class D(O): ...
class C(D, F): ...
class B(D, E): ...
class A(B, C): ...

# revealed: (<class 'C'>, <class 'D'>, <class 'F'>, <class 'O'>, <class 'object'>)
reveal_mro(C)
# revealed: (<class 'B'>, <class 'D'>, <class 'E'>, <class 'O'>, <class 'object'>)
reveal_mro(B)
# revealed: (<class 'A'>, <class 'B'>, <class 'C'>, <class 'D'>, <class 'E'>, <class 'F'>, <class 'O'>, <class 'object'>)
reveal_mro(A)
```

## Complex diamond inheritance (3)

This is "ex_6" from <https://docs.python.org/3/howto/mro.html#the-end>

```py
from ty_extensions._internal import reveal_mro

class O: ...
class F(O): ...
class E(O): ...
class D(O): ...
class C(D, F): ...
class B(E, D): ...
class A(B, C): ...

# revealed: (<class 'C'>, <class 'D'>, <class 'F'>, <class 'O'>, <class 'object'>)
reveal_mro(C)
# revealed: (<class 'B'>, <class 'E'>, <class 'D'>, <class 'O'>, <class 'object'>)
reveal_mro(B)
# revealed: (<class 'A'>, <class 'B'>, <class 'E'>, <class 'C'>, <class 'D'>, <class 'F'>, <class 'O'>, <class 'object'>)
reveal_mro(A)
```

## Complex diamond inheritance (4)

This is "ex_9" from <https://docs.python.org/3/howto/mro.html#the-end>

```py
from ty_extensions._internal import reveal_mro

class O: ...
class A(O): ...
class B(O): ...
class C(O): ...
class D(O): ...
class E(O): ...
class K1(A, B, C): ...
class K2(D, B, E): ...
class K3(D, A): ...
class Z(K1, K2, K3): ...

# revealed: (<class 'K1'>, <class 'A'>, <class 'B'>, <class 'C'>, <class 'O'>, <class 'object'>)
reveal_mro(K1)
# revealed: (<class 'K2'>, <class 'D'>, <class 'B'>, <class 'E'>, <class 'O'>, <class 'object'>)
reveal_mro(K2)
# revealed: (<class 'K3'>, <class 'D'>, <class 'A'>, <class 'O'>, <class 'object'>)
reveal_mro(K3)
# revealed: (<class 'Z'>, <class 'K1'>, <class 'K2'>, <class 'K3'>, <class 'D'>, <class 'A'>, <class 'B'>, <class 'C'>, <class 'E'>, <class 'O'>, <class 'object'>)
reveal_mro(Z)
```

## Inheritance from `Unknown`

```py
from ty_extensions._internal import reveal_mro
from does_not_exist import DoesNotExist  # error: [import-not-found]

class A(DoesNotExist): ...
class B: ...
class C: ...
class D(A, B, C): ...
class E(B, C): ...
class F(E, A): ...

reveal_mro(A)  # revealed: (<class 'A'>, Unknown, <class 'object'>)
reveal_mro(D)  # revealed: (<class 'D'>, <class 'A'>, Unknown, <class 'B'>, <class 'C'>, <class 'object'>)
reveal_mro(E)  # revealed: (<class 'E'>, <class 'B'>, <class 'C'>, <class 'object'>)
# revealed: (<class 'F'>, <class 'E'>, <class 'B'>, <class 'C'>, <class 'A'>, Unknown, <class 'object'>)
reveal_mro(F)
```

## Inheritance with intersections that include `Unknown`

An intersection that includes `Unknown` or `Any` is permitted as long as the intersection is not
disjoint from `type`.

```py
from ty_extensions._internal import reveal_mro
from does_not_exist import DoesNotExist  # error: [import-not-found]

reveal_type(DoesNotExist)  # revealed: Unknown

if hasattr(DoesNotExist, "__mro__"):
    reveal_type(DoesNotExist)  # revealed: Unknown & <Protocol with members '__mro__'>

    class Foo(DoesNotExist): ...  # no error!
    reveal_mro(Foo)  # revealed: (<class 'Foo'>, Unknown, <class 'object'>)

if not isinstance(DoesNotExist, type):
    reveal_type(DoesNotExist)  # revealed: Unknown & ~type

    class Foo(DoesNotExist): ...  # error: [unsupported-base]
    reveal_mro(Foo)  # revealed: (<class 'Foo'>, Unknown, <class 'object'>)
```

## Inheritance from `type[Any]` and `type[Unknown]`

Using `type[T]` for a non-dynamic `T` as a base keeps the class analyzable, even though the exact
MRO cannot be determined:

```py
from ty_extensions._internal import reveal_mro

class Base:
    base_attr: int = 1

def f(x: type[Base]):
    class Foo(x): ...  # error: [unsupported-base]
    reveal_mro(Foo)  # revealed: (<class 'Foo'>, Unknown, <class 'object'>)
```

Inheritance from `type[Any]` and `type[Unknown]` is also permitted, in keeping with the gradual
guarantee:

```py
from typing import Any
from ty_extensions import Intersection
from ty_extensions._internal import Unknown, reveal_mro

def f(x: type[Any], y: Intersection[Unknown, type[Any]]):
    class Foo(x): ...
    reveal_mro(Foo)  # revealed: (<class 'Foo'>, Any, <class 'object'>)

    class Bar(y): ...
    reveal_mro(Bar)  # revealed: (<class 'Bar'>, Unknown, <class 'object'>)
```

## `__bases__` lists that cause errors at runtime

If the class's `__bases__` cause an exception to be raised at runtime and therefore the class
creation to fail, we infer the class's `__mro__` as being `[<class>, Unknown, object]`:

```py
from ty_extensions._internal import reveal_mro

# error: [inconsistent-mro] "Cannot create a consistent method resolution order (MRO) for class `Foo` with bases list `[<class 'object'>, <class 'int'>]`"
class Foo(object, int): ...

reveal_mro(Foo)  # revealed: (<class 'Foo'>, Unknown, <class 'object'>)

class Bar(Foo): ...

reveal_mro(Bar)  # revealed: (<class 'Bar'>, <class 'Foo'>, Unknown, <class 'object'>)

# This is the `TypeError` at the bottom of "ex_2"
# in the examples at <https://docs.python.org/3/howto/mro.html#the-end>
class O: ...
class X(O): ...
class Y(O): ...
class A(X, Y): ...
class B(Y, X): ...

reveal_mro(A)  # revealed: (<class 'A'>, <class 'X'>, <class 'Y'>, <class 'O'>, <class 'object'>)
reveal_mro(B)  # revealed: (<class 'B'>, <class 'Y'>, <class 'X'>, <class 'O'>, <class 'object'>)

# error: [inconsistent-mro] "Cannot create a consistent method resolution order (MRO) for class `Z` with bases list `[<class 'A'>, <class 'B'>]`"
class Z(A, B): ...

reveal_mro(Z)  # revealed: (<class 'Z'>, Unknown, <class 'object'>)

class AA(Z): ...

reveal_mro(AA)  # revealed: (<class 'AA'>, <class 'Z'>, Unknown, <class 'object'>)
```

## Fallback MROs keep `object` last

A class cannot inherit from `object` before another base. Its fallback MRO retains the known bases
for member lookup, but defers `object` to the end. Subclasses also keep `object` last, whether they
use single or multiple inheritance.

```py
from typing import Any
from ty_extensions._internal import reveal_mro

class A:
    value: int

class Other: ...

# error: [inconsistent-mro]
Broken = type("Broken", (object, A), {})

class Child(Broken): ...
class Multiple(Broken, Other): ...

reveal_mro(Broken)  # revealed: (<class 'Broken'>, <class 'A'>, <class 'object'>)
reveal_mro(Child)  # revealed: (<class 'Child'>, <class 'Broken'>, <class 'A'>, <class 'object'>)
# revealed: (<class 'Multiple'>, <class 'Broken'>, <class 'A'>, <class 'Other'>, <class 'object'>)
reveal_mro(Multiple)
reveal_type(Multiple().value)  # revealed: int
```

The same fallback applies when a gradual base suppresses the MRO error.

```py
Gradual = type("Gradual", (object, A, Any), {})

reveal_mro(Gradual)  # revealed: (<class 'Gradual'>, <class 'A'>, Any, <class 'object'>)
```

## `__bases__` includes a `Union`

We don't support union types in a class's bases; a base must resolve to a single `ClassType`. If we
find a union type in a class's bases, we infer the class's `__mro__` as being
`[<class>, Unknown, object]`, the same as for MROs that cause errors at runtime.

```py
from ty_extensions._internal import reveal_mro

def returns_bool() -> bool:
    return True

class A: ...
class B: ...

if returns_bool():
    x = A
else:
    x = B

reveal_type(x)  # revealed: <class 'A'> | <class 'B'>

# snapshot: unsupported-base
class Foo(x): ...

reveal_mro(Foo)  # revealed: (<class 'Foo'>, Unknown, <class 'object'>)

def f():
    if returns_bool():
        class C: ...

    else:
        class C: ...

    class D(C): ...  # snapshot: unsupported-base
```

```snapshot
warning[unsupported-base]: Unsupported class base
  --> src/mdtest_snippet.py:17:11
   |
17 | class Foo(x): ...
   |           ^ Has type `<class 'A'> | <class 'B'>`
info: ty cannot resolve a consistent method resolution order (MRO) for class `Foo` due to this base
info: Only class objects or `Any` are supported as class bases


warning[unsupported-base]: Unsupported class base
  --> src/mdtest_snippet.py:28:13
   |
28 |     class D(C): ...  # snapshot: unsupported-base
   |             ^ Has type `<class 'mdtest_snippet.<locals of function 'f'>.C @ src/mdtest_snippet.py:23:15'> | <class 'mdtest_snippet.<locals of function 'f'>.C @ src/mdtest_snippet.py:26:15'>`
info: ty cannot resolve a consistent method resolution order (MRO) for class `D` due to this base
info: Only class objects or `Any` are supported as class bases
```

## `UnionType` instances are now allowed as a base

This is not legal:

```py
class A: ...
class B: ...

EitherOr = A | B

# error: [invalid-base] "Invalid class base with type `<types.UnionType special-form 'A | B'>`"
class Foo(EitherOr): ...
```

## `__bases__` is a union of a dynamic type and valid bases

If a dynamic type such as `Any` or `Unknown` is one of the elements in the union, and all other
types _would be_ valid class bases, we do not emit an `invalid-base` or `unsupported-base`
diagnostic, and we use the dynamic type as a base to prevent further downstream errors.

```py
from typing import Any
from ty_extensions._internal import reveal_mro

def _(flag: bool, any: Any):
    if flag:
        Base = any
    else:
        class Base: ...

    class Foo(Base): ...
    reveal_mro(Foo)  # revealed: (<class 'Foo'>, Any, <class 'object'>)
```

## `__bases__` includes multiple `Union`s

```py
from ty_extensions._internal import reveal_mro

def returns_bool() -> bool:
    return True

class A: ...
class B: ...
class C: ...
class D: ...

if returns_bool():
    x = A
else:
    x = B

if returns_bool():
    y = C
else:
    y = D

reveal_type(x)  # revealed: <class 'A'> | <class 'B'>
reveal_type(y)  # revealed: <class 'C'> | <class 'D'>

# error: 11 [unsupported-base] "Unsupported class base with type `<class 'A'> | <class 'B'>`"
# error: 14 [unsupported-base] "Unsupported class base with type `<class 'C'> | <class 'D'>`"
class Foo(x, y): ...

reveal_mro(Foo)  # revealed: (<class 'Foo'>, Unknown, <class 'object'>)
```

## `__bases__` lists that cause errors... now with `Union`s

```py
from ty_extensions._internal import reveal_mro

def returns_bool() -> bool:
    return True

class O: ...
class X(O): ...
class Y(O): ...

if returns_bool():
    foo = Y
else:
    foo = object

# error: 21 [unsupported-base] "Unsupported class base with type `<class 'Y'> | <class 'object'>`"
class PossibleError(foo, X): ...

reveal_mro(PossibleError)  # revealed: (<class 'PossibleError'>, Unknown, <class 'object'>)

class A(X, Y): ...

reveal_mro(A)  # revealed: (<class 'A'>, <class 'X'>, <class 'Y'>, <class 'O'>, <class 'object'>)

if returns_bool():
    class B(X, Y): ...

else:
    class B(Y, X): ...

# revealed: (<class 'mdtest_snippet.B @ src/mdtest_snippet.py:25:11'>, <class 'X'>, <class 'Y'>, <class 'O'>, <class 'object'>) | (<class 'mdtest_snippet.B @ src/mdtest_snippet.py:28:11'>, <class 'Y'>, <class 'X'>, <class 'O'>, <class 'object'>)
reveal_mro(B)

# error: 12 [unsupported-base] "Unsupported class base with type `<class 'mdtest_snippet.B @ src/mdtest_snippet.py:25:11'> | <class 'mdtest_snippet.B @ src/mdtest_snippet.py:28:11'>`"
class Z(A, B): ...

reveal_mro(Z)  # revealed: (<class 'Z'>, Unknown, <class 'object'>)
```

## `__bases__` lists that include objects that are not instances of `type`

```py
class Foo(2): ...  # snapshot: invalid-base
```

```snapshot
error[invalid-base]: Invalid class base with type `Literal[2]`
 --> src/mdtest_snippet.py:1:11
  |
1 | class Foo(2): ...  # snapshot: invalid-base
  |           ^
info: Definition of class `Foo` will raise `TypeError` at runtime
```

A base that is not an instance of `type` but does have an `__mro_entries__` method will not raise an
exception at runtime, so we issue `unsupported-base` rather than `invalid-base`:

```py
class Foo:
    def __mro_entries__(self, bases: tuple[type, ...]) -> tuple[type, ...]:
        return ()

class Bar(Foo()): ...  # snapshot: unsupported-base
```

```snapshot
warning[unsupported-base]: Unsupported class base
 --> src/mdtest_snippet.py:6:11
  |
6 | class Bar(Foo()): ...  # snapshot: unsupported-base
  |           ^^^^^ Has type `Foo`
info: ty cannot resolve a consistent method resolution order (MRO) for class `Bar` due to this base
info: Only class objects or `Any` are supported as class bases
```

But for objects that have badly defined `__mro_entries__`, `invalid-base` is emitted rather than
`unsupported-base`:

```py
class Bad1:
    def __mro_entries__(self, bases, extra_arg):
        return ()

class Bad2:
    def __mro_entries__(self, bases) -> int:
        return 42

class BadSub1(Bad1()): ...  # snapshot: invalid-base
class BadSub2(Bad2()): ...  # snapshot: invalid-base
```

```snapshot
error[invalid-base]: Invalid class base with type `Bad1`
  --> src/mdtest_snippet.py:15:15
   |
15 | class BadSub1(Bad1()): ...  # snapshot: invalid-base
   |               ^^^^^^
info: Definition of class `BadSub1` will raise `TypeError` at runtime
info: An instance type is only a valid class base if it has a valid `__mro_entries__` method
info: Type `Bad1` has an `__mro_entries__` method, but it cannot be called with the expected arguments
info: Expected a signature at least as permissive as `def __mro_entries__(self, bases: tuple[type, ...], /) -> tuple[type, ...]`


error[invalid-base]: Invalid class base with type `Bad2`
  --> src/mdtest_snippet.py:16:15
   |
16 | class BadSub2(Bad2()): ...  # snapshot: invalid-base
   |               ^^^^^^
info: Definition of class `BadSub2` will raise `TypeError` at runtime
info: An instance type is only a valid class base if it has a valid `__mro_entries__` method
info: Type `Bad2` has an `__mro_entries__` method, but it does not return a tuple of types
```

For a union base where one member lacks `__mro_entries__`, `invalid-base` should be emitted with a
sub-diagnostic identifying the problematic union member:

```py
class HasMroEntries:
    def __mro_entries__(self, bases: tuple[type, ...]) -> tuple[type, ...]:
        return ()

class NoMroEntries: ...

def _(base: HasMroEntries | NoMroEntries):
    class Foo(base): ...  # snapshot: invalid-base
```

```snapshot
error[invalid-base]: Invalid class base with type `HasMroEntries | NoMroEntries`
  --> src/mdtest_snippet.py:24:15
   |
24 |     class Foo(base): ...  # snapshot: invalid-base
   |               ^^^^
info: Definition of class `Foo` will raise `TypeError` at runtime
info: An instance type is only a valid class base if it has a valid `__mro_entries__` method
info: Type `HasMroEntries | NoMroEntries` may have an `__mro_entries__` attribute, but it may be missing
info: `NoMroEntries` does not implement `__mro_entries__`
```

## `__bases__` lists with duplicate bases

```py
from ty_extensions._internal import reveal_mro

class Foo(str, str): ...  # snapshot: duplicate-base

reveal_mro(Foo)  # revealed: (<class 'Foo'>, Unknown, <class 'object'>)
```

```snapshot
error[duplicate-base]: Duplicate base class `str`
 --> src/mdtest_snippet.py:3:7
  |
3 | class Foo(str, str): ...  # snapshot: duplicate-base
  |       ^^^ ---  ^^^ Class `str` later repeated here
  |           |
  |           Class `str` first included in bases list here
info: Definition of class `Foo` will raise `TypeError` at runtime
```

```py
class Spam: ...
class Eggs: ...
class Bar: ...
class Baz: ...

# fmt: off

# snapshot: duplicate-base
# snapshot: duplicate-base
class Ham(
    Spam,
    Eggs,
    Bar,
    Baz,
    Spam,
    Eggs,
): ...

# fmt: on

reveal_mro(Ham)  # revealed: (<class 'Ham'>, Unknown, <class 'object'>)
```

```snapshot
error[duplicate-base]: Duplicate base class `Eggs`
  --> src/mdtest_snippet.py:15:7
   |
15 | class Ham(
   |       ^^^
16 |     Spam,
17 |     Eggs,
   |     ---- Class `Eggs` first included in bases list here
18 |     Bar,
19 |     Baz,
20 |     Spam,
21 |     Eggs,
   |     ^^^^ Class `Eggs` later repeated here
info: Definition of class `Ham` will raise `TypeError` at runtime


error[duplicate-base]: Duplicate base class `Spam`
  --> src/mdtest_snippet.py:15:7
   |
15 | class Ham(
   |       ^^^
16 |     Spam,
   |     ---- Class `Spam` first included in bases list here
17 |     Eggs,
18 |     Bar,
19 |     Baz,
20 |     Spam,
   |     ^^^^ Class `Spam` later repeated here
info: Definition of class `Ham` will raise `TypeError` at runtime
```

```py
class Mushrooms: ...
class Omelette(Spam, Eggs, Mushrooms, Mushrooms): ...  # snapshot: duplicate-base

reveal_mro(Omelette)  # revealed: (<class 'Omelette'>, Unknown, <class 'object'>)
```

```snapshot
error[duplicate-base]: Duplicate base class `Mushrooms`
  --> src/mdtest_snippet.py:28:7
   |
28 | class Omelette(Spam, Eggs, Mushrooms, Mushrooms): ...  # snapshot: duplicate-base
   |       ^^^^^^^^             ---------  ^^^^^^^^^ Class `Mushrooms` later repeated here
   |                            |
   |                            Class `Mushrooms` first included in bases list here
info: Definition of class `Omelette` will raise `TypeError` at runtime
```

```py
# fmt: off

# snapshot: duplicate-base
class VeryEggyOmelette(
    Eggs,
    Ham,
    Spam,
    Eggs,
    Mushrooms,
    Bar,
    Eggs,
    Baz,
    Eggs,
): ...

# fmt: off
```

```snapshot
error[duplicate-base]: Duplicate base class `Eggs`
  --> src/mdtest_snippet.py:34:7
   |
34 | class VeryEggyOmelette(
   |       ^^^^^^^^^^^^^^^^
35 |     Eggs,
   |     ---- Class `Eggs` first included in bases list here
36 |     Ham,
37 |     Spam,
38 |     Eggs,
   |     ^^^^ Class `Eggs` later repeated here
39 |     Mushrooms,
40 |     Bar,
41 |     Eggs,
   |     ^^^^ Class `Eggs` later repeated here
42 |     Baz,
43 |     Eggs,
   |     ^^^^ Class `Eggs` later repeated here
info: Definition of class `VeryEggyOmelette` will raise `TypeError` at runtime
```

A `type: ignore` comment can only suppress `duplicate-bases` errors if it is on the same line as the
class name:

```py
# fmt: off

class A: ...

class B(  # type: ignore[ty:duplicate-base]
    A,
    A,
): ...

class C(  # snapshot: duplicate-base
    A,
    A
# snapshot: unused-type-ignore-comment
):  # type: ignore[ty:duplicate-base]
    x: int

# fmt: on
```

```snapshot
error[duplicate-base]: Duplicate base class `A`
  --> src/mdtest_snippet.py:56:7
   |
56 | class C(  # snapshot: duplicate-base
   |       ^
57 |     A,
   |     - Class `A` first included in bases list here
58 |     A
   |     ^ Class `A` later repeated here
info: Definition of class `C` will raise `TypeError` at runtime


warning[unused-type-ignore-comment]: Unused `type: ignore` directive
  --> src/mdtest_snippet.py:60:5
   |
60 | ):  # type: ignore[ty:duplicate-base]
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove the unused suppression comment
   |
59 | # snapshot: unused-type-ignore-comment
   - ):  # type: ignore[ty:duplicate-base]
60 + ):
61 |     x: int
   |
```

This is a limitation that we live with for now, since it seems anyway highly unlikely that anybody
would want to suppress a `duplicate-base` diagnostic.

## `__bases__` lists with duplicate `Unknown` bases

We do not emit errors on classes where multiple bases are inferred as `Unknown`, `Todo` or `Any`.
Usually having duplicate bases in a bases list like this would cause us to emit a diagnostic;
however, for gradual types this would break the
[gradual guarantee](https://typing.python.org/en/latest/spec/concepts.html#the-gradual-guarantee):
the dynamic base can usually be materialised to a type that would lead to a resolvable MRO.

```py
from ty_extensions._internal import reveal_mro
from unresolvable_module import UnknownBase1, UnknownBase2  # error: [import-not-found]

reveal_type(UnknownBase1)  # revealed: Unknown
reveal_type(UnknownBase2)  # revealed: Unknown

# no error here -- we respect the gradual guarantee:
class Foo(UnknownBase1, UnknownBase2): ...

reveal_mro(Foo)  # revealed: (<class 'Foo'>, Unknown, <class 'object'>)
```

However, if there are duplicate class elements, we do emit an error, even if there are also multiple
dynamic members. The following class definition will definitely fail, no matter what the dynamic
bases materialize to:

```py
# error: [duplicate-base] "Duplicate base class `Foo`"
class Bar(UnknownBase1, Foo, UnknownBase2, Foo): ...

reveal_mro(Bar)  # revealed: (<class 'Bar'>, Unknown, <class 'object'>)
```

Starred bases that expand to fixed-length tuples still report diagnostics for the unpacked base
entries:

```py
from ty_extensions._internal import reveal_mro

duplicate_bases = (int, int)
invalid_bases = (int, 1)

# error: [duplicate-base] "Duplicate base class `int`"
class InlineDuplicateBases(*(int, int)): ...

# error: [duplicate-base] "Duplicate base class `int`"
class NameDuplicateBases(*duplicate_bases): ...

reveal_mro(InlineDuplicateBases)  # revealed: (<class 'InlineDuplicateBases'>, Unknown, <class 'object'>)
reveal_mro(NameDuplicateBases)  # revealed: (<class 'NameDuplicateBases'>, Unknown, <class 'object'>)

# error: [invalid-base] "Invalid class base with type `Literal[1]`"
class StarredInvalidBases(*invalid_bases): ...
```

Per-base lint checks also see the unpacked entries:

```py
from typing import Generic, NamedTuple, Protocol

# error: [inconsistent-mro]
# error: [subclass-of-final-class]
class InheritsFromFinalViaStarred(*(int, bool)): ...

final_bases = (int, bool)

# error: [inconsistent-mro]
# error: [subclass-of-final-class]
class InheritsFromFinalViaNamedStarred(*final_bases): ...

# error: [instance-layout-conflict]
# error: [invalid-named-tuple]
# error: [invalid-named-tuple]
class NamedTupleWithStarredBases(NamedTuple, *(int, str)): ...

# error: [inconsistent-mro]
# error: [invalid-protocol]
# error: [invalid-protocol]
class ProtocolWithStarredBases(Protocol, *(int, str)): ...

# error: [invalid-base]
class BareGenericInStarred(*(int, Generic)): ...
```

## Inline tuple-literal starred bases point diagnostics at unpacked elements

```py
# snapshot: duplicate-base
class InlineTupleDuplicateBases(*(int, int)): ...

# snapshot: invalid-base
class InlineTupleInvalidBases(*(int, 1)): ...
```

```snapshot
error[duplicate-base]: Duplicate base class `int`
 --> src/mdtest_snippet.py:2:7
  |
2 | class InlineTupleDuplicateBases(*(int, int)): ...
  |       ^^^^^^^^^^^^^^^^^^^^^^^^^   ---  ^^^ Class `int` later repeated here
  |                                   |
  |                                   Class `int` first included in bases list here
info: Definition of class `InlineTupleDuplicateBases` will raise `TypeError` at runtime


error[invalid-base]: Invalid class base with type `Literal[1]`
 --> src/mdtest_snippet.py:5:38
  |
5 | class InlineTupleInvalidBases(*(int, 1)): ...
  |                                      ^
info: Definition of class `InlineTupleInvalidBases` will raise `TypeError` at runtime
```

## Unrelated objects inferred as `Any`/`Unknown` do not have special `__mro__` attributes

```py
from does_not_exist import unknown_object  # error: [import-not-found]

reveal_type(unknown_object)  # revealed: Unknown
reveal_type(unknown_object.__mro__)  # revealed: Unknown
```

## MROs of classes that use multiple inheritance with generic aliases and subscripted `Generic`

```py
from typing import Generic, TypeVar, Iterator
from ty_extensions._internal import reveal_mro

T = TypeVar("T")

class peekable(Generic[T], Iterator[T]): ...

# revealed: (<class 'peekable[Unknown]'>, <class 'Iterator[T@peekable]'>, <class 'Iterable[T@peekable]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(peekable)

class peekable2(Iterator[T], Generic[T]): ...

# revealed: (<class 'peekable2[Unknown]'>, <class 'Iterator[T@peekable2]'>, <class 'Iterable[T@peekable2]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(peekable2)

class Base: ...
class Intermediate(Base, Generic[T]): ...
class Sub(Intermediate[T], Base): ...

# revealed: (<class 'Sub[Unknown]'>, <class 'Intermediate[T@Sub]'>, <class 'Base'>, typing.Generic, <class 'object'>)
reveal_mro(Sub)
```

## Generic ancestors shared by multiple inheritance paths

A generic ancestor appears only once in the MRO, even when one inheritance path leaves its type
arguments unspecified. A concrete override on the other path takes precedence over that ancestor.

```py
from typing import Generic, TypeVar
from ty_extensions._internal import reveal_mro

T = TypeVar("T")

class Base(Generic[T]):
    item: T

    def method(self) -> object: ...

class Unspecified(Base): ...  # error: [missing-type-argument]

class Concrete(Base[int]):
    def method(self) -> int:
        return 0

class Child(Unspecified, Concrete): ...

# revealed: (<class 'Child'>, <class 'Unspecified'>, <class 'Concrete'>, <class 'Base[Unknown]'>, typing.Generic, <class 'object'>)
reveal_mro(Child)
reveal_type(Child().method())  # revealed: int
reveal_type(Child().item)  # revealed: Unknown
```

The same ordering applies when the first path supplies the type argument and the concrete override
inherits an unspecified specialization. The first path's specialization remains available for
inherited attributes.

```py
class Specialized(Base[int]): ...

class UnspecifiedConcrete(Unspecified):
    def method(self) -> int:
        return 0

class Other(Specialized, UnspecifiedConcrete): ...

# revealed: (<class 'Other'>, <class 'Specialized'>, <class 'UnspecifiedConcrete'>, <class 'Unspecified'>, <class 'Base[int]'>, typing.Generic, <class 'object'>)
reveal_mro(Other)
reveal_type(Other().method())  # revealed: int
reveal_type(Other().item)  # revealed: int
```

Classes created with `type()` use the same ordering.

```py
Dynamic = type("Dynamic", (Unspecified, Concrete), {})

# revealed: (<class 'Dynamic'>, <class 'Unspecified'>, <class 'Concrete'>, <class 'Base[Unknown]'>, typing.Generic, <class 'object'>)
reveal_mro(Dynamic)
reveal_type(Dynamic().method())  # revealed: int
```

## Duplicate generic bases

Different specializations of the same class are still duplicate bases when both appear directly in
the bases list.

```py
from typing import Generic, TypeVar

T = TypeVar("T")

class Base(Generic[T]): ...

# error: [duplicate-base]
class Duplicate(Base[int], Base[str]): ...
```

## Unresolvable MROs involving generics have the original bases reported in the error message, not the resolved bases

```py
from typing_extensions import Protocol, TypeVar, Generic

T = TypeVar("T", covariant=True)

class Foo(Protocol): ...
class Bar(Protocol[T]): ...
class Baz(Protocol[T], Foo, Bar[T]): ...  # snapshot: inconsistent-mro
```

```snapshot
error[inconsistent-mro]: Cannot create a consistent method resolution order (MRO) for class `Baz` with bases list `[<special-form 'typing.Protocol[T]'>, <class 'Foo'>, <class 'Bar[T@Baz]'>]`
 --> src/mdtest_snippet.py:7:7
  |
7 | class Baz(Protocol[T], Foo, Bar[T]): ...  # snapshot: inconsistent-mro
  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Classes that inherit from themselves

These are invalid, but we need to be able to handle them gracefully without panicking.

```pyi
from ty_extensions._internal import reveal_mro

class Foo(Foo): ...  # error: [cyclic-class-definition]

reveal_type(Foo)  # revealed: <class 'Foo'>
reveal_mro(Foo)  # revealed: (<class 'Foo'>, Unknown, <class 'object'>)

class Bar: ...
class Baz: ...
class Boz(Bar, Baz, Boz): ...  # error: [cyclic-class-definition]

reveal_type(Boz)  # revealed: <class 'Boz'>
reveal_mro(Boz)  # revealed: (<class 'Boz'>, Unknown, <class 'object'>)
```

## Classes with indirect cycles in their MROs

These are similarly unlikely, but we still shouldn't crash:

```pyi
from ty_extensions._internal import reveal_mro

class Foo(Bar): ...  # error: [cyclic-class-definition]
class Bar(Baz): ...  # error: [cyclic-class-definition]
class Baz(Foo): ...  # error: [cyclic-class-definition]

reveal_mro(Foo)  # revealed: (<class 'Foo'>, Unknown, <class 'object'>)
reveal_mro(Bar)  # revealed: (<class 'Bar'>, Unknown, <class 'object'>)
reveal_mro(Baz)  # revealed: (<class 'Baz'>, Unknown, <class 'object'>)
```

## Classes with cycles in their MROs, and multiple inheritance

```pyi
from ty_extensions._internal import reveal_mro

class Spam: ...
class Foo(Bar): ...  # error: [cyclic-class-definition]
class Bar(Baz): ...  # error: [cyclic-class-definition]
class Baz(Foo, Spam): ...  # error: [cyclic-class-definition]

reveal_mro(Foo)  # revealed: (<class 'Foo'>, Unknown, <class 'object'>)
reveal_mro(Bar)  # revealed: (<class 'Bar'>, Unknown, <class 'object'>)
reveal_mro(Baz)  # revealed: (<class 'Baz'>, Unknown, <class 'object'>)
```

## Overlapping inheritance cycles

`B` and `C` form a cycle, but `C`'s other base closes a second cycle through `A`. Only `D` inherits
a cycle without participating in one.

```pyi
class A(B): ...  # error: [cyclic-class-definition]
class B(C): ...  # error: [cyclic-class-definition]
class C(B, A): ...  # error: [cyclic-class-definition]
class D(B): ...
```

## Classes with cycles in their MRO, and a sub-graph

```pyi
from ty_extensions._internal import reveal_mro

class FooCycle(BarCycle): ...  # error: [cyclic-class-definition]
class Foo: ...
class BarCycle(FooCycle): ...  # error: [cyclic-class-definition]
class Bar(Foo): ...

# Avoid emitting the errors for these. The classes have cyclic superclasses,
# but are not themselves cyclic...
class Baz(Bar, BarCycle): ...
class Spam(Baz): ...

reveal_mro(FooCycle)  # revealed: (<class 'FooCycle'>, Unknown, <class 'object'>)
reveal_mro(BarCycle)  # revealed: (<class 'BarCycle'>, Unknown, <class 'object'>)
reveal_mro(Baz)  # revealed: (<class 'Baz'>, Unknown, <class 'object'>)
reveal_mro(Spam)  # revealed: (<class 'Spam'>, Unknown, <class 'object'>)
```

## Other classes with possible cycles

```toml
[environment]
python-version = "3.13"
```

```pyi
from ty_extensions._internal import reveal_mro

class C(C.a): ...

reveal_type(C.__class__)  # revealed: <class 'type'>
reveal_mro(C)  # revealed: (<class 'C'>, Unknown, <class 'object'>)

class D(D.a):  # error: [unsupported-base]
    a: D

reveal_type(D.__class__)  # revealed: <class 'type'>
reveal_mro(D)  # revealed: (<class 'D'>, Unknown, <class 'object'>)

class E[T](E.a): ...

reveal_type(E.__class__)  # revealed: <class 'type'>
reveal_mro(E)  # revealed: (<class 'E[Unknown]'>, Unknown, typing.Generic, <class 'object'>)

class F[T](F(), F): ...  # error: [cyclic-class-definition]

reveal_type(F.__class__)  # revealed: type[Unknown]
reveal_mro(F)  # revealed: (<class 'F[Unknown]'>, Unknown, <class 'object'>)
```

## `builtins.NotImplemented`

Typeshed tells us that `NotImplementedType` inherits from `Any`, but that causes more problems for
us than it fixes. We override typeshed here so that we understand `NotImplementedType` as inheriting
directly from `object` (as it does at runtime).

```py
import types
from ty_extensions._internal import reveal_mro

reveal_mro(types.NotImplementedType)  # revealed: (<class 'NotImplementedType'>, <class 'object'>)
reveal_mro(type(NotImplemented))  # revealed: (<class 'NotImplementedType'>, <class 'object'>)
```
