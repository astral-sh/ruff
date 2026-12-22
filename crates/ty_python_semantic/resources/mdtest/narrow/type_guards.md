# User-defined type guards

User-defined type guards are functions of which the return type is either `TypeGuard[...]` or
`TypeIs[...]`.

## Display

```py
from ty_extensions import Intersection, Not
from ty_extensions._internal import TypeOf
from typing_extensions import TypeGuard, TypeIs

def _(
    a: TypeGuard[str],
    b: TypeIs[str | int],
    c: TypeGuard[bool],
    d: TypeIs[tuple[TypeOf[bytes]]],
    e: TypeGuard,  # error: [invalid-type-form] "`typing.TypeGuard` requires exactly one argument when used in a parameter annotation"
    f: TypeIs,  # error: [invalid-type-form] "`typing.TypeIs` requires exactly one argument when used in a parameter annotation"
):
    reveal_type(a)  # revealed: TypeGuard[str]
    reveal_type(b)  # revealed: TypeIs[str | int]
    reveal_type(c)  # revealed: TypeGuard[bool]
    reveal_type(d)  # revealed: TypeIs[tuple[<class 'bytes'>]]
    reveal_type(e)  # revealed: Unknown
    reveal_type(f)  # revealed: Unknown

# error: [invalid-implicit-return-in-function-with-stub-body] "Function always implicitly returns `None`, which is not assignable to return type `TypeGuard[str]`"
def _(a) -> TypeGuard[str]: ...

# error: [invalid-implicit-return-in-function-with-stub-body] "Function always implicitly returns `None`, which is not assignable to return type `TypeIs[str]`"
def _(a) -> TypeIs[str]: ...
def f(a) -> TypeGuard[str]:
    return True

def g(a) -> TypeIs[str]:
    return True

def _(a: object):
    reveal_type(f(a))  # revealed: TypeGuard[str @ a]
    reveal_type(g(a))  # revealed: TypeIs[str @ a]
```

## Parameters

A user-defined type guard must accept at least one positional argument (in addition to `self`/`cls`
for non-static methods).

```pyi
from typing import Any, TypeVar
from typing_extensions import TypeGuard, TypeIs

T = TypeVar("T")

# Multiple parameters are allowed
def is_str_list(val: list[object], allow_empty: bool) -> TypeGuard[list[str]]: ...
def is_set_of(val: set[Any], type: type[T]) -> TypeGuard[set[T]]: ...
def is_two_element_tuple(val: tuple[object, ...], a: str, b: str) -> TypeIs[tuple[str, str]]: ...

# error: [invalid-type-guard-definition] "`TypeGuard` function must have a parameter to narrow"
def _() -> TypeGuard[str]: ...

# error: [invalid-type-guard-definition] "`TypeGuard` function must have a parameter to narrow"
def _(*args) -> TypeGuard[str]: ...

# error: [invalid-type-guard-definition] "`TypeIs` function must have a parameter to narrow"
def _(**kwargs) -> TypeIs[str]: ...

class _:
    # fine
    def _(self, /, a) -> TypeGuard[str]: ...
    @classmethod
    def _(cls, a) -> TypeGuard[str]: ...
    @staticmethod
    def _(a) -> TypeIs[str]: ...

    # errors
    # error: [invalid-type-guard-definition] "`TypeGuard` function must have a parameter to narrow"
    def _(self) -> TypeGuard[str]: ...
    # error: [invalid-type-guard-definition] "`TypeGuard` function must have a parameter to narrow"
    def _(self, /, *, a) -> TypeGuard[str]: ...
    @classmethod
    def _(cls) -> TypeIs[str]: ...  # error: [invalid-type-guard-definition] "`TypeIs` function must have a parameter to narrow"
    @classmethod  # error: [invalid-argument-type] "Argument to class `classmethod` is incorrect"
    def _() -> TypeIs[str]: ...  # error: [invalid-type-guard-definition] "`TypeIs` function must have a parameter to narrow"
    @staticmethod
    # error: [invalid-type-guard-definition] "`TypeGuard` function must have a parameter to narrow"
    def _(*, a) -> TypeGuard[str]: ...
```

The narrowed type in a `TypeIs` function must be assignable to the declared parameter type.

```pyi
from typing import Any
from typing_extensions import TypeIs

def _(a: object) -> TypeIs[str]: ...
def _(a: Any) -> TypeIs[str]: ...
def _(a: tuple[object]) -> TypeIs[tuple[str]]: ...
def _(a: str | Any) -> TypeIs[str]: ...
def _(a) -> TypeIs[str]: ...
```

If the narrowed type is incompatible and disjoint from the parameter type, ty reports an error:

```pyi
# snapshot: disjoint-type-is-narrowing
def _(a: int) -> TypeIs[str]: ...
```

```snapshot
error[disjoint-type-is-narrowing]: Narrowed type `str` is disjoint from the declared parameter type `int`
  --> src/mdtest_snippet.pyi:49:18
   |
49 | def _(a: int) -> TypeIs[str]: ...
   |                  ^^^^^^^^^^^
info: `int` is disjoint from `str`
info: `str` and `int` are disjoint due to incompatible instance layouts
```

```pyi
# snapshot: disjoint-type-is-narrowing
def _(a: list[int]) -> TypeIs[list[str]]: ...
```

```snapshot
error[disjoint-type-is-narrowing]: Narrowed type `list[str]` is disjoint from the declared parameter type `list[int]`
  --> src/mdtest_snippet.pyi:51:24
   |
51 | def _(a: list[int]) -> TypeIs[list[str]]: ...
   |                        ^^^^^^^^^^^^^^^^^
info: `list[int]` is disjoint from `list[str]`
info: `str` and `int` are not mutual subtypes of each other, but must be due to invariance
```

An incompatible narrowing to a type that can overlap the parameter type produces a warning. Here,
`int` overlaps with `bool` but is too broad for the parameter:

```pyi
# snapshot: suspicious-type-is-narrowing
def _(a: bool | str) -> TypeIs[int]: ...
```

```snapshot
warning[suspicious-type-is-narrowing]: Narrowed type `int` is not assignable to the declared parameter type `bool | str`
  --> src/mdtest_snippet.pyi:53:25
   |
53 | def _(a: bool | str) -> TypeIs[int]: ...
   |                         ^^^^^^^^^^^
info: This is not necessarily unsound, but may indicate a mistake in the signature
```

