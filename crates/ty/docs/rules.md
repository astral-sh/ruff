<!-- WARNING: This file is auto-generated (cargo dev generate-all). Edit the lint-declarations in 'crates/ty_python_semantic/src/types/diagnostic.rs' if you want to change anything here. -->

# Rules

## `abstract-and-final-method`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.64">0.0.64</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22abstract-and-final-method%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1262" target="_blank">View source</a>
</small>


**What it does**


Checks for methods decorated with both `@abstractmethod` and `@final`.

**Why is this bad?**


An abstract method must be overridden for a subclass to become concrete, but a final method cannot
be overridden. Combining the decorators therefore makes it impossible for a subclass to provide a
concrete implementation.

**Example**


```python
from abc import ABC, abstractmethod
from typing import final


class Base(ABC):
    @final
    @abstractmethod
    def method(self) -> None: ...  # error
```

## `abstract-class-instantiation`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.100">0.0.100</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22abstract-class-instantiation%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1289" target="_blank">View source</a>
</small>


**What it does**


Checks for direct instantiation of protocol classes and classes with unimplemented abstract methods.

**Why is this bad?**


Abstract methods describe behavior that a subclass must implement before it can be instantiated.
Classes using `ABCMeta` enforce this at runtime. ty also checks classes without `ABCMeta` and
rejects direct instantiation of protocols.

**Examples**


```python
from abc import ABC, abstractmethod


class Abstract(ABC):
    @abstractmethod
    def method(self) -> int: ...


# `method` has not been implemented.
Abstract()  # error


class Concrete(Abstract):
    def method(self) -> int:
        return 42


Concrete()  # OK
```

```python
from typing import Protocol


class HasName(Protocol):
    name: str


HasName()  # error
```

<a id="call-abstract-method"></a>

## `abstract-method-call`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.16">0.0.16</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%28%22abstract-method-call%22+OR+%22call-abstract-method%22%29" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1280" target="_blank">View source</a>
</small>


**What it does**


Checks for calls to abstract `@classmethod`s or `@staticmethod`s with "trivial bodies" when accessed
on the class object itself.

"Trivial bodies" are bodies that solely consist of `...`, `pass`, a docstring, and/or
`raise NotImplementedError`.

**Why is this bad?**


An abstract method with a trivial body has no concrete implementation to execute, so calling such a
method directly on the class will probably not have the desired effect.

It is also unsound to call these methods directly on the class. Unlike other methods, ty permits
abstract methods with trivial bodies to have non-`None` return types even though they can return
`None` at runtime. This is because it is expected that these methods will always be overridden
rather than being called directly. As a result of this exception to the normal rule, ty may infer an
incorrect type if one of these methods is called directly, which may then mean that type errors
elsewhere in your code go undetected by ty.

Calling abstract classmethods or staticmethods via `type[X]` is allowed, since the actual runtime
type could be a concrete subclass with an implementation.

**Example**


```python
from abc import ABC, abstractmethod


class Foo(ABC):
    @classmethod
    @abstractmethod
    def method(cls) -> int: ...


# cannot call abstract classmethod
Foo.method()  # error
```

**Rule history**


