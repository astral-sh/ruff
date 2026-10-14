# Generic callables: PEP 695 syntax

```toml
[environment]
python-version = "3.12"
```

## Callables can be generic

Many items that are callable can also be generic. Generic functions are the most obvious example:

```py
from typing import Callable, Never
from ty_extensions._internal import generic_context

def identity[T](t: T) -> T:
    return t

# revealed: ty_extensions._internal.GenericContext[T@identity]
reveal_type(generic_context(identity))
# revealed: Literal[1]
reveal_type(identity(1))

def identity2[**P, T](c: Callable[P, T]) -> Callable[P, T]:
    return c

# revealed: ty_extensions._internal.GenericContext[P@identity2, T@identity2]
reveal_type(generic_context(identity2))
# revealed: [T](t: T) -> T
reveal_type(identity2(identity))

def empty[U: Never]() -> list[U]:
    return []

reveal_type([identity, empty])  # revealed: list[([T](t: T) -> T) | ([U]() -> list[U])]
reveal_type(identity2(empty)())  # revealed: list[Never]

class CallableInstance:
    def __call__(self, value: int, /) -> str:
        return str(value)

# revealed: (value: int, /) -> str
reveal_type(identity2(CallableInstance()))
```

Generic classes are another example, since you invoke the class to instantiate it:

```py
class C[T]:
    t: T  # invariant

    def __init__(self, t: T) -> None: ...

# revealed: ty_extensions._internal.GenericContext[T@C]
reveal_type(generic_context(C))
# revealed: C[int]
reveal_type(C(1))
```

Explicit generic receiver annotations constrain a bound method's callable type:

```py
from typing import Callable

class GenericReceiver:
    def method[T](self: T, value: T) -> T:
        return self

receiver = GenericReceiver()

# Binding adds `GenericReceiver <= T`. `T = object` satisfies that constraint, but `T = int` does
# not.
accepts_object: Callable[[object], object] = receiver.method
accepts_int: Callable[[int], int] = receiver.method  # error: [invalid-assignment]
```

The receiver must also satisfy a method type variable's declared bound or constraints:

```py
from typing import Callable

class InvalidBoundedReceiver:
    def method[T: int](self: T) -> None: ...

class ValidBoundedReceiver(int):
    def method[T: int](self: T) -> None: ...

class InvalidConstrainedReceiver:
    def method[T: (int, str)](self: T) -> None: ...

class ValidConstrainedReceiver(str):
    def method[T: (int, str)](self: T) -> None: ...

type ReceiverAlias[T] = T

class InvalidAliasedBoundedReceiver:
    def method[T: int](self: ReceiverAlias[T]) -> None: ...

class InvalidNestedBoundedReceiver(list[str]):
    def method[T: int](self: list[T]) -> None: ...

class InvalidUnionConstrainedReceiver:
    def method[T: (int, str)](self: T | None) -> None: ...

invalid_bound: Callable[[], None] = InvalidBoundedReceiver().method  # error: [invalid-assignment]
valid_bound: Callable[[], None] = ValidBoundedReceiver().method

invalid_constraints: Callable[[], None] = InvalidConstrainedReceiver().method  # error: [invalid-assignment]
valid_constraints: Callable[[], None] = ValidConstrainedReceiver().method

invalid_aliased_bound: Callable[[], None] = InvalidAliasedBoundedReceiver().method  # error: [invalid-assignment]

invalid_nested_bound: Callable[[], None] = InvalidNestedBoundedReceiver().method  # error: [invalid-assignment]
invalid_union_constraints: Callable[[], None] = InvalidUnionConstrainedReceiver().method  # error: [invalid-assignment]
```

When we coerce a generic callable into a `Callable` type, it remembers that it is generic:

```py
from ty_extensions._internal import into_regular_callable

# revealed: [T](t: T) -> T
reveal_type(into_regular_callable(identity))
# revealed: ty_extensions._internal.GenericContext[T@identity]
reveal_type(generic_context(into_regular_callable(identity)))
# revealed: Literal[1]
reveal_type(into_regular_callable(identity)(1))

# revealed: [**P, T](c: (**P) -> T) -> ((**P) -> T)
reveal_type(into_regular_callable(identity2))
# revealed: ty_extensions._internal.GenericContext[P@identity2, T@identity2]
reveal_type(generic_context(into_regular_callable(identity2)))
# revealed: [T](t: T) -> T
reveal_type(into_regular_callable(identity2)(identity))

# revealed: [T](t: T) -> C[T]
reveal_type(into_regular_callable(C))
# revealed: ty_extensions._internal.GenericContext[T@C]
reveal_type(generic_context(into_regular_callable(C)))
# revealed: C[int]
reveal_type(into_regular_callable(C)(1))
```

## Constructor callbacks with receiver-specific overloads

In the below example, the applicable `__new__` overload for `Factory[int]` returns a `Factory[int]`,
so construction also calls `__init__`. Callback compatibility therefore requires its `int` argument.
The overload that returns `str` applies only to `Factory[str]` and cannot bypass this requirement.

```py
from __future__ import annotations
from typing import Callable, overload

class Factory[T]:
    value: T

    @overload
    def __new__(cls: type[Factory[int]], *args: object) -> Factory[int]: ...
    @overload
    def __new__(cls: type[Factory[str]], *args: object) -> str: ...
    def __new__(cls, *args: object) -> Factory[int] | str:
        raise NotImplementedError

    def __init__(self, value: int) -> None: ...

valid: Callable[[int], Factory[int]] = Factory[int]
missing_argument: Callable[[], Factory[int]] = Factory[int]  # error: [invalid-assignment]
wrong_argument: Callable[[str], Factory[int]] = Factory[int]  # error: [invalid-assignment]
```

## Generic `__iter__` methods with explicit receivers

Binding `__iter__` to an `Unpacker[Iterable[int]]` infers `S` as `int` from the explicit
`self: Unpacker[Iterable[S]]` annotation. Calls to `list()` and `iter()` preserve this element type,
just as `tuple()` and `for` loops do.

Regression test for <https://github.com/astral-sh/ty/issues/3598>.

```py
from collections.abc import Iterable, Iterator

class Unpacker[T: Iterable[object]]:
    def __init__(self, it: T, /) -> None:
        self._it = it
    def __iter__[S](self: "Unpacker[Iterable[S]]") -> Iterator[S]:
        return iter(self._it)

def integers() -> Unpacker[Iterable[int]]:
    return Unpacker([1, 2, 3])

reveal_type(tuple(integers()))  # revealed: tuple[int, ...]
for x in integers():
    reveal_type(x)  # revealed: int
reveal_type(list(integers()))  # revealed: list[int]
reveal_type(iter(integers()))  # revealed: Iterator[int]
```

## Naming a generic `Callable`: type aliases

The easiest way to refer to a generic `Callable` type directly is via a type alias:

```py
from typing import Callable
from ty_extensions._internal import generic_context

type IdentityCallable[T] = Callable[[T], T]

def decorator_factory[T]() -> IdentityCallable[T]:
    def decorator[T](fn: T) -> T:
        return fn
    # revealed: ty_extensions._internal.GenericContext[T@decorator]
    reveal_type(generic_context(decorator))

    return decorator

# Note that `decorator_factory` returns a generic callable, but is not itself generic!
# revealed: None
reveal_type(generic_context(decorator_factory))

# revealed: [T'return](T'return, /) -> T'return
reveal_type(decorator_factory())
# revealed: ty_extensions._internal.GenericContext[T'return@decorator_factory]
reveal_type(generic_context(decorator_factory()))
# revealed: Literal[1]
reveal_type(decorator_factory()(1))
```

## Naming a generic `Callable` with paramspecs: type aliases

The same pattern holds if the callable involves a paramspec.

```py
from typing import Callable
from ty_extensions._internal import generic_context

type IdentityCallable[**P, T] = Callable[[Callable[P, T]], Callable[P, T]]

def decorator_factory[**P, T]() -> IdentityCallable[P, T]:
    def decorator[**P, T](fn: Callable[P, T]) -> Callable[P, T]:
        return fn
    # revealed: ty_extensions._internal.GenericContext[P@decorator, T@decorator]
    reveal_type(generic_context(decorator))

    return decorator

# Note that `decorator_factory` returns a generic callable, but is not itself generic!
# revealed: None
reveal_type(generic_context(decorator_factory))

def identity[T](t: T) -> T:
    return t

# revealed: [**P'return, T'return]((**P'return) -> T'return, /) -> ((**P'return) -> T'return)
reveal_type(decorator_factory())
# revealed: ty_extensions._internal.GenericContext[P'return@decorator_factory, T'return@decorator_factory]
reveal_type(generic_context(decorator_factory()))
# revealed: [T](t: T) -> T
reveal_type(decorator_factory()(identity))
# revealed: Literal[1]
reveal_type(decorator_factory()(identity)(1))
```