## `TypeIs` narrowing to or from `Never`

`Never` is a subtype of every type, so `TypeIs[Never]` satisfies the assignability requirement for
any parameter type. It can describe a predicate that always returns `False`.

```pyi
from typing_extensions import Never, TypeIs

def always_false(a: int) -> TypeIs[Never]: ...  # ok
def unreachable(a: Never) -> TypeIs[Never]: ...  # ok
```

A `Never` parameter follows the same assignability rule. `Any` is assignable to `Never` because it
can materialize to `Never`.

```pyi
from typing import Any

# error: [disjoint-type-is-narrowing] "Narrowed type `str` is disjoint from the declared parameter type `Never`"
def narrow_to_str(a: Never) -> TypeIs[str]: ...
def narrow_to_any(a: Never) -> TypeIs[Any]: ...  # ok
```

## Overloaded definitions

Each overload is checked exactly once, and distinct invalid overloads each report their own
diagnostic.

```pyi
from typing import overload
from typing_extensions import TypeIs

@overload
# error: [disjoint-type-is-narrowing] "Narrowed type `str` is disjoint from the declared parameter type `int`"
def one_invalid(value: int) -> TypeIs[str]: ...
@overload
def one_invalid(value: str) -> TypeIs[str]: ...

# Two distinct invalid overloads should each report their own diagnostic.
@overload
# error: [disjoint-type-is-narrowing] "Narrowed type `int` is disjoint from the declared parameter type `str`"
def two_invalid(value: str) -> TypeIs[int]: ...
@overload
# error: [disjoint-type-is-narrowing] "Narrowed type `str` is disjoint from the declared parameter type `int`"
def two_invalid(value: int) -> TypeIs[str]: ...
```

## Methods

Methods narrow the first positional argument after `self` or `cls`

```py
from typing import TypeGuard

class C:
    def f(self, x: object, other: object = object()) -> TypeGuard[str]:
        return True

    @classmethod
    def g(cls, x: object, other: object = object()) -> TypeGuard[int]:
        return True

    def h(
        self,
    ) -> TypeGuard[str]:  # error: [invalid-type-guard-definition] "`TypeGuard` function must have a parameter to narrow"
        return True

    @classmethod
    def j(cls) -> TypeGuard[int]:  # error: [invalid-type-guard-definition] "`TypeGuard` function must have a parameter to narrow"
        return True

def _(x: object, other: object):
    if C().f(x):
        reveal_type(x)  # revealed: str
    if C.f(C(), x):
        reveal_type(x)  # revealed: str
    if C.g(x):
        reveal_type(x)  # revealed: int
    if C().g(x):
        reveal_type(x)  # revealed: int
    if C().f(other=other, x=x):
        reveal_type(x)  # revealed: str
        reveal_type(other)  # revealed: object
    if C.f(C(), other=other, x=x):
        reveal_type(x)  # revealed: str
        reveal_type(other)  # revealed: object
    if C.g(other=other, x=x):
        reveal_type(x)  # revealed: int
        reveal_type(other)  # revealed: object
    if C().h():
        pass
    if C.j():
        pass
```

```py
from typing_extensions import TypeIs

def is_int(val: object) -> TypeIs[int]:
    return isinstance(val, int)

class A:
    def is_int(self, val: object) -> TypeIs[int]:
        return isinstance(val, int)

    @classmethod
    def is_int2(cls, val: object) -> TypeIs[int]:
        return isinstance(val, int)

def _(x: object):
    if is_int(x):
        reveal_type(x)  # revealed: int

    if A().is_int(x):
        reveal_type(x)  # revealed: int

    if A.is_int(A(), x):
        reveal_type(x)  # revealed: int

    if A().is_int2(x):
        reveal_type(x)  # revealed: int

    if A.is_int2(x):
        reveal_type(x)  # revealed: int
```

## Arguments to special forms

`TypeGuard` and `TypeIs` accept exactly one type argument.

```py
from typing_extensions import TypeGuard, TypeIs

a = 123

# error: [invalid-type-form] "Special form `typing.TypeGuard` expected exactly one type parameter"
def f(_) -> TypeGuard[int, str]: ...

# error: [invalid-type-form] "Special form `typing.TypeIs` expected exactly one type parameter"
def g(_) -> TypeIs[a, str]: ...

reveal_type(f(0))  # revealed: Unknown
reveal_type(g(0))  # revealed: Unknown
```

## Return types

All code paths in a type guard function must return booleans.

```py
from typing_extensions import Literal, TypeGuard, TypeIs, assert_never

def _(a: object, flag: bool) -> TypeGuard[str]:
    if flag:
        # error: [invalid-explicit-return] "Return type does not match returned value: expected `TypeGuard[str]`, found `Literal[0]`"
        return 0

    # error: [invalid-explicit-return] "Return type does not match returned value: expected `TypeGuard[str]`, found `Literal["foo"]`"
    return "foo"

# error: [invalid-implicit-return] "Function can implicitly return `None`, which is not assignable to return type `TypeIs[str]`"
def f(a: object, flag: bool) -> TypeIs[str]:
    if flag:
        # error: [invalid-explicit-return] "Return type does not match returned value: expected `TypeIs[str]`, found `float*`"
        return 1.2

def g(a: Literal["foo", "bar"]) -> TypeIs[Literal["foo"]]:
    if a == "foo":
        # Logically wrong, but allowed regardless
        return False

    return False
```

A valid boolean return must also be accepted when the predicate's return annotation is an alias of
`TypeIs` or `TypeGuard`, rather than incorrectly producing an `invalid-explicit-return` diagnostic.

```py
from typing_extensions import TypeAliasType

TypeIsAlias = TypeAliasType("TypeIsAlias", TypeIs[int])
TypeGuardAlias = TypeAliasType("TypeGuardAlias", TypeGuard[int])

def aliased_type_is(value: object) -> TypeIsAlias:
    return True

def aliased_type_guard(value: object) -> TypeGuardAlias:
    return True
```

## Calls