- v0.0.102: Renamed from [`call-abstract-method`](#call-abstract-method).

    [`call-abstract-method`](#call-abstract-method) remains as a compatibility alias for this rule.

## `abstract-method-in-final-class`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.14">0.0.14</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22abstract-method-in-final-class%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1271" target="_blank">View source</a>
</small>


**What it does**


Checks for `@final` classes that have unimplemented abstract methods.

**Why is this bad?**


A class decorated with `@final` cannot be subclassed. If such a class has abstract methods that are
not implemented, the class can never be properly instantiated, as the abstract methods can never be
implemented (since subclassing is prohibited).

At runtime, instantiation of classes with unimplemented abstract methods is only prevented for
classes that have `ABCMeta` (or a subclass of it) as their metaclass. However, type checkers also
enforce this for classes that do not use `ABCMeta`, since the intent for the class to be abstract is
clear from the use of `@abstractmethod`.

**Example**


```python
from abc import ABC, abstractmethod
from typing import final


class Base(ABC):
    @abstractmethod
    def method(self) -> int: ...


@final
# `Derived` does not implement `method`
class Derived(Base):  # error
    pass
```

## `ambiguous-protocol-member`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.20">0.0.1-alpha.20</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22ambiguous-protocol-member%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L444" target="_blank">View source</a>
</small>


**What it does**


Checks for protocol classes with members that will lead to ambiguous interfaces.

**Why is this bad?**


Assigning to an undeclared variable in a protocol class, or to an undeclared attribute through a
protocol method's `self` or `cls` receiver, leads to an ambiguous interface which may lead to the
type checker inferring unexpected things. It's recommended to ensure that all members of a protocol
class are explicitly declared.

**Examples**


```py
from typing import ClassVar, Protocol


class BaseProto(Protocol):
    a: int  # fine (explicitly declared as `int`)
    instance_member: str
    class_member: ClassVar[str]

    # fine: a method definition using `def` is considered a declaration
    def method_member(self) -> int: ...

    def method(self) -> None:
        self.instance_member = "value"  # fine (declared in the class body)
        self.implicit = "value"  # error: [ambiguous-protocol-member]

    @classmethod
    def class_method(cls) -> None:
        cls.class_member = "value"  # fine (declared in the class body)
        cls.implicit_class = "value"  # error: [ambiguous-protocol-member]

    # no explicit declaration, leading to ambiguity
    c = "some variable"  # error
    # no explicit declaration, leading to ambiguity
    b = method_member  # error

    # This creates implicit assignments of `d` and `e` in the protocol class body.
    # Were they really meant to be considered protocol members?
    # error: "`d` is not declared as a protocol member"
    # error: "`e` is not declared as a protocol member"
    for d, e in enumerate(range(42)):
        pass


class SubProto(BaseProto, Protocol):
    a = 42  # fine (declared in superclass)
```

## `assert-type-unspellable-subtype`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.14">0.0.14</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22assert-type-unspellable-subtype%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1325" target="_blank">View source</a>
</small>


**What it does**


Checks for `assert_type()` calls where the actual type is an unspellable subtype of the asserted
type.

**Why is this bad?**


`assert_type()` is intended to ensure that the inferred type of a value is exactly the same as the
asserted type. But in some situations, ty has nonstandard extensions to the type system that allow
it to infer more precise types than can be expressed in user annotations. ty emits a different error
code to [`type-assertion-failure`](#type-assertion-failure) in these situations so that users can easily differentiate between
the two cases.

**Example**


```toml
[environment]
python-version = "3.11"
```

```python
from typing import assert_type


def _(x: int):
    assert_type(x, int)  # fine
    if x:
        # the actual type is `int & ~AlwaysFalsy`,
        # which excludes types like `Literal[0]`
        # error: [assert-type-unspellable-subtype]
        assert_type(x, int)
```

## `blanket-ignore-comment`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'ignore'."><code>ignore</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.58">0.0.58</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22blanket-ignore-comment%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Fsuppression.rs#L80" target="_blank">View source</a>
</small>


**What it does**


Checks for `ty: ignore` comments that don't specify which rules to ignore.

**Why is this bad?**


A blanket `ty: ignore` comment suppresses every type-checking diagnostic on the applicable line or
file. Specifying rule codes documents which diagnostics are expected and prevents the comment from
silencing unrelated errors.

**Examples**


```py
# error
value = unknown  # ty: ignore
```

Use instead:

```py
value = unknown  # ty: ignore[unresolved-reference]
```

<a id="call-top-callable"></a>

## `call-to-function-with-unknown-signature`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.7">0.0.7</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%28%22call-to-function-with-unknown-signature%22+OR+%22call-top-callable%22%29" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L299" target="_blank">View source</a>
</small>


**What it does**


Detects calls to objects where ty knows that the object is callable, but cannot determine what the
signature of the callable object is.

Specifically, this diagnostic emits errors on calls to objects inferred as having the type
`Top[Callable[..., T]]`. This type represents the "infinite union" of all callable types with return
type `T`.

**Why is this bad?**


When ty's `analysis.strict-generic-narrowing` setting is enabled, `if callable(x)` and
`if isinstance(x, Callable)` will narrow `x` to `Top[Callable[..., object]]`. We know that `x` is
callable, but we don't know its precise signature. `Top[Callable[..., object]]` represents the set
of all possible callable types (including, e.g., functions that take no arguments and functions that
require arguments), so no specific set of arguments can be guaranteed to be valid.

**Examples**


```toml
[analysis]
strict-generic-narrowing = true
```

```python
def f(x: object):
    if callable(x):
        # We know `x` is callable, but not what arguments it accepts
        x()  # error
```

**Rule history**


- v0.0.102: Renamed from [`call-top-callable`](#call-top-callable) to [`call-to-function-with-unknown-signature`](#call-to-function-with-unknown-signature).

    [`call-top-callable`](#call-top-callable) remains as a compatibility alias for this rule.

## `conflicting-declarations`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22conflicting-declarations%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L317" target="_blank">View source</a>
</small>


**What it does**


Checks whether a variable has been declared as two conflicting types.

**Why is this bad**


A variable with two conflicting declarations likely indicates a mistake. Moreover, it could lead to
incorrect or ill-defined type inference for other code that relies on these variables.

**Examples**


```python
if __name__ == "__main__":
    a: int
else:
    a: str

a = 1  # error
```

## `conflicting-metaclass`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22conflicting-metaclass%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L326" target="_blank">View source</a>
</small>


**What it does**


Checks for class definitions where the metaclass of the class being created would not be a subclass
of the metaclasses of all the class's bases.

**Why is it bad?**


Such a class definition raises a `TypeError` at runtime.

**Examples**


```pyi
class M1(type): ...
class M2(type): ...
class A(metaclass=M1): ...
class B(metaclass=M2): ...

# TypeError: metaclass conflict
class C(A, B): ...  # error
```

## `cyclic-class-definition`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22cyclic-class-definition%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L335" target="_blank">View source</a>
</small>


**What it does**


Checks for class definitions that inherit (directly or indirectly) from themselves.

**Why is it bad?**


It is impossible to resolve a consistent [method resolution order] for a class that inherits from
itself.

**Examples**


In a stub file, this diagnostic can be triggered simply using forward references:

`foo.pyi`:

```pyi
class A(B): ...  # error
class B(A): ...  # error
```

In `.py` files, the diagnostic can only occur if your code uses cyclic imports:

`a.py`:

```py
from b import B


class A(B): ...  # error
```

`b.py`:

```py
from a import A


class B(A): ...  # error
```

[method resolution order]: https://docs.python.org/3/glossary.html#term-method-resolution-order

## `cyclic-type-alias-definition`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.29">0.0.1-alpha.29</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22cyclic-type-alias-definition%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L344" target="_blank">View source</a>
</small>


**What it does**


Checks for circular type alias definitions.

**Why is it bad?**


Recursive aliases are valid when recursive references occur inside another type, such as
`list[Tree]`. An alias cannot expand directly to itself or include itself as a union member. This
applies to implicit type aliases, aliases annotated with `TypeAlias`, `type` statements, and aliases
created with `TypeAliasType`.

**Examples**


```toml
[environment]
python-version = "3.12"
```

```python
from typing import TypeAlias, TypeAliasType, Union

type Itself = Itself  # error

type A = B  # error
type B = A  # error

type IntOr = int | IntOr  # error

Cycle = TypeAliasType("Cycle", "Cycle")  # error

LegacyCycle: TypeAlias = "int | LegacyCycle"  # error

ImplicitCycle = Union[int, "ImplicitCycle"]  # error
value: ImplicitCycle

type Tree = int | list[Tree]  # valid recursive alias
```

## `deprecated`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.16">0.0.1-alpha.16</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22deprecated%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L362" target="_blank">View source</a>
</small>


**What it does**


Checks for uses of deprecated items

**Why is this bad?**


Deprecated items should no longer be used.

**Examples**


```toml
[environment]
python-version = "3.13"
```

```python
import warnings


@warnings.deprecated("use new_func instead")
def old_func(): ...


old_func()  # error: [deprecated]
```

## `disjoint-cast`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'ignore'."><code>ignore</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.78">0.0.78</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22disjoint-cast%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1507" target="_blank">View source</a>
</small>


**What it does**


Detects `cast` calls where the inferred type of the value is disjoint from the destination type.

Two types are disjoint if they are entirely non-overlapping. For example, `str` and `int` are
disjoint types because it is impossible to create a Python object that is both a `str` and an `int`
at the same time: Python forbids multiple inheritance between these two classes:

```pycon
>>> class StrAndInt(int, str): ...
Traceback (most recent call last):
  File "<python-input-0>", line 1, in <module>
    class StrAndInt(int, str): ...
TypeError: multiple bases have instance lay-out conflict
```

This means that any object of type `int` can never also be of type `str`, and any object of type
`str` can never also inhabit the type `int`. The only common subtype of these two types is
[`Never`][never], the uninhabited type, which has no members.

**Why is this bad?**


`cast()` is deliberately designed as an "escape hatch" in the type system that is neither validated
at runtime nor, by default, by type checkers. While upcasting to a supertype is always sound, and
casting to a subtype can be sound in some situations if accompanied by careful validation checks,
`cast()` is also deliberately designed to allow unsound narrowing, and most useful applications of
`cast()` in real-world code cannot be fully validated by a type checker.

Nonetheless, even while acknowledging the fact that `cast()` is intentionally designed to allow
unsoundness, casting a value to an entirely *disjoint* type is especially likely to indicate a
mistake in your code. A cast from an `int` to a `str`, for example, likely indicates a bug or
misunderstanding.

This rule therefore provides a means for codebases to partially validate their uses of `cast()`
without banning the API -- or even banning all unsound uses of the API -- entirely.

**Example**


```py
from typing import cast


def parse(value: int) -> str:
    return cast(str, value)  # error: [disjoint-cast]
```

Casts between overlapping (non-disjoint) types are allowed:

```py
from collections.abc import Sequence
from typing import cast


def validate(numbers: Sequence[int | None]) -> Sequence[int]:
    if None in numbers:
        raise TypeError("must provide a sequence of numbers!")
    return cast(Sequence[int], numbers)
```

Note that disjointness between types can sometimes be surprising. For example, `list[int]` is
disjoint from `list[bool]` even though `bool` is a subtype of `int`. Due to the fact that `list` is
[mutable and invariant], it would be deeply unsound for ty to ever narrow an object of type
`list[int]` to the type `list[bool]`. As such, ty will complain about a cast from `list[int]` to
`list[bool]` when this rule is enabled.

Similarly, two `NewType`s can be disjoint even when they share the same underlying nominal base
type, unless one `NewType` is explicitly declared as a sub-newtype of the other.

```py
from typing import NewType, cast


UserId = NewType("UserId", int)
ProUserId = NewType("ProUserId", int)


def f(x: list[int], user_id: UserId):
    y = cast(list[bool], x)  # error: [disjoint-cast]
    pro_user_id = cast(ProUserId, user_id)  # error: [disjoint-cast]
```

**Alternatives**


In many cases, the diagnostic can be avoided by switching to use covariant generic types rather than
invariant ones:

```py
# `Sequence`, unlike `list`, is immutable and covariant
from collections.abc import Sequence
from typing import cast


def f(x: Sequence[int]):
    y = cast(Sequence[bool], x)  # no diagnostic
```

Though if you're able to use covariant types, a type-safe narrowing mechanism that provides runtime
validation, such as using `TypeIs`, is generally preferable to using `cast`:

```py
# `Sequence`, unlike `list`, is immutable and covariant
from collections.abc import Sequence
from typing_extensions import TypeIs, reveal_type


def is_sequence_of_bools(x: Sequence[int]) -> TypeIs[Sequence[bool]]:
    return all(isinstance(item, bool) for item in x)


def f(x: Sequence[int]):
    assert is_sequence_of_bools(x)
    reveal_type(x)  # revealed: Sequence[bool]
```

If you're unable to switch to an immutable, covariant generic type, other solutions to this
particular diagnostic might include assigning a new list altogether:

```py
def f(x: list[int]):
    y: list[bool] = []
    for item in x:
        assert isinstance(item, bool)
        y.append(item)
```

Or using a `TypeGuard`. While the "narrowing" below is still unsound, there is at least some runtime
validation of the element types taking place, making it superior to the `cast`:

```py
from typing_extensions import TypeGuard, reveal_type


def is_list_of_bools(x: list[int]) -> TypeGuard[list[bool]]:
    return all(isinstance(item, bool) for item in x)


def f(x: list[int]):
    assert is_list_of_bools(x)
    reveal_type(x)  # revealed: list[bool]
```

**Default level**


This rule is disabled by default. It is designed as a strict rule for users who want additional
soundness checks from their type checker, and it may have false positives in some situations.

**See also**


- The Ruff rule [`banned-api`][banned-api] can be used to ban the use of `cast()` entirely in your
    codebase.
- [`redundant-cast`](#redundant-cast) detects casts where the value already has the destination type.

[banned-api]: https://docs.astral.sh/ruff/rules/banned-api/
[mutable and invariant]: https://docs.astral.sh/ty/reference/typing-faq/#invariant-generics
[never]: https://docs.python.org/3/library/typing.html#typing.Never

## `disjoint-type-is-narrowing`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.106">0.0.106</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22disjoint-type-is-narrowing%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L980" target="_blank">View source</a>
</small>


**What it does**


Checks for `TypeIs[T]` return annotations where `T` is disjoint from and [not assignable to] the
declared type of the parameter being narrowed.

**Why is this bad?**


When a `TypeIs[T]` function returns `True`, ty narrows the argument to the values that match both
its existing type and `T`. If no value can belong to both types simultaneously, the check can never
truthfully return `True` for an argument of the declared parameter type.

**Examples**


```python
from typing_extensions import TypeIs


def is_string(value: int) -> TypeIs[str]:  # error
    return isinstance(value, str)
```

If the function is meant to distinguish strings from integers, accept both in the parameter type:

```python
def is_string(value: int | str) -> TypeIs[str]:
    return isinstance(value, str)
```

**See also**


This rule exclusively covers cases where the parameter type is disjoint from the narrowed type,
which is always useless. Its sibling rule, [`suspicious-type-is-narrowing`](#suspicious-type-is-narrowing), covers cases where the
two types are not disjoint, but where the narrowed type is [not assignable to] the parameter type.

**References**


[Typing specification] rules for `TypeIs` functions.

**Rule history**


- v0.0.1-alpha.11: First reported as part of [`invalid-type-guard-definition`](#invalid-type-guard-definition).
- v0.0.106: Split out from [`invalid-type-guard-definition`](#invalid-type-guard-definition) as a standalone rule.

[not assignable to]: https://typing.python.org/en/latest/spec/glossary.html#term-assignable
[typing specification]: https://typing.python.org/en/latest/spec/narrowing.html#typeis

## `division-by-zero`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'ignore'."><code>ignore</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22division-by-zero%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L353" target="_blank">View source</a>
</small>


**What it does**


It detects division by zero.

**Why is this bad?**


Dividing by zero raises a `ZeroDivisionError` at runtime.

**Rule status**


This rule is currently disabled by default because of the number of false positives it can produce.

**Examples**


```python
5 / 0  # error
```

## `duplicate-base`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22duplicate-base%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L371" target="_blank">View source</a>
</small>


**What it does**


Checks for class definitions with duplicate bases.

**Why is this bad?**


Class definitions with duplicate bases raise `TypeError` at runtime.

**Examples**


```python
class A: ...


# TypeError: duplicate base class
class B(A, A): ...  # error
```

## `duplicate-kw-only`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.12">0.0.1-alpha.12</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22duplicate-kw-only%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L380" target="_blank">View source</a>
</small>


**What it does**


Checks for dataclass definitions with more than one field annotated with `KW_ONLY`.

**Why is this bad?**


`dataclasses.KW_ONLY` is a special marker used to emulate the `*` syntax in normal signatures. It
can only be used once per dataclass.

Attempting to annotate two different fields with it will lead to a runtime error.

**Examples**


```python
from dataclasses import dataclass, KW_ONLY


# Crash at runtime
@dataclass
class A:  # error
    b: int
    _1: KW_ONLY
    c: str
    _2: KW_ONLY
    d: bytes
```

## `dynamic-function-decorator-return`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'ignore'."><code>ignore</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.73">0.0.73</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22dynamic-function-decorator-return%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L554" target="_blank">View source</a>
</small>


**What it does**


Detects decorator applications that replace a function with `Any` or another [dynamic type].

**Why is this bad?**


A decorator can replace the function it receives with any object. Type checkers therefore use the
decorator's return type as the type of the decorated function. If the decorator returns `Any` or
`Unknown` (explicitly or implicitly), the original type is lost, along with the type checker's
ability to catch invalid calls and attribute accesses:

```py
def untyped_decorator(function):
    return function


# error: "Decorator returns `Unknown`"
@untyped_decorator
def stringify(value: int) -> str:
    return str(value)


# No type error is reported, even though `stringify` expects an integer.
stringify("not an integer")
```

This rule identifies the point where a decorator erases useful type information, before that
imprecision spreads to every use of the decorated function. It can be especially useful in cases
where the decorator is defined in a third-party library. Whereas linter rules such as
[`ANN201`][ann201] and [`ANN202`][ann202] can complain about missing annotations in your first-party
code, they cannot identify instances where unsound types leak into your code due to missing type
annotations in third-party code installed into `site-packages`.

**Examples**


`third_party_library.py`:

```py
def untyped_decorator(function):
    return function
```

`first_party.py`:

```py
from third_party_library import untyped_decorator


# error: "Decorator returns `Unknown`"
@untyped_decorator
def greet(name: str) -> str:
    return f"Hello, {name}!"
```

If making a PR to the third-party library to improve their annotations is not possible, fixes for
this diagnostic could include writing your own decorator or introducing a type-safe wrapper:

```py
from collections.abc import Callable
from typing import TypeVar

from third_party_library import untyped_decorator


FunctionT = TypeVar("FunctionT", bound=Callable[..., object])


def typed_wrapper(f: FunctionT) -> FunctionT:
    decorated = untyped_decorator(f)
    assert decorated is f
    return decorated


@typed_wrapper
def greet(name: str) -> str:
    return f"Hello, {name}!"
```

**Default level**


This rule is disabled by default. It is intended for advanced users wanting additional soundness
checks from their type checker, not for users who have just started to use type checkers on their
Python code.

[ann201]: https://docs.astral.sh/ruff/rules/missing-return-annotation-for-public-function/
[ann202]: https://docs.astral.sh/ruff/rules/missing-return-annotation-for-private-function/
[dynamic type]: https://typing.python.org/en/latest/spec/glossary.html#term-dynamic-type

## `escape-character-in-forward-annotation`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22escape-character-in-forward-annotation%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fstring_annotation.rs#L42" target="_blank">View source</a>
</small>


**What it does**


Checks for forward annotations that contain escape characters.

**Why is this bad?**


Static analysis tools like ty can't analyze type annotations that contain escape characters.

**Example**


```python
def foo() -> "intt\b": ...  # error
```

## `experimental-syntax`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.50">0.0.50</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22experimental-syntax%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L280" target="_blank">View source</a>
</small>


**What it does**


Checks for experimental syntax that is not part of the Python typing specification.

**Why is this bad?**


Experimental syntax is specific to ty. It may be rejected by other type checkers and may never be
standardized, or be subject to breaking changes. There are also tools and libraries that inspect
and/or evaluate type annotations at runtime, including stringized annotations (e.g. Pydantic,
typeguard or beartype). Using experimental syntax may lead to runtime errors in this context.

If you need Python to evaluate these annotations, install
[`ty-extensions`](https://pypi.org/project/ty-extensions/) and use `Intersection[A, B]` and `Not[A]`
from `ty_extensions` instead of `A & B` and `~A`.

Conversely, if you are only using ty as your type checker, and if you are not relying on runtime
inspection of type annotations, you can safely ignore this rule.

**Examples**


```toml
[environment]
python-version = "3.14"
```

```python
class A: ...


class B: ...


def f(value: A & B) -> None: ...  # error: [experimental-syntax]
def g(value: ~A) -> None: ...  # error: [experimental-syntax]
```

## `final-on-non-method`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.20">0.0.20</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22final-on-non-method%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1244" target="_blank">View source</a>
</small>


**What it does**


Checks for `@final` decorators applied to non-method functions.

**Why is this bad?**


The `@final` decorator is only meaningful on methods and classes. Applying it to a module-level
function or a nested function has no effect and is likely a mistake.

**Example**


```python
from typing import final


# @final is not allowed on non-method functions
@final  # error
def my_function() -> int:
    return 0
```

## `final-without-value`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.15">0.0.15</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22final-without-value%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1253" target="_blank">View source</a>
</small>


**What it does**


Checks for `Final` symbols that are declared without a value and are never assigned a value in their
scope.

**Why is this bad?**


A `Final` symbol must be initialized with a value at the time of declaration or in a subsequent
assignment. At module or function scope, the assignment must occur in the same scope. In a class
body, the assignment may occur in `__init__`. Protocol members are declarations of an interface and
do not require a value. `Final` declarations in stub files can also omit the value.

**Examples**


```python
from typing import Final

# `Final` symbol without a value
MY_CONSTANT: Final[int]  # error

# OK: `Final` symbol with a value
INITIALIZED_CONSTANT: Final[int] = 1
```

<a id="implicit-concatenated-string-type-annotation"></a>

## `implicit-string-concatenation-in-annotation`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%28%22implicit-string-concatenation-in-annotation%22+OR+%22implicit-concatenated-string-type-annotation%22%29" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fstring_annotation.rs#L23" target="_blank">View source</a>
</small>


**What it does**


Checks for [type expressions][type expression] written as two or more adjacent string literals.

**Why is this bad?**


ty can't resolve a string annotation when a [type expression] spans multiple string literals.

**Examples**


<!-- fmt:off -->

```python
from typing import Literal

def test() -> "Literal[" "5" "]":  # error
    return 5
```

<!-- fmt:on -->

Use instead:

```python
from typing import Literal


def test() -> "Literal[5]":
    return 5
```

Note that this rule is only applied to [type expressions][type expression] in annotations. Regions
in type annotations that are interpreted as _value_ expressions -- for example, the second argument
to `Annotated[]` -- are not reported by this rule:

<!-- fmt:off -->

```python
from typing import Annotated

# the first argument to `Annotated[]` is interpreted as a type expression, so is reported
count: Annotated["in" "t", "item count"]  # error

# all remaining arguments to `Annotated[]` are interpreted as value expressions, so are not reported
total: Annotated[int, "item " "count"]  # ok
```

<!-- fmt:on -->

**Rule history**


- v0.0.102: Renamed from [`implicit-concatenated-string-type-annotation`](#implicit-concatenated-string-type-annotation).

    [`implicit-concatenated-string-type-annotation`](#implicit-concatenated-string-type-annotation) remains as a compatibility alias for this rule.

[type expression]: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions

<a id="unresolved-import"></a>

## `import-not-found`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%28%22import-not-found%22+OR+%22unresolved-import%22%29" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1420" target="_blank">View source</a>
</small>


**What it does**


Checks for imports where ty cannot resolve the module.

**Why is this bad?**


Importing a missing module raises `ModuleNotFoundError` at runtime.

These diagnostics can often be caused due to ty's Python environment or search paths being
configured incorrectly. See the
[import troubleshooting FAQ](https://docs.astral.sh/ty/reference/typing-faq/#why-cant-ty-resolve-my-imports)
for more details.

**Examples**


```python
# ModuleNotFoundError: No module named 'mathh'
import mathh  # error
```

**Rule history**


- v0.0.97: Renamed from [`unresolved-import`](#unresolved-import).

    [`unresolved-import`](#unresolved-import) remains as a compatibility alias for this rule.

- v0.0.105: [`missing-module-member`](#missing-module-member) was split into a separate rule.

<a id="invalid-attribute-override"></a>

## `incompatible-attribute-override`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.33">0.0.33</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%28%22incompatible-attribute-override%22+OR+%22invalid-attribute-override%22%29" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1589" target="_blank">View source</a>
</small>


**What it does**


Detects attribute overrides that change whether an inherited attribute is a class variable or an
instance variable, expose an incompatible value type, or make a writable attribute read-only.

Narrowing a mutable attribute's type is checked separately by the [`incompatible-mutable-override`](#incompatible-mutable-override)
rule. Overrides involving properties are checked by [`incompatible-property-override`](#incompatible-property-override).

**Why is this bad?**


Pure class variables and instance variables have different access and assignment behavior.
Overriding one with the other violates the
[Liskov Substitution Principle][liskov-substitution-principle] ("LSP"), because code that is valid
for the superclass may no longer be valid for the subclass.

**Example**


```python
from typing import ClassVar, Final


class Base:
    instance_attr: int
    class_attr: ClassVar[int]
    name: str
    count: int


class Sub(Base):
    instance_attr: ClassVar[int]  # error: [incompatible-attribute-override]
    class_attr: int  # error: [incompatible-attribute-override]
    name: bytes  # error: [incompatible-attribute-override]
    count: Final[int] = 0  # error: [incompatible-attribute-override]
```

Code that reads `Base.name` on an instance expects a string. Code that accepts a `Base` can also
assign to `count`; making it final in the subclass removes that operation.

**Rule history**


- v0.0.100: Renamed from [`invalid-attribute-override`](#invalid-attribute-override).

    [`invalid-attribute-override`](#invalid-attribute-override) remains as a compatibility alias for this rule.

[liskov-substitution-principle]: https://en.wikipedia.org/wiki/Liskov_substitution_principle

<a id="invalid-method-override"></a>

## `incompatible-method-override`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.20">0.0.1-alpha.20</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%28%22incompatible-method-override%22+OR+%22invalid-method-override%22%29" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1616" target="_blank">View source</a>
</small>


**What it does**


Detects method overrides that violate the
[Liskov Substitution Principle][liskov-substitution-principle] ("LSP").

The LSP states that an instance of a subtype should be substitutable for an instance of its
supertype. Applied to Python, this means:

1. All argument combinations a superclass method accepts must also be accepted by an overriding
    subclass method.
1. The return type of an overriding subclass method must be a subtype of the return type of the
    superclass method.

An otherwise compatible override that renames a positional-or-keyword parameter or makes it
positional-only can trigger [`lost-keyword-for-regular-parameter`](#lost-keyword-for-regular-parameter).

**Why is this bad?**


Violating the Liskov Substitution Principle will lead to many of ty's assumptions and inferences
being incorrect, which will mean that it will fail to catch many possible type errors in your code.

**Example**


```python
class Super:
    def method(self, x) -> int:
        return 42


class Sub(Super):
    # Liskov violation: `str` is not a subtype of `int`,
    # but the supertype method promises to return an `int`.
    def method(self, x) -> str:  # error: [incompatible-method-override]
        return "foo"


def accepts_super(s: Super) -> int:
    return s.method(x=42)


# The result of this call is a string, but ty will infer it to be an `int`
# due to the violation of the Liskov Substitution Principle.
accepts_super(Sub())
```

**Common issues**


**Why does ty complain about my `__eq__` method?**


`__eq__` and `__ne__` methods in Python are generally expected to accept arbitrary objects as their
second argument, for example:

```python
class A:
    x: int

    def __eq__(self, other: object) -> bool:
        # gracefully handle an object of an unexpected type
        # without raising an exception
        if not isinstance(other, A):
            return False
        return self.x == other.x
```

If `A.__eq__` here were annotated as only accepting `A` instances for its second argument, it would
imply that you wouldn't be able to use `==` between instances of `A` and instances of unrelated
classes without an exception possibly being raised. While some classes in Python do indeed behave
this way, the strongly held convention is that it should be avoided wherever possible. As part of
this check, therefore, ty enforces that `__eq__` and `__ne__` methods accept `object` as their
second argument.

**Why does ty disagree with Ruff about how to write my method?**


Ruff has several rules that will encourage you to rename a parameter, or change its type signature,
if it thinks you're falling into a certain anti-pattern. For example, Ruff's
[`ARG002`](https://docs.astral.sh/ruff/rules/unused-method-parameter/) rule recommends that an
unused parameter should either be removed or renamed to start with `_`. Renaming the parameter in an
override can trigger [`lost-keyword-for-regular-parameter`](#lost-keyword-for-regular-parameter) if the base method accepts it by keyword.
Removing the parameter can trigger [`incompatible-method-override`](#incompatible-method-override) if the override no longer accepts
a call allowed by the base method.

This can usually be resolved by adding [`@typing.override`][override] to your method definition.
Ruff knows that a method decorated with `@typing.override` is intended to override a method by the
same name on a superclass, and avoids reporting rules like `ARG002` for such methods; it knows that
the changes recommended by `ARG002` would violate the Liskov Substitution Principle.

Correct use of `@override` is enforced by ty's [`invalid-explicit-override`](#invalid-explicit-override) rule.

**Rule history**


- v0.0.100: ty used to have a rule called [`invalid-method-override`](#invalid-method-override) that covered both
    [`incompatible-method-override`](#incompatible-method-override) and [`lost-keyword-for-regular-parameter`](#lost-keyword-for-regular-parameter).

    The old [`invalid-method-override`](#invalid-method-override) name is now an alias for [`incompatible-method-override`](#incompatible-method-override) only. If
    you previously had any configuration for [`invalid-method-override`](#invalid-method-override) specifically, you should go
    through [`lost-keyword-for-regular-parameter`](#lost-keyword-for-regular-parameter) to see if you want to configure it in the same way.

[liskov-substitution-principle]: https://en.wikipedia.org/wiki/Liskov_substitution_principle
[override]: https://docs.python.org/3/library/typing.html#typing.override

<a id="invalid-mutable-override"></a>

## `incompatible-mutable-override`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.81">0.0.81</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%28%22incompatible-mutable-override%22+OR+%22invalid-mutable-override%22%29" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1607" target="_blank">View source</a>
</small>


**What it does**


Detects overrides that narrow the type of a writable attribute.

**Why is this bad?**


A subclass must accept every write allowed by the superclass. Narrowing a mutable attribute's type
allows code using the superclass interface to invalidate the subclass's attribute type.

**Example**


```python
class Base:
    value: int


class Child(Base):
    value: bool  # error: [incompatible-mutable-override]


def reset(obj: Base) -> None:
    obj.value = 42


reset(Child())  # The value is no longer a bool.
```

Use the same annotation in both classes, or expose a read-only property if callers do not need to
write the attribute.

**Rule history**


- v0.0.100: Renamed from [`invalid-mutable-override`](#invalid-mutable-override).

    [`invalid-mutable-override`](#invalid-mutable-override) remains as a compatibility alias for this rule.

<a id="invalid-property-type-override"></a>

## `incompatible-property-override`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.81">0.0.81</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%28%22incompatible-property-override%22+OR+%22invalid-property-type-override%22%29" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1598" target="_blank">View source</a>
</small>


**What it does**


Detects overrides that change the readable type of an inherited property incompatibly, restrict the
values accepted by its setter, or remove a required write operation.

**Why is this bad?**


Code using the superclass interface must continue to work on subclass instances. A getter can return
a more specific type, but a setter must accept every value accepted by the superclass. A writable
attribute cannot be replaced by a read-only property.

**Example**


```python
class Base:
    @property
    def value(self) -> int:
        return 0


class Child(Base):
    @property
    def value(self) -> str:  # error: [incompatible-property-override]
        return ""
```

An override returning `bool` would be valid because `bool` is a subtype of `int`.

**Rule history**


- v0.0.100: Renamed from [`invalid-property-type-override`](#invalid-property-type-override).

    [`invalid-property-type-override`](#invalid-property-type-override) remains as a compatibility alias for this rule.

## `inconsistent-mro`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22inconsistent-mro%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L471" target="_blank">View source</a>
</small>


**What it does**


Checks for classes with an inconsistent [method resolution order] (MRO).

**Why is this bad?**


Classes with an inconsistent MRO will raise a `TypeError` at runtime.

**Examples**


```python
class A: ...


class B(A): ...


# TypeError: Cannot create a consistent method resolution order
class C(A, B): ...  # error
```

[method resolution order]: https://docs.python.org/3/glossary.html#term-method-resolution-order

**Fix safety**


If moving a `Generic[...]` base to the end of the bases list would make the MRO consistent, this
rule's fix does that. The fix is always marked as unsafe because reordering a class's bases changes
its method resolution order, and with it which base class's attributes and methods are found first
at runtime.

**Fix availability**

Some diagnostics from this rule come with a fix. Editors offer these fixes as [quick fixes](../features/language-server.md#code-actions-and-refactorings), but [`ty check --fix`](./cli.md#ty-check--fix) doesn't apply them.

## `inconsistent-overload-decorator`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.100">0.0.100</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22inconsistent-overload-decorator%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1755" target="_blank">View source</a>
</small>


**What it does**


Checks for inconsistent use of decorators on overloaded methods. If one definition uses
`@staticmethod` or `@classmethod`, every overload and the implementation, if present, must use the
same decorator.

**Why is this bad?**


Python's runtime doesn't know about overloads, but it does have a different binding behavior for
instance methods, class methods and staticmethods. Overloads therefore need to be consistent about
their use of `@staticmethod` and `@classmethod` decorators.

**Example**


```pyi
from typing import overload

class Reader:
    @staticmethod
    @overload
    def read() -> str: ...
    @overload
    def read(self, size: int) -> str: ...  # error
```

If `read` is an instance method, remove `@staticmethod` and add `self` to the first overload. Both
overloads then account for the implicit `self` in `reader.read()` and `reader.read(10)`.

**References**


- [Typing specification: Invalid overload definitions](https://typing.python.org/en/latest/spec/overload.html#invalid-overload-definitions)

## `inconsistent-overload-implementation`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.100">0.0.100</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22inconsistent-overload-implementation%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1746" target="_blank">View source</a>
</small>


**What it does**


Checks for overload implementations that are incompatible with one or more overloads.

After decorators are applied, the implementation must accept every call allowed by the overloads.
Each overload's return type must be assignable to the implementation's return type.

**Why is this bad?**


Callers rely on the overloads to know which arguments they can pass and what type to expect in
return.

**Examples**


**Incompatible parameters**


```py
from typing import overload


@overload
def read() -> str: ...  # error
@overload
def read(size: int) -> str: ...
def read(size: int) -> str:
    return "x" * size
```

The first overload allows `read()`. At runtime, that call raises `TypeError` because the
implementation requires a `size` argument.

**Incompatible return type**


```py
from typing import overload


@overload
def double(value: int) -> int: ...  # error
@overload
def double(value: str) -> str: ...
def double(value: int | str) -> str:
    return str(value) * 2
```

The first overload promises an `int`, but `double(3)` returns the string `"33"`.

**A decorator makes the implementation uncallable**


```py
from collections.abc import Callable
from typing import overload

handlers: list[Callable[..., str]] = []


def register(func: Callable[..., str]) -> None:
    handlers.append(func)


@overload
def greet() -> str: ...
@overload
def greet(name: str) -> str: ...
@register
def greet(name: str = "world") -> str:  # error
    return f"Hello, {name}!"
```

`register` returns `None`, so `@register` leaves `greet` bound to `None`. Calling `greet()` raises
`TypeError`.

**References**


- [Typing specification: Implementation consistency](https://typing.python.org/en/latest/spec/overload.html#implementation-consistency)

## `index-out-of-bounds`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22index-out-of-bounds%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L481" target="_blank">View source</a>
</small>


**What it does**


Checks for attempts to use an out of bounds index to get an item from a container.

**Why is this bad?**


Using an out of bounds index will raise an `IndexError` at runtime.

**Examples**


```python
t = (0, 1, 2)
# IndexError: tuple index out of range
t[3]  # error
```

## `ineffective-final`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.33">0.0.1-alpha.33</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22ineffective-final%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1235" target="_blank">View source</a>
</small>


**What it does**


Checks for calls to `final()` that type checkers cannot interpret.

**Why is this bad?**


The `final()` function is designed to be used as a decorator. When called directly as a function
(e.g., `final(type(...))`), type checkers will not understand the application of `final` and will
not prevent subclassing.

**Example**


```python
from typing import final

# Incorrect: type checkers will not prevent subclassing
MyClass = final(type("MyClass", (), {}))  # error


# Correct: use `final` as a decorator
@final
class MyClass: ...
```

## `instance-layout-conflict`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.12">0.0.1-alpha.12</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22instance-layout-conflict%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L425" target="_blank">View source</a>
</small>


**What it does**


Checks for classes definitions which will fail at runtime due to "instance memory layout conflicts".

This error is usually caused by attempting to combine multiple classes that define non-empty
`__slots__` in a class's [Method Resolution Order][method-resolution-order] (MRO), or by attempting
to combine multiple builtin classes in a class's MRO.

**Why is this bad?**


Inheriting from bases with conflicting instance memory layouts will lead to a `TypeError` at
runtime.

An instance memory layout conflict occurs when CPython cannot determine the memory layout instances
of a class should have, because the instance memory layout of one of its bases conflicts with the
instance memory layout of one or more of its other bases.

For example, if a Python class defines non-empty `__slots__`, this will impact the memory layout of
instances of that class. Multiple inheritance from more than one different class defining non-empty
`__slots__` can cause a layout conflict:

```python
class A:
    __slots__ = ("a", "b")


class B:
    __slots__ = ("a", "b")  # Even if the values are the same


# TypeError: multiple bases have instance lay-out conflict
class C(A, B): ...  # error
```

An instance layout conflict can also be caused by attempting to use multiple inheritance with two
builtin classes, due to the way that these classes are implemented in a CPython C extension:

```python
# TypeError: multiple bases have instance lay-out conflict
class A(int, float): ...  # error
```

Note that pure-Python classes with no `__slots__`, or pure-Python classes with empty `__slots__`,
are always compatible:

```python
class A: ...


class B:
    __slots__ = ()


class C:
    __slots__ = ("a", "b")


# fine
class D(A, B, C): ...
```

Classes that define non-empty `__slots__` are examples of *disjoint bases*. If two disjoint bases
appear in a class's MRO, ty reports an instance layout conflict unless one is a subclass of the
other.

You can use `@disjoint_base` to tell ty that the same restriction applies to a class even if it has
no `__slots__`. This can be especially useful when writing stubs for C extensions whose layout
restrictions aren't otherwise apparent from the stub. For example, the stubs for `int` and `float`
both use the decorator, which is how ty detects the conflict in `class A(int, float)` above.

```python
from typing_extensions import disjoint_base


@disjoint_base
class Base1: ...


@disjoint_base
class Base2: ...


class Combined(Base1, Base2): ...  # error
```

**Known problems**


Classes whose `__slots__` values cannot be determined statically are not always considered disjoint
bases by ty. Static definitions can include string literals, fixed-length tuples, and literal lists,
sets, or dictionaries of string literals.

**Further reading**


- [CPython documentation: `__slots__`](https://docs.python.org/3/reference/datamodel.html#slots)
- [CPython documentation: Method Resolution Order](https://docs.python.org/3/glossary.html#term-method-resolution-order)
- [CPython documentation: `@typing.disjoint_base`](https://docs.python.org/3/library/typing.html#typing.disjoint_base)
- [Typing specification: `@typing.disjoint_base`](https://typing.python.org/en/latest/spec/directives.html#disjoint-base)

[method-resolution-order]: https://docs.python.org/3/glossary.html#term-method-resolution-order

## `invalid-argument-type`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-argument-type%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L518" target="_blank">View source</a>
</small>


**What it does**


Detects call arguments whose type is not assignable to the corresponding typed parameter.

**Why is this bad?**


Passing an argument of a type the function (or callable object) does not accept violates the
expectations of the function author. It may cause unexpected runtime errors within the body of the
function.

**Examples**


```python
def func(x: int): ...


func("foo")  # error: [invalid-argument-type]
```

## `invalid-assignment`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-assignment%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L599" target="_blank">View source</a>
</small>


**What it does**


Checks for assignments where the type of the value is not [assignable to] the type of the assignee.

**Why is this bad?**


Such assignments break the rules of the type system and weaken a type checker's ability to
accurately reason about your code.

**Examples**


```python
a: int = ""  # error
```

[assignable to]: https://typing.python.org/en/latest/spec/glossary.html#term-assignable

## `invalid-attribute-access`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-attribute-access%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1498" target="_blank">View source</a>
</small>


**What it does**


Checks for assignments to class variables from instances and assignments to instance-only attributes
from their class. Also checks for reads and writes of generic instance attributes through a generic
class or a specialized generic alias.

An "instance-only" variable is one which is only ever assigned to or declared when accessed via
`self` in an instance method.

A generic instance attribute has a type that depends on the class's type parameters. Specializing a
generic class does not create separate class attribute storage, so these attributes cannot be
accessed through the generic class or a specialized alias. Access through a `type[...]` receiver is
allowed because it can refer to a concrete subclass with its own class attributes.

**Why is this bad?**


Incorrect assignments break the rules of the type system and weaken a type checker's ability to
accurately reason about your code.

**Examples**


```python
from typing import ClassVar


class C:
    instance_var: int
    class_var: ClassVar[int] = 1

    def __init__(self):
        # instance variable declared in the class body
        self.instance_var = 42

        # instance-only variable not declared in the class body
        self.instance_only_var: int = 42


C.class_var = 3  # okay

C.instance_var = 56  # okay
C().instance_var = 72  # okay

C().instance_only_var = 100  # okay

# Cannot assign to class variable from instance
C().class_var = 3  # error

# Cannot assign to instance-only variable from class
C.instance_only_var = 56  # error
```

```python
from typing import Generic, TypeVar

T = TypeVar("T")


class Box(Generic[T]):
    value: T


Box[int].value = 1  # error
Box.value  # error

box = Box[int]()
box.value = 1  # okay
```

## `invalid-await`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.19">0.0.1-alpha.19</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-await%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L617" target="_blank">View source</a>
</small>


**What it does**


Checks for `await` being used with types that are not [Awaitable][awaitable-abc].

**Why is this bad?**


Such expressions will lead to `TypeError` being raised at runtime.

**Examples**


```python
import asyncio


class InvalidAwait:
    def __await__(self) -> int:
        return 5


async def main() -> None:
    await InvalidAwait()  # error: [invalid-await]
    await 42  # error: [invalid-await]


asyncio.run(main())
```

[awaitable-abc]: https://docs.python.org/3/library/collections.abc.html#collections.abc.Awaitable

## `invalid-base`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-base%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L626" target="_blank">View source</a>
</small>


**What it does**


Checks for class definitions that have bases which will lead to exceptions at runtime.

**Why is this bad?**


At runtime, a class base must either be an instance of `type` or have a valid `__mro_entries__`
method. A class base that fails both criteria will lead to `TypeError` being raised at runtime.

**Examples**


```python
class A(42): ...  # error: [invalid-base]
```

**See also**


- [`unsupported-base`](#unsupported-base) detects class bases that may succeed at runtime, but which ty cannot
    understand.

## `invalid-context-manager`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-context-manager%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L653" target="_blank">View source</a>
</small>


**What it does**


Checks for expressions used in `with` statements that do not implement the context manager protocol.

**Why is this bad?**


Such a statement will raise `TypeError` at runtime.

**Examples**


```python
# TypeError: 'int' object does not support the context manager protocol
with 1:  # error
    print(2)
```

## `invalid-dataclass`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.13">0.0.13</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-dataclass%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L407" target="_blank">View source</a>
</small>


**What it does**


Checks for invalid applications of the `@dataclass` decorator.

**Why is this bad?**


Applying `@dataclass` with incompatible arguments raises an exception while creating the class:

- `order=True` with `eq=False`
- `weakref_slot=True` with `slots=False`
- `slots=True` when the class already defines `__slots__`

Applying `@dataclass` to a class that inherits from `NamedTuple`, `TypedDict`, `Enum`, or `Protocol`
is also invalid:

- `NamedTuple` classes will raise an exception at runtime when instantiating the class.
- `Enum` classes with `@dataclass` are [explicitly not supported] at runtime.
- `Protocol` classes define interfaces and cannot be instantiated.
- `TypedDict` classes always create instances of `dict` at runtime when they are instantiated, so
    applying the `@dataclass` decorator to these classes serves no useful purpose and is likely a
    mistake.

**Examples**


```python
from dataclasses import dataclass
from typing import NamedTuple


@dataclass(order=True, eq=False)  # error: [invalid-dataclass]
class Ordered: ...


@dataclass
class Foo(NamedTuple):  # error: [invalid-dataclass]
    x: int
```

See: <https://docs.python.org/3/library/dataclasses.html#dataclasses.dataclass>

**Rule history**


- v0.0.105: [`invalid-dataclass-post-init`](#invalid-dataclass-post-init) was split into a separate rule.

[explicitly not supported]: https://docs.python.org/3/howto/enum.html#dataclass-support

<a id="dataclass-field-order"></a>

## `invalid-dataclass-field-order`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.15">0.0.15</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%28%22invalid-dataclass-field-order%22+OR+%22dataclass-field-order%22%29" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L389" target="_blank">View source</a>
</small>


**What it does**


Checks for dataclass definitions where required positional-or-keyword fields are defined after
positional-or-keyword fields with default values.

**Why is this bad?**


In dataclasses, all positional-or-keyword fields that are "required" (do not have default values)
must be defined before any positional-or-keyword fields with default values. `@dataclass` raises
`TypeError` at runtime if the generated `__init__` would place a required positional-or-keyword
parameter after one with a default.

**Example**


```python
from dataclasses import dataclass


@dataclass
class Example:
    x: int = 1  # Positional-or-keyword field with default value
    # Required positional-or-keyword field after one with a default
    y: str  # error
```

**Use instead**


To fix this diagnostic, either reorder your dataclass fields:

```py
from dataclasses import dataclass


# Fine
@dataclass
class FixedExample:
    y: str
    x: int = 1
```

Or make all fields on your dataclass keyword-only:

```py
# Also fine
@dataclass(kw_only=True)
class FixedExample2:
    x: int = 1
    y: str
```

Or make only some fields on your dataclass keyword-only:

```py
from dataclasses import KW_ONLY


# Also fine
@dataclass
class FixedExample2:
    x: int = 1
    _: KW_ONLY
    y: str
```

**Rule history**


- v0.0.102: Renamed from [`dataclass-field-order`](#dataclass-field-order).

    [`dataclass-field-order`](#dataclass-field-order) remains as a compatibility alias for this rule.

## `invalid-dataclass-override`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.13">0.0.13</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-dataclass-override%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L398" target="_blank">View source</a>
</small>


**What it does**


Checks for dataclass definitions that have both `frozen=True` and a custom `__setattr__` or
`__delattr__` method defined.

**Why is this bad?**


Frozen dataclasses synthesize `__setattr__` and `__delattr__` methods which raise a
`FrozenInstanceError` to emulate immutability.

Overriding either of these methods raises a runtime error.

**Examples**


```python
from dataclasses import dataclass


@dataclass(frozen=True)
class A:
    def __setattr__(self, name: str, value: object) -> None: ...  # error
```

## `invalid-dataclass-post-init`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.105">0.0.105</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-dataclass-post-init%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L416" target="_blank">View source</a>
</small>


**What it does**


Checks whether a dataclass's `__post_init__` method accepts the arguments passed by the generated
`__init__` method.

**Why is this bad?**


If a dataclass defines a `__post_init__` method, its generated `__init__` method will pass every
`InitVar` field as a positional argument to the `__post_init__` method. If the number or kind of
parameters is incompatible with that call, constructing an instance raises `TypeError`. If a
parameter has an incompatible type, the method can receive a value it cannot handle.

**Example**


```python
from dataclasses import InitVar, dataclass


@dataclass
class Sample:
    count: InitVar[int]

    # `count` is declared as `int` in the field body, but declared as `str` in `__post_init__`:
    #
    # error: [invalid-dataclass-post-init]
    def __post_init__(self, count: str) -> None: ...
```

**Rule history**


- v0.0.105: Split out from [`invalid-dataclass`](#invalid-dataclass).

## `invalid-declaration`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-declaration%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L662" target="_blank">View source</a>
</small>


**What it does**


Checks for declarations where the inferred type of an existing symbol is not [assignable to] its
post-hoc declared type.

**Why is this bad?**


Such declarations break the rules of the type system and weaken a type checker's ability to
accurately reason about your code.

**Examples**


```python
a = 1
a: str  # error
```

[assignable to]: https://typing.python.org/en/latest/spec/glossary.html#term-assignable

## `invalid-enum-member-annotation`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.21">0.0.21</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-enum-member-annotation%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L681" target="_blank">View source</a>
</small>


**What it does**


Checks for enum members that have explicit type annotations.

**Why is this bad?**


The [typing spec] states that type checkers should infer a literal type for all enum members. An
explicit type annotation on an enum member is misleading because the annotated type will be
incorrect — the actual runtime type is the enum class itself, not the annotated type.

In CPython's `enum` module, annotated assignments with values are still treated as members at
runtime, but the annotation will confuse readers of the code.

**Examples**


```python
from enum import Enum


class Pet(Enum):
    CAT = 1  # OK
    # enum members should not be annotated
    DOG: int = 2  # error
```

Use instead:

```python
from enum import Enum


class Pet(Enum):
    CAT = 1
    DOG = 2
```

**References**


- [Typing spec: Enum members](https://typing.python.org/en/latest/spec/enums.html#enum-members)

[typing spec]: https://typing.python.org/en/latest/spec/enums.html#enum-members

## `invalid-exception-caught`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-exception-caught%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L671" target="_blank">View source</a>
</small>


**What it does**


Checks for exception handlers that catch non-exception classes.

**Why is this bad?**


Catching classes that do not inherit from `BaseException` will raise a `TypeError` at runtime.

**Example**


```python
import random


def might_raise() -> float:
    return 1 / random.choice([0, 1, 2, 3, 4, 5])


try:
    might_raise()
except 1:  # error
    ...
```

Use instead:

```python
import random


def might_raise() -> float:
    return 1 / random.choice([0, 1, 2, 3, 4, 5])


try:
    might_raise()
except ZeroDivisionError:
    ...
```

**References**


- [Python documentation: except clause](https://docs.python.org/3/reference/compound_stmts.html#except-clause)
- [Python documentation: Built-in Exceptions](https://docs.python.org/3/library/exceptions.html#built-in-exceptions)

**Ruff rule**


This rule corresponds to Ruff's
[`except-with-non-exception-classes` (`B030`)](https://docs.astral.sh/ruff/rules/except-with-non-exception-classes)

**Fix safety**


If the `except` clause names `NotImplemented`, this rule's fix replaces it with
`NotImplementedError`. The fix is always marked as unsafe because it changes which exceptions the
`except` clause catches: catching `NotImplemented` raises a `TypeError` when an exception reaches the
clause, while the fixed code catches `NotImplementedError` instead.

**Fix availability**

Some diagnostics from this rule come with a fix. Editors offer these fixes as [quick fixes](../features/language-server.md#code-actions-and-refactorings), but [`ty check --fix`](./cli.md#ty-check--fix) doesn't apply them.

## `invalid-explicit-override`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.28">0.0.1-alpha.28</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-explicit-override%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1298" target="_blank">View source</a>
</small>


**What it does**


Checks for methods that are decorated with `@override` but do not override any method in a
superclass.

**Why is this bad?**


Decorating a method with `@override` declares to the type checker that the intention is that it
should override a method from a superclass.

**Example**


```toml
[environment]
python-version = "3.12"
```

```python
from typing import override


class A:
    @override
    def foo(self): ...  # error


class B(A):
    @override
    def ffooo(self): ...  # error


class C:
    @override
    def __repr__(self): ...  # fine: overrides `object.__repr__`


class D(A):
    @override
    def foo(self): ...  # fine: overrides `A.foo`
```

<a id="invalid-return-type"></a>

## `invalid-explicit-return`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%28%22invalid-explicit-return%22+OR+%22invalid-return-type%22%29" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L536" target="_blank">View source</a>
</small>


**What it does**


Checks for `return` statements where the value returned is inconsistent with the function's
return-type annotation.

**Why is this bad?**


A caller relying on the annotated return type can receive a value of an unexpected type and fail at
runtime.

**Details and Examples**


In a regular (non-generator) function, the value returned by a `return` statement must be assignable
to the function's annotated return type:

```py
def meaning_of_life() -> int:
    return 42  # OK


def bad() -> int:
    return "not a number"  # error: [invalid-explicit-return]
```

This applies in the same way to async functions:

```py
async def meaning_of_life_async() -> int:
    return 42  # OK


async def bad_async() -> int:
    return "not a number"  # error: [invalid-explicit-return]
```

Note that a bare `return` statement -- without an explicit value being returned -- always returns
`None`, so this can also be flagged by the rule:

```py
def fallible_meaning_of_life(should_answer: bool) -> int | None:
    if not should_answer:
        return  # OK: the return-type annotation allows returning `None`
    return 42


def bad_fallible_function(coinflip: bool) -> int:
    if coinflip:
        # This statement returns `None`, which is not allowed by the return-type annotation:
        return  # error: [invalid-explicit-return]
    return 42
```

For a synchronous generator function annotated with `Generator`, `GeneratorType` or similar,
however, a `return` statement is only valid if it returns a value consistent with the third type
parameter supplied to `Generator`/`GeneratorType`:

```python
from collections.abc import Generator


def gen_func(coinflip: bool) -> Generator[int, None, str]:
    yield 42

    if coinflip:
        # this statement returns `None`, which is not assignable to the third type
        # parameter (`str`) supplied to `Generator` in the return annotation
        return  # error: [invalid-explicit-return]

    yield 42

    # and this returns a `bytes` object, which is also not assignable to `str`
    return b"oops, a bytestring"  # error: [invalid-explicit-return]
```

**Rule history**


- v0.0.1-alpha.1: Initially added under the name [`invalid-return-type`](#invalid-return-type)

- v0.0.14: [`empty-body`](#empty-body) (since renamed as [`invalid-implicit-return-in-function-with-stub-body`](#invalid-implicit-return-in-function-with-stub-body)) was
    split into a separate rule.

- v0.0.102: [`invalid-implicit-return`](#invalid-implicit-return) and [`invalid-generator-return-type`](#invalid-generator-return-type) were split into separate
    rules, and the rule was renamed as [`invalid-explicit-return`](#invalid-explicit-return). [`invalid-return-type`](#invalid-return-type) remains as a
    compatibility alias for this rule.

## `invalid-frozen-dataclass-subclass`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.35">0.0.1-alpha.35</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-frozen-dataclass-subclass%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1634" target="_blank">View source</a>
</small>


**What it does**


Checks for dataclasses with invalid frozen inheritance:

- A frozen dataclass cannot inherit from a non-frozen dataclass.
- A non-frozen dataclass cannot inherit from a frozen dataclass.

**Why is this bad?**


Python raises a `TypeError` at runtime when either of these inheritance patterns occurs.

**Example**


```python
from dataclasses import dataclass


@dataclass
class Base:
    x: int


@dataclass(frozen=True)
class Child(Base):  # error
    y: int


@dataclass(frozen=True)
class FrozenBase:
    x: int


@dataclass
class NonFrozenChild(FrozenBase):  # error
    y: int
```

## `invalid-generator-return-type`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.102">0.0.102</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-generator-return-type%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L527" target="_blank">View source</a>
</small>


**What it does**


Checks whether a generator function's return annotation allows the generator object it produces.

**Why is this bad?**


Calling a generator function produces a generator object. A synchronous generator function's
return-type annotation must be a supertype of `types.GeneratorType[Never, object, Never]`, and an
asynchronous generator function's return-type annotation must be a supertype of
`types.AsyncGeneratorType[Never, object]`. Other return-type annotations contradict what the
function does; a caller relying on the annotated return type could receive a generator object
instead of the expected type and fail at runtime.

**Examples**


```python
from collections.abc import Generator


# error: [invalid-generator-return-type]
def numbers() -> int:
    yield 1


# error: [invalid-generator-return-type]
async def numbers() -> Generator[int]:
    yield 1
```

Use instead:

```py
from collections.abc import AsyncGenerator, Generator


def numbers() -> Generator[int]:
    yield 1


async def numbers() -> AsyncGenerator[int]:
    yield 1
```

**See also**


- [`invalid-explicit-return`](#invalid-explicit-return) emits errors on synchronous generator functions where the return-type
    annotation is a valid supertype of `types.GeneratorType` but specific `return` statements in the
    body of the generator function are not consistent with the third type parameter supplied to
    `types.GeneratorType`, `collections.abc.Generator` or similar in the return-type annotation.

- [`invalid-implicit-return`](#invalid-implicit-return) emits errors on synchronous generator functions where a non-`None` type
    is provided in the return-type annotation as the third type argument to `types.GeneratorType`,
    `collections.abc.Generator` or similar, yet the function body includes code paths that
    implicitly return `None`.

**Rule history**


- v0.0.0-alpha.5: First added to ty as part of the pre-existing [`invalid-return-type`](#invalid-return-type) diagnostic

- v0.0.102: [`invalid-generator-return-type`](#invalid-generator-return-type) was split out as a standalone rule from
    [`invalid-return-type`](#invalid-return-type), and [`invalid-return-type`](#invalid-return-type) was renamed as [`invalid-explicit-return`](#invalid-explicit-return)

## `invalid-generic-class`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-generic-class%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L699" target="_blank">View source</a>
</small>


**What it does**


Checks for the creation of invalid generic classes

**Why is this bad?**


There are several requirements that you must follow when defining a generic class. Many of these
result in `TypeError` being raised at runtime if they are violated.

**Examples**


```toml
[environment]
python-version = "3.12"
```

```python
from typing_extensions import Generic, TypeVar

T = TypeVar("T")
U = TypeVar("U", default=int)


# class uses both PEP-695 syntax and legacy syntax
class C[U](Generic[T]): ...  # error


# type parameter with default comes before type parameter without default
class D(Generic[U, T]): ...  # error
```

**References**


- [Typing spec: Generics](https://typing.python.org/en/latest/spec/generics.html#introduction)

**Fix safety**


If a `Protocol[...]` base repeats the same type parameters as a `Generic[...]` base or the class's
PEP 695 type parameters, this rule's fix removes the type parameters from the `Protocol` base. The
fix is always marked as unsafe because it changes the class's bases, which code that inspects the
class at runtime (for example, through `__orig_bases__`) can observe.

**Fix availability**

Some diagnostics from this rule come with a fix. Editors offer these fixes as [quick fixes](../features/language-server.md#code-actions-and-refactorings), but [`ty check --fix`](./cli.md#ty-check--fix) doesn't apply them.

## `invalid-generic-enum`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.12">0.0.12</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-generic-enum%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L690" target="_blank">View source</a>
</small>


**What it does**


Checks for enum classes that are also generic.

**Why is this bad?**


Enum classes cannot be generic. Python does not support generic enums: attempting to create one will
either result in an immediate `TypeError` at runtime, or will create a class that cannot be
specialized in the way that a normal generic class can.

**Examples**


```toml
[environment]
python-version = "3.12"
```

```python
from enum import Enum
from typing import Generic, TypeVar

T = TypeVar("T")


# enum class cannot be generic (class creation fails with `TypeError`)
class E[T](Enum):  # error
    A = 1


# enum class cannot be generic (class creation fails with `TypeError`)
class F(Enum, Generic[T]):  # error
    A = 1


# enum class cannot be generic -- the class creation does not immediately fail...
class G(Generic[T], Enum):  # error
    A = 1


# ...but this raises `KeyError`:
x: G[int]
```

**References**


- [Python documentation: Enum](https://docs.python.org/3/library/enum.html)

## `invalid-ignore-comment`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-ignore-comment%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Fsuppression.rs#L71" target="_blank">View source</a>
</small>


**What it does**


Checks for `type: ignore` and `ty: ignore` comments that are syntactically incorrect.

**Why is this bad?**


A syntactically incorrect ignore comment is probably a mistake and is useless.

**Examples**


```py
# error
a = 20 / 1  # type: ignoree
```

Use instead:

```py
a = 20 / 0  # type: ignore
```

## `invalid-implicit-return`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.102">0.0.102</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-implicit-return%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L545" target="_blank">View source</a>
</small>


**What it does**


Detects nonempty functions that can reach the end of their body and implicitly return `None`,
despite the fact that their return-type annotations do not allow `None` to be returned.

This rule only covers functions with non-empty bodies. Functions with empty "stub" bodies are
covered by the separate [`invalid-implicit-return-in-function-with-stub-body`](#invalid-implicit-return-in-function-with-stub-body) rule.

**Why is this bad?**


When execution reaches the end of a function, Python implicitly returns `None`. If the return-type
annotation does not permit `None` to be returned, a caller relying on the annotated return type can
then fail at runtime.

For a regular non-generator function, an implicit return is only allowed if the return-type
annotation is `None` or a supertype of `None`. For a synchronous generator function annotated with
`Generator[YieldType, SendType, ReturnType]` or similar, an implicit return is only allowed if
`ReturnType` is `None` or a supertype of `None`.

**Examples**


```python
from collections.abc import Generator
from hashlib import sha256
from pathlib import Path
from typing import BinaryIO


# error: [invalid-implicit-return]
def find_pyproject() -> Path:
    """Search upward for pyproject.toml, returning None if no such file is found."""
    cwd = Path.cwd()
    for directory in (cwd, *cwd.parents):
        config = directory / "pyproject.toml"
        if config.is_file():
            return config

    # If no `pyproject.toml` file was found, we get to here, and the function implicitly
    # returns `None`. The docstring states that this is intentional, so adjusting the return
    # annotation is appropriate here.


# error: [invalid-implicit-return]
def sale_price(price_in_cents: int, *, on_sale: bool) -> int:
    """If `on_sale` is `True`, return half the usual price; otherwise, return the usual price"""
    if on_sale:
        return price_in_cents // 2

    # If `on_sale=False`, we get to here, and the function implicitly returns `None`.
    # This function is missing a `return price_in_cents` statement at the end.


# error: [invalid-implicit-return]
def read_chunks(source: BinaryIO) -> Generator[bytes, None, str]:
    """Yield chunks of bytes and return the file's SHA-256 digest when the stream ends."""
    checksum = sha256()

    while chunk := source.read(8192):
        checksum.update(chunk)
        yield chunk

    # The generator implicitly returns `None` after all chunks have been yielded,
    # contradicting the third type argument of the return-type annotation.
    # Per the docstring, the user meant to add `return checksum.hexdigest()` at the end.
```

Use instead:

```py
from collections.abc import Generator
from hashlib import sha256
from pathlib import Path
from typing import BinaryIO


def find_pyproject() -> Path | None:
    """Search upward for pyproject.toml, returning None if no such file is found."""
    cwd = Path.cwd()
    for directory in (cwd, *cwd.parents):
        config = directory / "pyproject.toml"
        if config.is_file():
            return config


def sale_price(price_in_cents: int, *, on_sale: bool) -> int:
    """If `on_sale` is `True`, return half the usual price; otherwise, return the usual price"""
    if on_sale:
        return price_in_cents // 2
    return price_in_cents


def read_chunks(source: BinaryIO) -> Generator[bytes, None, str]:
    """Yield chunks of bytes and return the file's SHA-256 digest when the stream ends."""
    checksum = sha256()

    while chunk := source.read(8192):
        checksum.update(chunk)
        yield chunk

    return checksum.hexdigest()
```

**Rule history**


- v0.0.0-alpha.2: First added to ty as part of the [`invalid-return-type`](#invalid-return-type) diagnostic (since renamed
    to [`invalid-explicit-return`](#invalid-explicit-return)).
- v0.0.102: Split out from [`invalid-return-type`](#invalid-return-type) as a standalone rule.

<a id="empty-body"></a>

## `invalid-implicit-return-in-function-with-stub-body`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.14">0.0.14</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%28%22invalid-implicit-return-in-function-with-stub-body%22+OR+%22empty-body%22%29" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L590" target="_blank">View source</a>
</small>


**What it does**


Detects functions with stub-like bodies whose return-type annotations exclude `None`.

The errors reported by this rule have the same motivation as the [`invalid-implicit-return`](#invalid-implicit-return) rule. The
diagnostic exists as a separate error code to allow users to disable this rule while prototyping
code. While we strongly recommend enabling this rule if possible, users migrating from other type
checkers may also find it useful to temporarily disable this rule on some or all of their codebase
if they find it results in a large number of diagnostics.

**Why is this bad?**


A function with an empty body (containing only `...`, `pass`, or a docstring) will implicitly return
`None` at runtime. Returning `None` when the return type is non-`None` is unsound, and will lead to
ty inferring incorrect types elsewhere.

Functions with empty bodies are permitted in certain contexts where they serve as declarations
rather than implementations:

- Functions in stub files (`.pyi`)
- Methods in Protocol classes
- Abstract methods decorated with `@abstractmethod`
- Overload declarations decorated with `@overload`
- Functions in `if TYPE_CHECKING` blocks

**Examples**


```python
def foo() -> int: ...  # error: [invalid-implicit-return-in-function-with-stub-body]


def bar() -> str:  # error: [invalid-implicit-return-in-function-with-stub-body]
    """A function that does nothing."""
    pass
```

**Rule history**


- v0.0.0-alpha.2: First added to ty as part of the [`invalid-return-type`](#invalid-return-type) diagnostic (since renamed
    to [`invalid-explicit-return`](#invalid-explicit-return)).

- v0.0.14: Split out from [`invalid-return-type`](#invalid-return-type) as a new [`empty-body`](#empty-body) diagnostic.

- v0.0.102: Renamed from [`empty-body`](#empty-body) to [`invalid-implicit-return-in-function-with-stub-body`](#invalid-implicit-return-in-function-with-stub-body).

    [`empty-body`](#empty-body) remains as a compatibility alias for this rule.

## `invalid-init-type-variable`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.83">0.0.83</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-init-type-variable%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L931" target="_blank">View source</a>
</small>


**What it does**


Checks for type variables from outer scopes in an explicit annotation of the `self` parameter of
`__init__`.

**Why is this bad?**


An explicit `self` annotation on `__init__` can determine the type arguments of the constructed
class. Referring to type variables bound to the class or an enclosing scope in this annotation can
make their meaning ambiguous. The
[typing specification](https://typing.python.org/en/latest/spec/constructors.html#init-method)
allows type variables scoped to `__init__` instead.

**Example**


```toml
[environment]
python-version = "3.12"
```

```python
class Container[T]:
    # error: [invalid-init-type-variable]
    def __init__(self: "Container[list[T]]", value: T) -> None: ...
```

Use a type variable scoped to `__init__` instead:

```python
class ListContainer[T]:
    def __init__[U](self: "ListContainer[list[U]]", value: U) -> None: ...
```

If the receiver annotation does not change the class's type arguments, it can be omitted:

```python
class Box[T]:
    def __init__(self, value: T) -> None: ...
```

This restriction also applies to type variables declared with legacy syntax:

```python
from typing import Generic, TypeVar

T = TypeVar("T")


class LegacyContainer(Generic[T]):
    # error: [invalid-init-type-variable]
    def __init__(self: "LegacyContainer[list[T]]", value: T) -> None: ...
```

**References**


- [Typing specification: `__init__` method](https://typing.python.org/en/latest/spec/constructors.html#init-method)

## `invalid-legacy-positional-parameter`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'ignore'."><code>ignore</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.15">0.0.15</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-legacy-positional-parameter%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1652" target="_blank">View source</a>
</small>


**What it does**


Checks for parameters that appear to be attempting to use the legacy convention to specify that a
parameter is positional-only, but do so incorrectly.

The "legacy convention" for specifying positional-only parameters was specified in
[PEP 484][pep-484]. Parameters whose names start but do not end with `__` should be considered
positional-only by type checkers. [PEP 570][pep-570], introduced in Python 3.8, added dedicated
syntax for specifying positional-only parameters, rendering the legacy convention obsolete. However,
some codebases may still use the legacy convention for compatibility with older Python versions.

This rule is disabled by default because modern code may use `__`-prefixed parameter names for other
purposes. Enable it if your codebase uses the legacy convention and you want to check that it is
applied consistently.

**Why is this bad?**


In most cases, a type checker will not consider a parameter to be positional-only if it comes after
a positional-or-keyword parameter, even if its name starts with `__`. This may be unexpected if the
author intended to use the legacy convention.

**Example**


```python
# `__y` is not considered positional-only
def f(x, __y):  # error
    pass
```

Use instead:

```python
def f(__x, __y):  # If you need compatibility with Python <=3.7
    pass
```

or:

```python
def f(x, y, /):  # Python 3.8+ syntax
    pass
```

**References**


- [Typing spec: positional-only parameters (legacy syntax)](https://typing.python.org/en/latest/spec/historical.html#pos-only-double-underscore)
- [Python glossary: parameters](https://docs.python.org/3/glossary.html#term-parameter)

[pep-484]: https://peps.python.org/pep-0484/#positional-only-arguments
[pep-570]: https://peps.python.org/pep-0570/

## `invalid-legacy-type-variable`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-legacy-type-variable%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L727" target="_blank">View source</a>
</small>


**What it does**


Checks for the creation of invalid legacy `TypeVar`s

**Why is this bad?**


There are several requirements that you must follow when creating a legacy `TypeVar`.

**Examples**


```python
from typing import TypeVar

T = TypeVar("T")  # okay
T = TypeVar("T")  # error: "Cannot redefine `T` as a type variable"


# TypeVar must be immediately assigned to a variable
# error
def f(t: TypeVar("U")): ...  # ty: ignore[invalid-type-form]
```

**References**


- [Typing spec: Generics](https://typing.python.org/en/latest/spec/generics.html#introduction)

**Rule history**


- v0.0.105: Instantiating a legacy `TypeVar` with exactly one constraint passed to the constructor
    now triggers [`invalid-type-variable-constraints`](#invalid-type-variable-constraints). In earlier versions of ty, it caused
    [`invalid-legacy-type-variable`](#invalid-legacy-type-variable) to be emitted.

## `invalid-match-pattern`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.18">0.0.18</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-match-pattern%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L950" target="_blank">View source</a>
</small>


**What it does**


Checks for invalid match patterns.

**Why is this bad?**


Invalid match patterns can cause a `TypeError` at runtime. This includes:

- Using a non-type object in a class pattern.
- Providing positional subpatterns when `__match_args__` is missing or has an invalid static type.
- Matching against `collections.abc.Callable` with positional subpatterns.

**Examples**


```python
class Point:
    __match_args__ = ("x", "y")


def describe(p: Point) -> None:
    match p:
        # TypeError at runtime: Point() accepts 2 positional sub-patterns (3 given)
        case Point(x, y, z):  # error: [invalid-match-pattern]
            ...
```

```python
NotAClass = 42

match object():
    # TypeError at runtime: called match pattern must be a class
    case NotAClass():  # error: [invalid-match-pattern]
        ...
```

## `invalid-metaclass`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-metaclass%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L867" target="_blank">View source</a>
</small>


**What it does**


Checks for arguments to `metaclass=` that are invalid.

**Why is this bad?**


Python allows arbitrary expressions to be used as the argument to `metaclass=`. These expressions,
however, need to be callable and accept the same arguments as `type.__new__`.

**Example**


```python
# TypeError: 'int' object is not callable
class B(metaclass=42): ...  # error
```

**References**


- [Python documentation: Metaclasses](https://docs.python.org/3/reference/datamodel.html#metaclasses)

## `invalid-module-getattr-call`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.72">0.0.72</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-module-getattr-call%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L709" target="_blank">View source</a>
</small>


**What it does**


Checks for imports that fail when calling a module-level `__getattr__` function.

**Why is this bad?**


If a module defines `__getattr__`, Python calls it when a `from` import requests a name that is not
otherwise defined. The import raises an exception if `__getattr__` cannot accept the requested name.

**Examples**


`module.py`:

```python
def __getattr__() -> str:
    return "fallback"
```

`main.py`:

```python
# TypeError: __getattr__() takes 0 positional arguments but 1 was given
from module import missing  # error
```

## `invalid-named-tuple`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.19">0.0.1-alpha.19</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-named-tuple%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L453" target="_blank">View source</a>
</small>


**What it does**


Checks for invalid definitions of `typing.NamedTuple` and `collections.namedtuple` classes.

**Why is this bad?**


An invalidly defined `NamedTuple` class may lead to the type checker drawing incorrect conclusions.
It may also lead to errors at runtime, such as `ValueError`, `TypeError`, or `AttributeError`.

**Examples**


A class definition cannot combine `NamedTuple` with other base classes in multiple inheritance;
doing so raises a `TypeError` at runtime. The sole exception to this rule is `Generic[]`, which can
be used alongside `NamedTuple` in a class's bases list.

```pycon
>>> from typing import NamedTuple
>>> class Foo(NamedTuple, object): ...
TypeError: can only inherit from a NamedTuple type and Generic
```

Further, `NamedTuple` field names cannot start with an underscore:

```pycon
>>> from typing import NamedTuple
>>> class Foo(NamedTuple):
...     _bar: int
ValueError: Field names cannot start with an underscore: '_bar'
```

Nor can they be keywords:

```pycon
>>> from collections import namedtuple
>>> X = namedtuple("X", ["class"])
ValueError: Type names and field names cannot be a keyword: 'class'
```

or invalid identifiers:

```pycon
>>> from collections import namedtuple
>>> X = namedtuple("X", ["-"])
ValueError: Type names and field names must be valid identifiers: '-'
```

Similar restrictions apply to the `typename` argument:

```pycon
>>> from typing import NamedTuple
>>> X = NamedTuple("class", [])
ValueError: Type names and field names cannot be a keyword: 'class'
>>> X = NamedTuple("x-", [])
ValueError: Type names and field names must be valid identifiers: 'x-'
```

`NamedTuple` classes also have certain synthesized attributes (like `_asdict`, `_make`, `_replace`,
etc.) that cannot be overwritten. Attempting to assign to these attributes without a type annotation
will raise an `AttributeError` at runtime.

```pycon
>>> from typing import NamedTuple
>>> class Foo(NamedTuple):
...     x: int
...     _asdict = 42
AttributeError: Cannot overwrite NamedTuple attribute _asdict
```

Finally, `NamedTuple` field annotations cannot use the `ClassVar` or `Final` type qualifiers. These
qualifiers also cause a runtime error when annotations are evaluated eagerly:

```pycon
>>> from typing import ClassVar, NamedTuple
>>> class Foo(NamedTuple):
...     x: ClassVar[int]
TypeError: typing.ClassVar[int] is not valid as type argument
```

## `invalid-named-tuple-override`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.31">0.0.31</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-named-tuple-override%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L462" target="_blank">View source</a>
</small>


**What it does**


Checks for subclass members that override inherited `NamedTuple` fields.

**Why is this bad?**


Reusing an inherited `NamedTuple` field name in a subclass creates a class where tuple indexing and
`repr()` still reflect the original field, while attribute access follows the subclass member.

**Default level**


This rule is a warning by default because these overrides do not make the class invalid at runtime.

**Examples**


```python
from typing import NamedTuple


class User(NamedTuple):
    name: str


class Admin(User):
    name = "shadowed"  # error: [invalid-named-tuple-override]


admin = Admin("Alice")
admin.name  # "shadowed"
admin[0]  # "Alice"
```

## `invalid-newtype`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.27">0.0.1-alpha.27</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-newtype%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L754" target="_blank">View source</a>
</small>


**What it does**


Checks for the creation of invalid `NewType`s

**Why is this bad?**


There are several requirements that you must follow when creating a `NewType`.

**Examples**


```python
from typing import NewType

Foo = NewType("Foo", int)  # okay
# The first argument to `NewType` must be a string
Bar = NewType(42, int)  # error
# invalid base for `typing.NewType`
Baz = NewType("Baz", int | str)  # error
```

## `invalid-parameter-default`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-parameter-default%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L894" target="_blank">View source</a>
</small>


**What it does**


Checks for default values that can't be assigned to the parameter's annotated type.

**Why is this bad?**


This breaks the rules of the type system and weakens a type checker's ability to accurately reason
about your code.

**Examples**


```python
def f(a: int = ""): ...  # error
```

## `invalid-paramspec`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-paramspec%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L736" target="_blank">View source</a>
</small>


**What it does**


Checks for the creation of invalid `ParamSpec`s

**Why is this bad?**


There are several requirements that you must follow when creating a `ParamSpec`.

**Examples**


```python
from typing import ParamSpec

P1 = ParamSpec("P1")  # okay
# ParamSpec requires a name
P2 = ParamSpec()  # error
```

**References**


- [Typing spec: ParamSpec](https://typing.python.org/en/latest/spec/generics.html#paramspec)

## `invalid-protocol`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-protocol%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L434" target="_blank">View source</a>
</small>


**What it does**


Checks for protocol classes that are invalid at runtime or do not satisfy the typing specification.

**Why is this bad?**


An invalidly defined protocol class may lead to the type checker inferring unexpected things or
accepting unsafe operations. Some invalid protocol definitions also raise `TypeError` at runtime.

**Examples**


A `Protocol` class cannot inherit from a non-`Protocol` class; this raises a `TypeError` at runtime:

```pycon
>>> from typing import Protocol
>>> class Foo(int, Protocol): ...
Traceback (most recent call last):
  File "<python-input-1>", line 1, in <module>
    class Foo(int, Protocol): ...
TypeError: Protocols can only inherit from other protocols, got <class 'int'>
```

A generic protocol's declared type-variable variance must match how that variable is used by its
protocol members. For example, the following protocol uses `T` only as the return type of `read`, so
it must be covariant:

```py
from typing import Protocol, TypeVar

T = TypeVar("T")


class Source(Protocol[T]):  # error: [invalid-protocol]
    def read(self) -> T: ...
```

Although Python constructs this protocol successfully at runtime, it is invalid for static typing.
Declare the type variable with `TypeVar("T", covariant=True)` instead.

## `invalid-raise`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-raise%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L903" target="_blank">View source</a>
</small>


Checks for `raise` statements that raise non-exceptions or use invalid causes for their raised
exceptions.

**Why is this bad?**


Only subclasses or instances of `BaseException` can be raised. For an exception's cause, the same
rules apply, except that `None` is also permitted. Violating these rules results in a `TypeError` at
runtime.

**Examples**


```python
def something():
    raise NameError


def cause() -> None:
    pass


def f():
    try:
        something()
    except NameError:
        # error: "Cannot raise object of type `Literal["oops!"]`"
        # error: "Cannot use object of type `def cause() -> None` as an exception cause"
        raise "oops!" from cause


def g():
    # error: "Cannot raise `NotImplemented`"
    # error: "Cannot use object of type `Literal[42]` as an exception cause"
    raise NotImplemented from 42
```

Use instead:

```python
def something():
    raise NameError


def f():
    try:
        something()
    except NameError as e:
        raise RuntimeError("oops!") from e


def g():
    raise NotImplementedError from None
```

**References**


- [Python documentation: The `raise` statement](https://docs.python.org/3/reference/simple_stmts.html#raise)
- [Python documentation: Built-in Exceptions](https://docs.python.org/3/library/exceptions.html#built-in-exceptions)

**Fix safety**


If the code raises `NotImplemented`, this rule's fix replaces it with `NotImplementedError`. The fix
is always marked as unsafe because it changes which exception the code raises at runtime: raising
`NotImplemented` raises a `TypeError`, while the fixed code raises `NotImplementedError`.

**Fix availability**

Some diagnostics from this rule come with a fix. Editors offer these fixes as [quick fixes](../features/language-server.md#code-actions-and-refactorings), but [`ty check --fix`](./cli.md#ty-check--fix) doesn't apply them.

## `invalid-super-argument`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-super-argument%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L913" target="_blank">View source</a>
</small>


**What it does**


Detects `super()` calls where:

- the first argument is not a valid class literal, or
- the second argument is not an instance or subclass of the first argument.

**Why is this bad?**


`super(type, obj)` expects:

- the first argument to be a class,
- and the second argument to satisfy one of the following:
    - `isinstance(obj, type)` is `True`
    - `issubclass(obj, type)` is `True`

Violating this relationship will raise a `TypeError` at runtime.

**Examples**


```python
class A: ...


class B(A): ...


super(A, B())  # it's okay! `A` satisfies `isinstance(B(), A)`

# `A()` is not a class
super(A(), B())  # error

# `A()` does not satisfy `isinstance(A(), B)`
super(B, A())  # error
# `A` does not satisfy `issubclass(A, B)`
super(B, A)  # error
```

**References**


- [Python documentation: super()](https://docs.python.org/3/library/functions.html#super)

## `invalid-syntax-in-forward-annotation`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-syntax-in-forward-annotation%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fstring_annotation.rs#L32" target="_blank">View source</a>
</small>


**What it does**


Checks for string-literal annotations where the string cannot be parsed as a Python expression.

**Why is this bad?**


Type annotations are expected to be Python expressions that describe the expected type of a
variable, parameter, attribute or `return` statement.

Type annotations are permitted to be string-literal expressions, in order to enable forward
references to names not yet defined. However, it must be possible to parse the contents of that
string literal as a normal Python expression.

**Example**


```python
def foo() -> "instance of C":  # error
    return 42


class C: ...
```

Use instead:

```python
def foo() -> "C":
    return C()


class C: ...
```

**References**


- [Typing spec: The meaning of annotations](https://typing.python.org/en/latest/spec/annotations.html#the-meaning-of-annotations)
- [Typing spec: String annotations](https://typing.python.org/en/latest/spec/annotations.html#string-annotations)

**Fix safety**


For a string annotation that isn't valid Python syntax, this rule's fix wraps the string in
`Literal[...]`, importing `Literal` if needed. The fix is always marked as unsafe because ty can't
tell whether you meant a string literal type or the annotation contains a mistake.

**Fix availability**

Some diagnostics from this rule come with a fix. Editors offer these fixes as [quick fixes](../features/language-server.md#code-actions-and-refactorings), but [`ty check --fix`](./cli.md#ty-check--fix) doesn't apply them.

## `invalid-total-ordering`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.10">0.0.10</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-total-ordering%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1643" target="_blank">View source</a>
</small>


**What it does**


Checks for classes decorated with `@functools.total_ordering` that don't define any ordering method
(`__lt__`, `__le__`, `__gt__`, or `__ge__`).

**Why is this bad?**


The `@total_ordering` decorator requires the class to define at least one ordering method. If none
is defined, Python raises a `ValueError` at runtime.

**Example**


```python
from functools import total_ordering


# no ordering method defined
@total_ordering  # error
class MyClass:
    def __eq__(self, other: object) -> bool:
        return True
```

Use instead:

```python
from functools import total_ordering


@total_ordering
class MyClass:
    def __eq__(self, other: object) -> bool:
        return True

    def __lt__(self, other: "MyClass") -> bool:
        return True
```

## `invalid-type-alias-type`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.6">0.0.1-alpha.6</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-type-alias-type%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L745" target="_blank">View source</a>
</small>


**What it does**


Checks for the creation of invalid `TypeAliasType`s

**Why is this bad?**


There are several requirements that you must follow when creating a `TypeAliasType`.

**Examples**


```toml
[environment]
python-version = "3.12"
```

```python
from typing import TypeAliasType, TypeVar

IntOrStr = TypeAliasType("IntOrStr", int | str)  # okay
# TypeAliasType name must be a string
NewAlias = TypeAliasType(42, int)  # error

T = TypeVar("T")
GenericAlias = TypeAliasType("GenericAlias", list[T], type_params=(T,))  # okay
# TypeAliasType type parameters must be type variables
InvalidAlias = TypeAliasType("InvalidAlias", list[T], type_params=(list[T],))  # error
```

## `invalid-type-arguments`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.29">0.0.1-alpha.29</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-type-arguments%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1126" target="_blank">View source</a>
</small>


**What it does**


Checks for invalid type arguments in explicit type specialization.

**Why is this bad?**


Providing the wrong number of type arguments or type arguments that don't satisfy the type
variable's bounds or constraints will lead to incorrect type inference and may indicate a
misunderstanding of the generic type's interface.

**Examples**


Using legacy type variables:

```toml
[environment]
python-version = "3.12"
```

```python
from typing import Generic, TypeVar

T1 = TypeVar("T1", int, str)
T2 = TypeVar("T2", bound=int)


class Foo1(Generic[T1]): ...


class Foo2(Generic[T2]): ...


# bytes does not satisfy T1's constraints
Foo1[bytes]  # error
# str does not satisfy T2's bound
Foo2[str]  # error
```

Using PEP 695 type variables:

```python
class Foo[T]: ...


class Bar[T, U]: ...


# too many arguments
Foo[int, str]  # error
# too few arguments
Bar[int]  # error
```

## `invalid-type-checking-constant`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-type-checking-constant%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L922" target="_blank">View source</a>
</small>


**What it does**


Checks for a value other than `False` assigned to the `TYPE_CHECKING` variable, or an annotation not
assignable from `bool`.

**Why is this bad?**


The name `TYPE_CHECKING` is reserved for a flag that can be used to provide conditional code seen
only by the type checker, and not at runtime. Normally this flag is imported from `typing` or
`typing_extensions`, but it can also be defined locally. If defined locally, it must be assigned the
value `False` at runtime; the type checker will consider its value to be `True`. If annotated, it
must be annotated as a type that can accept `bool` values.

**Examples**


```python
TYPE_CHECKING: str  # error
TYPE_CHECKING = ""  # error
```

## `invalid-type-form`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-type-form%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L940" target="_blank">View source</a>
</small>


**What it does**


Checks for expressions that are used as [type expressions] but cannot validly be interpreted as
such.

**Why is this bad?**


Such expressions cannot be understood by ty. In some cases, they might raise errors at runtime.

**Examples**


```python
from typing import Annotated

# Int literals are not allowed in this context in type expressions
a: list[1]  # error
# `Annotated` expects at least two arguments
b: Annotated[int]  # error
```

[type expressions]: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions

**Fix safety**


This rule offers several fixes that replace an invalid type expression with the valid one it most
likely meant:

- A literal value such as `1` or `b"data"` is wrapped in `Literal[...]`, importing `Literal` if
    needed.
- `[int]` is replaced with `list[int]`, `(int, str)` with `tuple[int, str]`, `{int}` with
    `set[int]`, and `{str: int}` with `dict[str, int]`.
- A module such as `datetime` is replaced with the class of the same name inside it, such as
    `datetime.datetime`.
- `Callable[[...], int]` is replaced with `Callable[..., int]`.
- `LiteralString[...]` is replaced with `Literal[...]`.

These fixes are always marked as unsafe because ty can only guess what you meant, and changing an
annotation can change the behavior of code that evaluates annotations at runtime, such as
`dataclasses` or `typing.get_type_hints()`.

**Fix availability**

Some diagnostics from this rule come with a fix. Editors offer these fixes as [quick fixes](../features/language-server.md#code-actions-and-refactorings), but [`ty check --fix`](./cli.md#ty-check--fix) doesn't apply them.

## `invalid-type-guard-definition`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.11">0.0.1-alpha.11</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-type-guard-definition%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L959" target="_blank">View source</a>
</small>


**What it does**


Checks for type guard functions without a first non-self-like non-keyword-only non-variadic
parameter.

**Why is this bad?**


Type narrowing functions must accept at least one positional argument (non-static methods must
accept another in addition to `self`/`cls`).

Extra parameters are allowed. They can affect the narrowed type but are not narrowing targets.

**Examples**


```toml
[environment]
python-version = "3.13"
```

```python
from typing import TypeIs


# no parameter
def f() -> TypeIs[int]:  # error
    return True


# no positional arguments allowed
def f(*, v: object) -> TypeIs[int]:  # error
    return True


# expected variadic arguments
def f(*args: object) -> TypeIs[int]:  # error
    return True


class C:
    # only positional argument is `self`
    def f(self) -> TypeIs[int]:  # error
        return True
```

**Rule history**


- v0.0.106: The checks for incompatible `TypeIs` narrowings moved to [`disjoint-type-is-narrowing`](#disjoint-type-is-narrowing)
    and [`suspicious-type-is-narrowing`](#suspicious-type-is-narrowing).

## `invalid-type-variable-bound`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.15">0.0.15</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-type-variable-bound%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1007" target="_blank">View source</a>
</small>


**What it does**


Checks for [type variables][type variable] whose bounds reference type variables.

**Why is this bad?**


The bound of a type variable must be a concrete type.

**Examples**


```toml
[environment]
python-version = "3.12"
```

```python
from typing import TypeVar

# error: [invalid-type-variable-bound]
RecursiveT = TypeVar("RecursiveT", bound=list["RecursiveT"])
U = TypeVar("U")
# error: [invalid-type-variable-bound]
BoundT = TypeVar("BoundT", bound=U)


def f[T: list[T]](): ...  # error: [invalid-type-variable-bound]
def g[U, T: U](): ...  # error: [invalid-type-variable-bound]
```

[type variable]: https://docs.python.org/3/library/typing.html#typing.TypeVar

## `invalid-type-variable-constraints`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-type-variable-constraints%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L998" target="_blank">View source</a>
</small>


**What it does**


Checks that constrained [type variables] have at least two constraints and that none of their
constraints reference type variables.

**Why is this bad?**


A constrained type variable must have at least two constraints.

**Examples**


```toml
[environment]
python-version = "3.12"
```

```python
from typing import TypeVar

I = TypeVar("I", bound=int)
# constraint references `I`
S = TypeVar("S", list[I], int)  # error

# a constrained type variable needs at least two constraints
N = TypeVar("N", int)  # error


def f[T: (int,)](): ...  # error
```

Use instead:

```python
from typing import TypeVar

U = TypeVar("U", str, int)  # valid constrained TypeVar

# or

T = TypeVar("T", bound=str)  # valid bound TypeVar

V = TypeVar("V", list[int], int)  # valid constrained Type
```

**Rule history**


- v0.0.105: This rule now also reports legacy `TypeVar` instantiations with exactly one constraint.
    Previously, this rule only applied to PEP-695 type variables, and [`invalid-legacy-type-variable`](#invalid-legacy-type-variable)
    reported the error for legacy type variables.

[type variables]: https://docs.python.org/3/library/typing.html#typing.TypeVar

## `invalid-type-variable-default`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.17">0.0.17</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-type-variable-default%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1016" target="_blank">View source</a>
</small>


**What it does**


Checks for [type variables] whose default type is not compatible with the type variable's bound or
constraints.

**Why is this bad?**


If a type variable has a bound, the default must be assignable to that bound (see: [bound rules]).
If a type variable has constraints, the default must be one of the constraints (see:
[constraint rules]).

**Examples**


```toml
[environment]
python-version = "3.13"
```

```python
from typing import TypeVar

T = TypeVar("T", bound=str, default=int)  # error: [invalid-type-variable-default]
U = TypeVar("U", int, str, default=bytes)  # error: [invalid-type-variable-default]
```

[bound rules]: https://typing.python.org/en/latest/spec/generics.html#bound-rules
[constraint rules]: https://typing.python.org/en/latest/spec/generics.html#constraint-rules
[type variables]: https://docs.python.org/3/library/typing.html#typing.TypeVar

## `invalid-typed-dict-field`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.28">0.0.28</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-typed-dict-field%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1571" target="_blank">View source</a>
</small>


**What it does**


Detects invalid `TypedDict` field declarations.

**Why is this bad?**


`TypedDict` subclasses cannot redefine inherited fields incompatibly. Doing so breaks the subtype
guarantees that `TypedDict` inheritance is meant to preserve.

**Example**


```python
from typing import TypedDict


class Base(TypedDict):
    x: int


class Child(Base):
    x: str  # error: [invalid-typed-dict-field]
```

## `invalid-typed-dict-header`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.14">0.0.14</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-typed-dict-header%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1580" target="_blank">View source</a>
</small>


**What it does**


Detects errors in `TypedDict` class headers, such as unexpected arguments or invalid base classes.

**Why is this bad?**


The typing spec states that `TypedDict`s are not permitted to have custom metaclasses. Using `**`
unpacking in a `TypedDict` header is also prohibited by ty, as it means that ty cannot statically
determine whether keys in the `TypedDict` are intended to be required or optional.

**Example**


```python
from typing import TypedDict


class Meta(type): ...


class Foo(TypedDict, metaclass=Meta):  # error: [invalid-typed-dict-header]
    ...


def f(options: dict[str, object]):
    class Bar(TypedDict, **options):  # error: [invalid-typed-dict-header]
        ...
```

<a id="invalid-key"></a>

## `invalid-typed-dict-key`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.100">0.0.100</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%28%22invalid-typed-dict-key%22+OR+%22invalid-key%22%29" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L490" target="_blank">View source</a>
</small>


**What it does**


Checks for invalid keys when accessing or assigning items on a `TypedDict`.

This rule flags invalid keys such as a misspelled string literal or an integer. If the rejected key
is a string whose value is unknown, ty reports [`non-literal-typed-dict-key`](#non-literal-typed-dict-key) instead.

**Why is this bad?**


Reading a missing key raises `KeyError`. Assigning to an undeclared key can silently add it to the
dictionary.

**Example**


```python
from typing import TypedDict


class Person(TypedDict):
    name: str
    age: int


alice = Person(name="Alice", age=30)

# KeyError: 'height'
print(f"The height of Alice is {alice['height']}")  # error
```

**Rule history**


- v0.0.100: ty used to have a rule called [`invalid-key`](#invalid-key) that covered [`invalid-typed-dict-key`](#invalid-typed-dict-key),
    [`unknown-typed-dict-constructor-key`](#unknown-typed-dict-constructor-key), and [`non-literal-typed-dict-key`](#non-literal-typed-dict-key).

    The old [`invalid-key`](#invalid-key) name is now an alias for [`invalid-typed-dict-key`](#invalid-typed-dict-key) only. If you previously
    had any configuration for [`invalid-key`](#invalid-key) specifically, you should go through the other two rules
    to see if you want to configure them in the same way.

**Fix safety**


If an unknown key looks like a misspelling of an existing key, this rule's fix replaces it with
that key. The fix is always marked as unsafe because the suggested key might not be the one you
meant, and changing the key changes which item the code reads or writes.

**Fix availability**

Some diagnostics from this rule come with a fix. Editors offer these fixes as [quick fixes](../features/language-server.md#code-actions-and-refactorings), but [`ty check --fix`](./cli.md#ty-check--fix) doesn't apply them.

## `invalid-typed-dict-statement`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.10">0.0.10</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-typed-dict-statement%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1562" target="_blank">View source</a>
</small>


**What it does**


Detects unsupported statements in `TypedDict` class bodies.

Supported statements must be one of the following:

- An annotated declaration (`x: int`, etc.)
- A `pass` statement
- A `...` expression
- A class or field docstring
- Or an `if` statement in which every statement in every branch is a supported `TypedDict` statement

**Why is this bad?**


A `TypedDict` class declaration exists primarily for type-checking purposes. At runtime,
"instantiating" a `TypedDict` simply creates an instance of `dict`. Any methods defined on the
class, or any values assigned to fields in the class body, will not be available on "instances" of
the `TypedDict`, and therefore likely indicate a mistake on the part of the author of the code.

**Example**


```python
from typing import TypedDict


class Foo(TypedDict):
    def bar(self):  # error: [invalid-typed-dict-statement]
        pass
```

## `invalid-yield`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.25">0.0.25</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22invalid-yield%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L572" target="_blank">View source</a>
</small>


**What it does**


Detects `yield` and `yield from` expressions where the "yield" or "send" type is incompatible with
the generator function's annotated return type.

**Why is this bad?**


Yielding a value of a type that doesn't match the generator's declared yield type, or using
`yield from` with a sub-iterator whose yield or send type is incompatible, is a type error that may
cause downstream consumers of the generator to receive values of an unexpected type.

**Examples**


```python
from typing import Iterator


def gen() -> Iterator[int]:
    yield "not an int"  # error: [invalid-yield]
```

## `isinstance-against-protocol`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.14">0.0.14</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22isinstance-against-protocol%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L500" target="_blank">View source</a>
</small>


**What it does**


Reports invalid runtime checks against `Protocol` classes. This includes explicit calls
`isinstance()`/`issubclass()` against non-runtime-checkable protocols, `issubclass()` calls against
protocols that have non-method members, and implicit `isinstance()` checks against
non-runtime-checkable protocols via pattern matching.

**Why is this bad?**


These calls (implicit or explicit) raise `TypeError` at runtime.

**Examples**


```python
from typing_extensions import Protocol, runtime_checkable


class HasX(Protocol):
    x: int


@runtime_checkable
class HasY(Protocol):
    y: int


def f(arg: object, arg2: type):
    # not runtime-checkable
    isinstance(arg, HasX)  # error: [isinstance-against-protocol]
    # not runtime-checkable
    issubclass(arg2, HasX)  # error: [isinstance-against-protocol]


def g(arg: object):
    match arg:
        # not runtime-checkable
        case HasX():  # error: [isinstance-against-protocol]
            pass


def h(arg2: type):
    isinstance(arg2, HasY)  # fine (runtime-checkable)

    # `HasY` is runtime-checkable, but has non-method members,
    # so it still can't be used in `issubclass` checks)
    issubclass(arg2, HasY)  # error: [isinstance-against-protocol]
```

**References**


- [Typing documentation: `@runtime_checkable`](https://docs.python.org/3/library/typing.html#typing.runtime_checkable)

## `isinstance-against-typed-dict`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.15">0.0.15</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22isinstance-against-typed-dict%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L509" target="_blank">View source</a>
</small>


**What it does**


Reports runtime checks against `TypedDict` classes. This includes explicit calls to
`isinstance()`/`issubclass()` and implicit checks performed by `match` class patterns.

**Why is this bad?**


Using a `TypedDict` class in these contexts raises `TypeError` at runtime.

**Examples**


```python
from typing_extensions import TypedDict


class Movie(TypedDict):
    name: str
    director: str


def f(arg: object, arg2: type):
    isinstance(arg, Movie)  # error: [isinstance-against-typed-dict]
    issubclass(arg2, Movie)  # error: [isinstance-against-typed-dict]


def g(arg: object):
    match arg:
        case Movie():  # error: [isinstance-against-typed-dict]
            pass
```

**References**


- [Typing specification: `TypedDict`](https://typing.python.org/en/latest/spec/typeddict.html)

## `lost-keyword-for-regular-parameter`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.100">0.0.100</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22lost-keyword-for-regular-parameter%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1625" target="_blank">View source</a>
</small>


**What it does**


Detects method overrides that rename a positional-or-keyword parameter or make it positional-only.

**Why is this bad?**


Code that uses the base class's interface can pass the argument by keyword. The same call may raise
`TypeError` on an instance of the subclass.

**Example**


```python
class Base:
    def scale(self, factor: int) -> int:
        return factor * 2


class Wrong1(Base):
    # error: [lost-keyword-for-regular-parameter]
    def scale(self, multiplier: int) -> int:
        return multiplier * 3


class Wrong2(Base):
    # error: [lost-keyword-for-regular-parameter]
    def scale(self, factor: int, /) -> int:
        return factor * 3


def scale_by_two(obj: Base) -> int:
    return obj.scale(factor=2)


scale_by_two(Wrong1())  # Raise TypeError
scale_by_two(Wrong2())  # Raise TypeError
```

To fix this, rename `multiplier` to `factor` in `Wrong1.scale`, or remove the positional-only
modifier `/` in `Wrong2.scale`.

**See also**


- [`incompatible-method-override`](#incompatible-method-override) reports other signature incompatibilities, such as a narrower
    parameter type or an incompatible return type, even when the override also drops a keyword name.

## `mismatched-enum-name`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'ignore'."><code>ignore</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.108">0.0.108</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22mismatched-enum-name%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L777" target="_blank">View source</a>
</small>


**What it does**


Checks whether the class name passed to a functional enum constructor, such as `Enum`, `IntEnum`, or
`Flag`, differs from the assigned variable's name.

This rule is only applied if ty infers a string literal type for the class name argument.

**Why is this bad?**


A mismatched name can be a typo and can make an enum's runtime representation confusing.

**Default level**


This rule is disabled by default because enum names are not required to match their assigned
variables, and sometimes the preferred `__repr__` for an enum may include non-identifier characters.

Enable this rule to enforce consistent enum naming.

**Examples**


```python
from enum import Enum

# error: [mismatched-enum-name] "Expected "Color", got "Colour""
Color = Enum("Colour", "RED BLUE")
```

**Rule history**


- v0.0.108: Split out from `mismatched-type-name`.

**Fix safety**


This rule's autofix is always marked as unsafe because the runtime name may intentionally differ
from the variable name.

**Fix availability**

Every diagnostic from this rule comes with a fix. Editors offer these fixes as [quick fixes](../features/language-server.md#code-actions-and-refactorings), but [`ty check --fix`](./cli.md#ty-check--fix) doesn't apply them.

## `mismatched-namedtuple-name`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'ignore'."><code>ignore</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.108">0.0.108</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22mismatched-namedtuple-name%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L787" target="_blank">View source</a>
</small>


**What it does**


Checks whether the `typename` passed to `typing.NamedTuple` or `collections.namedtuple` differs from
the assigned variable's name.

This rule is only applied if ty infers a string literal type for the `typename` argument.

**Why is this bad?**


A mismatched name can be a typo and can make a namedtuple's runtime representation confusing.

**Default level**


This rule is disabled by default because namedtuple names are not required to match their assigned
variables.

Enable this rule to enforce consistent namedtuple naming.

**Examples**


```python
from collections import namedtuple
from typing import NamedTuple

# error: [mismatched-namedtuple-name] "Expected "Point", got "Vector""
Point = NamedTuple("Vector", [("x", int)])
# error: [mismatched-namedtuple-name] "Expected "Pair", got "Coordinates""
Pair = namedtuple("Coordinates", "x y")
```

**See also**


[`invalid-named-tuple`](#invalid-named-tuple) is emitted on namedtuples that will actually lead to exceptions being raised
at runtime, due to a `typename` that is either an invalid identifier or a keyword.

**Rule history**


- v0.0.108: Split out from `mismatched-type-name`.

**Fix safety**


This rule's autofix is always marked as unsafe because the runtime name may intentionally differ
from the variable name.

**Fix availability**

Some diagnostics from this rule come with a fix. Editors offer these fixes as [quick fixes](../features/language-server.md#code-actions-and-refactorings), but [`ty check --fix`](./cli.md#ty-check--fix) doesn't apply them.

## `mismatched-newtype-name`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.108">0.0.108</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22mismatched-newtype-name%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L797" target="_blank">View source</a>
</small>


**What it does**


Checks whether the name passed to `NewType` differs from the assigned variable, or if ty cannot
determine the value of a string passed to the `name` argument.

**Why is this bad?**


The `name` argument sets the newtype's `__name__`. A typo can make the type appear under an
unexpected name in diagnostics.

**Examples**


```python
from typing import NewType

# error: "Expected "UserId", got "Id""
UserId = NewType("Id", int)


def f(x: str):
    # error: "Cannot verify that a value of type `str` matches "Id""
    Id = NewType(x, int)
```

**Rule history**


- v0.0.108: Split out from `mismatched-type-name`.

**Fix safety**


This rule's autofix is usually marked as safe. ty marks it as unsafe if either of the following
conditions holds:

- The definition is outside module scope in a non-stub file. Changing the name can break pickling in
    these scenarios.
- The `name` argument is more complex than a single string literal or a simple variable name like
    `x`. Replacing a more complex expression can remove comments between adjacent literals or skip
    side effects.

**Fix availability**

Every diagnostic from this rule comes with a fix. [`ty check --fix`](./cli.md#ty-check--fix) applies some of these fixes. Editors offer all of them as [quick fixes](../features/language-server.md#code-actions-and-refactorings).

## `mismatched-paramspec-name`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.108">0.0.108</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22mismatched-paramspec-name%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L807" target="_blank">View source</a>
</small>


**What it does**


Checks whether the name passed to `ParamSpec` differs from the assigned variable, or if ty cannot
determine the value of a string passed to the `name` argument.

**Why is this bad?**


The `name` argument identifies the parameter specification in a callable's signature. A mismatch can
make it harder to connect that signature to the definition.

**Examples**


```python
from typing import ParamSpec

# error: "Expected "P", got "Q""
P = ParamSpec("Q")


def f(x: str):
    # error: "Cannot verify that a value of type `str` matches "Q""
    Q = ParamSpec(x)
```

**Rule history**


- v0.0.108: Split out from `mismatched-type-name`.

**Fix safety**


This rule's autofix is usually marked as safe. ty marks it as unsafe if either of the following
conditions holds:

- The definition is outside module scope in a non-stub file. Changing the name can break pickling in
    these scenarios.
- The `name` argument is more complex than a single string literal or a simple variable name like
    `x`. Replacing a more complex expression can remove comments between adjacent literals or skip
    side effects.

**Fix availability**

Every diagnostic from this rule comes with a fix. [`ty check --fix`](./cli.md#ty-check--fix) applies some of these fixes. Editors offer all of them as [quick fixes](../features/language-server.md#code-actions-and-refactorings).

## `mismatched-sentinel-name`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'ignore'."><code>ignore</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.87">0.0.87</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22mismatched-sentinel-name%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L857" target="_blank">View source</a>
</small>


**What it does**


Checks for `builtins.sentinel` and `typing_extensions.Sentinel` definitions whose `name` argument
does not match the variable they are assigned to. In class scope, the name can be unqualified or
include the full enclosing class path.

**Why is this bad?**


A mismatched name can be a typo and can make a sentinel's runtime representation confusing.

**Default level**


This rule is disabled by default because sentinel names are not required to match their assigned
variables, and sometimes the preferred `__repr__` for a sentinel may include non-identifier
characters.

Enable this rule to enforce consistent sentinel naming.

**Examples**


```python
from typing_extensions import Sentinel

MISSING = Sentinel("OTHER")  # error: [mismatched-sentinel-name]
```

Use a matching name instead:

```python
from typing_extensions import Sentinel

MISSING = Sentinel("MISSING")


class Container:
    UNSET = Sentinel("Container.UNSET")
```

**Fix safety**


This rule's autofix is always marked as unsafe because the runtime name may intentionally differ
from the variable name.

**Fix availability**

Every diagnostic from this rule comes with a fix. Editors offer these fixes as [quick fixes](../features/language-server.md#code-actions-and-refactorings), but [`ty check --fix`](./cli.md#ty-check--fix) doesn't apply them.

## `mismatched-type-alias-name`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.108">0.0.108</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22mismatched-type-alias-name%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L817" target="_blank">View source</a>
</small>


**What it does**


Checks whether the name passed to `TypeAliasType` differs from the assigned variable, or if ty
cannot determine the value of a string passed to the `name` argument.

**Why is this bad?**


A mismatched name can be a typo and can make a type alias's runtime representation confusing.

**Examples**


```python
from typing_extensions import TypeAliasType

# error: "Expected "UserId", got "Id""
UserId = TypeAliasType("Id", int)


def f(x: str):
    # error: "Cannot verify that a value of type `str` matches "Id""
    Id = TypeAliasType(x, int)
```

**Rule history**


- v0.0.108: Split out from `mismatched-type-name`.

**Fix safety**


This rule's autofix is usually marked as safe. ty marks it as unsafe if either of the following
conditions holds:

- The definition is outside module scope in a non-stub file. Changing the name can break pickling in
    these scenarios.
- The `name` argument is more complex than a single string literal or a simple variable name like
    `x`. Replacing a more complex expression can remove comments between adjacent literals or skip
    side effects.

**Fix availability**

Every diagnostic from this rule comes with a fix. [`ty check --fix`](./cli.md#ty-check--fix) applies some of these fixes. Editors offer all of them as [quick fixes](../features/language-server.md#code-actions-and-refactorings).

## `mismatched-typeddict-name`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.108">0.0.108</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22mismatched-typeddict-name%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L827" target="_blank">View source</a>
</small>


**What it does**


Checks whether the name passed to the functional form of `TypedDict` differs from the assigned
variable, or if ty cannot determine the value of a string passed to the `typename` argument.

**Why is this bad?**


A mismatched name can be a typo and can make a `TypedDict`'s runtime representation confusing.

**Examples**


```python
from typing import TypedDict

# error: "Expected "Movie", got "Film""
Movie = TypedDict("Film", {"title": str})


def f(x: str):
    # error: "Cannot verify that a value of type `str` matches "Film""
    Film = TypedDict(x, {"title": str})
```

**Rule history**


- v0.0.108: Split out from `mismatched-type-name`.

**Fix safety**


This rule's autofix is usually marked as safe. ty marks it as unsafe if either of the following
conditions holds:

- The definition is outside module scope in a non-stub file. Changing the name can break pickling in
    these scenarios.
- The `typename` argument is more complex than a single string literal or a simple variable name
    like `x`. Replacing a more complex expression can remove comments between adjacent literals or
    skip side effects.

**Fix availability**

Every diagnostic from this rule comes with a fix. [`ty check --fix`](./cli.md#ty-check--fix) applies some of these fixes. Editors offer all of them as [quick fixes](../features/language-server.md#code-actions-and-refactorings).

## `mismatched-typevar-name`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.108">0.0.108</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22mismatched-typevar-name%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L837" target="_blank">View source</a>
</small>


**What it does**


Checks whether the name passed to `TypeVar` differs from the assigned variable, or if ty cannot
determine the value of a string passed to the `name` argument.

**Why is this bad?**


A mismatched name can be a typo and can make a `TypeVar`'s runtime representation confusing.

**Examples**


```python
from typing import TypeVar

# error: "Expected "T", got "U""
T = TypeVar("U")


def f(x: str):
    # error: "Cannot verify that a value of type `str` matches "U""
    U = TypeVar(x)
```

**Rule history**


- v0.0.108: Split out from `mismatched-type-name`.

**Fix safety**


This rule's autofix is usually marked as safe. ty marks it as unsafe if either of the following
conditions holds:

- The definition is outside module scope in a non-stub file. Changing the name can break pickling in
    these scenarios.
- The `name` argument is more complex than a single string literal or a simple variable name like
    `x`. Replacing a more complex expression can remove comments between adjacent literals or skip
    side effects.

**Fix availability**

Every diagnostic from this rule comes with a fix. [`ty check --fix`](./cli.md#ty-check--fix) applies some of these fixes. Editors offer all of them as [quick fixes](../features/language-server.md#code-actions-and-refactorings).

## `mismatched-typevartuple-name`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.108">0.0.108</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22mismatched-typevartuple-name%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L847" target="_blank">View source</a>
</small>


**What it does**


Checks whether the name passed to `TypeVarTuple` differs from the assigned variable, or if ty cannot
determine the value of a string passed to the `name` argument.

**Why is this bad?**


A mismatched name can be a typo and can make a `TypeVarTuple`'s runtime representation confusing.

**Examples**


```python
from typing_extensions import TypeVarTuple

# error: "Expected "Ts", got "Us""
Ts = TypeVarTuple("Us")


def f(x: str):
    # error: "Cannot verify that a value of type `str` matches "Us""
    Us = TypeVarTuple(x)
```

**Rule history**


- v0.0.108: Split out from `mismatched-type-name`.

**Fix safety**


This rule's autofix is usually marked as safe. ty marks it as unsafe if either of the following
conditions holds:

- The definition is outside module scope in a non-stub file. Changing the name can break pickling in
    these scenarios.
- The `name` argument is more complex than a single string literal or a simple variable name like
    `x`. Replacing a more complex expression can remove comments between adjacent literals or skip
    side effects.

**Fix availability**

Every diagnostic from this rule comes with a fix. [`ty check --fix`](./cli.md#ty-check--fix) applies some of these fixes. Editors offer all of them as [quick fixes](../features/language-server.md#code-actions-and-refactorings).

## `misplaced-overload-decorator`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.100">0.0.100</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22misplaced-overload-decorator%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1764" target="_blank">View source</a>
</small>


**What it does**


Checks for `@final` or `@override` decorators applied to the wrong definition of an overloaded
method. If the overload set has an implementation function, put the decorator on the implementation.
Otherwise, e.g. in a stub file, put the decorator on the first overload.

**Why is this bad?**


These decorators apply to the whole method. Placing one on an individual overload suggests that only
that overload is final or overrides a superclass method.

**Example**


```pyi
from typing_extensions import overload, override

class Decoder:
    def decode(self, data: bytes) -> str: ...

class BatchDecoder(Decoder):
    @overload
    def decode(self, data: bytes) -> str: ...
    @overload
    @override
    def decode(self, data: list[bytes]) -> list[str]: ...  # error
```

Move `@override` to the first overload of `BatchDecoder.decode`.

**References**


- [Typing specification: Invalid overload definitions](https://typing.python.org/en/latest/spec/overload.html#invalid-overload-definitions)

## `missing-argument`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22missing-argument%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1034" target="_blank">View source</a>
</small>


**What it does**


Checks for missing required arguments in a call.

**Why is this bad?**


Failing to provide a required argument will raise a `TypeError` at runtime.

**Examples**


```python
def func(x: int): ...


# TypeError: func() missing 1 required positional argument: 'x'
func()  # error
```

<a id="unresolved-attribute"></a>

## `missing-attribute`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%28%22missing-attribute%22+OR+%22unresolved-attribute%22%29" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1402" target="_blank">View source</a>
</small>


**What it does**


Checks for references to attributes that ty cannot find on the object's type. For a union, this rule
applies when every member lacks the attribute. If only some members lack it, ty reports
[`missing-union-attribute`](#missing-union-attribute).

**Why is this bad?**


Accessing an unbound attribute will raise an `AttributeError` at runtime. An unresolved attribute is
not guaranteed to exist from the type alone, so this could also indicate that the object is not of
the type that the user expects.

**Examples**


```python
class A: ...


# AttributeError: 'A' object has no attribute 'foo'
A().foo  # error
```

**Rule history**


- v0.0.100: ty used to have a rule called [`unresolved-attribute`](#unresolved-attribute) that covered both
    [`missing-attribute`](#missing-attribute) and [`missing-union-attribute`](#missing-union-attribute).

    The old [`unresolved-attribute`](#unresolved-attribute) name is now an alias for [`missing-attribute`](#missing-attribute) only. If you
    previously had any configuration for [`unresolved-attribute`](#unresolved-attribute) specifically, you should go through
    [`missing-union-attribute`](#missing-union-attribute) to see if you want to configure it in the same way.

## `missing-direct-dependency`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'ignore'."><code>ignore</code></a> ·
Preview (since <a href="https://github.com/astral-sh/ty/releases/tag/0.0.76">0.0.76</a>) ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22missing-direct-dependency%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1438" target="_blank">View source</a>
</small>


**What it does**


Checks for imports from installable packages that the current project or PEP 723 script does not
declare as direct dependencies.

The name used in dependency declarations can differ from the import name: for example, the `pillow`
package is imported as `PIL`.

**Why is this bad?**


A dependency can be installed because another package requires it. Importing that dependency without
declaring it makes your code rely on another package's dependency list. If that package removes the
dependency, your imports can fail.

Declare the packages that provide your imports in `project.dependencies` or
`project.optional-dependencies` in `pyproject.toml`. Non-package files, such as tests and
development scripts, can also use dependencies declared in dependency groups.

See uv's [guide to managing dependencies](https://docs.astral.sh/uv/concepts/projects/dependencies/)
for how to add these declarations.

**Rule status**


This rule is disabled by default and requires uv integration.

For projects, set `project-manager.project = "uv"` in your ty configuration and use an existing,
synchronized environment. Running [`uv check`](https://docs.astral.sh/uv/reference/cli/#uv-check)
synchronizes the environment automatically before invoking ty, unless `--no-sync` is passed. For
these checks, ty reads the dependency graph and module ownership returned by `uv workspace metadata`
without changing installed packages. uv may update the lockfile to match the current dependency
declarations. uv 0.12.3 or later is required.

For PEP 723 scripts, set `project-manager.script = "uv"` in your ty configuration. ty synchronizes
each script's environment and checks imports against its inline `dependencies` list. Declarations
and environments from the enclosing workspace or other scripts do not apply.

**Known limitations**


Imports guarded by `TYPE_CHECKING` are not reported because they are not executed at runtime. They
can use development-only dependencies, such as type stub packages, without requiring those packages
as runtime dependencies.

Standard-library imports and imports whose owning package cannot be identified unambiguously are
also not reported.

Imports of [namespace packages](https://docs.python.org/3/reference/import.html#namespace-packages)
themselves, such as `import ns`, are not reported: the namespace can contain modules from several
installable packages. Imports of their submodules, such as `import ns.child`, are checked when the
owning package is known. An `__init__.pyi` stub does not change this distinction.

Native packages that ty can resolve only as namespace packages at runtime are also skipped. For
other native modules, ty can use stubs to resolve the import and uv's ownership map to identify
which package to declare.

Some editable installations add the whole project directory to Python's import path, making both
package code and files such as `tests/test_app.py` importable. If uv does not identify which modules
belong to the installable package, ty allows dependency-group imports throughout that directory,
including in package code, to avoid incorrectly flagging imports in tests and scripts.

**Examples**


With `requests` as a direct dependency, `urllib3` may also be installed because `requests` depends
on it:

```python {data-mdtest="ignore"}
import requests
import urllib3  # error: [missing-direct-dependency]
```

Add `urllib3` to `project.dependencies` if your code imports it directly.

## `missing-module-member`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.105">0.0.105</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22missing-module-member%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1429" target="_blank">View source</a>
</small>


**What it does**


Checks for names in a `from ... import ...` statement that ty cannot find in the resolved module.
For a package, an importable submodule also satisfies the import.

**Why is this bad?**


Importing a missing name from an existing module raises `ImportError` at runtime. Check the spelling
of the imported name and whether the installed version of the module provides it.

**Examples**


```python
from math import sine  # error
```

Use instead:

```python
from math import sin
```

**Rule history**


- v0.0.105: Split from [`import-not-found`](#import-not-found).

## `missing-overload-implementation`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.100">0.0.100</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22missing-overload-implementation%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1737" target="_blank">View source</a>
</small>


**What it does**


Checks for overloaded functions and methods without a required implementation. An implementation can
be omitted in any of the following cases:

- The overloads are defined in a stub file (`.pyi`).
- All overloads are defined inside `if TYPE_CHECKING` blocks.
- The overloaded method is defined in a protocol.
- The method is defined in an abstract base class and every overload is decorated with
    `@abstractmethod`.

**Why is this bad?**


The `@overload` definitions describe the calls a type checker should accept. A separate
implementation handles those calls at runtime. Calling an overloaded function without an
implementation raises `NotImplementedError`.

**Example**


```py
from typing import overload


@overload
def foo() -> None: ...  # error
@overload
def foo(x: int) -> int: ...
```

**References**


- [Python documentation: `@overload`](https://docs.python.org/3/library/typing.html#typing.overload)

## `missing-override-decorator`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'ignore'."><code>ignore</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.41">0.0.41</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22missing-override-decorator%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1307" target="_blank">View source</a>
</small>


**What it does**


Checks for methods that override a method or attribute in a superclass but are not decorated with
`@override`.

This rule is disabled by default. Enable it to opt in to strict `@override` enforcement for a
project.

**Exemptions**


Overriding `__init__`, `__new__`, `__init_subclass__`, or `__post_init__` does not require
`@override`, even if the method is explicitly declared by a superclass.

**Why is this bad?**


Without an `@override` annotation, refactors can silently change whether a method is an override.
Requiring `@override` on every override lets ty report when an intended override stops overriding
anything, and when a method unexpectedly starts overriding a superclass member.

**Example**


```toml
[environment]
python-version = "3.12"
```

```python
from typing import override


class Parent:
    def method(self) -> int:
        return 1


class Child(Parent):
    # when the rule is enabled
    def method(self) -> int:  # error
        return 2


class ExplicitChild(Parent):
    @override
    def method(self) -> int:  # fine
        return 2
```

## `missing-slot`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.75">0.0.75</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22missing-slot%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1411" target="_blank">View source</a>
</small>


**What it does**


Checks for assignments to declared attributes that have no matching `__slots__` entry on the class
or its bases, and no instance dictionary to store their values.

**Why is this bad?**


Most Python objects store their attributes in an "instance dictionary". Assigning to a new attribute
adds an entry to this dictionary; deleting that attribute removes it again. Accordingly, most Python
objects allow for **arbitrary attributes to be set and read**. The advantage of this is that it
allows for many dynamic features; the disadvantage is that it can be costly in terms of memory, and
can easily allow for typos to slip in accidentally, e.g.:

```py
class Foo:
    def __init__(self, x):
        self.x = x

    def update_x(self, x):
        self.xx = x  # oops, this was meant to be the same attribute set in `__init__`,
        # but ended up being an entirely separate one!
```

Defining `__slots__` lets a class reserve space for a fixed set of instance attributes instead.
Unless an instance dictionary is inherited from a base class or requested by including `"__dict__"`
in `__slots__`, instances of the class have no dictionary in which to store additional attributes.
Attempting to assign to an attribute not declared in `__slots__` will often raise `AttributeError`
at runtime if the instance has no instance dictionary.

**Examples**


**Class definitions**


```python
class Item:
    __slots__ = ()
    value: int


Item().value = 1  # error: [missing-slot]
```

If you control the class, include the attribute in `__slots__` to make the assignment valid:

```python
class Item:
    __slots__ = ("value",)
    value: int


Item().value = 1
```

**Stub files**


Stub files can use properties to indicate that instances have attributes that are readable and
writable but do not appear in `__slots__`, for example:

```pyi
class Item:
    __slots__ = ()
    @property
    def value(self) -> int: ...
    @value.setter
    def value(self, value: int) -> None: ...
```

**References**


- [Python data model: `__slots__`](https://docs.python.org/3/reference/datamodel.html#slots)

## `missing-type-argument`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'ignore'."><code>ignore</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.45">0.0.45</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22missing-type-argument%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1043" target="_blank">View source</a>
</small>


**What it does**


Checks for cases where failing to provide a type argument for a generic type leads to the type being
implicitly specialized with `Unknown` by ty.

**Why is this bad?**


`Unknown` is assignable to any type, so an omitted type argument can hide type errors elsewhere in
your code. For example, if a function is annotated as returning `list`, ty treats its return type as
`list[Unknown]`. ty therefore accepts the result as an argument to `str.join`, which expects an
iterable of strings, even if the function returns a list of integers at runtime:

```python
def user_ids() -> list:  # error: [missing-type-argument]
    return [1, 2, 3]


", ".join(user_ids())  # TypeError at runtime; not detected by ty
```

Specifying the element type lets ty catch the error at the call to `join`.

```python
def user_ids() -> list[int]:
    return [1, 2, 3]


", ".join(user_ids())  # error: [no-matching-overload]
```

Type arguments can be omitted for types that provide defaults for their type parameters:

```toml
[environment]
python-version = "3.13"
```

```python
from typing import reveal_type


class Box[T = int]:
    value: T


# no error: the default specialization of `Box` is `Box[int]`, not `Box[Unknown]`
def unbox(box: Box) -> int:
    reveal_type(box)  # revealed: Box[int]
    return box.value
```

## `missing-typed-dict-key`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.20">0.0.1-alpha.20</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22missing-typed-dict-key%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1553" target="_blank">View source</a>
</small>


**What it does**


Detects missing required keys when constructing `TypedDict` instances.

**Why is this bad?**


`TypedDict` requires all non-optional keys to be provided during construction. Missing items can
lead to a `KeyError` at runtime.

**Example**


```python
from typing import TypedDict


class Person(TypedDict):
    name: str
    age: int


# missing required key 'age'
alice: Person = {"name": "Alice"}  # error

# missing required key 'name'
graham = Person(age=42)  # error

alice["age"]  # KeyError
```

## `missing-union-attribute`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.100">0.0.100</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22missing-union-attribute%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1710" target="_blank">View source</a>
</small>


**What it does**


Checks for reads or deletions of attributes that are present on some members of a union and missing
from others.

**Why is this bad?**


Reading or deleting the attribute raises an `AttributeError` when the runtime value lacks it.

**Examples**


```python
def normalize(value: str | bytes) -> str:
    return value.decode()  # error: [missing-union-attribute]
```

Narrow the type before accessing the attribute:

```python
def normalize(value: str | bytes) -> str:
    if isinstance(value, bytes):
        return value.decode()
    return value
```

**See also**


- [`missing-attribute`](#missing-attribute) reports attributes missing from every union member and explains how to migrate
    from [`unresolved-attribute`](#unresolved-attribute).

## `no-matching-overload`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22no-matching-overload%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1108" target="_blank">View source</a>
</small>


**What it does**


Checks for calls to an overloaded function that do not match any of the overloads.

**Why is this bad?**


Passing arguments that do not match any overloads of a function (or callable object) violates the
expectations of the function author. It may cause unexpected runtime errors within the body of the
function.

**Examples**


```python
from typing import overload


@overload
def func(x: int): ...
@overload
def func(x: bool): ...
def func(x: int | bool): ...


func("string")  # error: [no-matching-overload]
```

## `non-callable-init-subclass`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.30">0.0.30</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22non-callable-init-subclass%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L718" target="_blank">View source</a>
</small>


**What it does**


Checks for class definitions that will fail due to non-callable `__init_subclass__` methods.

**Why is this bad?**


If a class defines a non-callable `__init_subclass__` method/attribute, any attempt to subclass that
class will raise a `TypeError` at runtime.

**Examples**


```python
class Super:
    __init_subclass__ = None


class Sub(Super): ...  # error: [non-callable-init-subclass]
```

**References**


- [Python data model: Customizing class creation](https://docs.python.org/3/reference/datamodel.html#customizing-class-creation)

## `non-literal-typed-dict-key`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.100">0.0.100</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22non-literal-typed-dict-key%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1719" target="_blank">View source</a>
</small>


**What it does**


Reports attempts to subscript `TypedDict` instances with a key of type `str`.

**Why is this bad?**


A `TypedDict` declares a mapping type where a known set of keys may exist and each key may have a
distinct value type. Given an arbitrary `str`, ty cannot check for possible `KeyError`s, and cannot
infer a precise type for the subscript expression.

`TypedDict`s that explicitly set the `extra_items` keyword are excluded from this check.

**Example**


```python
from typing import TypedDict


class Movie(TypedDict):
    title: str
    year: int


def get_field(movie: Movie, key: str) -> str | int:
    return movie[key]  # error: [non-literal-typed-dict-key]
```

Use instead:

```py
from typing import Literal, TypedDict


class Movie(TypedDict):
    title: str
    year: int


def get_known_field(movie: Movie, key: Literal["title", "year"]) -> str | int:
    return movie[key]  # OK
```

Or alternatively, declare that unknown keys should be accepted by explicitly setting the
`extra_items` keyword at the definition of the `TypedDict`:

```py
from typing_extensions import TypedDict


class Movie(TypedDict, extra_items=int):
    title: str
    year: int


def get_field(movie: Movie, key: str) -> str | int:
    return movie[key]  # OK
```

**See also**


- [`invalid-typed-dict-key`](#invalid-typed-dict-key) reports other invalid subscripts, such as a misspelled field name or an
    integer key.

**References**


- [Python documentation: `TypedDict`](https://docs.python.org/3/library/typing.html#typing.TypedDict)
- [Typing specification: `TypedDict`](https://typing.python.org/en/latest/spec/typeddict.html)

<a id="call-non-callable"></a>

## `not-callable`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%28%22not-callable%22+OR+%22call-non-callable%22%29" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L289" target="_blank">View source</a>
</small>


**What it does**


Checks for calls to non-callable objects.

**Why is this bad?**


Calling a non-callable object will raise a `TypeError` at runtime.

**Example**


```python
# TypeError: 'int' object is not callable
4()  # error
```

**See also**


- [`abstract-class-instantiation`](#abstract-class-instantiation) reports attempts to instantiate a protocol class or a class with
    unimplemented abstract methods.

**Rule history**


- v0.0.102: Renamed from [`call-non-callable`](#call-non-callable), which remains as a deprecated alias for this rule.

**Fix safety**


If the code calls `NotImplemented`, this rule's fix replaces it with `NotImplementedError`. The fix
is always marked as unsafe because it changes what happens at runtime: calling `NotImplemented`
raises a `TypeError`, while the fixed code creates a `NotImplementedError`.

**Fix availability**

Some diagnostics from this rule come with a fix. Editors offer these fixes as [quick fixes](../features/language-server.md#code-actions-and-refactorings), but [`ty check --fix`](./cli.md#ty-check--fix) doesn't apply them.

## `not-iterable`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22not-iterable%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1135" target="_blank">View source</a>
</small>


**What it does**


Checks for objects that are not iterable but are used in a context that requires them to be.

**Why is this bad?**


Iterating over an object that is not iterable will raise a `TypeError` at runtime.

**Examples**


```python
# TypeError: 'int' object is not iterable
for i in 34:  # error
    pass
```

**Common issues**


**Async generator stubs**


Calling an `async def` function whose body contains `yield` produces an async iterator, which can be
consumed with `async for`. Without `yield`, calling the function produces a coroutine, and its
return annotation describes the result of awaiting that coroutine.

This distinction matters in stub files, where replacing the implementation with `...` removes the
`yield`. For example, this stub describes a coroutine function, even though its return annotation is
`AsyncIterator[int]`:

`stubs.pyi`:

```pyi
from collections.abc import AsyncIterator

async def values() -> AsyncIterator[int]: ...
```

Iterating over the coroutine is an error. An `async for` loop awaits each item; it does not
automatically await a coroutine to obtain the iterator:

`main.py`:

```python
from stubs import values


async def consume() -> None:
    # error: "Object of type `CoroutineType[Any, Any, AsyncIterator[int]]` is not async-iterable"
    async for value in values():
        print(value)
```

To declare a function that directly produces an async iterator, use `def` rather than `async def` in
the stub:

`with_def.pyi`:

```pyi
from collections.abc import AsyncIterator

def values() -> AsyncIterator[int]: ...
```

Alternatively, keep `async def` and include a `yield` expression in the stub body:

`with_yield.pyi`:

```pyi
from collections.abc import AsyncIterator

async def values() -> AsyncIterator[int]:
    yield 1
```

If the function intentionally returns a coroutine that produces an async iterator, await it before
iterating: `async for value in await values(): ...`.

## `not-subscriptable`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22not-subscriptable%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1117" target="_blank">View source</a>
</small>


**What it does**


Checks for subscripting objects that do not support subscripting.

**Why is this bad?**


Subscripting an object that does not support it will raise a `TypeError` at runtime.

**Examples**


```python
# TypeError: 'int' object is not subscriptable
4[1]  # error
```

## `override-of-final-method`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.29">0.0.1-alpha.29</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22override-of-final-method%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1216" target="_blank">View source</a>
</small>


**What it does**


Checks for methods on subclasses that override superclass methods decorated with `@final`.

**Why is this bad?**


Decorating a method with `@final` declares to the type checker that it should not be overridden on
any subclass.

**Example**


```python
from typing import final


class A:
    @final
    def foo(self): ...


class B(A):
    def foo(self): ...  # error
```

**Fix safety**


This rule's fix removes the overriding method, including its overloads. The fix is always marked
as unsafe because the subclass then uses the `@final` method from its superclass instead, which can
change the program's behavior.

**Fix availability**

Some diagnostics from this rule come with a fix. Editors offer these fixes as [quick fixes](../features/language-server.md#code-actions-and-refactorings), but [`ty check --fix`](./cli.md#ty-check--fix) doesn't apply them.

## `override-of-final-variable`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.17">0.0.17</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22override-of-final-variable%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1226" target="_blank">View source</a>
</small>


**What it does**


Checks for class variables on subclasses that override a superclass variable that has been declared
as `Final`.

**Why is this bad?**


Declaring a variable as `Final` indicates to the type checker that it should not be overridden on
any subclass.

**Example**


```python
from typing import Final


class A:
    X: Final[int] = 1


class B(A):
    X = 2  # error
```

## `parameter-already-assigned`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22parameter-already-assigned%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1153" target="_blank">View source</a>
</small>


**What it does**


Checks for calls which provide more than one argument for a single parameter.

**Why is this bad?**


Providing multiple values for a single parameter will raise a `TypeError` at runtime.

**Examples**


```python
def f(x: int) -> int:
    return x


f(1, x=2)  # error
```

## `positional-only-parameter-as-kwarg`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.22">0.0.1-alpha.22</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22positional-only-parameter-as-kwarg%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1393" target="_blank">View source</a>
</small>


**What it does**


Checks for keyword arguments in calls that match positional-only parameters of the callable.

**Why is this bad?**


Providing a positional-only parameter as a keyword argument will raise `TypeError` at runtime.

**Example**


```python
def f(x: int, /) -> int:
    return x


f(x=1)  # error
```

## `possibly-missing-attribute`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'ignore'."><code>ignore</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.22">0.0.1-alpha.22</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22possibly-missing-attribute%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1162" target="_blank">View source</a>
</small>


**What it does**


Checks for possibly missing attributes.

**Why is this bad?**


Attempting to access a missing attribute will raise an `AttributeError` at runtime.

**Rule status**


This rule is currently disabled by default because of the number of false positives it can produce.

**Examples**


```python
class A:
    if __name__ == "__main__":
        c = 0


# AttributeError: type object 'A' has no attribute 'c'
A.c  # error
```

## `possibly-missing-implicit-call`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.22">0.0.1-alpha.22</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22possibly-missing-implicit-call%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L308" target="_blank">View source</a>
</small>


**What it does**


Checks for implicit calls to possibly missing methods.

**Why is this bad?**


Expressions such as `x[y]` and `Foo()` call methods under the hood (`__getitem__` and
`__new__`/`__init__` respectively). Calling a missing method can lead to an exception such as
`TypeError` being raised at runtime.

**Examples**


```python
import datetime


class A:
    # subscripts are only allowed on Saturdays.
    if datetime.date.today().weekday() != 6:

        def __getitem__(self, v): ...


# TypeError: 'A' object is not subscriptable
A()[0]  # error
```

## `possibly-missing-import`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'ignore'."><code>ignore</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.22">0.0.1-alpha.22</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22possibly-missing-import%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1180" target="_blank">View source</a>
</small>


**What it does**


Checks for imports of symbols that may be missing.

**Why is this bad?**


Importing a missing module or name will raise a `ModuleNotFoundError` or `ImportError` at runtime.

**Rule status**


This rule is currently disabled by default because of the number of false positives it can produce.

**Examples**


`module.py`:

```python
import datetime

if datetime.date.today().weekday() != 6:
    a = 1
```

`main.py`:

```python
# ImportError: cannot import name 'a' from 'module'
from module import a  # error
```

## `possibly-missing-submodule`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.23">0.0.23</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22possibly-missing-submodule%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1171" target="_blank">View source</a>
</small>


**What it does**


Checks for accesses of submodules that might not've been imported.

**Why is this bad?**


When module `a` has a submodule `b`, `import a` isn't generally enough to let you access `a.b.` You
either need to explicitly `import a.b`, or else you need the `__init__.py` file of `a` to include
`from . import b`. Without one of those, `a.b` is an `AttributeError`.

**Examples**


```python
import html

# AttributeError: module 'html' has no attribute 'parser'
html.parser  # error
```

## `possibly-unresolved-reference`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'ignore'."><code>ignore</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22possibly-unresolved-reference%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1189" target="_blank">View source</a>
</small>


**What it does**


Checks for references to names that are possibly not defined.

**Why is this bad?**


Using an undefined variable will raise a `NameError` at runtime.

**Rule status**


This rule is currently disabled by default because of the number of false positives it can produce.

**Example**


```python
for i in range(int(input())):
    x = i

# NameError: name 'x' is not defined
print(x)  # error
```

## `pydantic-discarded-extra-argument`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.60">0.0.60</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22pydantic-discarded-extra-argument%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1380" target="_blank">View source</a>
</small>


**What it does**


Checks for extra keyword arguments that Pydantic silently discards when a model uses
`extra="ignore"`, either implicitly or explicitly.

**Why is this bad?**


A discarded argument has no effect on the constructed model, but it may indicate a misspelled field
name or an incorrect assumption about the model's schema.

**Example**


```python {data-mdtest="ignore"}
from pydantic import BaseModel


class User(BaseModel):
    name: str
    admin: bool = False


user = User(name="Alice", admni=True)  # error: [pydantic-discarded-extra-argument]
```

If the field name has been misspelled, fix the typo. Otherwise, consider removing the extra
argument, or explicitly configure the model with `extra="allow"`.

## `raw-string-type-annotation`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22raw-string-type-annotation%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fstring_annotation.rs#L14" target="_blank">View source</a>
</small>


**What it does**


Checks for raw-strings in type annotation positions.

**Why is this bad?**


Static analysis tools like ty can't analyze type annotations that use raw-string notation.

**Examples**


```python
def test() -> r"int":  # error
    return 1
```

Use instead:

```python
def test() -> "int":
    return 1
```

## `redundant-cast`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22redundant-cast%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1516" target="_blank">View source</a>
</small>


**What it does**


Detects redundant `cast` calls where the value already has the target type.

**Why is this bad?**


These casts have no effect and can be removed.

**Example**


```python
from typing import cast


def f() -> int:
    return 10


# Redundant
cast(int, f())  # error
```

**Fix availability**

Some diagnostics from this rule come with a fix. [`ty check --fix`](./cli.md#ty-check--fix) applies these fixes.

## `redundant-condition`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.79">0.0.79</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22redundant-condition%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1670" target="_blank">View source</a>
</small>


**What it does**


Detects boolean conditions where the condition can be statically inferred to be always true or
always false due to the inferred type of the condition.

This rule is enabled by default, and is deliberately not comprehensive. In order to avoid false
positives, it excludes conditions that meet any of these criteria:

- The boolean test is inferred as evaluating to `True` itself, `False` itself, or an exact integer
    such as `1` or `0`.
- The boolean test can be inferred as always evaluating to `True` and `False`, but this inference is
    due to boolean-test short-circuiting in `if` conditions, `while` conditions or `assert` tests
    rather than the inferred type of the boolean test.
- The condition uses a walrus operator (`:=`). The assignment's side effect may be intentional, even
    when its result has fixed truthiness.

**Why is this bad?**


A boolean condition that is always true or always false usually indicates a mistake in your code,
and can often lead to incorrect behavior. If an `if` condition is inferred as always false,
moreover, ty will infer all code within that `if` branch as being unreachable, and will not report
any diagnostics on code in that region.

**Examples**


A common error that triggers this rule is to forget to call a function, for example:

```py
import random


def should_do_action() -> bool:
    return random.choice([True, False])


# oops! You forgot the parentheses here... this should have been `if should_do_action()`.
# Because it's not, this will always be `True`:
if should_do_action:  # error: [redundant-condition]
    print("Doing stuff...")
```

Another common mistake is to forget to `await` a coroutine:

```py
import random


async def should_do_async_action():
    return random.choice([True, False])


async def main():
    # oops! Forgot the await here... this should have been `if await should_do_async_action()`.
    # Because it's not, this will always be `True`:
    if should_do_async_action():  # error: [redundant-condition]
        print("Doing stuff async...")
```

Or to forget that `tuple[X]` means "A tuple with exactly one element" rather than "a tuple with an
arbitrary number of elements" (for which you'd use `tuple[X, ...]`):

```py
# you almost certainly meant to write `tuple[str, ...]` here rather than `tuple[str]`...
def consume_tuples(x: tuple[str]):
    # ...and that means that this later condition is inferred as always being True by ty:
    if x:  # error: [redundant-condition]
        print("Got a non-empty tuple")
```

Some Pythonistas fall into the trap of thinking that a generator expression will be falsy if it has
zero elements inside it -- but generator expressions are lazy, and so they're always truthy unless
you collect them into a tuple:

```py
def test_my_data(data: list[int]):
    # this will always be `True`, because the asserted object is a `types.GeneratorType` instance,
    # not a `tuple`! `assert any(item for item in data if item > 42)`
    # is probably what you meant instead.
    assert (item for item in data if item > 42)  # error: [redundant-condition]
```

**Boolean operators used to compute values**


The rule checks `and` and `or` operands when the expression is used as a condition: in an `if`,
`elif`, `while`, or `assert` test, a conditional expression, a comprehension filter, a match guard,
or as the operand of `not`. It does not flag `and` or `or` expressions used to compute values --
even if an operand in an `and` or `or` expression is always truthy, it doesn't necessarily make the
expression redundant:

```py
def f(): ...
def g(): ...


def test(coinflip: bool):
    # could also be written as `func = f if coinflip else g`,
    # but use of an `and` expression for this is common in older codebases.
    func = coinflip and f or g

    # `func` will be the `f` function if `coinflip` is `True`,
    # and the `g` function otherwise
    func()
```

This also allows calls that are deliberately always falsy but are used for their side effects:

```py
from unittest.mock import patch


def ask_to_continue() -> bool:
    return input("Continue? ") == "yes"


def test_ask_to_continue():
    prompts = []
    with patch(
        "builtins.input",
        side_effect=lambda prompt: prompts.append(prompt) or "yes",
    ):
        assert ask_to_continue()

    assert prompts == ["Continue? "]
```

By contrast, `not` always produces a boolean, so we will still emit a diagnostic on the following
example -- negating the truthiness of a function object is pointless, since a function object is
always truthy:

```py
def f(): ...


value = not f  # error: [redundant-condition]
```

**Known issues and workarounds**


This rule can sometimes trigger on code that is not incorrect, but could be written in a clearer
way. For example, the rule will flag this code:

```py
def find_duplicate_coordinates(coordinates: list[tuple[int, int]]):
    seen: set[tuple[int, int]] = set()
    # error: [redundant-condition] "Expression `seen.add(coord)` is always falsy (has type `None`)"
    duplicates = {coord for coord in coordinates if coord in seen or seen.add(coord)}
    print(f"Duplicates are {duplicates}")
```

The error here is triggered due to `seen.add(coord)` being used in a boolean expression, despite the
fact that `set.add()` always returns `None`. Here this is deliberate: `set.add()` is being used for
its side effect.

To workaround this issue, the above code could be rewritten like this, which may also be easier for
some readers to understand:

```py
def find_duplicate_coordinates(coordinates: list[tuple[int, int]]):
    seen: set[tuple[int, int]] = set()
    duplicates: set[tuple[int, int]] = set()

    for coord in coordinates:
        if coord in seen:
            duplicates.add(coord)
        else:
            seen.add(coord)

    print(f"Duplicates are {duplicates}")
```

**See also**


- [`truthiness-test-of-callable`](#truthiness-test-of-callable) detects suspicious boolean tests where `Callable`-typed variables
    are tested for their truthiness
- [`truthiness-test-of-iterable`](#truthiness-test-of-iterable) detects suspicious boolean tests where `Iterable`-typed variables
    are tested for their truthiness

**Fix safety**


If the condition is an awaitable object that is always truthy, such as a coroutine that wasn't
awaited, this rule's fix adds `await`. The fix is always marked as unsafe because awaiting the
object runs it, which changes what the code does at runtime.

**Fix availability**

Some diagnostics from this rule come with a fix. Editors offer these fixes as [quick fixes](../features/language-server.md#code-actions-and-refactorings), but [`ty check --fix`](./cli.md#ty-check--fix) doesn't apply them.

## `redundant-condition-strict`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'ignore'."><code>ignore</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.79">0.0.79</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22redundant-condition-strict%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1680" target="_blank">View source</a>
</small>


**What it does**


Detects boolean conditions where the condition can be statically inferred to be always true or
always false.

This rule is disabled by default. It exclusively covers cases that its sibling (enabled-by-default)
rule [`redundant-condition`](#redundant-condition) does not cover. These cases often flag real bugs in user code, but also
have a significantly higher rate of unavoidable false positives than other cases.

This rule reports redundant conditions that meet any of these criteria:

- The boolean test is inferred as evaluating to `True` itself, `False` itself, or an exact integer
    such as `1` or `0`.
- Short-circuit evaluation means the condition can be guaranteed to be always truthy or always falsy
    despite fixed truthiness not being guaranteed by the inferred type of the expression's value
    (see "Short-circuiting boolean conditions" below for an example).
- The condition uses a walrus operator (`:=`). The assignment's side effect may be intentional, even
    when its result has fixed truthiness.

**Why is this bad?**


A boolean condition that is always true or always false usually indicates a mistake in your code,
and can often lead to incorrect behavior. If an `if` condition is inferred as always false,
moreover, ty will infer all code within that `if` branch as being unreachable, and will not report
any diagnostics on code in that region.

**Examples**


A common error in Python code is to make the mistake of thinking that indexing into a `bytes` object
will get you an object of type `bytes`. But `bytes` work differently to `str`s in Python -- although
a string is a sequence of strings, a bytestring is a sequence of `int`s, so indexing into a `bytes`
object gives you an `int`. This rule can catch that error by alerting you to the fact that checking
whether a `bytes` object is unequal to an `int` will always evaluate to `True`:

```py
def validate_record(data: bytes) -> None:
    if data[0] != b"\x1e":  # error: [redundant-condition-strict]
        raise ValueError("Invalid record separator")
```

Another common mistake is to assume that annotating `**kwargs` with `dict[str, str]` describes the
dictionary containing the keyword arguments. In fact, a `**kwargs` annotation describes each
individual keyword argument, so this annotation says that every value is itself a dictionary.
Comparing one of those values with a string will therefore always evaluate to `False`:

```py
def trace(**kwargs: dict[str, str]) -> None:
    if kwargs.get("operation") == "task":  # error: [redundant-condition-strict]
        print("Tracing task")
```

**Short-circuiting boolean conditions**


In some situations, ty can know that a condition will always be true, or it can know that a
condition will always be false, even when this is not guaranteed by the inferred type of that
condition. This is because of the way that Python short-circuits evaluation of conditions in the
context of `if` tests, `while` tests and `assert` statements.

Consider a class whose comparison method has an `object` return type:

```py
from typing_extensions import reveal_type


class Comparable:
    def __lt__(self, other: int) -> object: ...


def check(value: Comparable):
    reveal_type(value < 1 < 0)  # revealed: ~AlwaysTruthy

    if value < 1 < 0:  # error: [redundant-condition-strict] "always false"
        pass
```

Outside the context of an `if` test, the revealed type of the condition here is `~AlwaysTruthy`: in
other words, ty knows that this expression is not *always true*, but cannot guarantee that it is
definitely *always false*. It could be an object that is sometimes true and sometimes false -- for
example, a `list` (which is falsy when it is empty, and truthy otherwise).

Nonetheless, when `value < 1 < 0` is used directly as a condition, ty knows that the condition will
always be falsy and the `if` branch will never be taken. Python tests the truthiness of the object
returned by `Comparable.__lt__` once: if it is falsy, the condition fails immediately. If it is
truthy, Python evaluates `1 < 0`, which is false. There is no second truthiness test of the object
returned by `__lt__`.

If the chained comparison is saved as a variable first, its value can be the object returned by
`__lt__`, if that object was falsy when first tested. The `if result` statement then tests that
object's truthiness again. A user-defined `__bool__` method can return a different result on that
second call, so ty cannot guarantee that the saved value is still falsy, and no diagnostic is
emitted:

```py
def check_saved(value: Comparable):
    result = value < 1 < 0
    if result:  # no diagnostic
        pass
```

**Exemptions**


Like [`redundant-condition`](#redundant-condition), this rule checks subexpressions of an `and` or `or` expression only when
the outer expression is used as a condition. This is to avoid emitting false-positive diagnostics on
code like the following, where the `and` expression is clearly not redundant despite the fact that
both `CONSTANT_1` and `CONSTANT_2` are always truthy:

```py
from typing import Final


CONSTANT_1: Final = 1
CONSTANT_2: Final = 2


def do_something(coinflip: bool):
    # could also be written as `constant_to_use = CONSTANT_1 if coinflip else CONSTANT_2`,
    # but use of an `and` expression for this is common in older codebases.
    constant_to_use = coinflip and CONSTANT_1 or CONSTANT_2

    # do something with `constant_to_use` now...
    ...
```

Unlike `and` and `or`, however, `not` explicitly converts its operand to a boolean, so the rule
checks `not` expressions in every context.

Another exemption applied by this rule concerns `assert`-statement tests. A common pattern in Python
code is to use defensive `assert`s to enforce behaviour at runtime, even when the asserted condition
can be inferred statically to be always true. For example:

```py
def add_one(x: int) -> int:
    assert isinstance(x, int)  # no diagnostic
    return x + 1
```

This kind of defensive behaviour is often reasonable, since the author of a library cannot guarantee
that end users of the library will run a type checker on code calling into the library, meaning that
it's entirely possible at runtime for an object passed into the `x`a parameter above to be a `str`
(for example) even though the parameter annotation states that only `int`s can ever be passed in.
This rule therefore also exempts all assertion tests or subexpressions that evaluate to a subtype of
`int` or `bool`:

[`redundant-condition-strict`](#redundant-condition-strict) can still trigger on `assert` statements in some contexts, however. For
example, [`redundant-condition-strict`](#redundant-condition-strict) will be emitted on the below example, where the left-hand side
of the `and` expression is always true and not a subtype of `bool` or `int`, but where the condition
is nonetheless excluded from the enabled-by-default [`redundant-condition`](#redundant-condition) rule due to the use of the
walrus operator:

```py
def func() -> bool:
    return True


def test_func():
    assert (result := func) and result != func()  # error: [redundant-condition-strict]
```

For similar reasons to the `assert` exemptions, this rule also exempts always-false `if` or `elif`
conditions when their bodies end in a defensive check: a `raise`, an assertion that could fail, a
call returning `Never`, an `await` to a call returning `Never`, or `return NotImplemented`:

```py
import sys


def add_two(x: int) -> int:
    if not isinstance(x, int):  # no diagnostic
        raise TypeError("need an int!!")
    return x + 2


def add_three(x: int) -> int:
    if not isinstance(x, int):  # no diagnostic
        assert False, "unreachable"
    return x + 3


def add_four(x: int) -> int:
    if not isinstance(x, int):  # no diagnostic
        sys.exit(1)
    return x + 4


class Foo:
    def __init__(self, data: int):
        self.data = data

    def __add__(self, other: "Foo"):
        if not isinstance(other, Foo):  # no diagnostic
            return NotImplemented
        return Foo(self.data + other.data)
```

And an exemption is applied for always-true `if` or `elif` statements that are followed by branches
which contain defensive checks:

```py
from typing_extensions import assert_never


def parse_data(data: int | str):
    if isinstance(data, int):
        print("got an int")
    elif isinstance(data, str):  # Always true, but no diagnostic, since
        # the `else` branch following this branch is always terminal.
        # (`assert_never` returns `Never`, indicating that it always raises an exception)
        print("got a str")
    else:
        assert_never(data)


def parse_data_early_return(data: int | str):
    if isinstance(data, int):
        print("got an int")
        return

    # Always true, but no diagnostic, since
    # the suite following this branch is always terminal
    # (every control-flow path following this `if` statement ends in a `raise` statement)
    if isinstance(data, str):
        print("got a str")
        return

    raise AssertionError("unexpected data")
```

Any conditions defined in relation to `sys.version_info`, `sys.platform`, `os.name` or
`typing.TYPE_CHECKING` are also exempted. The rule recursively follows the definitions of names and
attributes across module boundaries to determine if a name or attribute was indirectly defined in
relation to one of these highly special-cased symbols:

```toml
[environment]
python-version = "3.14"
python-platform = "linux"
```

```py
import os
import sys
from typing import TYPE_CHECKING

if sys.version_info >= (3, 14):  # inferred as always true here, but no diagnostic
    pass

if sys.platform == "win32":  # inferred as always false here, but no diagnostic
    pass

LINE_ENDING = "\n" if os.name == "posix" else "\r\n"

if LINE_ENDING == "\n":  # inferred as always true here, but no diagnostic
    pass

if TYPE_CHECKING:  # inferred as always true, but no diagnostic
    pass
```

Conditions involving these constants, or conditions involving values defined in relation to these
constants, can often be inferred as always-true or always-false by ty. Indeed, these conditions
usually *will* be always true or always false across a single invocation run of a Python programme.
Nonetheless, Python code is often written so that it can work on multiple different Python versions
and/or multiple different operating systems, and a condition that is always true on one operating
system might very well be always false on another operating system (for example). Flagging these
conditions as being always true or always false would only add noise: the aim of the rule is to flag
conditions that are *unintentionally* always true or always false.

Lastly, some conditions involving literal integers and booleans in the AST are also exempted:
there's no reason why you'd use a condition like this unless it was intentional.

```py
if True:  # inferred as always true (obviously), but no diagnostic
    pass

if 0:
    pass  # inferred as always false, but no diagnostic
```

**Known issues and workarounds**


This rule can often trigger on code that is not incorrect, but could be written in a clearer way.
For example, the rule will flag this code:

```py
from enum import Enum


class YesOrNo(Enum):
    YES = 1
    NO = 0


def say_yes_or_no(what_to_say: YesOrNo):
    if what_to_say == YesOrNo.YES:
        print("yes")
    elif what_to_say == YesOrNo.NO:  # error: [redundant-condition-strict]
        print("no")
```

This snippet could be written more clearly as this, which would not trigger the rule owing to the
exemptions described in the section above:

```py
def say_yes_or_no(what_to_say: YesOrNo):
    if what_to_say == YesOrNo.YES:
        print("yes")
    else:
        assert what_to_say == YesOrNo.NO
        print("no")
```

or the snippet could also be rewritten as this, which would also be fine according to the rule's
heuristics:

```py
from typing_extensions import assert_never


def say_yes_or_no(what_to_say: YesOrNo):
    if what_to_say == YesOrNo.YES:
        print("yes")
    elif what_to_say == YesOrNo.NO:
        print("no")
    else:
        assert_never(what_to_say)
```

In a similar vein, this rule can often flag `and` or `or` expressions that have operands which are
deliberately always truthy or deliberately always falsy, because the purpose of the operand is to
have some side effect occur. For example:

```py
import random
from typing import Literal


def want_to_go_fishing() -> bool:
    return random.choice([True, False])


def weather_report() -> Literal["rainy", "sunny", "cloudy"]:
    return random.choice(["rainy", "sunny", "cloudy"])


def have_fishing_supplies() -> bool:
    return random.choice([True, False])


def main():
    if (
        want_to_go_fishing()
        and (weather := weather_report())  # error: [redundant-condition-strict]
        and have_fishing_supplies()
    ):
        print(f"The weather is {weather}, let's go fishing")
```

The middle operand in the above `and` expression is always truthy. This might be deliberate, but
even if it is, the function would arguably be clearer if it were written like this instead:

```py
def main():
    if want_to_go_fishing():
        weather = weather_report()
        if have_fishing_supplies():
            print(f"The weather is {weather}, let's go fishing")
```

Lastly, the rule cannot reliably distinguish in all cases comparisons that are intentionally always
true/false from those that are unintentionally always true/false. The rule takes care to avoid
flagging code that uses `if TYPE_CHECKING`, `if sys.version_info < (X, Y)`, `if sys.platform == ...`
and `if os.name == ...`. But it cannot reliably determine that code like this was written the way it
was meant to be:

```py
DEBUGGING = 0

if DEBUGGING:  # error: [redundant-condition-strict]
    print("Doing debugging stuff...")
```

**See also**


- [`truthiness-test-of-callable`](#truthiness-test-of-callable) detects suspicious boolean tests where `Callable`-typed variables
    are tested for their truthiness
- [`truthiness-test-of-iterable`](#truthiness-test-of-iterable) detects suspicious boolean tests where `Iterable`-typed variables
    are tested for their truthiness

**Fix safety**


If the last `elif` condition in an `if` chain is always true, this rule offers one of two fixes:

- If the condition narrows a variable to `Never` when it's false, the fix adds an `else` branch that
    calls `assert_never()` on that variable, importing `assert_never` if needed.
- Otherwise, the fix replaces the `elif` with an `else` branch that starts with an `assert` of the
    original condition.

Both fixes are always marked as unsafe because the new branch fails at runtime if ty's assumptions
about the types are wrong. In addition, Python removes `assert` statements when it runs with `-O`.

**Fix availability**

Some diagnostics from this rule come with a fix. Editors offer these fixes as [quick fixes](../features/language-server.md#code-actions-and-refactorings), but [`ty check --fix`](./cli.md#ty-check--fix) doesn't apply them.

## `redundant-final-classvar`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.18">0.0.18</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22redundant-final-classvar%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1526" target="_blank">View source</a>
</small>


**What it does**


Checks for redundant combinations of the `ClassVar` and `Final` type qualifiers.

**Why is this bad?**


An attribute that is marked `Final` in a class body is implicitly a class variable. Marking it as
`ClassVar` is therefore redundant.

Note that this diagnostic is not emitted for dataclass fields or protocol members, where
`ClassVar[Final[int]]` has a distinct meaning from `Final[int]`.

**Examples**


```python
from typing import ClassVar, Final


class C:
    # redundant
    x: ClassVar[Final[int]] = 1  # error
    # redundant
    y: Final[ClassVar[int]] = 1  # error
```

## `renamed-rule-in-ignore-comment`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.98">0.0.98</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22renamed-rule-in-ignore-comment%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Fsuppression.rs#L61" target="_blank">View source</a>
</small>


**What it does**


Checks for renamed rules in `ty: ignore` and `type: ignore[ty:...]` comments.

**Why is this bad?**


When ty renames a rule, the old name still works in ignore comments. Prefer the current name to keep
ignore comments consistent across your codebase.

**Examples**


If ty renames `old-rule-name` to `new-rule-name`, the automatic fix changes
`# ty: ignore[old-rule-name]` to `# ty: ignore[new-rule-name]`.

**Fix availability**

Every diagnostic from this rule comes with a fix. [`ty check --fix`](./cli.md#ty-check--fix) applies these fixes.

## `shadowed-type-variable`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.20">0.0.20</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22shadowed-type-variable%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1535" target="_blank">View source</a>
</small>


**What it does**


Checks for type variables in nested generic classes or functions that shadow type variables from an
enclosing scope.

**Why is this bad?**


Shadowing type variables makes the code confusing and is disallowed by the typing spec.

**Examples**


```toml
[environment]
python-version = "3.12"
```

```python
class Outer[T]:
    # `T` is already used by `Outer`
    class Inner[T]: ...  # error

    # `T` is already used by `Outer`
    def method[T](self, x: T) -> T:  # error
        return x
```

**References**


- [Typing spec: Generics](https://typing.python.org/en/latest/spec/generics.html#introduction)

## `single-overload`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.100">0.0.100</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22single-overload%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L876" target="_blank">View source</a>
</small>


**What it does**


Checks for functions and methods with only one `@overload` declaration.

**Why is this bad?**


An overload describes one of several ways to call a function. If one signature describes all valid
calls, keep the implementation and remove the overload declaration. In a stub file, keep the
declaration and remove the `@overload` decorator.

**Example**


```py
from typing import overload


# This overload definition can be removed.
@overload
def foo(x: int) -> int: ...  # error: [single-overload]
def foo(x: int) -> int:
    return x
```

**References**


- [Typing specification: Invalid overload definitions](https://typing.python.org/en/latest/spec/overload.html#invalid-overload-definitions)

**Rule history**


- v0.0.102: Changed the default severity from `error` to `warn`.

- v0.0.100: ty used to have a rule called `invalid-overload` that covered [`single-overload`](#single-overload),
    [`missing-overload-implementation`](#missing-overload-implementation), [`inconsistent-overload-implementation`](#inconsistent-overload-implementation),
    [`inconsistent-overload-decorator`](#inconsistent-overload-decorator), and [`misplaced-overload-decorator`](#misplaced-overload-decorator).

    The old `invalid-overload` rule was removed. If you previously had any configuration for
    `invalid-overload` specifically, you should go through the five rules to see if you want to
    configure them in the same way.

## `static-assert-error`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22static-assert-error%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1489" target="_blank">View source</a>
</small>


**What it does**


Makes sure that the argument of `static_assert` is statically known to be true.

**Why is this bad?**


A `static_assert` call represents an explicit request from the user for the type checker to emit an
error if the argument cannot be verified to evaluate to `True` in a boolean context.

**Examples**


```python
from ty_extensions import static_assert

# evaluates to `False`
static_assert(1 + 1 == 3)  # error

# does not have a statically known truthiness
static_assert(int(2.0 * 3.0) == 6)  # error
```

Note that running this example would require the
[`ty-extensions`](https://pypi.org/project/ty-extensions/) package.

## `subclass-of-dataclass-with-order`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.39">0.0.39</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22subclass-of-dataclass-with-order%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1207" target="_blank">View source</a>
</small>


**What it does**


Checks for classes that inherit from a dataclass with `order=True`.

**Why is this bad?**


When a dataclass has `order=True`, comparison methods (`__lt__`, `__le__`, `__gt__`, `__ge__`) are
generated that compare instances as tuples of their fields. These methods raise a `TypeError` at
runtime when comparing instances of different classes in the inheritance hierarchy, even if one is a
subclass of the other.

This violates the [Liskov Substitution Principle][liskov-substitution-principle] because child class
instances cannot be used in all contexts where parent class instances are expected.

**Example**


```python
from dataclasses import dataclass


@dataclass(order=True)
class Parent:
    value: int


class Child(Parent):  # error
    pass


# At runtime, this raises TypeError:
# Child(1) < Parent(2)
```

Consider using [`functools.total_ordering`][total_ordering] instead, which does not have this
limitation.

[liskov-substitution-principle]: https://en.wikipedia.org/wiki/Liskov_substitution_principle
[total_ordering]: https://docs.python.org/3/library/functools.html#functools.total_ordering

## `subclass-of-final-class`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22subclass-of-final-class%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1198" target="_blank">View source</a>
</small>


**What it does**


Checks for classes that subclass final classes.

**Why is this bad?**


Decorating a class with `@final` declares to the type checker that it should not be subclassed.

**Example**


```python
from typing import final


@final
class A: ...


class B(A): ...  # error
```

## `super-call-in-named-tuple-method`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.30">0.0.1-alpha.30</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22super-call-in-named-tuple-method%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1352" target="_blank">View source</a>
</small>


**What it does**


Checks for calls to `super()` inside methods of `NamedTuple` classes.

**Why is this bad?**


Using `super()` in a method of a `NamedTuple` class will raise an exception at runtime.

**Examples**


```python
from typing import NamedTuple


class F(NamedTuple):
    x: int

    def method(self):
        # super() is not supported in methods of NamedTuple classes
        super()  # error
```

**References**


- [Python documentation: super()](https://docs.python.org/3/library/functions.html#super)

## `suspicious-type-is-narrowing`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.106">0.0.106</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22suspicious-type-is-narrowing%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L989" target="_blank">View source</a>
</small>


**What it does**


Checks for `TypeIs[T]` return annotations where `T` can overlap with the declared type of the
parameter being narrowed but is not [assignable to] it.

This is a sibling rule to [`disjoint-type-is-narrowing`](#disjoint-type-is-narrowing), which flags `TypeIs` functions where `T` is
disjoint from the declared type of the parameter being narrowed. Unlike those cases, which are
always useless, the cases caught by this rule can be sound and useful in some situations.
Nonetheless, their usefulness is rare; this rule can often help identify mistakes in your code.

**Why is this bad?**


`TypeIs` allows you to define functions that help ty narrow the type of an object based on a runtime
check. For example:

```python
from typing_extensions import TypeIs


def is_string(value: object) -> TypeIs[str]:
    return isinstance(value, str)


def process(value: int | str) -> None:
    if is_string(value):
        print(value.upper())  # value is a str
    else:
        print(value.bit_length())  # value is an int
```

When a `TypeIs[T]` function returns `True`, ty combines its existing knowledge of the argument's
type with the knowledge that it is also of type `T`. When the function returns `False`, ty can
exclude `T` from the argument's possible types.

For the inputs the function accepts, `TypeIs[T]` promises to return `True` exactly when the argument
is a `T`. Checking that `T` is [assignable to] the parameter type helps catch mistakes in the choice
of `T`. A target that is too broad can be a sign that the annotation describes a different test from
the one the function performs.

**Examples**


`bad.py`:

```python
from collections.abc import Sequence
from typing_extensions import TypeIs, TypeAlias

Selection: TypeAlias = int | list[int] | set[int]


# error: "`Sequence[int]` is not assignable to the declared parameter type `int | list[int] | set[int]`"
def is_collection(value: Selection) -> TypeIs[Sequence[int]]:
    return isinstance(value, (list, set))


def first_three(value: Selection) -> None:
    if is_collection(value):
        # this will raise an exception if `value` is a `set`,
        # but the `TypeIs[Sequence[int]]` annotation tells ty the value is a sequence
        print(value[:3])


first_three({1, 2, 3})  # 💥
```

Lists of integers match both `Selection` and `Sequence[int]`. Tuples of integers also match
`Sequence[int]`, which makes it too broad for `Selection`. The function returns `True` for sets even
though a set is outside the declared narrowed type.

Declare the types for which the function returns `True`. ty can then flag the slice on a set:

`good.py`:

```py
from typing_extensions import TypeIs, TypeAlias

Selection: TypeAlias = int | list[int] | set[int]


# no error: `list[int] | set[int]` is assignable to `int | list[int] | set[int]`
def is_collection(value: Selection) -> TypeIs[list[int] | set[int]]:
    return isinstance(value, (list, set))


def first_three(value: Selection) -> None:
    if is_collection(value):
        # with the corrected `TypeIs` function, ty can now detect the invalid
        # subscription and emit an appropriate error:
        #
        # error: [not-subscriptable] "Cannot subscript object of type `set[int]`"
        print(value[:3])


first_three({1, 2, 3})  # 💥
```

**Rule status**


This rule has [warning severity] by default because violating the assignability restriction does not
necessarily make a narrowing function unsafe.

For example, the following function performs sound narrowing, but is still flagged by this rule:

<!-- fmt:off -->

```python
from typing_extensions import TypeIs


class Foo: ...
class Bar: ...
class Both(Foo, Bar): ...


# Although `Bar` is not assignable to `Foo`, an object can be an instance of both classes.
def is_bar(value: Foo) -> TypeIs[Bar]:  # error: "`Bar` is not assignable to the declared parameter type `Foo`"
    return isinstance(value, Bar)
```

<!-- fmt:on -->

**References**


[Typing specification] rules for `TypeIs` functions.

**Rule history**


- v0.0.1-alpha.11: First reported as part of [`invalid-type-guard-definition`](#invalid-type-guard-definition).
- v0.0.106: Split out from [`invalid-type-guard-definition`](#invalid-type-guard-definition) as a standalone rule.

[assignable to]: https://typing.python.org/en/latest/spec/glossary.html#term-assignable
[typing specification]: https://typing.python.org/en/latest/spec/narrowing.html#typeis
[warning severity]: https://docs.astral.sh/ty/rules/#rule-levels

## `too-many-positional-arguments`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22too-many-positional-arguments%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1334" target="_blank">View source</a>
</small>


**What it does**


Checks for calls that pass more positional arguments than the callable can accept.

**Why is this bad?**


Passing too many positional arguments will raise `TypeError` at runtime.

**Example**


```python
def f(): ...


f("foo")  # error
```

## `truthiness-test-of-callable`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.83">0.0.83</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22truthiness-test-of-callable%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1690" target="_blank">View source</a>
</small>


**What it does**


Detects suspicious truthiness tests of `Callable`-typed values and unions of callable types.

**Why is this bad?**


`Callable`-typed variables are nearly always functions in practice, and functions are always truthy.
If `predicate` is a variable inferred as having a `Callable` type, therefore, a boolean test such as
`if predicate:` is usually not what you want; `if predicate()` (or similar) is usually what was
intended.

**Examples**


```py
from collections.abc import Callable


def announce_if_ready(is_ready: Callable[[], bool]):
    if is_ready:  # error: [truthiness-test-of-callable]
        print("Ready")
```

You probably meant to call the value instead:

```py
def announce_if_ready_fixed(is_ready: Callable[[], bool]):
    if is_ready():  # no diagnostic
        print("Ready")
```

**See also**


- [`redundant-condition`](#redundant-condition) and [`redundant-condition-strict`](#redundant-condition-strict) detect conditions that can be inferred as
    always being truthy or falsy
- [`truthiness-test-of-iterable`](#truthiness-test-of-iterable) detects suspicious boolean tests where `Iterable`-typed variables
    are tested for their truthiness

**Fix safety**


If the callable takes no arguments, this rule's fix calls it by adding `()`, and adds `await` if the
call returns an awaitable. The fix is always marked as unsafe because calling the function runs it,
which changes what the code does at runtime. If the callable takes arguments, ty only suggests a
call without offering a fix.

**Fix availability**

Some diagnostics from this rule come with a fix. Editors offer these fixes as [quick fixes](../features/language-server.md#code-actions-and-refactorings), but [`ty check --fix`](./cli.md#ty-check--fix) doesn't apply them.

## `truthiness-test-of-iterable`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.83">0.0.83</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22truthiness-test-of-iterable%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1700" target="_blank">View source</a>
</small>


**What it does**


Detects boolean conditions where variables typed as `Iterable`, `Iterator`, `Generator` or similar
are tested for their truthiness.

**Why is this bad?**


Testing an `Iterable` object for truthiness strongly suggests that the code expects the object to
evaluate as falsy in a boolean context if it is empty. However, even empty `Iterable` objects can be
truthy if they do not define `__len__` or `__bool__`. The classic example of this is a generator:
unevaluated generators in Python are always truthy, even if they do not yield any elements at
runtime.

**Examples**


```py
from collections.abc import Iterable


def process(items: Iterable[int]):
    if items:  # error: [truthiness-test-of-iterable]
        print("Received items")
    else:
        print("Didn't receive any items")


# prints "Received items", even though the passed-in generator is empty!
process(x for x in range(42) if x > 43)
```

If `process` in the above example does not need to accept generators, one solution is to rewrite the
annotation to use `Collection` instead of `Iterable`. `Collection` mandates that the object passed
in must define `__len__`, making a truthiness test much more likely to be meaningful:

```py
from collections.abc import Collection


def process(items: Collection[int]):
    if items:  # no diagnostic
        print("Received items")
    else:
        print("Didn't receive any items")


# passing in a generator is now rejected:
# error: [invalid-argument-type] "Expected `Collection[int]`, found `GeneratorType[int, None, None]`"
process(x for x in range(42) if x > 43)
```

If the function must also accept generators, another solution can be to collect the iterable into a
tuple or list before testing its length:

```py
def process(items: Iterable[int]):
    collected = tuple(items)
    if collected:  # no diagnostic
        print("Received items")
    else:
        print("Didn't receive any items")


# correctly prints "Didn't receive any items"
process(x for x in range(42) if x > 43)
```

**See also**


- [`redundant-condition`](#redundant-condition) and [`redundant-condition-strict`](#redundant-condition-strict) detect conditions that can be inferred as
    always being truthy or falsy
- [`truthiness-test-of-callable`](#truthiness-test-of-callable) detects suspicious boolean tests where `Callable`-typed variables
    are tested for their truthiness

**Fix safety**


If the iterable's type comes from an `Iterable[...]` annotation in the same file, this rule's fix
changes that annotation to `Collection[...]`, importing `Collection` if needed. The fix is always
marked as unsafe because it narrows the types the annotation accepts: code that passes a generator
or another iterable without `__len__` gets new type errors.

**Fix availability**

Some diagnostics from this rule come with a fix. Editors offer these fixes as [quick fixes](../features/language-server.md#code-actions-and-refactorings), but [`ty check --fix`](./cli.md#ty-check--fix) doesn't apply them.

## `truthiness-test-of-none-union`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'ignore'."><code>ignore</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.85">0.0.85</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22truthiness-test-of-none-union%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1661" target="_blank">View source</a>
</small>


**What it does**


Detects truthiness checks of unions with `None` whose non-`None` part can also be falsy, like an
`if value: ...` check on a value of type `int | None`.

This rule is disabled by default. It can catch mistakes where a valid value is confused with missing
data, but may also flag code that deliberately treats `None` and other falsy values alike.

**Why is this bad?**


`None` is a sentinel often used to indicate the absence of a meaningful value. A variable annotated
as `int | None` can hold an integer or `None`. Since `None` is falsy, testing an object's truthiness
is a common way to check whether a value is present, but this can lead to incorrect behavior. An
object of type `int | None` can still be falsy even if it is an integer, since `0` is falsy. Boolean
tests on objects of type `str | None`, `bytes | None`, or `list | None` have similar pitfalls: an
empty string, bytestring, or list is also falsy in Python.

**Examples**


Consider a function that returns at most a given number of items, or all items if no limit was
provided:

```py
def take(items: list[str], limit: int | None = None) -> list[str]:
    if not limit:  # error: [truthiness-test-of-none-union]
        return items
    return items[:limit]
```

The intention here is that `take(items, 0)` should return no items. But because both `None` and `0`
are falsy, it returns all of them instead. Checking explicitly for `None` fixes the mistake:

```py
def take(items: list[str], limit: int | None = None) -> list[str]:
    if limit is None:
        return items
    return items[:limit]
```

**Known issues and workarounds**


This rule can trigger on conditions that intentionally treat missing and empty values alike. For
example, the following function intentionally treats both `None` and empty lists as equivalent:

```py
def default_preset(presets: list[str] | None) -> str:
    if presets:  # error: [truthiness-test-of-none-union]
        return presets[0]
    return "auto"
```

Replacing the condition with `presets is not None` would introduce an `IndexError` for an empty
list.

Checking that `presets` is a list before testing its truthiness preserves the intended behavior
without triggering the rule:

```py
def default_preset(presets: list[str] | None) -> str:
    if isinstance(presets, list) and presets:
        return presets[0]
    return "auto"
```

**See also**


[`redundant-condition`](#redundant-condition) and [`redundant-condition-strict`](#redundant-condition-strict) detect Boolean conditions that are always
true or always false.

## `type-assertion-failure`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22type-assertion-failure%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1316" target="_blank">View source</a>
</small>


**What it does**


Checks for `assert_type()` and `assert_never()` calls where the actual type is not the same as the
asserted type.

**Why is this bad?**


`assert_type()` allows confirming the inferred type of a certain value.

**Example**


```toml
[environment]
python-version = "3.11"
```

```python
from typing import assert_type


def _(x: int):
    assert_type(x, int)  # fine
    # Actual type does not match asserted type
    assert_type(x, str)  # error
```

## `unavailable-implicit-super-arguments`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22unavailable-implicit-super-arguments%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1343" target="_blank">View source</a>
</small>


**What it does**


Detects invalid `super()` calls where implicit arguments like the enclosing class or first method
argument are unavailable.

**Why is this bad?**


When `super()` is used without arguments, Python tries to find two things: the nearest enclosing
class and the first argument of the immediately enclosing function (typically self or cls). If
either of these is missing, the call will fail at runtime with a `RuntimeError`.

**Examples**


```python
# no enclosing class or function found
super()  # error


def func():
    # no enclosing class or first argument exists
    super()  # error


class A:
    # no enclosing function to provide the first argument
    f = super()  # error

    def method(self):
        def nested():
            # first argument does not exist in this nested function
            super()  # error

        # first argument does not exist in this lambda
        lambda: super()  # error

        # argument is not available in generator expression
        (super() for _ in range(10))  # error

        super()  # okay! both enclosing class and first argument are available
```

**References**


- [Python documentation: super()](https://docs.python.org/3/library/functions.html#super)

## `unbound-type-variable`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.21">0.0.21</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22unbound-type-variable%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1025" target="_blank">View source</a>
</small>


**What it does**


Checks for type variables that are used in a scope where they are not bound to any enclosing generic
context.

**Why is this bad?**


Using a type variable outside of a scope that binds it has no well-defined meaning.

**Examples**


```python
from typing import TypeVar, Generic

T = TypeVar("T")
S = TypeVar("S")

# unbound type variable in module scope
x: T  # error


class C(Generic[T]):
    # S is not in this class's generic context
    x: list[S] = []  # error
```

**References**


- [Typing spec: Scoping rules for type variables](https://typing.python.org/en/latest/spec/generics.html#scoping-rules-for-type-variables)

## `undefined-reveal`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22undefined-reveal%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1361" target="_blank">View source</a>
</small>


**What it does**


Checks for calls to `reveal_type` without importing it.

**Why is this bad?**


Using `reveal_type` without importing it will raise a `NameError` at runtime.

**Examples**


```python
# NameError: name 'reveal_type' is not defined
# error
reveal_type(1)  # revealed: Literal[1]
```

**Fix safety**


This rule's fix imports `reveal_type` from `typing`, or from `typing_extensions` on Python versions
before 3.11 if it's installed. The fix is always marked as unsafe because it changes what the code
does at runtime: without the import, the call raises a `NameError`; with it, the call prints the
type of its argument and continues.

**Fix availability**

Some diagnostics from this rule come with a fix. Editors offer these fixes as [quick fixes](../features/language-server.md#code-actions-and-refactorings), but [`ty check --fix`](./cli.md#ty-check--fix) doesn't apply them.

## `unknown-argument`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22unknown-argument%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1371" target="_blank">View source</a>
</small>


**What it does**


Checks for keyword arguments in calls that don't match any parameter of the callable.

**Why is this bad?**


Providing an unknown keyword argument will raise `TypeError` at runtime.

**Example**


```python
def f(x: int) -> int:
    return x


f(x=1, y=2)  # error
```

<a id="ignore-comment-unknown-rule"></a>

## `unknown-rule-in-ignore-comment`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%28%22unknown-rule-in-ignore-comment%22+OR+%22ignore-comment-unknown-rule%22%29" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Fsuppression.rs#L52" target="_blank">View source</a>
</small>


**What it does**


Checks for `ty: ignore[code]` or `type: ignore[ty:code]` comments where `code` isn't a known lint
rule.

**Why is this bad?**


A `ty: ignore[code]` or a `type: ignore[ty:code]` directive with a `code` that doesn't match any
known rule will not suppress any type errors, and is probably a mistake.

**Examples**


```py
# error
a = 20 / 1  # ty: ignore[division-by-zer]
```

Use instead:

```py
a = 20 / 0  # ty: ignore[division-by-zero]
```

**Rule history**


- v0.0.109: Renamed from [`ignore-comment-unknown-rule`](#ignore-comment-unknown-rule) to [`unknown-rule-in-ignore-comment`](#unknown-rule-in-ignore-comment).

    [`ignore-comment-unknown-rule`](#ignore-comment-unknown-rule) remains as a compatibility alias for this rule.

## `unknown-typed-dict-constructor-key`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.100">0.0.100</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22unknown-typed-dict-constructor-key%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1728" target="_blank">View source</a>
</small>


**What it does**


Reports `TypedDict` constructions where an unknown key is or may be provided.

**Why is this bad?**


An unexpected key in a constructor often means a field name was misspelled. Even an implicitly open
`TypedDict` rejects an explicitly supplied key it does not declare.

**Examples**


```python
from typing_extensions import TypedDict, NotRequired


class Person(TypedDict):
    name: str
    age: NotRequired[int]


# error: "Unknown key "aeg""
carol = Person(name="Carol", aeg=25)  # typo!


# error: "Unknown key "nickname""
bob: Person = {"name": "Robert", "nickname": "Bob", "age": 30}  # unknown key!
```

If a `TypedDict` is declared with `closed=True`, this rule will also flag a string key being passed
to the constructor, as this might introduce an illegal extra item:

```py
import json
from typing_extensions import TypedDict


class NotificationPatch(TypedDict, closed=True, total=False):
    email: bool
    sms: bool


def encode_patch(channel: str, enabled: bool) -> str:
    # error: "Non-literal string key may be unknown"
    payload: NotificationPatch = {channel: enabled}
    return json.dumps(payload)
```

## `unresolved-global`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.15">0.0.1-alpha.15</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22unresolved-global%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1544" target="_blank">View source</a>
</small>


**What it does**


Detects variables declared as `global` in an inner scope that have no explicit bindings or
declarations in the global scope.

**Why is this bad?**


Function bodies with `global` statements can run in any order (or not at all), which makes it hard
for static analysis tools to infer the types of globals without explicit definitions or
declarations.

**Example**


**Assigning without a global-scope declaration**


```python
def f():
    # unresolved global
    global x  # error
    x = 42


def g():
    print(x)  # unresolved reference
```

**Use instead**


**Declare the global**


```python
x: int


def f():
    global x
    x = 42


def g():
    print(x)
```

**Initialize the global**


```python
x: int | None = None


def f():
    global x
    x = 42


def g():
    print(x)
```

## `unresolved-reference`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22unresolved-reference%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1451" target="_blank">View source</a>
</small>


**What it does**


Checks for references to names that are not defined.

**Why is this bad?**


Using an undefined variable will raise a `NameError` at runtime.

**Example**


```python
# NameError: name 'x' is not defined
print(x)  # error
```

**Fix safety**


If the name is a `typing` alias such as `List` that has a builtin equivalent, this rule's fix
replaces it with the builtin, such as `list`. The fix is always marked as unsafe because ty can't
be sure that's the name you meant, and the fixed code no longer raises a `NameError` at runtime.

**Fix availability**

Some diagnostics from this rule come with a fix. Editors offer these fixes as [quick fixes](../features/language-server.md#code-actions-and-refactorings), but [`ty check --fix`](./cli.md#ty-check--fix) doesn't apply them.

## `unsound-assignment`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'ignore'."><code>ignore</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.74">0.0.74</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22unsound-assignment%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L608" target="_blank">View source</a>
</small>


**What it does**


Detects variable assignments that unsoundly assign a type that is not a [subtype] of a variable's
declared type.

This rule is a stricter version of [`invalid-assignment`](#invalid-assignment). Whereas that rule also flags assignments to
attributes and subscripts, however, this rule is only applied to variable assignments.

This rule has no effect on stub files.

**Why is this bad?**


By default, type checkers consider an assignment valid if the inferred type of the assigned value is
[assignable] to the target's declared type. However, this makes it easy for incorrect types to
percolate through your code unexpectedly due to a single expression being inferred as `Any`. This
can easily lead to runtime errors that are not caught by the type checker:

```py
from typing import Any


def returns_any() -> Any:
    return "not an integer"


# error: "Unsound assignment: `Any` is not a subtype of `int`"
my_integer: int = returns_any()

# Fails at runtime, even though the type checker infers both operands as being of type `int`!
my_integer + 42
```

This rule treats ["fully static"][fully-static] declared types as "typed boundaries" for your code.
With this rule enabled, ty would emit an error on the `my_integer: int = returns_any()` assignment,
since the `returns_any()` call is inferred as having type `Any`, and `Any` is not a subtype of
`int`. This helps prevent the unsoundness from spreading far from its original source (in this case,
the return type of the `returns_any` function).

Note that this rule is only applied to assignments where the declared type is
[fully static][fully-static]. It will not trigger if `Any` or `Unknown` appear anywhere in the
declared type, either implicitly or explicitly:

```py
from typing import Any


def returns_any() -> Any:
    return "not an integer"


explicitly_dynamic: Any = returns_any()  # no error
also_dynamic: list[Any] = returns_any()  # no error

# no `unsound-assignment` error, since `list` is implicitly the same as `list[Unknown]`
# (which is what the `missing-type-argument` error is complaining about)
#
# error: [missing-type-argument]
implicitly_dynamic: list = returns_any()
```

This rule works especially well when combined with ty's [`missing-type-argument`](#missing-type-argument) rule.

**Examples**


```py
from typing import Any


def returns_any() -> Any:
    return 42


# error: "Unsound assignment: `Any` is not a subtype of `int`"
my_integer: int = returns_any()

another_integer: int

# error: "Unsound assignment: `Any` is not a subtype of `int`"
another_integer = returns_any()
```

Narrow the value before assigning it to fix the diagnostics:

```py
from typing import Any


def returns_any() -> Any:
    return 42


value = returns_any()
assert isinstance(value, int)
my_integer: int = value  # no error: `Any & int` is a subtype of `int`
```

**Default level**


This rule is disabled by default. It is intended for advanced users wanting additional soundness
checks from their type checker, not for users who have just started to use type checkers on their
Python code.

**See also**


- [`unsound-return`](#unsound-return) is a similar rule that triggers on unsound `return` statements rather than
    unsound assignments
- [`unsound-yield`](#unsound-yield) is a similar rule that triggers on unsound `yield` expressions rather than unsound
    assignments

[assignable]: https://typing.python.org/en/latest/spec/glossary.html#term-assignable
[fully-static]: https://typing.python.org/en/latest/spec/glossary.html#term-fully-static-type
[subtype]: https://typing.python.org/en/latest/spec/glossary.html#term-subtype

<a id="unsound-return-statement"></a>

## `unsound-return`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'ignore'."><code>ignore</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.70">0.0.70</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%28%22unsound-return%22+OR+%22unsound-return-statement%22%29" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L563" target="_blank">View source</a>
</small>


**What it does**


Detects `return` statements that unsoundly return a type that is not a [subtype] of the function's
annotated return type.

This lint is a stricter version of [`invalid-explicit-return`](#invalid-explicit-return).

**Why is this bad?**


By default, type checkers consider a `return` statement valid if the inferred type of the object
being returned is [assignable] to the annotated return type of the function it's in. However, this
makes it easy for incorrect types to percolate through your code unexpectedly due to a single
expression being inferred as `Any`. This can easily lead to runtime errors that are not caught by
the type checker:

```py
from typing import Any


def returns_any() -> Any:
    return "foo"


def returns_int() -> int:
    # error: "Unsound return statement: `Any` is not a subtype of `int`"
    return returns_any()


# fails at runtime, even though the type checker infers both operands as being of type `int`!
returns_int() + 42
```

This rule allows you to use ["fully static"][fully-static] return types as "typed boundaries" for
your code. With this rule enabled, ty would emit an error on the `return returns_any()` statement in
`returns_int`, since the `returns_any()` call is inferred as having type `Any`, and `Any` is not a
subtype of `int`. This helps prevent the unsoundness from spreading far from its original source (in
this case, the return type of the `returns_any` function).

Note that this rule is only applied to functions annotated as returning [fully static][fully-static]
types. It will not trigger if `Any` or `Unknown` appear anywhere in your return type, either
implicitly or explicitly:

```py
from typing import Any


def returns_any() -> Any:
    return "foo"


# error: [missing-type-argument]
def returns_unparameterized_tuple() -> tuple:
    # no error, since the return type is implicitly `tuple[Unknown, ...]`
    # (which is what the `missing-type-argument` error is complaining about on the line above!)
    return returns_any()


def returns_list_of_any() -> list[Any]:
    # no error, since the return type is explicitly `list[Any]`
    return returns_any()
```

This rule works especially well when combined with ty's [`missing-type-argument`](#missing-type-argument) and
[`unsound-assignment`](#unsound-assignment) rules, as well as the Ruff rules [`ANN201`][ann201], [`ANN202`][ann202],
[`ANN204`][ann204], [`ANN205`][ann205], and [`ANN206`][ann206]. Enabling all these rules at once
effectively makes it much less likely that a `return` statement can lead to unsoundness "leaking"
out of a function unless that function has been *explicitly* annotated with a dynamic type in some
way (`-> Any` or `-> tuple[Any]`, for example).

This rule is analogous to mypy's [`no-any-return`][no-any-return] error code, which is enabled by
mypy’s [`--strict`][mypy-strict] mode and can also be enabled on its own using mypy’s
[`--warn-return-any`][warn-return-any] option.

**Examples**


```py
from typing import Any


def returns_any() -> Any:
    return 42


def returns_int() -> int:
    # error: "Unsound return statement: `Any` is not a subtype of `int`"
    return returns_any()
```

Narrow the type to a subtype of `int` to fix the diagnostic:

```py
from typing import Any
from typing_extensions import reveal_type


def returns_any() -> Any:
    return 42


def returns_int() -> int:
    my_int = returns_any()
    assert isinstance(my_int, int)
    reveal_type(my_int)  # revealed: Any & int
    return my_int  # no error: `Any & int` is a subtype of `int`
```

**Default level**


This rule is disabled by default. It is intended for advanced users wanting additional soundness
checks from their type checker, not for users who have just started to use type checkers on their
Python code.

**See also**


- [`unsound-yield`](#unsound-yield) is a similar rule that triggers on unsound `yield` expressions rather than unsound
    `return` statements
- [`unsound-assignment`](#unsound-assignment) is a similar rule that triggers on unsound assignments

**Rule history**


- v0.0.70: Added as [`unsound-return-statement`](#unsound-return-statement).
- v0.0.102: Renamed to [`unsound-return`](#unsound-return). [`unsound-return-statement`](#unsound-return-statement) remains as a compatibility alias
    for this rule.

[ann201]: https://docs.astral.sh/ruff/rules/missing-return-annotation-for-public-function/
[ann202]: https://docs.astral.sh/ruff/rules/missing-return-annotation-for-private-function/
[ann204]: https://docs.astral.sh/ruff/rules/missing-return-annotation-for-special-method/
[ann205]: https://docs.astral.sh/ruff/rules/missing-return-annotation-for-static-method/
[ann206]: https://docs.astral.sh/ruff/rules/missing-return-annotation-for-class-method/
[assignable]: https://typing.python.org/en/latest/spec/glossary.html#term-assignable
[fully-static]: https://typing.python.org/en/latest/spec/glossary.html#term-fully-static-type
[mypy-strict]: https://mypy.readthedocs.io/en/stable/command_line.html#cmdoption-mypy-strict
[no-any-return]: https://mypy.readthedocs.io/en/stable/error_code_list2.html#code-no-any-return
[subtype]: https://typing.python.org/en/latest/spec/glossary.html#term-subtype
[warn-return-any]: https://mypy.readthedocs.io/en/stable/command_line.html#cmdoption-mypy-warn-return-any

## `unsound-yield`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'ignore'."><code>ignore</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.70">0.0.70</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22unsound-yield%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L581" target="_blank">View source</a>
</small>


**What it does**


Detects `yield` and `yield from` expressions that unsoundly yield a type that is not a [subtype] of
the generator function's annotated yield type.

This lint is a stricter version of [`invalid-yield`](#invalid-yield).

**Why is this bad?**


By default, type checkers consider a yielded value valid if its inferred type is [assignable] to the
generator's annotated yield type. However, this makes it easy for incorrect types to percolate
through your code unexpectedly due to a single expression being inferred as `Any`. This can easily
lead to runtime errors that are not caught by the type checker:

```py
from typing import Any, Generator


def returns_any() -> Any:
    return "not an integer"


def integers() -> Generator[int]:
    # error: "Unsound `yield`: `Any` is not a subtype of `int`"
    yield returns_any()


# Fails at runtime, even though the type checker infers `integers` as yielding only `int`s!
sum(integers())
```

This rule treats ["fully static"][fully-static] yield types as "typed boundaries" for your code.
With this rule enabled, ty would emit an error on the `yield returns_any()` statement in `integers`,
since the `returns_any()` call is inferred as having type `Any`, and `Any` is not a subtype of
`int`. This helps prevent the unsoundness from spreading far from its original source (in this case,
the return type of the `returns_any` function).

Note that this rule is only applied to functions annotated as yielding [fully static][fully-static]
types. It will not trigger if `Any` or `Unknown` appear anywhere in your function's yield type,
either implicitly or explicitly. It will still trigger on functions that have non-fully-static send
and/or return types, however:

```py
from typing import Any, Generator


def returns_any() -> Any:
    return "not an integer"


def dynamic_yield_type() -> Generator[Any]:
    # no error
    yield returns_any()


def static_yield_type() -> Generator[int, Any, Any]:
    # error: "Unsound `yield`: `Any` is not a subtype of `int`"
    yield returns_any()
```

This rule works especially well when combined with ty's [`missing-type-argument`](#missing-type-argument) and
[`unsound-assignment`](#unsound-assignment) rules, as well as the Ruff rules [`ANN201`][ann201], [`ANN202`][ann202],
[`ANN204`][ann204], [`ANN205`][ann205], and [`ANN206`][ann206]. Enabling all these rules at once
effectively makes it much less likely that a `yield` expression can lead to unsoundness "leaking"
out of a function unless that function has been *explicitly* annotated with a dynamic type in some
way (`-> Generator[Any]` or `-> Generator[tuple[Any]]`, for example).

**Examples**


```py
from typing import Any, Iterator


def returns_any() -> Any:
    return "foo"


def any_iterator() -> Iterator[Any]:
    yield "foo"


def integers() -> Iterator[int]:
    # error: "Unsound `yield`: `Any` is not a subtype of `int`"
    yield returns_any()
    # error: "Unsound `yield from`: `Any` is not a subtype of `int`"
    yield from any_iterator()
```

Narrow the value before yielding it to fix the diagnostics:

```py
from typing import Any, Iterator


def returns_any() -> Any:
    return 42


def any_iterator() -> Iterator[Any]:
    yield "foo"


def integers() -> Iterator[int]:
    value = returns_any()
    assert isinstance(value, int)
    yield value

    for value in any_iterator():
        assert isinstance(value, int)
        yield value
```

**Default level**


This rule is disabled by default. It is intended for users who want stricter soundness checks at
generator boundaries.

**See also**


- [`unsound-return`](#unsound-return) is a similar rule that triggers on unsound `return` statements rather than
    unsound `yield` expressions
- [`unsound-assignment`](#unsound-assignment) is a similar rule that triggers on unsound assignments

[ann201]: https://docs.astral.sh/ruff/rules/missing-return-annotation-for-public-function/
[ann202]: https://docs.astral.sh/ruff/rules/missing-return-annotation-for-private-function/
[ann204]: https://docs.astral.sh/ruff/rules/missing-return-annotation-for-special-method/
[ann205]: https://docs.astral.sh/ruff/rules/missing-return-annotation-for-static-method/
[ann206]: https://docs.astral.sh/ruff/rules/missing-return-annotation-for-class-method/
[assignable]: https://typing.python.org/en/latest/spec/glossary.html#term-assignable
[fully-static]: https://typing.python.org/en/latest/spec/glossary.html#term-fully-static-type
[subtype]: https://typing.python.org/en/latest/spec/glossary.html#term-subtype

## `unsupported-base`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.7">0.0.1-alpha.7</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22unsupported-base%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L635" target="_blank">View source</a>
</small>


**What it does**


Checks for class definitions that have bases which are unsupported by ty.

**Why is this bad?**


If a class has a base that is an instance of a complex type such as a union type, ty will not be
able to resolve the [method resolution order] (MRO) for the class. This will lead to an inferior
understanding of your codebase and unpredictable type-checking behavior.

**Examples**


```python
import datetime


class A: ...


class B: ...


if datetime.date.today().weekday() != 6:
    C = A
else:
    C = B


class D(C): ...  # error: [unsupported-base]
```

[method resolution order]: https://docs.python.org/3/glossary.html#term-method-resolution-order

## `unsupported-bool-conversion`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22unsupported-bool-conversion%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1144" target="_blank">View source</a>
</small>


**What it does**


Checks for bool conversions where the object doesn't correctly implement `__bool__`.

**Why is this bad?**


If an exception is raised when you attempt to evaluate the truthiness of an object, using the object
in a boolean context will fail at runtime.

**Examples**


```python
class NotBoolable:
    __bool__ = None

    def __lt__(self, other: object) -> "NotBoolable":
        return self


b1 = NotBoolable()
b2 = NotBoolable()

# exception raised here
if b1:  # error
    pass

# exception raised here
b1 and b2  # error
# exception raised here
not b1  # error

# A chained comparison converts the result of `b1 < b2` to bool.
# exception raised here
b1 < b2 < b1  # error
```

## `unsupported-dynamic-base`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'ignore'."><code>ignore</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.12">0.0.12</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22unsupported-dynamic-base%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L644" target="_blank">View source</a>
</small>


**What it does**


Checks for dynamic class definitions (using `type()`) that have bases which are unsupported by ty.

This is equivalent to [`unsupported-base`](#unsupported-base) but applies to classes created via `type()` rather than
`class` statements.

**Why is this bad?**


If a dynamically created class has a base that is an unsupported type such as `type[T]`, ty will not
be able to resolve the [method resolution order] (MRO) for the class. This may lead to an inferior
understanding of your codebase and unpredictable type-checking behavior.

**Default level**


This rule is disabled by default because it will not cause a runtime error, and may be noisy on
codebases that use `type()` in highly dynamic ways.

**Examples**


```python
class Base: ...


def factory(base: type[Base]) -> type:
    # `base` can be `Base` or a subclass of `Base`
    return type("Dynamic", (base,), {})  # error: [unsupported-dynamic-base]
```

[method resolution order]: https://docs.python.org/3/glossary.html#term-method-resolution-order

## `unsupported-operator`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22unsupported-operator%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1461" target="_blank">View source</a>
</small>


**What it does**


Checks for binary expressions, comparisons, and unary expressions where the operands don't support
the operator.

**Why is this bad?**


Attempting to use an unsupported operator will raise a `TypeError` at runtime.

**Examples**


```python
class A: ...


# TypeError: unsupported operand type(s) for +: 'A' and 'A'
A() + A()  # error
```

## `unused-awaitable`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.21">0.0.21</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22unused-awaitable%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1470" target="_blank">View source</a>
</small>


**What it does**


Checks for coroutines that are used as expression statements without being awaited.

**Why is this bad?**


Calling an `async def` function returns a coroutine object. If the coroutine is never awaited, the
body of the async function will never execute, which is almost always a bug. Python emits a
`RuntimeWarning: coroutine was never awaited` at runtime in this case.

**Examples**


```python
async def fetch_data() -> str:
    return "data"


async def main() -> None:
    # Warning: coroutine is not awaited
    fetch_data()  # error
    await fetch_data()  # OK
```

**Fix safety**


This rule's fix adds `await` before the expression, adding parentheses where needed. The fix is
always marked as unsafe because awaiting the object runs it, which changes what the code does at
runtime.

**Fix availability**

Some diagnostics from this rule come with a fix. Editors offer these fixes as [quick fixes](../features/language-server.md#code-actions-and-refactorings), but [`ty check --fix`](./cli.md#ty-check--fix) doesn't apply them.

## `unused-ignore-comment`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22unused-ignore-comment%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Fsuppression.rs#L32" target="_blank">View source</a>
</small>


**What it does**


Checks for `ty: ignore` directives that are no longer applicable.

**Why is this bad?**


A `ty: ignore` directive that no longer matches any diagnostic violations is likely included by
mistake, and should be removed to avoid confusion.

**Examples**


```py
# error
a = 20 / 2  # ty: ignore[division-by-zero]
```

Use instead:

```py
a = 20 / 2
```

**Fix safety**


This rule's fix removes the unused suppression comment, or only its unused rule codes. The fix is
usually safe. It's marked as unsafe when the suppression comment is on its own line and another
comment follows it on the same line, as in `# ty: ignore[invalid-assignment]  # fmt: off`, because
removing the suppression would make the following comment an own-line comment, which can change how
other tools interpret it.

**Fix availability**

Every diagnostic from this rule comes with a fix. [`ty check --fix`](./cli.md#ty-check--fix) applies some of these fixes. Editors offer all of them as [quick fixes](../features/language-server.md#code-actions-and-refactorings).

## `unused-type-ignore-comment`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.15">0.0.15</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22unused-type-ignore-comment%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Fsuppression.rs#L42" target="_blank">View source</a>
</small>


**What it does**


Checks for `type: ignore` directives that are no longer applicable.

**Why is this bad?**


A `type: ignore` directive that no longer matches any diagnostic violations is likely included by
mistake, and should be removed to avoid confusion.

**Examples**


```py
# error
a = 20 / 2  # type: ignore
```

Use instead:

```py
a = 20 / 2
```

**Options**


This rule is skipped if
[`analysis.respect-type-ignore-comments`](https://docs.astral.sh/ty/reference/configuration/#respect-type-ignore-comments)
is set to `false`.

**Fix safety**


This rule's fix removes the unused suppression comment, or only its unused rule codes. The fix is
usually safe. It's marked as unsafe when the suppression comment is on its own line and another
comment follows it on the same line, as in `# type: ignore  # fmt: off`, because
removing the suppression would make the following comment an own-line comment, which can change how
other tools interpret it.

**Fix availability**

Every diagnostic from this rule comes with a fix. [`ty check --fix`](./cli.md#ty-check--fix) applies some of these fixes. Editors offer all of them as [quick fixes](../features/language-server.md#code-actions-and-refactorings).

## `useless-overload-body`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'warn'."><code>warn</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.22">0.0.1-alpha.22</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22useless-overload-body%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L885" target="_blank">View source</a>
</small>


**What it does**


Checks for various `@overload`-decorated functions that have non-stub bodies.

**Why is this bad?**


Functions decorated with `@overload` are ignored at runtime; they are overridden by the
implementation function that follows the series of overloads. While it is not illegal to provide a
body for an `@overload`-decorated function, it may indicate a misunderstanding of how the
`@overload` decorator works.

**Example**


```toml
[environment]
python-version = "3.11"
```

```py
from typing import overload


@overload
def foo(x: int) -> int:
    # will never be executed
    return x + 1  # error


@overload
def foo(x: str) -> str:
    # will never be executed
    return "Oh no, got a string"  # error


def foo(x: int | str) -> int | str:
    raise Exception("unexpected type encountered")
```

Use instead:

```py
from typing import assert_never, overload


@overload
def foo(x: int) -> int: ...


@overload
def foo(x: str) -> str: ...


def foo(x: int | str) -> int | str:
    if isinstance(x, int):
        return x + 1
    elif isinstance(x, str):
        return "Oh no, got a string"
    else:
        assert_never(x)
```

**References**


- [Python documentation: `@overload`](https://docs.python.org/3/library/typing.html#typing.overload)

## `zero-stepsize-in-slice`

<small>
Default level: <a href="../../rules#rule-levels" title="This lint has a default level of 'error'."><code>error</code></a> ·
Added in <a href="https://github.com/astral-sh/ty/releases/tag/0.0.1-alpha.1">0.0.1-alpha.1</a> ·
<a href="https://github.com/astral-sh/ty/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20%22zero-stepsize-in-slice%22" target="_blank">Related issues</a> ·
<a href="https://github.com/astral-sh/ruff/blob/main/crates%2Fty_python_semantic%2Fsrc%2Ftypes%2Fdiagnostic.rs#L1480" target="_blank">View source</a>
</small>


**What it does**


Checks for a step size of zero in slices when the operation is known to fail.

**Why is this bad?**


Python's built-in sequence types raise a `ValueError` when sliced with a step size of zero.

**Known problems**


This check is not exhaustive. It reports zero-step slices for certain built-in sequence types where
the operation is known to fail. A custom `__getitem__` implementation can accept or reject such a
slice, so ty cannot detect every runtime failure.

**Examples**


```python
values = list(range(10))
# ValueError: slice step cannot be zero
values[1:10:0]  # error

tuple_values = (1, 2, 3)
# ValueError: slice step cannot be zero
tuple_values[1:10:0]  # error
```

## Removed rules

### `invalid-overload`

Removed in [0.0.100](https://github.com/astral-sh/ty/releases/tag/0.0.100).

**Why was this rule removed?**

This rule has been split into multiple focussed rules with different severities.

Use [`single-overload`](#single-overload), [`inconsistent-overload-decorator`](#inconsistent-overload-decorator), [`misplaced-overload-decorator`](#misplaced-overload-decorator),
[`missing-overload-implementation`](#missing-overload-implementation), and/or [`inconsistent-overload-implementation`](#inconsistent-overload-implementation) instead.

### `invalid-type-guard-call`

Removed in [0.0.60](https://github.com/astral-sh/ty/releases/tag/0.0.60).

**Why was this rule removed?**

Type guard calls without a narrowing target are valid and have no narrowing effect.

**What it did**


Checked for type guard function calls without a valid target.

**Examples**


```toml
[environment]
python-version = "3.13"
```

```python
from typing import TypeIs


def is_int(value: object = object()) -> TypeIs[int]:
    return isinstance(value, int)


# no positional narrowing target
is_int()  # error

# narrowing target passed by keyword
is_int(value=1)  # error
```

### `mismatched-type-name`

Removed in [0.0.108](https://github.com/astral-sh/ty/releases/tag/0.0.108).

**Why was this rule removed?**

This rule has been split into a separate rule for each kind of type.

Use [`mismatched-enum-name`](#mismatched-enum-name), [`mismatched-namedtuple-name`](#mismatched-namedtuple-name), [`mismatched-newtype-name`](#mismatched-newtype-name),
[`mismatched-paramspec-name`](#mismatched-paramspec-name), [`mismatched-type-alias-name`](#mismatched-type-alias-name), [`mismatched-typeddict-name`](#mismatched-typeddict-name),
[`mismatched-typevar-name`](#mismatched-typevar-name), and/or [`mismatched-typevartuple-name`](#mismatched-typevartuple-name) instead.