## Naming a generic `Callable`: function return values

You can also return a generic `Callable` from a function. If a typevar _only_ appears inside of
`Callable`, and _only_ in return type position, then we treat the callable as generic, not the
function, just like above.

NOTE: This is one place where the PEP-695 syntax is misleading! It _looks_ like `decorator_factory`
is generic, since it contains a `[T]` binding context. However, we still notice that the only _use_
of `T` in the signature is in the return type, inside of a `Callable` — and so it is the returned
callable that is generic, not the function.

```py
from typing import Callable
from ty_extensions._internal import generic_context

def decorator_factory[T]() -> Callable[[T], T]:
    def decorator[T](fn: T) -> T:
        return fn
    # revealed: ty_extensions._internal.GenericContext[T@decorator]
    reveal_type(generic_context(decorator))

    return decorator

# Note that `decorator_factory` returns a generic callable, but is not itself generic!
# revealed: None
reveal_type(generic_context(decorator_factory))

# revealed: [T'return](T'return, /) -> T'return
reveal_type(decorator_factory())
# revealed: ty_extensions._internal.GenericContext[T'return@decorator_factory]
reveal_type(generic_context(decorator_factory()))
# revealed: Literal[1]
reveal_type(decorator_factory()(1))
```

If the typevar also appears in a parameter, it is the function that is generic, and the returned
`Callable` is not:

```py
def outside_callable[T](t: T) -> Callable[[T], T]:
    raise NotImplementedError

# revealed: ty_extensions._internal.GenericContext[T@outside_callable]
reveal_type(generic_context(outside_callable))

# revealed: (int, /) -> int
reveal_type(outside_callable(1))
# revealed: None
reveal_type(generic_context(outside_callable(1)))
# error: [invalid-argument-type]
outside_callable(1)("string")
```

A type variable in an alias object's arguments also belongs to the factory, even if the alias value
never uses that argument.

```py
from ty_extensions._internal import TypeOf

type Tag[A] = int

def tagged_factory[T](tag: TypeOf[Tag[T]]) -> Callable[[T], T]:
    return lambda value: value

# revealed: ty_extensions._internal.GenericContext[T@tagged_factory]
reveal_type(generic_context(tagged_factory))
```

## Naming a generic `Callable` with paramspecs: function return values

The same pattern holds if the callable involves a paramspec.

```py
from typing import Callable
from ty_extensions._internal import generic_context

def decorator_factory[**P, T]() -> Callable[[Callable[P, T]], Callable[P, T]]:
    def decorator[**P, T](fn: Callable[P, T]) -> Callable[P, T]:
        return fn
    # revealed: ty_extensions._internal.GenericContext[P@decorator, T@decorator]
    reveal_type(generic_context(decorator))

    return decorator

# Note that `decorator_factory` returns a generic callable, but is not itself generic!
# revealed: None
reveal_type(generic_context(decorator_factory))

def identity[T](t: T) -> T:
    return t

# revealed: [**P'return, T'return]((**P'return) -> T'return, /) -> ((**P'return) -> T'return)
reveal_type(decorator_factory())
# revealed: ty_extensions._internal.GenericContext[P'return@decorator_factory, T'return@decorator_factory]
reveal_type(generic_context(decorator_factory()))
# revealed: [T](t: T) -> T
reveal_type(decorator_factory()(identity))
# revealed: Literal[1]
reveal_type(decorator_factory()(identity)(1))
```

If the typevar also appears in a parameter, it is the function that is generic, and the returned
`Callable` is not:

```py
def outside_callable[**P, T](func: Callable[P, T]) -> Callable[P, T]:
    raise NotImplementedError

# revealed: ty_extensions._internal.GenericContext[P@outside_callable, T@outside_callable]
reveal_type(generic_context(outside_callable))

def int_identity(x: int) -> int:
    return x

# revealed: (x: int) -> int
reveal_type(outside_callable(int_identity))
# revealed: None
reveal_type(generic_context(outside_callable(int_identity)))
# error: [invalid-argument-type]
outside_callable(int_identity)("string")
```

The function's type parameters are still in scope inside the body, even if they only appear in a
return-position `Callable` and are scoped to the returned callable:

```py
from typing import Callable, cast

def body_annotation[**P]() -> Callable[P, None]:
    local: Callable[P, None] = cast(Callable[P, None], object())
    return local
```

## Inferring an explicit `object` upper bound from a callable

A type variable in a callable parameter position is constrained from above because callable
parameters are contravariant. An explicit `object` upper bound is still inference evidence; it is
different from having no inferred bound at all.

```py
from typing import Callable

def infer_from_consumer[T](consumer: Callable[[T], None]) -> T:
    raise NotImplementedError

def consume_object(value: object) -> None: ...

reveal_type(infer_from_consumer(consume_object))  # revealed: object
```

## Inference from bottom callable signatures

A callable that accepts every argument list and returns `Never` can satisfy any callable signature.
Its return and parameter types still provide inference evidence: `Never ≤ T` infers `Never`, while
`T ≤ object` infers `object`.

```py
from typing import Callable, Never

def abort(*args: object, **kwargs: object) -> Never:
    raise NotImplementedError

def wrap[T](callback: Callable[[], T]) -> list[T]:
    return []

def wrap_param[T](callback: Callable[[T], object]) -> list[T]:
    return []

# revealed: list[Never]
reveal_type(wrap(abort))
# revealed: list[object]
reveal_type(wrap_param(abort))
value: str = wrap_param(abort)[0]  # error: [invalid-assignment]
```

## Inference from top callable signatures

A callback accepting the top callable accepts any callable. Comparing its parameter with a callable
returning `T` still contributes `T ≤ object` to inference.

```py
from typing import Callable
from ty_extensions import Top

def wrap[T](callback: Callable[[Callable[[], T]], None]) -> list[T]:
    return []

def accepts_top(callback: Top[Callable[..., object]]) -> None: ...

# revealed: list[object]
reveal_type(wrap(accepts_top))
value: str = wrap(accepts_top)[0]  # error: [invalid-assignment]
```

Ignoring a source receiver restriction still preserves return-type inference.

```py
class Restricted[T]:
    def method(self: "Allowed[T]") -> T:
        raise NotImplementedError

class Allowed[T](Restricted[T]): ...

def infer[T](callback: Top[Callable[..., T]]) -> list[T]:
    return []

def check(restricted: Restricted[int]) -> None:
    # revealed: list[int]
    reveal_type(infer(restricted.method))
```

## Intersecting inferred union upper bounds

Multiple callable arguments can infer multiple union upper bounds for the same type variable. We
keep those bounds factored and infer a compact type satisfying every bound rather than losing the
inference result while materializing their full cross product.

```py
from typing import Callable, final

def infer_from_consumers[T](
    left: Callable[[T], None],
    right: Callable[[T], None],
) -> T:
    raise NotImplementedError

@final
class A: ...

@final
class B: ...

@final
class C: ...

@final
class D: ...

@final
class E: ...

def consume_left(value: A | B | C) -> None: ...
def consume_right(value: B | D | E) -> None: ...

reveal_type(infer_from_consumers(consume_left, consume_right))  # revealed: B
```

## Union without intersection does not consider budget

If the precise inferred solution comes from a single union type, rather than an intersection of
several unions, we return the precise solution.

```py
from typing import Callable, final

def infer_from_consumer[T](consumer: Callable[[T], None]) -> T:
    raise NotImplementedError

@final
class A: ...

@final
class B: ...

@final
class C: ...

@final
class D: ...

@final
class E: ...

def consume(value: A | B | C | D | E) -> None: ...

reveal_type(infer_from_consumer(consume))  # revealed: A | B | C | D | E
```

The same union remains precise when it is defined through nested type aliases:

```py
type FirstTwo = A | B
type NextTwo = C | D
type Options = FirstTwo | NextTwo | E

def consume_alias(value: Options) -> None: ...

reveal_type(infer_from_consumer(consume_alias))  # revealed: A | B | C | D | E
```

## Overlapping inferred union upper bounds with few surviving alternatives

The individual union upper bounds can exceed the solution budget when only a few alternatives
survive their intersection. Disjoint alternatives do not count toward the budget.