```py
from typing import Any, Literal, overload
from typing_extensions import TypeGuard, TypeIs

def f(a: object, other: object = object()) -> TypeGuard[str]:
    return True

def g(a: object, other: object = object()) -> TypeIs[int]:
    return True

def defaulted(a: object = object(), other: object = object()) -> TypeIs[int]:
    return True

@overload
def overloaded(a: object, mode: Literal[True]) -> TypeIs[int]: ...
@overload
def overloaded(a: object, mode: Literal[False]) -> TypeIs[int]: ...
def overloaded(a: object, mode: bool) -> TypeIs[int]:
    return True

def _(d: Any, guarded: object, narrowed: object, other: object, mode: bool):
    if f():  # error: [missing-argument] "No argument provided for required parameter `a` of function `f`"
        ...

    if g(*d):
        pass

    if f("foo"): ...

    if f(other=other, a=guarded):
        reveal_type(guarded)  # revealed: str
        reveal_type(other)  # revealed: object

    if g(other=other, a=narrowed):
        reveal_type(narrowed)  # revealed: int
        reveal_type(other)  # revealed: object

    if defaulted(other=other):
        reveal_type(other)  # revealed: object

    if defaulted():
        pass

    if overloaded(mode=mode, a=narrowed):
        reveal_type(narrowed)  # revealed: int
```

## Intersections

Guards for overlapping types can share a common subtype. A function returning `TypeGuard[int]`
satisfies both callable types below and can return `True` for an integer. Calling their intersection
preserves both guard wrappers.

```py
from typing import Callable
from typing_extensions import Never, TypeGuard, TypeIs
from ty_extensions import Intersection, Not

def is_int(value: object) -> TypeGuard[int]:
    return isinstance(value, int)

def check_overlapping_guards(
    guard: Intersection[Callable[[object], TypeGuard[int | str]], Callable[[object], TypeGuard[int | bytes]]],
    value: object,
):
    reveal_type(guard(value))  # revealed: TypeGuard[int | str] & TypeGuard[int | bytes]

check_overlapping_guards(is_int, 1)
```

Even guards for disjoint types share `TypeGuard[Never]` as a common subtype. An always-false
function satisfies both callable types below, so their intersection also remains inhabited.

```py
def never_true(value: object) -> TypeGuard[Never]:
    return False

def check_disjoint_guards(
    guard: Intersection[Callable[[object], TypeGuard[int]], Callable[[object], TypeGuard[str]]],
    value: object,
):
    reveal_type(guard(value))  # revealed: TypeGuard[int] & TypeGuard[str]

check_disjoint_guards(never_true, object())
```

Distinct wrappers are also preserved in intersections of guard return types, including `TypeIs` and
mixed guard kinds.

```py
def _(
    guard: Intersection[TypeGuard[int], TypeGuard[str]],
    type_is: Intersection[TypeIs[int], TypeIs[str]],
    mixed: Intersection[TypeGuard[int], TypeIs[str]],
):
    reveal_type(guard)  # revealed: TypeGuard[int] & TypeGuard[str]
    reveal_type(type_is)  # revealed: TypeIs[int] & TypeIs[str]
    reveal_type(mixed)  # revealed: TypeGuard[int] & TypeIs[str]
```

Redundant components still simplify away. `TypeGuard` is covariant, whereas `TypeIs` is invariant.

```py
def _(
    covariant: Intersection[TypeGuard[int], TypeGuard[bool]],
    reversed: Intersection[TypeGuard[bool], TypeGuard[int]],
    invariant: Intersection[TypeIs[int], TypeIs[bool]],
    repeated: Intersection[TypeIs[int], TypeIs[int]],
    boolean: Intersection[TypeGuard[int], bool],
):
    reveal_type(covariant)  # revealed: TypeGuard[bool]
    reveal_type(reversed)  # revealed: TypeGuard[bool]
    reveal_type(invariant)  # revealed: TypeIs[int] & TypeIs[bool]
    reveal_type(repeated)  # revealed: TypeIs[int]
    reveal_type(boolean)  # revealed: TypeGuard[int]
```

Excluding a different guard retains the exclusion. Excluding a supertype still yields `Never`.

```py
def _(
    different: Intersection[TypeGuard[int], Not[TypeGuard[str]]],
    supertype: Intersection[TypeGuard[bool], Not[TypeGuard[int]]],
):
    reveal_type(different)  # revealed: TypeGuard[int] & ~TypeGuard[str]
    reveal_type(supertype)  # revealed: Never
```

## Narrowing

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Any
from typing_extensions import TypeGuard, TypeIs

class Foo: ...
class Bar: ...

def guard_foo(a: object) -> TypeGuard[Foo]:
    return True

def is_bar(a: object) -> TypeIs[Bar]:
    return True

def _(a: Foo | Bar):
    if guard_foo(a):
        reveal_type(a)  # revealed: Foo
    else:
        reveal_type(a)  # revealed: Foo | Bar

    if is_bar(a):
        reveal_type(a)  # revealed: Bar
    else:
        reveal_type(a)  # revealed: Foo & ~Bar
```

```py
from typing import TypeGuard, reveal_type

class P:
    pass

class A:
    pass

class B:
    pass

def is_b(val: object) -> TypeGuard[B]:
    return isinstance(val, B)

def _(x: P):
    if isinstance(x, A) or is_b(x):
        reveal_type(x)  # revealed: B | (P & A)
```

Attribute and subscript narrowing is supported:

```py
from typing_extensions import Any, Generic, Protocol, TypeVar

T = TypeVar("T")

class C(Generic[T]):
    v: T

def _(a: tuple[Foo, Bar] | tuple[Bar, Foo], c: C[Any]):
    if reveal_type(guard_foo(a[1])):  # revealed: TypeGuard[Foo @ a[1]]
        reveal_type(a)  # revealed: tuple[Foo, Bar] | tuple[Bar, Foo]
        reveal_type(a[1])  # revealed: Foo

    if reveal_type(is_bar(a[0])):  # revealed: TypeIs[Bar @ a[0]]
        reveal_type(a)  # revealed: tuple[Foo, Bar] | tuple[Bar, Foo]
        reveal_type(a[0])  # revealed: Bar

    if reveal_type(guard_foo(c.v)):  # revealed: TypeGuard[Foo @ c.v]
        reveal_type(c)  # revealed: C[Any]
        reveal_type(c.v)  # revealed: Foo

    if reveal_type(is_bar(c.v)):  # revealed: TypeIs[Bar @ c.v]
        reveal_type(c)  # revealed: C[Any]
        reveal_type(c.v)  # revealed: Any & Bar
```

Indirect usage is supported within the same scope:

```py
def _(a: Foo | Bar):
    b = guard_foo(a)
    c = is_bar(a)

    reveal_type(a)  # revealed: Foo | Bar
    reveal_type(b)  # revealed: TypeGuard[Foo @ a]
    reveal_type(c)  # revealed: TypeIs[Bar @ a]

    if b:
        reveal_type(a)  # revealed: Foo
    else:
        reveal_type(a)  # revealed: Foo | Bar

    if c:
        reveal_type(a)  # revealed: Bar
    else:
        reveal_type(a)  # revealed: Foo & ~Bar
```

Further writes to the narrowed place invalidate the narrowing:

```py
def _(x: Foo | Bar, flag: bool) -> None:
    b = is_bar(x)
    reveal_type(b)  # revealed: TypeIs[Bar @ x]

    if flag:
        x = Foo()

    if b:
        reveal_type(x)  # revealed: Foo | Bar
```

The `TypeIs` type remains effective across generic boundaries:

```py
from typing_extensions import TypeVar

IdentityT = TypeVar("IdentityT")

def f(v: object) -> TypeIs[Bar]:
    return True

def g(v: IdentityT) -> IdentityT:
    return v

def _(a: Foo):
    # `reveal_type()` has the type `[T]() -> T`
    if reveal_type(f(a)):  # revealed: TypeIs[Bar @ a]
        reveal_type(a)  # revealed: Foo & Bar

    if g(f(a)):
        reveal_type(a)  # revealed: Foo & Bar
```

Type guard narrowing also works when the callee has a `Callable` type:

```py
from typing import Callable

def _(x: Foo | Bar, is_bar: Callable[[object], TypeIs[Bar]]):
    if is_bar(x):
        reveal_type(x)  # revealed: Bar
    else:
        reveal_type(x)  # revealed: Foo & ~Bar
```

A `TypeIs` function can also be used to narrow to a specific callable type:

```py
def is_callable_that_returns_int(arg: object) -> TypeIs[Callable[[object], int]]:
    return callable(arg)

def is_callable_that_takes_str(arg: object) -> TypeIs[Callable[[str], object]]:
    return callable(arg)

def _(arg: Callable[[object], str] | Callable[[object], int]):
    if is_callable_that_returns_int(arg):
        reveal_type(arg)  # revealed: (object, /) -> int

def _(arg: Callable[[str], object] | Callable[[int], object]):
    if is_callable_that_takes_str(arg):
        reveal_type(arg)  # revealed: (str, /) -> object
```

## Generic union parameters

Guards infer type arguments separately for each union member, so narrowing preserves the selected
member's specialization. `TypeGuard` narrows only its positive branch; `TypeIs` also narrows its
negative branch.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Generic, TypeVar
from typing_extensions import TypeGuard, TypeIs

T = TypeVar("T", covariant=True)
E = TypeVar("E", covariant=True)

class Ok(Generic[T]): ...
class Err(Generic[E]): ...

def guard_error(value: Ok[T] | Err[E]) -> TypeGuard[Err[E]]:
    return isinstance(value, Err)

def is_error(value: Ok[T] | Err[E]) -> TypeIs[Err[E]]:
    return isinstance(value, Err)

def check(value: Ok[int] | Err[str]):
    if reveal_type(guard_error(value)):  # revealed: TypeGuard[Err[str] @ value]
        reveal_type(value)  # revealed: Err[str]
    else:
        reveal_type(value)  # revealed: Ok[int] | Err[str]

def check_is(value: Ok[int] | Err[str]):
    if reveal_type(is_error(value)):  # revealed: TypeIs[Err[str] @ value]
        reveal_type(value)  # revealed: Err[str]
    else:
        reveal_type(value)  # revealed: Ok[int] & ~Err[str]
```

PEP 695 functions preserve the specialization when the union members are reversed:

```py
def guard_error_pep695[T, E](value: Ok[T] | Err[E]) -> TypeGuard[Err[E]]:
    return isinstance(value, Err)

def is_error_pep695[T, E](value: Ok[T] | Err[E]) -> TypeIs[Err[E]]:
    return isinstance(value, Err)

def check_pep695(value: Err[str] | Ok[int]):
    reveal_type(guard_error_pep695(value))  # revealed: TypeGuard[Err[str] @ value]
    reveal_type(is_error_pep695(value))  # revealed: TypeIs[Err[str] @ value]
```

## `TypeIs` narrowing with generic classes and gradual types

### Non-strict mode

```toml
[environment]
python-version = "3.12"

[analysis]
strict-generic-narrowing = false

[rules]
# This rule is ignored in ty's default settings. Disable it here as well to
# allow usage of `Getter` without a type argument below. 
missing-type-argument = "ignore"
```

In non-strict narrowing mode, a `TypeIs` function that returns a gradual specialization of a generic
class narrows from `object` to that gradual specialization:

```py
from typing import Any
from typing_extensions import TypeIs

class Getter[T]:
    def get(self) -> T:
        raise NotImplementedError

def is_getter(arg: object) -> TypeIs[Getter[Any]]:
    return isinstance(arg, Getter)

def is_getter_unspecialized(arg: object) -> TypeIs[Getter]:
    return isinstance(arg, Getter)

def _(obj: object):
    if is_getter(obj):
        reveal_type(obj)  # revealed: Getter[Any]
        reveal_type(obj.get())  # revealed: Any

    if is_getter_unspecialized(obj):
        reveal_type(obj)  # revealed: Getter[Unknown]
        reveal_type(obj.get())  # revealed: Unknown

    # For comparison, `isinstance` narrowing behaves in the same way:
    if isinstance(obj, Getter):
        reveal_type(obj)  # revealed: Getter[Unknown]
        reveal_type(obj.get())  # revealed: Unknown
```

When narrowing from a union of a specific `Getter` specialization and another type, the positive
branch retains the specific `Getter` specialization and the negative branch excludes `Getter`
entirely:

```py
from typing import final

@final
class Unrelated: ...

def _(obj: Unrelated | Getter[int]):
    if is_getter(obj):
        reveal_type(obj)  # revealed: Getter[int]
        reveal_type(obj.get())  # revealed: int
    else:
        reveal_type(obj)  # revealed: Unrelated

    # For comparison, `isinstance` narrowing behaves in the same way:
    if isinstance(obj, Getter):
        reveal_type(obj)  # revealed: Getter[int]
        reveal_type(obj.get())  # revealed: int
    else:
        reveal_type(obj)  # revealed: Unrelated
```