```py
from typing import Callable, final

def infer_from_consumers[T](
    left: Callable[[T], None],
    right: Callable[[T], None],
) -> T:
    raise NotImplementedError

@final
class A: ...

@final
class B: ...

@final
class C: ...

@final
class D: ...

@final
class E: ...

@final
class F: ...

@final
class G: ...

@final
class H: ...

def consume_left(value: A | B | C | D | E) -> None: ...
def consume_right(value: A | B | F | G | H) -> None: ...

reveal_type(infer_from_consumers(consume_left, consume_right))  # revealed: A | B
```

Aliases for these unions also preserve the precise intersection in either argument order:

```py
type Left = A | B | C | D | E
type Right = A | B | F | G | H

def consume_left_alias(value: Left) -> None: ...
def consume_right_alias(value: Right) -> None: ...

reveal_type(infer_from_consumers(consume_left_alias, consume_right_alias))  # revealed: A | B
reveal_type(infer_from_consumers(consume_right_alias, consume_left_alias))  # revealed: A | B
```

## Intersecting aliased upper bounds exceeding the solution budget

Each consumer constrains `T` to a different union. The classes can share subclasses, so their
intersection has eight distinct alternatives. Type aliases do not exempt this expansion from the
solution budget: inference falls back to `Unknown` instead of constructing the entire intersection.

```py
from typing import Callable

class A: ...
class B: ...
class C: ...
class D: ...
class E: ...
class F: ...

type First = A | B
type Second = C | D
type Third = E | F

def infer_from_consumers[T](
    first: Callable[[T], None],
    second: Callable[[T], None],
    third: Callable[[T], None],
) -> T:
    raise NotImplementedError

def consume_first(value: First) -> None: ...
def consume_second(value: Second) -> None: ...
def consume_third(value: Third) -> None: ...

reveal_type(infer_from_consumers(consume_first, consume_second, consume_third))  # revealed: Unknown
```

The same budget applies when an explicit union is intersected with aliased unions:

```py
def consume_explicit(value: E | F) -> None: ...

reveal_type(infer_from_consumers(consume_first, consume_second, consume_explicit))  # revealed: Unknown
```

## Argument diagnostics and the construction budget

Matching each string against both `T` and `Sequence[T]` can exhaust the construction budget. The
callback still violates the upper bound on `U` in either argument order.

```py
from collections.abc import Callable, Sequence
from typing import Literal

type Words = Literal[
    "abcdefghijklmnop", "aa", "bb", "cc", "dd", "ee", "ff", "gg", "hh", "ii", "jj", "kk", "ll", "mm", "nn", "oo", "pp"
]

def consume[T, U: int](value: T | Sequence[T], other: Callable[[], U]) -> None: ...
def check(value: Words, other: Callable[[], str]) -> None:
    consume(value=value, other=other)  # error: [invalid-argument-type] "does not satisfy upper bound `int`"
    consume(other=other, value=value)  # error: [invalid-argument-type] "does not satisfy upper bound `int`"
```

The same comparison arises when we infer the return type of `make`. Since `0` already rules out the
call, we skip that comparison and recover `T` from `fallback`. The resulting callable doesn't accept
strings.

```py
def make[T](values: list[T] | None, fallback: T) -> Callable[[T | Sequence[T]], T]:
    return lambda _: fallback

def check_callable(fallback: int):
    # error: [invalid-argument-type] "Expected `list[int] | None`, found `Literal[0]`"
    # error: [invalid-assignment] "`(int | Sequence[int], /) -> int`"
    fn: Callable[[Words], object] = make(0, fallback)
```

## Narrowing negated intersection aliases

The negation of an aliased intersection acts as a union of negations. Intersecting three such upper
bounds can exceed the solution budget, but an additional literal upper bound leaves just one
solution. We infer the literal regardless of the consumer order.

```py
from typing import Callable, Literal
from ty_extensions import Intersection, Not

class A: ...
class B: ...
class C: ...
class D: ...
class E: ...
class F: ...

type AB = Intersection[A, B]
type CD = Intersection[C, D]
type EF = Intersection[E, F]

def infer_from_consumers[T](
    first: Callable[[T], None],
    second: Callable[[T], None],
    third: Callable[[T], None],
    fourth: Callable[[T], None],
) -> T:
    raise NotImplementedError

def exclude_ab(value: Not[AB]) -> None: ...
def exclude_cd(value: Not[CD]) -> None: ...
def exclude_ef(value: Not[EF]) -> None: ...
def consume_literal(value: Literal[5]) -> None: ...

reveal_type(infer_from_consumers(exclude_ab, exclude_cd, exclude_ef, consume_literal))  # revealed: Literal[5]
reveal_type(infer_from_consumers(consume_literal, exclude_ab, exclude_cd, exclude_ef))  # revealed: Literal[5]
```

## Intersecting recursive inferred union upper bounds

A recursive alias can contribute an upper bound without expanding its nested occurrences. Here, only
`int` satisfies both consumers, regardless of their order.

```py
from typing import Callable

type Recursive = int | list[Recursive]

def infer_from_consumers[T](left: Callable[[T], None], right: Callable[[T], None]) -> T:
    raise NotImplementedError

def consume_recursive(value: Recursive) -> None: ...
def consume_int_or_str(value: int | str) -> None: ...

reveal_type(infer_from_consumers(consume_recursive, consume_int_or_str))  # revealed: int
reveal_type(infer_from_consumers(consume_int_or_str, consume_recursive))  # revealed: int
```

## Narrowing recursive inferred union upper bounds

The third consumer restricts two recursive unions to the literal `5`. Its position does not change
the inferred result.

```py
from typing import Callable, Literal

class A: ...
class B: ...
class C: ...
class D: ...

type First = Literal[5] | A | B | list[First]
type Second = Literal[5] | C | D | list[Second]

def infer_from_consumers[T](
    first: Callable[[T], None],
    second: Callable[[T], None],
    third: Callable[[T], None],
) -> T:
    raise NotImplementedError

def consume_first(value: First) -> None: ...
def consume_second(value: Second) -> None: ...
def consume_literal(value: Literal[5]) -> None: ...

reveal_type(infer_from_consumers(consume_first, consume_second, consume_literal))  # revealed: Literal[5]
reveal_type(infer_from_consumers(consume_literal, consume_first, consume_second))  # revealed: Literal[5]
```

## Contextual generic return exceeding the solution budget

A generic call can receive an upper bound from the type context in which its return value is used.
An existing union in that upper bound should not consume the bounded-intersection budget unless an
intersection actually needs to be distributed over it.

```py
from collections.abc import Sequence
from typing import Literal

def make_list[T](value: T) -> list[T]:
    return [value]

def consume(values: Sequence[Literal["a", "b", "c", "d", "e"]] | None) -> None: ...

consume(make_list("a"))
```

## Disjoint inferred union upper bounds

If `Never` is the only type satisfying all inferred union upper bounds, it is the valid inferred
specialization for the type variable.

```py
from typing import Callable, final

def infer_from_consumers[T](
    left: Callable[[T], None],
    right: Callable[[T], None],
) -> T:
    raise NotImplementedError

@final
class A: ...

@final
class B: ...

@final
class C: ...

@final
class D: ...

def consume_left(value: A | B) -> None: ...
def consume_right(value: C | D) -> None: ...

reveal_type(infer_from_consumers(consume_left, consume_right))  # revealed: Never
```

## Disjoint inferred union upper bounds exceeding the solution budget

Large disjoint union upper bounds also exceed the budget before we can discover that their precise
intersection is bottom.

```py
from typing import Callable, final

def infer_from_consumers[T](
    left: Callable[[T], None],
    right: Callable[[T], None],
) -> T:
    raise NotImplementedError

@final
class A: ...

@final
class B: ...

@final
class C: ...

@final
class D: ...

@final
class E: ...

@final
class F: ...

@final
class G: ...

@final
class H: ...

@final
class I: ...

@final
class J: ...

def consume_left(value: A | B | C | D | E) -> None: ...
def consume_right(value: F | G | H | I | J) -> None: ...

reveal_type(infer_from_consumers(consume_left, consume_right))  # revealed: Never
```

## Combining inferred and declared upper bounds

A declared type-variable bound also participates when selecting a type that satisfies an inferred
union upper bound.

```py
from typing import Any, Callable

def infer_str[T: str](consumer: Callable[[T], None]) -> T:
    raise NotImplementedError

def consume_int_or_str(value: int | str) -> None: ...

# revealed: str
reveal_type(infer_str(consume_int_or_str))
```

A gradual declared bound restricts which specializations are valid without becoming part of a
concrete specialization that already satisfies it:

```py
class GenericBase[T]: ...
class Child(GenericBase[int]): ...

def infer_child[T: GenericBase[Any]](consumer: Callable[[T], None]) -> T:
    raise NotImplementedError

def consume_child(value: Child) -> None: ...

# revealed: Child
reveal_type(infer_child(consume_child))
```

## Callbacks that accept final classes

When a callback accepts `type[Closed]`, we infer `T` in `Callable[[type[T]], None]` as the instance
type `Closed`. Declaring the class as final does not change this: `T` describes instances of
`Closed`, not the class object itself.

```py
from typing import Callable, final

def solve[T](callback: Callable[[type[T]], None]) -> T:
    raise NotImplementedError

@final
class Closed: ...

def takes_closed(cls: type[Closed]) -> None: ...

reveal_type(solve(takes_closed))  # revealed: Closed
```

For a final generic class, the inferred instance type includes the class's type arguments:

```py
@final
class GenericClosed[T]: ...

def takes_generic_closed(cls: type[GenericClosed[int]]) -> None: ...

reveal_type(solve(takes_generic_closed))  # revealed: GenericClosed[int]
```

## Decorating classmethods of final classes

This decorator accepts a method whose first argument is a class object and leaves the remaining
parameters unchanged:

```py
from typing import Callable, Concatenate, final

def decorate[T, **P](
    f: Callable[Concatenate[type[T], P], None],
) -> Callable[Concatenate[type[T], P], None]:
    return f
```

For a classmethod on a final class, the inferred `cls` type is the class object itself. We accept
the decorator by inferring `T` as the instance type `Closed`.

Regression test for <https://github.com/astral-sh/ty/issues/4664>.

```py
@final
class Closed:
    @decorate  # ok
    @classmethod
    def method(cls, value: int) -> None: ...
```

## Decorating a binary method with a bounded receiver

Both `self` and `abs(self)` satisfy the bound on `M`. The decorated method accepts another matrix,
even though the decorator's signature doesn't tell us whether the result keeps the receiver's type.

```py
from typing import Callable, Self

def decorate[A, B, R](fn: Callable[[A, B], R]) -> Callable[[A, B], R]:
    return fn

class Matrix:
    def __abs__(self) -> Self:
        return self

    @decorate
    def __add__[M: Matrix](self: M, other: M) -> M:
        return self

    def check(self):
        reveal_type(abs(self))  # revealed: Self@check
        reveal_type(self + self)  # revealed: Unknown
        reveal_type(abs(self) + self)  # revealed: Unknown
        abs(self) + 1  # error: [unsupported-operator]
```

## Decorating a generic function with a bounded decorator

`identity` accepts any value, but the decorator limits the wrapped function to integers.

```py
from typing import Callable

def integers[A: int, R: int](fn: Callable[[A], R]) -> Callable[[A], R]:
    return fn

@integers
def identity[T](value: T) -> T:
    return value

identity("x")  # error: [invalid-argument-type]
# revealed: int
reveal_type(identity(1))
```

## Gradual class parameters

A callback that accepts `type[Any]` or `type[Unknown]` can accept any class object.

```py
from typing import Any, Callable
from ty_extensions._internal import Unknown

def invoke[T](callback: Callable[[type], T]) -> T:
    return callback(int)

def _(f: Callable[[type[Any]], int], g: Callable[[type[Unknown]], str]):
    reveal_type(invoke(f))  # revealed: int
    reveal_type(invoke(g))  # revealed: str
```

A gradual class argument can also satisfy a callback's metaclass parameter:

```py
class Meta(type): ...

def f(cls: Meta) -> int:
    return 1

def invoke_any[T](callback: Callable[[type[Any]], T], cls: type[Any]) -> T:
    return callback(cls)

def _(cls: type[Any]):
    reveal_type(invoke_any(f, cls))  # revealed: int
```

## Inferring gradual tuple returns with concrete bounds

A callback returning `tuple[Any, ...]` satisfies a fixed-length tuple bound because both its
elements and its length are gradual. Inference preserves the callback's return type.

```py
from typing import Any, Callable

def get_tuple() -> tuple[Any, ...]:
    return ()

def infer_fixed[T: tuple[int]](callback: Callable[[], T]) -> T:
    return callback()

reveal_type(infer_fixed(get_tuple))  # revealed: tuple[Any, ...]
```

The gradual length can also supply required elements at either end of a variable-length bound.

```py
def infer_prefix[T: tuple[int, *tuple[int, ...]]](callback: Callable[[], T]) -> T:
    return callback()

def infer_suffix[T: tuple[*tuple[int, ...], int]](callback: Callable[[], T]) -> T:
    return callback()

reveal_type(infer_prefix(get_tuple))  # revealed: tuple[Any, ...]
reveal_type(infer_suffix(get_tuple))  # revealed: tuple[Any, ...]
```

Fixed elements still have to satisfy the bound, and an ordinary homogeneous tuple does not have a
gradual length.

```py
def wrong_element() -> tuple[str, *tuple[Any, ...]]:
    return ("",)

def get_ints() -> tuple[int, ...]:
    return ()

infer_fixed(wrong_element)  # error: [invalid-argument-type]
infer_prefix(wrong_element)  # error: [invalid-argument-type]
infer_fixed(get_ints)  # error: [invalid-argument-type]
infer_prefix(get_ints)  # error: [invalid-argument-type]
infer_suffix(get_ints)  # error: [invalid-argument-type]
```

## Inferring type variables from gradual tuple elements

A callback returning a gradual-length tuple can constrain the type variables of a fixed-length
tuple.

```py
from typing import Any, Callable

def infer_pair[K, V](callback: Callable[[], tuple[K, V]]) -> tuple[K, V]:
    return callback()

def _(
    callback: Callable[[], tuple[Any, ...]],
    prefix: Callable[[], tuple[int, *tuple[Any, ...]]],
    suffix: Callable[[], tuple[*tuple[Any, ...], str]],
):
    reveal_type(infer_pair(callback))  # revealed: tuple[Any, Any]
    reveal_type(infer_pair(prefix))  # revealed: tuple[int, Any]
    reveal_type(infer_pair(suffix))  # revealed: tuple[Any, str]
```

A concrete homogeneous tuple does not guarantee the required length:

```py
def _(callback: Callable[[], tuple[int, ...]]):
    infer_pair(callback)  # error: [invalid-argument-type]
```

## Source type variables in gradual tuple returns

A callback's fixed tuple element can contain an outer type variable and still satisfy a concrete
bound. The gradual segment can be empty, and inference preserves the outer type variable.

```py
from typing import Any, Callable

def infer_tuple[R: tuple[object]](callback: Callable[[], R]) -> R:
    return callback()

def outer[T](callback: Callable[[], tuple[list[T], *tuple[Any, ...]]]) -> None:
    reveal_type(infer_tuple(callback))  # revealed: tuple[list[T@outer], *tuple[Any, ...]]
```

## Inferring `Never` from a callable parameter

`Never` is a valid upper-bound inference result and should not be replaced with the fallback for an
unsolved type variable.

```py
from typing import Callable, NoReturn

def infer_from_consumer[T](consumer: Callable[[T], None]) -> T:
    raise NotImplementedError

def consume_never(value: NoReturn) -> None: ...

reveal_type(infer_from_consumer(consume_never))  # revealed: Never
```

## Conflicting inferred lower and upper bounds

A concrete argument can infer a lower bound that is incompatible with an upper bound inferred from a
callable argument. Such a call is invalid rather than producing a solution outside the inferred
upper bound.

```py
from typing import Callable, final

def infer_with_consumer[T](value: T, consumer: Callable[[T], None]) -> T:
    raise NotImplementedError

@final
class A: ...

@final
class B: ...

def consume_b(value: B) -> None: ...

infer_with_consumer(A(), consume_b)  # error: [invalid-argument-type]
```

A callable argument can make a call invalid even when another argument satisfies the declared
type-variable bound. The diagnostic should describe the incompatible callable rather than claim that
`Base` violates its own bound.

```py
from typing import Callable

class Base: ...
class Input: ...

def call[T: Base](callback: Callable[[T], T], value: T) -> None:
    raise NotImplementedError

def callback(value: Input) -> Base:
    raise NotImplementedError

# error: [invalid-argument-type] "Argument to function `call` is incorrect: Expected `(Base, /) -> Base`, found `def callback(value: Input) -> Base`"
call(callback, Base())
```

## Combined upper bounds uses redundancy

When solving an upper bound involving a union, we should use the same typing relation to look for
redundant elements as we use for unions in general.