If the other type is not final, the positive branch retains the possibility of multiple inheritance
between `Overlapping` and `Getter`:

```py
class Overlapping: ...

def _(obj: Overlapping | Getter[int]):
    if is_getter(obj):
        reveal_type(obj)  # revealed: (Overlapping & Getter[Any]) | Getter[int]
        reveal_type(obj.get())  # revealed: Any | int
    else:
        reveal_type(obj)  # revealed: Overlapping & ~Getter[object]

    # For comparison, `isinstance` narrowing behaves in the same way (except for Any -> Unknown)
    if isinstance(obj, Getter):
        reveal_type(obj)  # revealed: (Overlapping & Getter[Unknown]) | Getter[int]
        reveal_type(obj.get())  # revealed: Unknown | int
    else:
        reveal_type(obj)  # revealed: Overlapping & ~Getter[object]
```

The same also works for invariant generics:

```py
def is_list(value: object) -> TypeIs[list]:
    return isinstance(value, list)

def _(obj: object):
    if is_list(obj):
        reveal_type(obj)  # revealed: list[Unknown]
    else:
        reveal_type(obj)  # revealed: ~Top[list[Unknown]]

    # For comparison, `isinstance` narrowing behaves in the same way:
    if isinstance(obj, list):
        reveal_type(obj)  # revealed: list[Unknown]
    else:
        reveal_type(obj)  # revealed: ~Top[list[Unknown]]

def _(obj: Unrelated | list[int]):
    if is_list(obj):
        reveal_type(obj)  # revealed: list[int]
    else:
        reveal_type(obj)  # revealed: Unrelated

    # For comparison, `isinstance` narrowing behaves in the same way:
    if isinstance(obj, list):
        reveal_type(obj)  # revealed: list[int]
    else:
        reveal_type(obj)  # revealed: Unrelated

def _(obj: Overlapping | list[int]):
    if is_list(obj):
        reveal_type(obj)  # revealed: (Overlapping & list[Unknown]) | list[int]
    else:
        reveal_type(obj)  # revealed: Overlapping & ~Top[list[Unknown]]

    # For comparison, `isinstance` narrowing behaves in the same way:
    if isinstance(obj, list):
        reveal_type(obj)  # revealed: (Overlapping & list[Unknown]) | list[int]
    else:
        reveal_type(obj)  # revealed: Overlapping & ~Top[list[Unknown]]

# Regression test from https://github.com/astral-sh/ty/issues/4394
def _(value: int | list) -> int:
    if is_list(value):
        value = 0
    return value
```

Similarly, for gradual protocols, `TypeIs` narrowing retains the gradualness of protocol members in
non-strict mode, when narrowing from object:

```py
from typing import Protocol, runtime_checkable

@runtime_checkable
class Reader(Protocol):
    def read(self) -> Any: ...

def is_reader(arg: object) -> TypeIs[Reader]:
    return isinstance(arg, Reader)

def _(obj: object):
    if is_reader(obj):
        reveal_type(obj)  # revealed: Reader
        reveal_type(obj.read())  # revealed: Any
    else:
        reveal_type(obj)  # revealed: ~Top[Reader]

    # For comparison, `isinstance` narrowing behaves in the same way:
    if isinstance(obj, Reader):
        reveal_type(obj)  # revealed: Reader
        reveal_type(obj.read())  # revealed: Any
    else:
        reveal_type(obj)  # revealed: ~Top[Reader]
```

When narrowing from a union of a specific `Reader` implementation and another type, the positive
branch retains the specific `Reader` implementation, and the negative branch excludes it entirely:

```py
class SpecificReader:
    def read(self) -> str:
        raise NotImplementedError

def _(obj: SpecificReader | Unrelated):
    if is_reader(obj):
        reveal_type(obj)  # revealed: SpecificReader
        reveal_type(obj.read())  # revealed: str
    else:
        reveal_type(obj)  # revealed: Unrelated

    # For comparison, `isinstance` narrowing behaves in the same way:
    if isinstance(obj, Reader):
        reveal_type(obj)  # revealed: SpecificReader
        reveal_type(obj.read())  # revealed: str
    else:
        reveal_type(obj)  # revealed: Unrelated
```

Conversely, narrowing a gradual implementation with a fully static protocol retains the
intersection. `GradualReader.read` can return any type, but `IntReader.read` restricts the return
type to `int`, so the narrowed return type is `Any & int`:

```py
@runtime_checkable
class IntReader(Protocol):
    def read(self) -> int: ...

class GradualReader:
    def read(self) -> Any:
        raise NotImplementedError

def is_int_reader(x: object) -> TypeIs[IntReader]:
    raise NotImplementedError

def _(obj: GradualReader):
    if is_int_reader(obj):
        reveal_type(obj)  # revealed: GradualReader & IntReader
        reveal_type(obj.read())  # revealed: Any & int

    # For comparison, `isinstance` narrowing behaves in the same way:
    if isinstance(obj, IntReader):
        reveal_type(obj)  # revealed: GradualReader & IntReader
        reveal_type(obj.read())  # revealed: Any & int
```

### Strict mode

```toml
[environment]
python-version = "3.12"

[analysis]
strict-generic-narrowing = true

[rules]
# see above
missing-type-argument = "ignore"
```

In strict narrowing mode, we narrow to the top-materialization of the generic class:

```py
from typing import Any
from typing_extensions import TypeIs

class Getter[T]:
    def get(self) -> T:
        raise NotImplementedError

def is_getter(arg: object) -> TypeIs[Getter[Any]]:
    return isinstance(arg, Getter)

def is_getter_unspecialized(arg: object) -> TypeIs[Getter]:
    return isinstance(arg, Getter)

def _(obj: object):
    if is_getter(obj):
        reveal_type(obj)  # revealed: Getter[object]
        reveal_type(obj.get())  # revealed: object

    if is_getter_unspecialized(obj):
        reveal_type(obj)  # revealed: Getter[object]
        reveal_type(obj.get())  # revealed: object

    # For comparison, `isinstance` narrowing behaves in the same way:
    if isinstance(obj, Getter):
        reveal_type(obj)  # revealed: Getter[object]
        reveal_type(obj.get())  # revealed: object
```

Like in non-strict mode, when narrowing from a union of a specific `Getter` specialization and
another type, the positive branch retains the specific `Getter` specialization and the negative
branch excludes `Getter` entirely:

```py
from typing import final

@final
class Unrelated: ...

def _(obj: Unrelated | Getter[int]):
    if is_getter(obj):
        reveal_type(obj)  # revealed: Getter[int]
        reveal_type(obj.get())  # revealed: int
    else:
        reveal_type(obj)  # revealed: Unrelated

    # For comparison, `isinstance` narrowing behaves in the same way:
    if isinstance(obj, Getter):
        reveal_type(obj)  # revealed: Getter[int]
        reveal_type(obj.get())  # revealed: int
    else:
        reveal_type(obj)  # revealed: Unrelated
```

Like in non-strict mode, if the other type is not final, the positive branch retains the possibility
of multiple inheritance between `Overlapping` and `Getter`:

```py
class Overlapping: ...

def _(obj: Overlapping | Getter[int]):
    if is_getter(obj):
        reveal_type(obj)  # revealed: (Overlapping & Getter[object]) | Getter[int]
        reveal_type(obj.get())  # revealed: object
    else:
        reveal_type(obj)  # revealed: Overlapping & ~Getter[object]

    # For comparison, `isinstance` narrowing behaves in the same way:
    if isinstance(obj, Getter):
        reveal_type(obj)  # revealed: (Overlapping & Getter[object]) | Getter[int]
        reveal_type(obj.get())  # revealed: object
    else:
        reveal_type(obj)  # revealed: Overlapping & ~Getter[object]
```

The same also works for invariant generics:

```py
def is_list(value: object) -> TypeIs[list]:
    return isinstance(value, list)

def _(obj: object):
    if is_list(obj):
        reveal_type(obj)  # revealed: Top[list[Unknown]]
    else:
        reveal_type(obj)  # revealed: ~Top[list[Unknown]]

    # For comparison, `isinstance` narrowing behaves in the same way:
    if isinstance(obj, list):
        reveal_type(obj)  # revealed: Top[list[Unknown]]
    else:
        reveal_type(obj)  # revealed: ~Top[list[Unknown]]

def _(obj: Unrelated | list[int]):
    if is_list(obj):
        reveal_type(obj)  # revealed: list[int]
    else:
        reveal_type(obj)  # revealed: Unrelated

    # For comparison, `isinstance` narrowing behaves in the same way:
    if isinstance(obj, list):
        reveal_type(obj)  # revealed: list[int]
    else:
        reveal_type(obj)  # revealed: Unrelated

def _(obj: Overlapping | list[int]):
    if is_list(obj):
        reveal_type(obj)  # revealed: (Overlapping & Top[list[Unknown]]) | list[int]
    else:
        reveal_type(obj)  # revealed: Overlapping & ~Top[list[Unknown]]

    # For comparison, `isinstance` narrowing behaves in the same way:
    if isinstance(obj, list):
        reveal_type(obj)  # revealed: (Overlapping & Top[list[Unknown]]) | list[int]
    else:
        reveal_type(obj)  # revealed: Overlapping & ~Top[list[Unknown]]

# Regression test from https://github.com/astral-sh/ty/issues/4394
def _(value: int | list) -> int:
    if is_list(value):
        value = 0
    return value
```

Similarly, for gradual protocols, `TypeIs` narrowing in strict mode also narrows to the
top-materialization of the protocol:

```py
from typing import Protocol, runtime_checkable

@runtime_checkable
class Reader(Protocol):
    def read(self) -> Any: ...

def is_reader(arg: object) -> TypeIs[Reader]:
    return isinstance(arg, Reader)

def _(obj: object):
    if is_reader(obj):
        reveal_type(obj)  # revealed: Top[Reader]
        reveal_type(obj.read())  # revealed: object
    else:
        reveal_type(obj)  # revealed: ~Top[Reader]

    # For comparison, `isinstance` narrowing behaves in the same way:
    if isinstance(obj, Reader):
        reveal_type(obj)  # revealed: Top[Reader]
        reveal_type(obj.read())  # revealed: object
    else:
        reveal_type(obj)  # revealed: ~Top[Reader]
```

When narrowing from a union of a specific `Reader` implementation and another type, the positive
branch retains the specific `Reader` implementation, and the negative branch excludes it entirely:

```py
class SpecificReader:
    def read(self) -> str:
        raise NotImplementedError

def _(obj: SpecificReader | Unrelated):
    if is_reader(obj):
        reveal_type(obj)  # revealed: SpecificReader
        reveal_type(obj.read())  # revealed: str
    else:
        reveal_type(obj)  # revealed: Unrelated

    # For comparison, `isinstance` narrowing behaves in the same way:
    if isinstance(obj, Reader):
        reveal_type(obj)  # revealed: SpecificReader
        reveal_type(obj.read())  # revealed: str
    else:
        reveal_type(obj)  # revealed: Unrelated
```

Narrowing a gradual implementation with a fully static protocol retains the same intersection as in
non-strict mode, since materialization does not change the protocol:

```py
@runtime_checkable
class IntReader(Protocol):
    def read(self) -> int: ...

class GradualReader:
    def read(self) -> Any:
        raise NotImplementedError

def is_int_reader(x: object) -> TypeIs[IntReader]:
    raise NotImplementedError

def _(obj: GradualReader):
    if is_int_reader(obj):
        reveal_type(obj)  # revealed: GradualReader & IntReader
        reveal_type(obj.read())  # revealed: Any & int

    # For comparison, `isinstance` narrowing behaves in the same way:
    if isinstance(obj, IntReader):
        reveal_type(obj)  # revealed: GradualReader & IntReader
        reveal_type(obj.read())  # revealed: Any & int
```

### Strict narrowing with a recursively inferred type argument

The only assignment to `Box.value` reads the same attribute from another box, so ty cannot infer its
type. Strict narrowing gives the tuple element type `object`. An `isinstance` check can then narrow
the element to `str`.

```toml
[environment]
python-version = "3.13"

[analysis]
strict-generic-narrowing = true
```

```py
from typing import TypeIs

class Box:
    def copy_from(self, other: "Box"):
        self.value = other.value

def singleton_of[T](x: object, cls: type[T]) -> TypeIs[tuple[T]]:
    return isinstance(x, tuple) and len(x) == 1 and isinstance(x[0], cls)

def check(x: object, box: Box):
    if singleton_of(x, type(box.value)):
        item = x[0]
        reveal_type(item)  # revealed: object
        if isinstance(item, str):
            reveal_type(item)  # revealed: str
            item.upper()
        item + 1  # error: [unsupported-operator]
```