```py
from typing import Any, Callable, final

def infer[T](consumer: Callable[[T], None]) -> T:
    raise NotImplementedError

@final
class A: ...

def callback(value: A | Any) -> None: ...

reveal_type(infer(callback))  # revealed: A | Any
```

## Overloaded callable as generic `Callable` argument

An overloaded callable should be assignable to a non-overloaded callable type when the overload set
as a whole is compatible with the target callable.

Each overload independently validates the same call, specializing `T` to `str` or `bytes`. Since the
function receives only a consumer of `T`, it has no way to produce a value of type `T` to return.
The return type must satisfy both specializations, so their intersection, `Never`, correctly
captures that no value can be returned.

```py
from typing import Callable, overload

def accepts_callable[T](converter: Callable[[T], None]) -> T:
    raise NotImplementedError

@overload
def overloaded_consumer(val: str) -> None: ...
@overload
def overloaded_consumer(val: bytes) -> None: ...
def overloaded_consumer(val: str | bytes) -> None:
    pass

def _() -> None:
    reveal_type(accepts_callable(overloaded_consumer))  # revealed: Never
```

An additional argument of type `T` supplies the return value and constrains the valid
specializations. A `str | bytes` value is accepted because the overload set covers both cases:

```py
def accepts_callable_and_value[T](converter: Callable[[T], None], value: T) -> T:
    converter(value)
    return value

def _(string: str, data: bytes, either: str | bytes) -> None:
    reveal_type(accepts_callable_and_value(overloaded_consumer, string))  # revealed: str
    reveal_type(accepts_callable_and_value(overloaded_consumer, data))  # revealed: bytes
    reveal_type(accepts_callable_and_value(overloaded_consumer, either))  # revealed: str | bytes
```

A `str | int` value is rejected because neither overload of the consumer accepts its `int`
alternative:

```py
def _(value: str | int) -> None:
    # TODO: Do not include the consumer's `bytes` alternative in the error-recovery return type.
    # error: [invalid-argument-type]
    reveal_type(accepts_callable_and_value(overloaded_consumer, value))  # revealed: str | bytes | int
```

Type variables inferred from the same overload remain correlated. Here, the valid assignments are
`T = int, U = str` and `T = str, U = int`; inference does not mix the input type from one overload
with the return type from the other:

```py
class Result[T]:
    def use(self, callback: Callable[[T], int]) -> int:
        raise NotImplementedError

def infer_pair[T: (int, str), U](converter: Callable[[T], U]) -> Result[tuple[T, U]]:
    raise NotImplementedError

@overload
def swap(value: int) -> str: ...
@overload
def swap(value: str) -> int: ...
def swap(value: int | str) -> int | str:
    raise NotImplementedError

def _() -> None:
    reveal_type(infer_pair(swap))  # revealed: Result[tuple[int, str]] & Result[tuple[str, int]]
```

The refined return type is retained even with an explicit declared type annotation:

```py
def _() -> None:
    result: Result[tuple[int, str] | tuple[str, int]] = infer_pair(swap)
    reveal_type(result)  # revealed: Result[tuple[int, str]] & Result[tuple[str, int]]
```

When `T` is constrained to a union by other arguments, the overloaded callable must still be treated
as a whole to satisfy `Callable[[T], T]`.

```py
from typing import Callable, overload

def apply_twice[T](converter: Callable[[T], T], left: T, right: T) -> tuple[T, T]:
    return converter(left), converter(right)

@overload
def f(val: int) -> int: ...
@overload
def f(val: str) -> str: ...
def f(val: int | str) -> int | str:
    return val

x: int | str = 1
y: int | str = "a"

result = apply_twice(f, x, y)
# revealed: tuple[int | str, int | str]
reveal_type(result)
```

An overloaded callable returned from a generic callable factory should still be assignable to the
declared generic callable return type.

```py
from collections.abc import Callable, Coroutine
from typing import Any, overload

def singleton[S](flag: bool = False) -> Callable[[Callable[[int], S]], Callable[[int], S]]:
    @overload
    def wrapper[T](func: Callable[[int], Coroutine[Any, Any, T]]) -> Callable[[int], Coroutine[Any, Any, T]]: ...
    @overload
    def wrapper[U](func: Callable[[int], U]) -> Callable[[int], U]: ...
    def wrapper[T, U](func: Callable[[int], Coroutine[Any, Any, T] | U]) -> Callable[[int], Coroutine[Any, Any, T] | U]:
        return func

    return wrapper
```

## Returning callables with generic overloads

Matching the generic overload's return type to `A` also lets us infer `A` as the argument type of
the returned callable, even though another overload accepts only the narrower `B`.

```py
from typing import Callable, overload

class A: ...
class B(A): ...

def wrap[T](fn: Callable[[T], A]) -> Callable[[T], A]:
    return fn

@overload
def f(value: B) -> B: ...
@overload
def f[T: A](value: T) -> T: ...
def f(value: A) -> A:
    return value

wrapped = wrap(f)
reveal_type(wrapped)  # revealed: (A, /) -> A
wrapped(A())  # ok
```

The generic overload of `sum` accepts iterables of arbitrary integers, even though its first
overload only accepts iterables of booleans and certain integer literals. Wrapping it preserves this
behavior:

```py
def wrap_sum[T](fn: Callable[[T], int]) -> Callable[[T], int]:
    return fn

stage: Callable[[list[int]], int] = wrap_sum(sum)  # ok
```

## Inferring a callback's return type

The upper bound of a bounded type variable is used to infer the signature of a callable type:

```py
from typing import Callable

def apply[T](callback: Callable[[int], T]) -> T:
    return callback(1)

def _[F: Callable[[int], str]](callback: F):
    reveal_type(apply(callback))  # revealed: str
```

If the upper bound is a class type, the signature of the class's `__call__` method is used:

```py
class Printer:
    def __call__(self, value: int) -> str:
        return str(value)

def _[F: Printer](callback: F):
    reveal_type(apply(callback))  # revealed: str

    x1: Callable[[str], str] = callback  # error: [invalid-assignment]
    x2: Callable[[int], int] = callback  # error: [invalid-assignment]
```

If `__call__` returns `Self`, the type variable is preserved as the inferred return type:

```py
from typing import Self

class Clone:
    def __call__(self, value: int) -> Self:
        return self

def _[F: Clone](callback: F) -> F:
    reveal_type(apply(callback))  # revealed: F@_
    return apply(callback)
```

The type variable is also preserved for class methods that return `Self`:

```py
class ClassClone:
    @classmethod
    def __call__(cls, value: int) -> Self:
        return cls()

def _[F: ClassClone](callback: F) -> F:
    reveal_type(apply(callback))  # revealed: F@_
    return apply(callback)
```

When a `NewType` wraps `Clone`, a generic callback protocol also preserves the receiver type:

```py
from typing import NewType, Protocol

NewClone = NewType("NewClone", Clone)

class Callback[T](Protocol):
    def __call__(self, value: int) -> T: ...

def invoke[T](callback: Callback[T]) -> T:
    return callback(1)

def _(clone: NewClone):
    reveal_type(invoke(clone))  # revealed: NewClone
```

## Explicit receivers in callable bounds

An explicit receiver annotation restricts which specializations are callable:

```py
from typing import Callable

class Restricted[T]:
    def __call__(self: "Restricted[int]", value: int) -> str:
        return str(value)

def consume(callback: Callable[[int], str]) -> None: ...
def _(callback: Restricted[str]):
    consume(callback)  # error: [invalid-argument-type]
    x: Callable[[int], str] = callback  # error: [invalid-assignment]

def _[F: Restricted[str]](callback: F):
    consume(callback)  # error: [invalid-argument-type]
    x: Callable[[int], str] = callback  # error: [invalid-assignment]
```

The upper bound of a type variable satisfies an explicit receiver annotation with the same type:

```py
def _(callback: Restricted[int]):
    consume(callback)
    x: Callable[[int], str] = callback

def _[F: Restricted[int]](callback: F):
    consume(callback)
    x: Callable[[int], str] = callback  # ok
```

Note that a compatible receiver bound does not satisfy an incompatible return type:

```py
def _[F: Restricted[int]](callback: F):
    wrong: Callable[[int], bytes] = callback  # error: [invalid-assignment]
```

## Overloaded methods on a bounded type variable

Both overloads accept any receiver, so together they cover the protocol's input union even when the
receiver is `T`. The bound method's return type must account for both overloads.