## Materialized `TypeIs` narrowing

A `TypeIs[Any]` guard may materialize to any type, and so it narrows its argument to `Never` in the
negative branch:

```py
from typing import Any, Callable
from typing_extensions import TypeIs
from ty_extensions import Top

def _(predicate: Callable[[object], TypeIs[Any]], value: int) -> None:
    if predicate(value):
        reveal_type(value)  # revealed: int & Any
    else:
        reveal_type(value)  # revealed: Never
```

The top materialization of the guard, however, does not narrow its argument, as it describes the
union of guards for all static types:

```py
def _(predicate: Top[Callable[[object], TypeIs[Any]]], value: int) -> None:
    if predicate(value):
        reveal_type(value)  # revealed: int
    else:
        reveal_type(value)  # revealed: int
```

The static component of a top-materialized gradual `TypeIs` guard constrains the possible
materializations of its argument:

```py
def _(predicate: Top[Callable[[object], TypeIs[int | Any]]], value: int | str) -> None:
    if predicate(value):
        reveal_type(value)  # revealed: int | str
    else:
        reveal_type(value)  # revealed: str
```

## `TypeIs` narrowing of `NewType` instances

`NewType` constructors return their arguments unchanged, so an integer-based `NewType` can contain a
`bool`. A `TypeIs[bool]` guard preserves both the `NewType` and its runtime class.

```py
from typing import NewType
from typing_extensions import TypeIs

UserId = NewType("UserId", int)

def is_bool(value: object) -> TypeIs[bool]:
    return isinstance(value, bool)

def _(value: UserId):
    if is_bool(value):
        reveal_type(value)  # revealed: UserId & bool
```

## `TypeGuard` special cases

```py
from typing import Any
from typing_extensions import TypeGuard, TypeIs

class Foo: ...
class Bar: ...
class Baz(Bar): ...

def guard_foo(a: object) -> TypeGuard[Foo]:
    return True

def guard_bar(a: object) -> TypeGuard[Bar]:
    return True

def is_bar(a: object) -> TypeIs[Bar]:
    return True

def does_not_narrow_in_negative_case(a: Foo | Bar):
    if not guard_foo(a):
        reveal_type(a)  # revealed: Foo | Bar
    else:
        reveal_type(a)  # revealed: Foo

def narrowed_type_must_be_exact(a: object, b: Baz):
    if guard_foo(b):
        reveal_type(b)  # revealed: Foo

    if isinstance(a, Baz) and is_bar(a):
        reveal_type(a)  # revealed: Baz

    if isinstance(a, Bar) and guard_foo(a):
        reveal_type(a)  # revealed: Foo
        if guard_bar(a):
            reveal_type(a)  # revealed: Bar
```

## TypeGuard overrides normal constraints

TypeGuard constraints override any previous narrowing, but additional "regular" constraints can be
added on to TypeGuard constraints.

```py
from typing_extensions import TypeGuard, TypeIs

class A: ...
class B: ...
class C: ...

def f(x: object) -> TypeGuard[A]:
    return True

def g(x: object) -> TypeGuard[B]:
    return True

def h(x: object) -> TypeIs[C]:
    return True

def _(x: object):
    if f(x) and g(x) and h(x):
        reveal_type(x)  # revealed: B & C
```

## TypeGuard narrowing across multiple bindings

A conditional assignment can leave two bindings with the same original type. If a type guard
replaces the type of only one binding, both the replacement and the original type remain possible.

```py
from typing_extensions import TypeGuard

def make_int() -> int:
    return 1

def is_str(value: object) -> TypeGuard[str]:
    return True

def _(flag: bool):
    value = make_int()
    if flag:
        value = make_int()
        if not is_str(value):
            return

    reveal_type(value)  # revealed: int | str
```

Once both branches of a type guard rejoin, the replacement no longer applies. A call on the negative
branch must not preserve the positive branch's replacement.

```py
def _(flag: bool):
    value = make_int()
    if flag:
        value = make_int()

    if is_str(value):
        pass
    else:
        make_int()

    reveal_type(value)  # revealed: int
```

## TypeGuard joins after repeated suppressed assignments

Conditional assignments inside suppressing context managers preserve several possible bindings.
After a type guard's branches rejoin, its replacement no longer applies to any of those bindings,
even when a nested `TypeIs` check rules out the replacement type.

```py
from contextlib import suppress
from typing_extensions import TypeGuard, TypeIs

def make_int() -> int:
    return 1

def is_str(value: object) -> TypeGuard[str]:
    return True

def is_int(value: object) -> TypeIs[int]:
    return True

def _(flag: bool, value: int | None) -> None:
    with suppress(Exception):
        if flag:
            value = make_int()
    with suppress(Exception):
        if flag:
            value = make_int()
    with suppress(Exception):
        if flag:
            value = make_int()
    with suppress(Exception):
        if flag:
            value = make_int()

    if is_str(value):
        if is_int(value):
            reveal_type(value)  # revealed: Never
    reveal_type(value)  # revealed: int | None
```

## Boolean logic with TypeGuard and TypeIs

TypeGuard constraints need to properly distribute through boolean operations.

```py
from typing_extensions import TypeGuard, TypeIs

class A: ...
class B: ...
class C: ...

def f(x: object) -> TypeIs[A]:
    return True

def g(x: object) -> TypeGuard[B]:
    return True

def h(x: object) -> TypeIs[C]:
    return True

def _(x: object):
    # g(x) or h(x) should give B | C
    # Then f(x) and (...) should distribute: (f(x) and g(x)) or (f(x) and h(x))
    # Which is (Regular(A) & TypeGuard(B)) | (Regular(A) & Regular(C))
    # TypeGuard clobbers in the first branch, giving: B | (A & C)
    if f(x) and (g(x) or h(x)):
        reveal_type(x)  # revealed: B | (A & C)
```

## Narrowing with named expressions (walrus operator)

When a type guard is used with a named expression, the target of the named expression should be
narrowed. When a type guard is the value of a named expression, its argument should also be
narrowed.