```py
from typing import Callable, Protocol, overload

class Parser:
    @overload
    def parse(self: object, value: int, /) -> int: ...
    @overload
    def parse(self: object, value: str, /) -> str: ...
    def parse(self: object, value: int | str, /) -> int | str:
        return value

class SupportsParse(Protocol):
    def parse(self, value: int | str, /) -> int | str: ...

def check[T: Parser](parser: T):
    impl: SupportsParse = parser  # ok
    parse: Callable[[int | str], int | str] = parser.parse  # ok
    wrong: Callable[[int | str], int] = parser.parse  # error: [invalid-assignment]
```

## Constructor bounds in callable inference

The signature of a class constructor can be inferred from a type variable with an upper bound of
`type[C]` during callable inference:

```py
from typing import Callable

class C:
    def __init__(self, value: int) -> None: ...

def apply[T](callback: Callable[[int], T]) -> T:
    return callback(1)

def _[F: type[C]](callback: F):
    reveal_type(apply(callback))  # revealed: C

    x1: Callable[[int], C] = callback
    x2: Callable[[str], C] = callback  # error: [invalid-assignment]
    x3: Callable[[int], str] = callback  # error: [invalid-assignment]
```

## Comparing recursive generic protocol methods

`Left.combine` only accepts `Left`, and `Right` has no `extra` method. Both protocols therefore
remain in the union accepted by `Right.combine`.

```py
from __future__ import annotations

from typing import Protocol

class Left[T](Protocol):
    def extra(self) -> int: ...
    def combine[U](self, other: Left[U]) -> T: ...

class Right[T](Protocol):
    def combine[U](self, other: Left[U] | Right[U]) -> T:
        reveal_type(other)  # revealed: Left[U@combine] | Right[U@combine]
        raise NotImplementedError
```

## Comparing inherited recursive generic protocol methods

`Left` and `Right` inherit the same generic method, but `Left.combine` returns a list and
`Right.combine` returns a set. The method accepts either protocol for `other` and excludes `Right`
from `left_only`.

```py
from __future__ import annotations

from typing import Protocol
from ty_extensions import Intersection, Not

class Combines[T](Protocol):
    def combine[U](self, other: Left[U] | Right[U], left_only: Intersection[Left[U], Not[Right[U]]]) -> T:
        reveal_type(other)  # revealed: Left[U@combine] | Right[U@combine]
        reveal_type(left_only)  # revealed: Left[U@combine] & ~Right[U@combine]
        raise NotImplementedError

class Left[T](Combines[list[T]], Protocol): ...
class Right[T](Combines[set[T]], Protocol): ...
```

## Recursive callable types

Callable inference falls back to an error when a `__call__` signature involves unbounded recursion:

```py
from typing import Callable
from ty_extensions._internal import CallableTypeOf, RegularCallableTypeOf

class Recursive:
    __call__: "Recursive"

def _(callback: Recursive):
    x: Callable[[int], str] = callback  # error: [invalid-assignment]

def _[F: Recursive](callback: F):
    x1: CallableTypeOf[callback]  # error: [invalid-type-form]
    x2: RegularCallableTypeOf[callback]  # error: [invalid-type-form]
```

Concrete nested specializations of the same generic class do not trigger the fallback:

```py
class Wrapper[T]:
    @property
    def __call__(self) -> T:
        raise NotImplementedError

def apply[T](callback: Callable[[int], T]) -> T:
    return callback(1)

def _(callback: Wrapper[Wrapper[Callable[[int], str]]]):
    reveal_type(apply(callback))  # revealed: str

def _[F: Wrapper[Wrapper[Callable[[int], str]]]](callback: F):
    reveal_type(apply(callback))  # revealed: str
```

## Unresolved `Self` overloads

The inferred callable retains the argument types accepted by every overload, even when a `Self`
dependency in one overload cannot be resolved.

```py
from typing import Callable, Self, overload

def identity[A, B, R](fn: Callable[[A, B], R]) -> Callable[[A, B], R]:
    return fn

class C:
    @overload
    def method(self, value: int) -> "C": ...
    @overload
    def method(self, value: str) -> Self: ...
    def method(self, value: int | str) -> "C":
        return self

# TODO: Accept the callback without error.
# error: [invalid-argument-type]
method = identity(C.method)
reveal_type(method)  # revealed: (C, int | str, /) -> C

class Sub(C): ...

# TODO: revealed: Sub (preserve the generic `Self` overload)
reveal_type(method(Sub(), ""))  # revealed: C
```

## Dependent return types from generic callbacks

A generic identity callback can be used as either `Callable[[A], A]` or `Callable[[B], B]`: it
returns its argument unchanged:

```py
def identity[T](value: T) -> T:
    return value
```

This overloaded "consumer" can accept either an `A` or a `B`:

```py
from typing import Callable, overload

class A: ...
class B: ...

@overload
def consume(value: A) -> None: ...
@overload
def consume(value: B) -> None: ...
def consume(value: A | B) -> None: ...
```

If we pass both the callback and the consumer to a generic function, we can solve `T` (and thus also
`R`) to either `A` or `B`. This allows us to infer `A & B` as the return type.

```py
def infer_result[T, R](callback: Callable[[T], R], consumer: Callable[[T], None]) -> R:
    raise NotImplementedError

reveal_type(infer_result(identity, consume))  # revealed: A & B
```

If we additionally supply a value, that selects the specific consumer overload that accepts it. The
identity callback's result type follows that selected argument type:

```py
def infer_result_with_value[T, R](callback: Callable[[T], R], consumer: Callable[[T], None], value: T) -> R:
    return callback(value)

def _(a: A, b: B) -> None:
    reveal_type(infer_result_with_value(identity, consume, a))  # revealed: A
    reveal_type(infer_result_with_value(identity, consume, b))  # revealed: B
```

## Inferring from a union in a callback's return type

The `callback` parameter takes in a callable that can return a key and a value in either order.
Because `list` is invariant, the argument provided for `keys` fixes a particular `K` and determines
which order is possible.

```py
from typing import Callable

def infer[K, V](callback: Callable[[tuple[int, str]], tuple[K, V] | tuple[V, K]], keys: list[K]) -> V:
    raise NotImplementedError

def keep_pair(pair: tuple[int, str]) -> tuple[int, str]:
    return pair

def check(ints: list[int], strs: list[str], other: list[bytes]):
    # revealed: str
    reveal_type(infer(keep_pair, ints))
    # revealed: int
    reveal_type(infer(keep_pair, strs))
    infer(keep_pair, other)  # error: [invalid-argument-type]
```

The `identity` function returns its argument unchanged. When we use it as a callback for `infer`,
that allows solutions that satisfy either `int ≤ K ∧ str ≤ V` or `str ≤ K ∧ int ≤ V`. We choose a
specific solution based on the `keys` argument.

```py
def identity[T](value: T) -> T:
    return value

def check_generic(ints: list[int], strs: list[str], other: list[bytes]):
    # revealed: str
    reveal_type(infer(identity, ints))
    # revealed: int
    reveal_type(infer(identity, strs))
    infer(identity, other)  # error: [invalid-argument-type]
```

The `Letters` type is a union with a large number of elements. The callback that `partition` takes
has both a union parameter type and a union return type. Passing in `identity` as the callback links
those two unions, producing a separate `P ≤ R` constraint for each combination of a parameter type
element `P` and a return type element `R`. For each `P`, we need either `P ≤ K` or `P ≤ V`.
Enumerating all combinations of those choices can exhaust our inference budget before we can infer
specializations of `K` and `V` from the `keys` and `values` arguments.

When we eliminate `identity`'s type variable `T`, we don't need to decide yet which of `K` or `V`
each literal belongs to. We can preserve that choice for each literal independently. Once the other
arguments fix `K` to `int` and `V` to `str`, the choice is straightforward for every literal.

```py
from typing import Literal

Letters = Literal["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m"]

def partition[K, V](callback: Callable[[Letters], K | V], keys: list[K], values: list[V]) -> tuple[K, V]:
    raise NotImplementedError

def check_partition(ints: list[int], strs: list[str]):
    # revealed: tuple[int, str]
    reveal_type(partition(identity, ints, strs))
    wrong: tuple[str, int] = partition(identity, ints, strs)  # error: [invalid-assignment]
```

## Projecting a callback's local type variable out of a union

Passing `first` as the callback requires that `list[str]` be assignable to `list[A] | list[B]`.
Because `list` is invariant, this gives us the constraint `A = str ∨ B = str`. The declared upper
bound of `A` rules out the first alternative, so we should infer `B = str`.

Unfortunately, `A` is local to the callback signature. When we eliminate it, we currently discard
the entire disjunction, losing the information we need to infer `B`.