```py
from typing_extensions import TypeGuard, TypeIs

def is_str(x: object) -> TypeIs[str]:
    return isinstance(x, str)

def guard_str(x: object) -> TypeGuard[str]:
    return isinstance(x, str)

def get_value() -> int | str:
    return 1

def f():
    if is_str(x := get_value()):
        reveal_type(x)  # revealed: str
    else:
        reveal_type(x)  # revealed: int

    if guard_str(y := get_value()):
        reveal_type(y)  # revealed: str
    else:
        reveal_type(y)  # revealed: int | str

    value = get_value()
    if result := is_str(value):
        reveal_type(value)  # revealed: str
        reveal_type(result)  # revealed: TypeIs[str @ value] & ~AlwaysFalsy
    else:
        reveal_type(value)  # revealed: int
        reveal_type(result)  # revealed: TypeIs[str @ value] & ~AlwaysTruthy

    other = get_value()
    if result := guard_str(other):
        reveal_type(other)  # revealed: str
        reveal_type(result)  # revealed: TypeGuard[str @ other] & ~AlwaysFalsy
    else:
        reveal_type(other)  # revealed: int | str
        reveal_type(result)  # revealed: TypeGuard[str @ other] & ~AlwaysTruthy

def guard_list(value: object) -> TypeGuard[list[int]]:
    return isinstance(value, list)

def overwritten_target(value: object):
    if value := guard_list(value):
        reveal_type(value)  # revealed: TypeGuard[list[int] @ value] & ~AlwaysFalsy
    else:
        reveal_type(value)  # revealed: TypeGuard[list[int] @ value] & ~AlwaysTruthy
```

## Comparing exclusions that depend on the narrowed type

To decide whether `~tuple[Child]` is redundant, we need to know whether `Child` implements
`HasValue`. That depends on the type of `self.value`, which in turn depends on the narrowed type of
`x`. We keep both exclusions.

The integer check adds enough exclusions to exercise cycle recovery when we compare several
exclusions together. Narrowing to `tuple` removes the integers from the revealed type.

```toml
[environment]
python-version = "3.13"
```

```py
from typing import Protocol, TypeIs, runtime_checkable

@runtime_checkable
class HasValue(Protocol):
    value: object

def singleton_of[T](x: object, cls: type[T]) -> TypeIs[tuple[T]]:
    return isinstance(x, tuple) and len(x) == 1 and isinstance(x[0], cls)

class Child:
    def __init__(self, x: object):
        if x in (2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16):
            return
        if not singleton_of(x, Child) and not singleton_of(x, HasValue):
            self.value = x
            if isinstance(x, tuple):
                reveal_type(x)  # revealed: tuple[Unknown, ...] & ~tuple[HasValue] & ~tuple[Child]
```

## Negative TypeIs narrowing with recursive unions

Excluding a recursive union still exposes its literal exclusions. Removing `True` from `bool` leaves
a value whose truthiness is known.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Literal, assert_type
from typing_extensions import TypeIs

type RecursiveBool = Literal[True] | list[RecursiveBool]

def is_recursive_bool(value: object) -> TypeIs[RecursiveBool]:
    raise NotImplementedError

def f(value: bool):
    if not is_recursive_bool(value):
        assert_type(bool(value), Literal[False])
```

Excluding an enum member also narrows the remaining members' `name` and `value` attributes.

```py
from enum import Enum

class Color(Enum):
    RED = 1
    BLUE = 2

type RecursiveColor = Literal[Color.RED] | list[RecursiveColor]

def is_recursive_color(value: object) -> TypeIs[RecursiveColor]:
    raise NotImplementedError

def f(value: Color):
    if not is_recursive_color(value):
        assert_type(value.name, Literal["BLUE"])
        assert_type(value.value, Literal[2])
```

## Type guard definitions with recursive signatures

This chain is long enough for ty to reach its cycle recovery limit and infer `Unknown` for the
return types in the cached signatures. The annotations still tell us that `is_str` tries to narrow a
function to `str` and that `guard` has no parameter to narrow.

```pyi
from typing_extensions import TypeGuard, TypeIs
from ty_extensions._internal import TypeOf

def f0() -> TypeOf[f1]: ...
def f1() -> TypeOf[f2]: ...
def f2() -> TypeOf[f3]: ...
def f3() -> TypeOf[f4]: ...
def f4() -> TypeOf[f5]: ...
def f5() -> TypeOf[f6]: ...
def f6() -> TypeOf[f7]: ...
def f7() -> TypeOf[f8]: ...
def f8() -> TypeOf[f9]: ...
def f9() -> TypeOf[f10]: ...
def f10() -> TypeOf[f11]: ...
def f11() -> TypeOf[f12]: ...
def f12() -> TypeOf[f13]: ...
def f13() -> TypeOf[f14]: ...
def f14() -> TypeOf[f15]: ...
def f15() -> TypeOf[is_str]: ...
def is_str(value: TypeOf[guard]) -> TypeIs[str]: ...  # error: [disjoint-type-is-narrowing]
def guard() -> TypeGuard[TypeOf[f0]]: ...  # error: [invalid-type-guard-definition]
```

## Recursive TypeIs targets

An unresolved recursive `TypeIs` target does not make the negative branch unreachable. We retain the
recursive input while inferring assignments in both branches.

```py
from typing import Generic, TypeVar
from typing_extensions import TypeIs

T = TypeVar("T")

class Container(Generic[T]): ...

def is_container(value: object, other: T) -> TypeIs[Container[T]]:
    return True

while True:
    # error: [possibly-unresolved-reference]
    # error: [possibly-unresolved-reference]
    if is_container(value, type(value)):
        value = value.__str__  # error: [possibly-unresolved-reference]
        bad: str = 42  # error: [invalid-assignment]
    else:
        value = {value}  # error: [possibly-unresolved-reference]
        bad: str = 42  # error: [invalid-assignment]
    reveal_type(value)  # revealed: Divergent | set[Divergent]
```

## Recursive TypeIs targets with PEP 695 generics

```toml
[environment]
python-version = "3.12"
```

```py
from typing_extensions import TypeIs

class Container[T]: ...

def is_container[T](value: object, other: T) -> TypeIs[Container[T]]:
    return True

while True:
    # error: [possibly-unresolved-reference]
    # error: [possibly-unresolved-reference]
    if is_container(value, type(value)):
        value = value.__str__  # error: [possibly-unresolved-reference]
    else:
        value = {value}  # error: [possibly-unresolved-reference]
    reveal_type(value)  # revealed: Divergent | set[Divergent]
```