```py
from typing import Protocol

class Callback[B](Protocol):
    def __call__[A: int](self, x: list[str], y: A, /) -> list[A] | list[B]: ...

def first[T](x: T, y: int) -> T:
    return x

def infer[B](f: Callback[B]) -> B:
    raise NotImplementedError

# TODO: revealed: str
# revealed: Unknown
reveal_type(infer(first))
```

## Type variables captured by a generic callback

```py
type Pair[T, U] = tuple[T, U]

def pairs[T](captured: T):
    def pair[U](value: U) -> Pair[T, U]:
        return captured, value

    callbacks = {pair}
    callbacks |= {pair}
    reveal_type(callbacks.pop()(1))  # revealed: tuple[T@pairs, Literal[1]]
```

## Multiple occurrences of a higher-order generic callable

If a generic callable is used more than once in a higher-order call, each occurrence should get its
own fresh typevars. In this example, the outer `partial` call receives a second, independent
occurrence of `partial` as its first argument, and `drop` as its second argument.

```py
from typing import Callable

def partial[A, B, C](c: Callable[[A, B], C], a: A) -> Callable[[B], C]:
    def inner(b: B) -> C:
        return c(a, b)
    return inner

def drop[X, Y](x: X, y: Y) -> Y:
    return y

# TODO: revealed: Literal["x"]
# We are correctly combining the constraint sets from both arguments of the outer
# `partial(partial, drop)` call: one from passing `partial` as `c`, and one from passing `drop` as
# `a`. However, we do that after having existentially quantified away the typevars from the generic
# `partial` when it's used as an argument, so this remains `Unknown` even after generic callable
# occurrences are freshened.
reveal_type(partial(partial, drop)(1)("x"))  # revealed: Unknown
# TODO: revealed: Literal[1]
reveal_type(partial(partial, drop)("x")(1))  # revealed: Unknown
```

## SymPy one-import MRE scaffold (multi-file)

Reduced regression lock for a SymPy overload/protocol shape that can panic in the
overload-assignability path.

```py
from __future__ import annotations

from sympy.polys.compatibility import Domain, IPolys
from typing import overload

class DefaultPrinting:
    pass

class PolyRing[T](DefaultPrinting, IPolys[T]):
    symbols: tuple[object, ...]
    domain: Domain[T]

    def clone(
        self,
        symbols: object | None = None,
        domain: object | None = None,
        order: object | None = None,
    ) -> PolyRing[T]:
        return self

    @overload
    def __getitem__(self, key: int) -> PolyRing[T]: ...
    @overload
    def __getitem__(self, key: slice) -> PolyRing[T] | Domain[T]: ...
    def __getitem__(self, key: slice | int) -> PolyRing[T] | Domain[T]:
        symbols = self.symbols[key]
        if not symbols:
            return self.domain
        return self.clone(symbols=symbols)

def takes_ring(x: PolyRing[int]) -> None:
    reveal_type(x[0])  # revealed: PolyRing[int]
    reveal_type(x[:])  # revealed: PolyRing[int] | Domain[int]
```

`sympy/polys/compatibility.pyi`:

```pyi
from __future__ import annotations

from typing import Protocol, overload

class Domain[T]: ...

class IPolys[T](Protocol):
    @overload
    def clone(
        self,
        symbols: object | None = None,
        domain: None = None,
        order: None = None,
    ) -> IPolys[T]: ...
    @overload
    def clone[S](
        self,
        symbols: object | None = None,
        *,
        domain: Domain[S],
        order: None = None,
    ) -> IPolys[S]: ...
    @overload
    def __getitem__(self, key: int) -> IPolys[T]: ...
    @overload
    def __getitem__(self, key: slice) -> IPolys[T] | Domain[T]: ...
```

## Specializing generic methods

A method can use its own type parameter as the class argument of another instance. That class
argument stays fixed whether the method is called directly or saved as a bound method.

```py
class Box[C]:
    def __init__(self) -> None:
        self.callback = self.method

    def method[T](self, value: T) -> tuple[C, T]:
        def check(other: Box[T], arg: int) -> None:
            result = other.method(arg)
            # revealed: tuple[T@method, int]
            reveal_type(result)
            pair: tuple[T, int] = result  # no diagnostic
            # revealed: tuple[T@method, int]
            reveal_type(other.callback(arg))

        raise NotImplementedError
```

The same applies when the class argument comes from a separate generic function.

```py
def check[T](other: Box[T], arg: int) -> None:
    result = other.method(arg)
    # revealed: tuple[T@check, int]
    reveal_type(result)
    pair: tuple[T, int] = result  # no diagnostic
```

## Aliases in the owner of a generic method

Calling a generic method leaves the enclosing method's type parameter fixed, whether an alias
receives it as an argument or captures it in its definition.

```py
type Items[A] = list[A]
type Nested[A] = A | list[Nested[tuple[A]]]

class Box[C]:
    @staticmethod
    def get[T](value: T) -> C:
        type LocalItems = list[T]

        def check(explicit: "Box[Items[T]]", captured: "Box[LocalItems]", n: int) -> None:
            from_argument = explicit.get(n)
            ok: list[T] = from_argument
            wrong: list[int] = from_argument  # error: [invalid-assignment]

            from_definition = captured.get(n)
            ok_again: list[T] = from_definition
            wrong_again: list[int] = from_definition  # error: [invalid-assignment]

        def recursive(other: "Box[Nested[T]]", n: int) -> None:
            result = other.get(n)
            ok: Nested[T] = result
            wrong: Nested[int] = result  # error: [invalid-assignment]

        raise NotImplementedError
```

## `Self` as a protocol's type argument

When a method takes its owner's type argument and returns `Self`, binding the method fixes its
return type to the receiver. The argument keeps the type supplied when specializing the protocol.

```py
from typing import Callable, Protocol, Self

class P[C](Protocol):
    def method(self, value: C) -> tuple[C, Self]:
        def check(other: "P[Self]", value: Self) -> None:
            # revealed: tuple[Self@method, P[Self@method]]
            reveal_type(other.method(value))
            callback: Callable[[Self], tuple[Self, P[Self]]] = other.method  # ok
            other.method(object())  # error: [invalid-argument-type]

        raise NotImplementedError
```

## Inferred returns of specialized generic methods

An inferred return can refer to both the owner's type argument and the called method's type
argument. Only the latter is inferred from the call.

```toml
[environment]
python-version = "3.12"

[analysis]
return-type-inference = "always"
```

```py
from typing import final

@final
class Box[C]:
    value: C

    def pair[T](self, arg: T):
        def check(other: Box[T], n: int) -> tuple[T, T]:
            result = other.pair(n)
            # revealed: tuple[T@pair, int]
            reveal_type(result)
            return result  # error: [invalid-explicit-return]

        return self.value, arg
```

## Specializing generic constructors

A constructor's method type parameter is independent of an explicitly supplied class argument, even
when that argument is the type parameter of an enclosing call to the same constructor.

```py
class Box[C]:
    def __init__[T](self, value: tuple[C, T]) -> None:
        def check(arg: tuple[T, int]) -> None:
            # revealed: Box[T@__init__]
            reveal_type(Box[T](arg))

        def check_class_parameter(arg: tuple[C, int]) -> None:
            # revealed: Box[C@Box]
            reveal_type(Box[C](arg))
```

## Inferring a callback parameter through a protocol member

`Box` has no type arguments, but its `value` attribute carries the type variable from `put`.
Comparing the result of `put` with `HasValue` supplies the upper bound of `int` for `X`.

```py
from typing import Callable, Protocol

class HasValue(Protocol):
    @property
    def value(self) -> int: ...

class Box:
    def put[T: int](self, x: T) -> "Box":
        self.value = x
        return self

def argument[X](f: Callable[[X], HasValue]) -> X:
    raise NotImplementedError

def check(box: Box):
    reveal_type(argument(box.put))  # revealed: int
```

## Inferring independent specializations of protocol members

A generic function used for two protocol members can specialize independently for each member.

```py
from typing import Protocol

def identity[T](value: T, /) -> T:
    return value

class Required[A, B](Protocol):
    @staticmethod
    def first(value: int, /) -> A: ...
    @staticmethod
    def second(value: str, /) -> B: ...

class Implementation:
    first = staticmethod(identity)
    second = staticmethod(identity)

def infer[A, B](value: Required[A, B]) -> tuple[A, B]:
    return value.first(1), value.second("a")

reveal_type(infer(Implementation()))  # revealed: tuple[int, str]
```

## Callable specialization with protocol bounds

A generic callback must satisfy its declared bound. The bound's generic methods have their own
independent type parameters.

```py
from typing import Callable, Protocol

class Token(Protocol):
    def identity[T](self, value: T) -> T: ...

class Concrete:
    def identity[T](self, value: T) -> T:
        return value

def bounded[T: Token](value: T) -> T:
    return value

accepted: Callable[[Concrete], Concrete] = bounded  # no diagnostic
rejected: Callable[[int], int] = bounded  # error: [invalid-assignment]
```

## Inferring through protocol-valued callback returns

Specializing the callback also constrains the protocol's type argument.

```py
from typing import Callable, Protocol

class Value[T](Protocol):
    @property
    def value(self) -> T: ...

class IntValue:
    value: int = 1

def identity[U](value: U) -> U:
    return value

def infer[T](callback: Callable[[IntValue], Value[T]]) -> T:
    raise NotImplementedError

reveal_type(infer(identity))  # revealed: int
```

## Protocol bounds that capture outer type variables

A protocol defined inside a generic function can refer to that function's type parameter.
Specializing a callback bounded by the protocol does not choose a new value for that parameter.

```py
from typing import Callable, Protocol

class IntValue:
    value: int = 1

def check[T](value: T):
    class Captured(Protocol):
        @property
        def value(self) -> T: ...

    class Matching:
        @property
        def value(self) -> T:
            return value

    def bounded[U: Captured](value: U) -> U:
        return value

    accepted: Callable[[Matching], Matching] = bounded  # no diagnostic
    rejected: Callable[[IntValue], IntValue] = bounded  # error: [invalid-assignment]
```

## Specializing generic protocol methods

A method can use its own type parameter as the class argument of another instance of its protocol.
That class argument stays fixed while the other instance's method accepts independently chosen
argument types. An implementation that always returns `int` in the first tuple element therefore
satisfies `Required[int]`, but cannot satisfy `Required[T]` for an arbitrary `T`. The local `accept`
function captures `method`'s `T`, so passing an argument cannot infer a new value for it.

```py
from typing import Protocol

class Implementation:
    def method[U](self, value: U) -> tuple[int, U]:
        raise NotImplementedError

class Required[C](Protocol):
    def method[T](self, value: T) -> tuple[C, T]:
        def accept(value: Required[T]) -> None: ...

        accept(Implementation())  # error: [invalid-argument-type]
        raise NotImplementedError

def accept_int(value: Required[int]) -> None: ...
def accept_str(value: Required[str]) -> None: ...

accept_int(Implementation())  # no diagnostic
accept_str(Implementation())  # error: [invalid-argument-type]
```

## Specializing overloaded generic protocol methods

Each overload's type parameter is independent of the class argument. The local `accept` function
captures the first overload's type parameter. The second overload's return type places no
restriction on the class argument.

```toml
[environment]
python-version = "3.12"

[rules]
useless-overload-body = "ignore"
```

```py
from typing import Literal, Protocol, overload

class Implementation:
    def method[U](self, value: U, flag: bool) -> tuple[int, U]:
        raise NotImplementedError

class Required[C](Protocol):
    @overload
    def method[T](self, value: T, flag: Literal[False]) -> tuple[C, T]:
        def accept(value: Required[T]) -> None: ...

        accept(Implementation())  # error: [invalid-argument-type]
        raise NotImplementedError
    @overload
    def method[T](self, value: T, flag: Literal[True]) -> object: ...

def accept_int(value: Required[int]) -> None: ...
def accept_str(value: Required[str]) -> None: ...

accept_int(Implementation())  # no diagnostic
accept_str(Implementation())  # error: [invalid-argument-type]
```

## An invariant parameter shared with the return type

The return requires `T` to include `str`. The parameter must then accept `list[int | str]`.

```pyi
from typing import Callable
from typing_extensions import assert_type

def infer[T](f: Callable[[list[int | T]], list[int | T]]) -> T: ...
def append[S: (int | str, bytes)](xs: list[S]) -> list[S | str]: ...
def only_ints[I: int](xs: list[I]) -> list[I | str]: ...

assert_type(infer(append), str)
infer(only_ints)  # error: [invalid-argument-type]
```

## Returned callables with recursive parameter aliases

A type variable used by a recursive parameter alias belongs to the function. The returned callable
uses the type argument inferred from that parameter.

```py
from typing import Callable

type Tree[T] = tuple[T, Tree[T] | None]

def make[T](value: Tree[T]) -> Callable[[T], T]:
    raise NotImplementedError

callback = make((1, None))
reveal_type(callback)  # revealed: (int, /) -> int
callback("bad")  # error: [invalid-argument-type]
```

The type argument can also change at each recursive step.

```py
type Growing[T] = tuple[T, Growing[list[T]] | None]

def make_growing[T](value: Growing[T]) -> Callable[[T], T]:
    raise NotImplementedError

callback_growing = make_growing((1, None))
reveal_type(callback_growing)  # revealed: (int, /) -> int
callback_growing("bad")  # error: [invalid-argument-type]
```

## Inferring aliased return types from generic methods

A receiver can determine a generic method's return type through a type alias. Passing the instance
to a generic function preserves that concrete return type.

```py
from __future__ import annotations
from typing import Protocol

class Box[T]:
    def get(self) -> T:
        raise NotImplementedError

type Alias[T] = Box[T]

class Producer[T](Protocol):
    def produce(self) -> T: ...

class Factory[T]:
    def produce[S](self: Factory[S]) -> Alias[S]:
        raise NotImplementedError

def extract[T](producer: Producer[T]) -> T:
    raise NotImplementedError

def check(factory: Factory[int]):
    reveal_type(extract(factory))  # revealed: Box[int]
```

Nested applications of the same alias preserve the inferred type argument at every level.

```py
class NestedFactory[T]:
    def produce[S](self: NestedFactory[S]) -> Alias[Alias[S]]:
        raise NotImplementedError

def check_nested(factory: NestedFactory[int]):
    reveal_type(extract(factory))  # revealed: Box[Box[int]]

class DeeplyNestedFactory[T]:
    def produce[S](self: DeeplyNestedFactory[S]) -> Alias[Alias[Alias[S]]]:
        raise NotImplementedError

def check_deeply_nested(factory: DeeplyNestedFactory[int]):
    reveal_type(extract(factory))  # revealed: Box[Box[Box[int]]]
```

An unused alias parameter does not affect the return type.

```py
type Ignore[T] = int

class IgnoringFactory[T]:
    def produce[S](self: IgnoringFactory[S]) -> Ignore[S]:
        raise NotImplementedError

def check_ignored(factory: IgnoringFactory[str]):
    reveal_type(extract(factory))  # revealed: int
```

## Inferring recursive aliased return types

An explicitly annotated receiver can also specialize a recursive return type. Here the writable
`item` attribute makes the receiver invariant, so its argument determines `S` exactly.

```py
from __future__ import annotations
from typing import Protocol

type Growing[T] = tuple[T, Growing[list[T]] | None]
type Rotate[A, B] = tuple[A, Rotate[B, A] | None]
type First[T] = tuple[int, Second[T] | None]
type Second[T] = tuple[T, First[T] | None]

class Producer[T](Protocol):
    def produce(self) -> T: ...

def extract[T](producer: Producer[T]) -> T:
    raise NotImplementedError

class GrowingFactory[T]:
    item: T

    def produce[S](self: GrowingFactory[S]) -> Growing[S]:
        raise NotImplementedError

def check_growing(factory: GrowingFactory[int]):
    reveal_type(extract(factory))  # revealed: tuple[int, Growing[list[int]] | None]
```

Nested applications of a recursive alias also preserve the inferred type argument.

```py
class NestedGrowingFactory[T]:
    item: T

    def produce[S](self: NestedGrowingFactory[S]) -> Growing[Growing[Growing[S]]]:
        raise NotImplementedError

def check_nested_growing(factory: NestedGrowingFactory[int]):
    reveal_type(extract(factory))  # revealed: tuple[Growing[Growing[int]], Growing[list[Growing[Growing[int]]]] | None]
```

Recursive references can move an argument into another parameter position or pass it through another
alias before it appears in the return type.

```py
class RotatingFactory[T]:
    item: T

    def produce[S](self: RotatingFactory[S]) -> Rotate[str, S]:
        raise NotImplementedError

class MutualFactory[T]:
    item: T

    def produce[S](self: MutualFactory[S]) -> First[S]:
        raise NotImplementedError

def check_recursive(rotating: RotatingFactory[int], mutual: MutualFactory[bytes]):
    reveal_type(extract(rotating))  # revealed: tuple[str, Rotate[int, str] | None]
    reveal_type(extract(mutual))  # revealed: tuple[int, Second[bytes] | None]
```
