# Return type inference

```toml
[environment]
python-version = "3.14"  # I like using modern syntax

[analysis]
return-type-inference = "always"
```

## Basic

For a simple standalone function with a missing return type annotation, ty can infer the return type
based on the type of the expression in the `return` statement.

```py
def returns_1():
    return 1

def returns_a():
    return "a"

def returns_none():
    return None

reveal_type(returns_1())  # revealed: Literal[1]
reveal_type(returns_a())  # revealed: Literal["a"]
reveal_type(returns_none())  # revealed: None
```

If a return expression refers back to a parameter of unknown type, the inferred return type is
currently also inferred as `Unknown`.

pyright does something interesting for cases like these. It re-infers the body of "short" functions
at each call site, specializing the parameter type to the type of the argument passed at that call
site. This way, it is able to infer `Literal[1]` for `returns_unknown(1)` below.

```py
def returns_unknown(unknown):
    return unknown

reveal_type(returns_unknown(1))  # revealed: Unknown
reveal_type(returns_unknown(""))  # revealed: Unknown
```

For all the functions defined above, the inferred return type is also reflected in the inferred
signature:

```py
# TODO: should be `def returns_1() -> Literal[1]`
reveal_type(returns_1)  # revealed: def returns_1() -> Unknown
# TODO: should be `def returns_a() -> Literal["a"]`
reveal_type(returns_a)  # revealed: def returns_a() -> Unknown
# TODO: should be `def returns_none() -> None`
reveal_type(returns_none)  # revealed: def returns_none() -> Unknown
reveal_type(returns_unknown)  # revealed: def returns_unknown(unknown) -> Unknown
```

If a function has multiple return statements with different types, ty unions those to determine the
overall return type:

```py
def returns_literal_1_or_a(flag: bool):
    if flag:
        return 1
    else:
        return "a"

reveal_type(returns_literal_1_or_a(True))  # revealed: Literal[1, "a"]
```

If control flow in a function can reach the end, or if all return statements `return` without an
expression, ty infers the return type as `None`:

```py
def implicit_none_1():
    pass

def implicit_none_2():
    return

def implicit_none_3(flag: bool):
    if flag:
        return
    else:
        return

reveal_type(implicit_none_1())  # revealed: None
reveal_type(implicit_none_2())  # revealed: None
reveal_type(implicit_none_3(True))  # revealed: None
```

If the function has a mix of return statements with and without expressions, or some code paths that
do not have a return statement at all, ty will include `None` in the inferred return type to account
for the paths that return nothing:

```py
def returns_int_or_none_1(flag: bool):
    if flag:
        return 1

def returns_int_or_none_2(flag: bool):
    if flag:
        return 1
    else:
        return

reveal_type(returns_int_or_none_1(True))  # revealed: Literal[1] | None
reveal_type(returns_int_or_none_2(True))  # revealed: Literal[1] | None
```

Return type inference takes narrowed types into account, so this function can only return `str`:

```py
def to_str(x: int | str):
    if isinstance(x, int):
        return str(x)
    return x

reveal_type(to_str(1))  # revealed: str
```

## Functions with non-trivial control flow

### Returning from a loop

A `return` statement in a loop can be reached through multiple control flow paths, so the inferred
return type should be a union of all possible types:

```py
def returns_from_loop(some_condition):
    x = 1
    while True:
        if some_condition:
            return x
        x = "a"

reveal_type(returns_from_loop(True))  # revealed: Literal[1, "a"]
```

### Unreachable `return` statements

The `else` branch here is unreachable, so the inferred type should only consider the first branch.

```py
def can_only_return_int(flag: bool):
    if 1 + 1 == 2:
        return 1
    else:
        return "a"

reveal_type(can_only_return_int(True))  # revealed: Literal[1]
```

### Branches that do not return

Here, the `else` branch never returns, so there is no path that implicitly returns `None`:

```py
def non_returning_else(flag: bool):
    if flag:
        return 1
    else:
        raise Exception("This branch never returns")

reveal_type(non_returning_else(True))  # revealed: Literal[1]
```

### Exhaustive matches

```py
def type_name(x: int | str):
    match x:
        case int():
            return "int"
        case str():
            return "str"

reveal_type(type_name(1))  # revealed: Literal["int", "str"]
```

### Returning from `finally` clauses

The `finally` clause always executes, even if there is a `return` statement in the `try` block. So
this function can only return `str`:

```py
def returns_from_finally():
    try:
        return 1
    finally:
        return "a"

# TODO: should ideally be `Literal["a"]`
reveal_type(returns_from_finally())  # revealed: Literal[1, "a"]
```

If the `return` in the `finally` clause is conditional, both the `try` block and the `finally` block
can contribute to the inferred return type.

```py
def returns_from_try_or_finally(flag: bool):
    try:
        return 1
    finally:
        if flag:
            return "a"

reveal_type(returns_from_try_or_finally(True))  # revealed: Literal[1, "a"]
```

## Functions that do not return

### Infinite loops

A function with an infinite loop does not return, so its inferred return type should be `Never`.

```py
def infinite_loop():
    while True:
        pass

reveal_type(infinite_loop())  # revealed: Never
```

### Functions that always raise exceptions

Similarly, a function that always raises an exception, should also have an inferred return type of
`Never`.

```py
def always_raises():
    raise Exception("This function always raises")

reveal_type(always_raises())  # revealed: Never
```

### Functions that call other functions that do not return

A function that calls a function like `sys.exit()` never returns, so its inferred return type should
be `Never`.

```py
import sys

def my_exit():
    sys.exit()

reveal_type(my_exit())  # revealed: Never
```

## Generic functions

A generic function without a return type annotation can also have its return type inferred:

```py
def generic_identity[T](x: T):
    return x

reveal_type(generic_identity(1))  # revealed: Literal[1]
reveal_type(generic_identity("a"))  # revealed: Literal["a"]

def swap[X, Y](x: X, y: Y):
    return y, x

def _(x: int, y: str):
    reveal_type(swap(x, y))  # revealed: tuple[str, int]
```

If there are multiple paths, the inferred return type can be included in a union:

```py
def returns_t_or_none[T](x: T, flag: bool):
    if flag:
        return x

def _(flag: bool):
    reveal_type(returns_t_or_none(1, flag))  # revealed: Literal[1] | None
    reveal_type(returns_t_or_none("a", flag))  # revealed: Literal["a"] | None
```

## Internal structure that should not leak out

### Nested classes

We generally infer precise singleton types (`<class 'Inner'>`) for classes. However, if a nested
class is returned from a function, each function call would create a new class object, and they
wouldn't be identical:

```py
def returns_class():
    class Inner:
        attr: int

    reveal_type(Inner)  # revealed: <class 'Inner'>

    return Inner

Inner1 = returns_class()
Inner2 = returns_class()

reveal_type(Inner1 is Inner2)  # revealed: bool

# TODO: This should ideally be an error
i: Inner1 = Inner2()
```

Therefore, the return type of `returns_class` cannot be `<class 'Inner'>`. Instead, we currently
just treat it as `Unknown`.

```py
reveal_type(Inner1)  # revealed: Unknown
```

Unfortunately, this means that we cannot infer precise types for attributes/methods on those types:

```py
reveal_type(Inner1().attr)  # revealed: Unknown
```

If we wanted to improve this, we could return a synthetic protocol representing the structure of the
nested class.

### Nested functions

The same problem occurs for nested functions. Here, we can promote the function to a corresponding
`Callable` type (which is basically what the synthetic protocol approach would do for nested
classes):

```py
def returns_callable():
    def inner() -> int:
        return 1

    reveal_type(inner)  # revealed: def inner() -> int

    return inner

callable1 = returns_callable()
callable2 = returns_callable()

reveal_type(callable1 is callable2)  # revealed: bool

reveal_type(callable1)  # revealed: () -> int
reveal_type(callable1())  # revealed: int
```

### Nested definitions and generics

This case is a variant of the nested class problem, where an attribute depends on a function-scoped
type variable. This is probably not too important in practice, so it's probably fine if our behavior
here is not perfect from the start.

```py
def returns_instance[T](x: T):
    class Inner:
        attr: T

        def __init__(self, attr: T) -> None:
            self.attr = attr

    return Inner(x)

def _(x: int):
    inner = returns_instance(x)

    # TODO: Ideally, we would return a synthetic protocol with an `int` attribute.
    reveal_type(inner)  # revealed: Unknown

    # TODO: should ideally be `int`
    reveal_type(inner.attr)  # revealed: Unknown
```

## Generators

### Explicit returns

```py
def yields_and_returns():
    yield "yield"
    return "return"

# TODO: should ideally be `def yields_and_returns() -> GeneratorType[Literal["yield"], Any, Literal["return"]]`
reveal_type(yields_and_returns)  # revealed: def yields_and_returns() -> Unknown

reveal_type(yields_and_returns())  # revealed: GeneratorType[Literal["yield"], Any, Literal["return"]]

def _():
    for value in yields_and_returns():
        reveal_type(value)  # revealed: Literal["yield"]
```

### Implicit returns

As with ordinary functions, reaching the end of the body contributes `None` to the return type.

```py
def values():
    yield 1

def maybe_return(flag: bool):
    yield 1
    if flag:
        return 2

reveal_type(values())  # revealed: GeneratorType[Literal[1], Any, None]
reveal_type(maybe_return(True))  # revealed: GeneratorType[Literal[1], Any, Literal[2] | None]

def _():
    for value in values():
        reveal_type(value)  # revealed: Literal[1]

    for value in maybe_return(True):
        reveal_type(value)  # revealed: Literal[1]
```

### Yield-type inference

The inferred yield type of a generator is the union of the types of all (reachable) `yield`
expressions in its body:

```py
def yield_both(x: int, y: str):
    yield x
    yield y

reveal_type(yield_both(1, "a"))  # revealed: GeneratorType[int | str, Any, None]
```

A bare `yield` adds `None` to the inferred yield type:

```py
def yield_value_and_none(x: int):
    yield x
    yield

reveal_type(yield_value_and_none(1))  # revealed: GeneratorType[int | None, Any, None]
```

A potentially-reachable `yield` expression also contributes:

```py
def yield_maybe(x: int):
    if x > 0:
        yield x
    else:
        yield

reveal_type(yield_maybe(1))  # revealed: GeneratorType[int | None, Any, None]
```

An unreachable `yield` expression does not contribute to the inferred yield type:

```py
def unreachable_yield():
    yield 1
    return "done"
    yield 2  # error: [unreachable-after-terminal-statement]

reveal_type(unreachable_yield())  # revealed: GeneratorType[Literal[1], Any, Literal["done"]]
```

### `yield from`

A `yield from` expression delegates to another generator, yielding all of its values and returning
its final result.

```py
def numbers():
    yield from (1, 2, "three")
    return "done"

reveal_type(numbers())  # revealed: GeneratorType[Literal[1, 2, "three"], Any, Literal["done"]]
```

This also works if the called generator itself needs to be inferred.

```py
def numbers_delegated():
    result = yield from numbers()
    reveal_type(result)  # revealed: Literal["done"]
    return "also done"

reveal_type(numbers_delegated())  # revealed: GeneratorType[Literal[1, 2, "three"], Any, Literal["also done"]]
```

### `yield from` with a `Never` operand

If evaluating the operand never returns, `yield from` contributes nothing to the yield type.

```py
from typing import Never

def fail() -> Never:
    raise RuntimeError

def gen():
    yield 1
    yield from fail()

reveal_type(gen())  # revealed: GeneratorType[Literal[1], Any, None]
```

### Recursive generators

```py
def countdown(n: int):
    yield n
    if n <= 0:
        return 0
    return (yield from countdown(n - 1))

reveal_type(countdown(3))  # revealed: GeneratorType[int, Any, Literal[0]]

def _():
    for value in countdown(3):
        reveal_type(value)  # revealed: int
```

### Generator methods

For an overridable method, ty unions the generator type with `Unknown`.

```py
from typing import final

class Base:
    def values(self):
        yield 1
        return 2

    @final
    def fixed(self):
        yield 1
        return 2

def _(base: Base):
    reveal_type(base.values())  # revealed: GeneratorType[Literal[1], Any, Literal[2]] | Unknown
    reveal_type(base.fixed())  # revealed: GeneratorType[Literal[1], Any, Literal[2]]

    for value in base.values():
        reveal_type(value)  # revealed: Literal[1] | Unknown

    for value in base.fixed():
        reveal_type(value)  # revealed: Literal[1]
```

### Overriding a generator method

An override can return a different kind of iterator or a generator with a different return type, so
we union with `Unknown` in order to maintain Liskov compatibility.

```py
from collections.abc import Iterator

class Base:
    def values(self):
        yield 1
        return "base"

class OverridesWithIterator(Base):
    def values(self) -> Iterator[int]:
        return iter([2])

class OverridesWithOtherGenerator(Base):
    def values(self):
        yield 2
        return "override"

def _(base: Base):
    reveal_type(base.values())  # revealed: GeneratorType[Literal[1], Any, Literal["base"]] | Unknown

    for value in base.values():
        reveal_type(value)  # revealed: Literal[1] | Unknown

    result = yield from base.values()
    reveal_type(result)  # revealed: Literal["base"] | Unknown

def _(iterator: OverridesWithIterator):
    reveal_type(iterator.values())  # revealed: Iterator[int]

    for value in iterator.values():
        reveal_type(value)  # revealed: int

    result = yield from iterator.values()
    reveal_type(result)  # revealed: Unknown

def _(generator: OverridesWithOtherGenerator):
    reveal_type(generator.values())  # revealed: GeneratorType[Literal[2], Any, Literal["override"]] | Unknown

    for value in generator.values():
        reveal_type(value)  # revealed: Literal[2] | Unknown

    result = yield from generator.values()
    reveal_type(result)  # revealed: Literal["override"] | Unknown
```

### Inherited generator annotations

An inherited annotation specifies all three type arguments of the generator.

```py
from collections.abc import Generator

class Base:
    def values(self) -> Generator[int, bytes, str]:
        yield 1
        return "base"

class Derived(Base):
    def values(self):
        yield 2
        return "derived"

def _(derived: Derived):
    reveal_type(derived.values())  # revealed: Generator[int, bytes, str]

    for value in derived.values():
        reveal_type(value)  # revealed: int
```

### Async generators

Calling an async generator function returns an async generator directly.

```py
async def values():
    yield 1
    return

reveal_type(values())  # revealed: AsyncGeneratorType[Literal[1], Any]

async def _():
    async for value in values():
        reveal_type(value)  # revealed: Literal[1]
```

### Overridable async generator methods

```py
class Base:
    async def values(self):
        yield 1

async def _(base: Base):
    reveal_type(base.values())  # revealed: AsyncGeneratorType[Literal[1], Any] | Unknown

    async for value in base.values():
        reveal_type(value)  # revealed: Literal[1] | Unknown
```

### Inherited async generator annotations

An async generator override inherits the base method's annotation without awaiting it.

```py
from collections.abc import AsyncIterator

class Base:
    async def values(self) -> AsyncIterator[int]:
        yield 1

class Derived(Base):
    async def values(self):
        yield 2

async def _(derived: Derived):
    reveal_type(derived.values())  # revealed: AsyncIterator[int]

    async for value in derived.values():
        reveal_type(value)  # revealed: int
```

## Asynchronous functions

For async functions, the inferred return type will be wrapped in `CoroutineType`:

```py
async def async_func():
    return 1

# TODO: should be `def async_func() -> CoroutineType[Any, Any, Literal[1]]`
reveal_type(async_func)  # revealed: def async_func() -> CoroutineType[Any, Any, Unknown]

async def caller():
    result = async_func()
    reveal_type(result)  # revealed: CoroutineType[Any, Any, Literal[1]]
    reveal_type(await result)  # revealed: Literal[1]
```

## Recursive asynchronous functions

```py
async def countdown(n: int):
    if n <= 0:
        return 0
    return await countdown(n - 1)

async def caller():
    reveal_type(await countdown(3))  # revealed: Literal[0]
```

## Asynchronous methods

### Overridable methods

As with synchronous methods, a subclass can override the method and return a different type. ty
includes `Unknown` in the awaited result to account for this possibility.

```py
class Base:
    async def overridable(self):
        return 1

async def caller(base: Base):
    reveal_type(await base.overridable())  # revealed: Literal[1] | Unknown
```

### Final methods

Subclasses cannot override a final method, so ty uses the inferred result without adding `Unknown`.

```py
from typing import final

class Base:
    @final
    async def fixed(self):
        return 2

async def caller(base: Base):
    reveal_type(await base.fixed())  # revealed: Literal[2]
```

### Overriding an asynchronous method

An inherited return annotation takes precedence over the result inferred from the method body.

```py
class Base:
    async def inherited(self) -> str:
        return "base"

class Derived(Base):
    async def inherited(self):
        return "derived"

async def caller(derived: Derived):
    reveal_type(await derived.inherited())  # revealed: str
```

### Overriding a synchronous method that returns an awaitable

An asynchronous method can also override a synchronous method that returns `Awaitable[int]`.

```py
from collections.abc import Awaitable

class Base:
    def future(self) -> Awaitable[int]:
        raise NotImplementedError

class Derived(Base):
    async def future(self):
        return 42

async def caller(derived: Derived):
    reveal_type(await derived.future())  # revealed: int
```

## Decorated functions

Decorators that pass through the original function should not affect return type inference:

```py
from typing import Callable

def identity_1[T](func: T) -> T:
    return func

@identity_1
def returns_1():
    return 1

reveal_type(returns_1())  # revealed: Literal[1]
```

This should also work with decorators that use `Callable` and `ParamSpec`:

```py
def identity_2[**P, R](func: Callable[P, R]) -> Callable[P, R]:
    return func

@identity_2
def returns_2():
    return 2

# TODO: should be `Literal[2]`
reveal_type(returns_2())  # revealed: Unknown
```

In principle, return type inference can also be used to support unannotated decorators, but this
might be much harder to support:

```py
def identity_3(func):
    return func

@identity_3  # error: [dynamic-function-decorator-return]
def returns_3():
    return 3

# TODO: should ideally be `Literal[3]`
reveal_type(returns_3())  # revealed: Unknown

def replace(func):
    def returns_str():
        return "a"
    return returns_str

@replace
def returns_4_but_will_be_replaced():
    return 4

reveal_type(returns_4_but_will_be_replaced())  # revealed: Literal["a"]
```

## Decorated classes

When the inner decorator's return type is inferred, we still check the original class body. The
decorated name takes the type returned by the outer decorator.

```py
from typing import Final

def identity(cls: type):
    return cls

def replace(cls: type) -> type[bool]:
    return bool

@replace
@identity
class C:
    value: Final[int]  # error: [final-without-value]

reveal_type(C)  # revealed: <class 'bool'>
```

## Methods

### Overrides

Methods on classes need special treatment for return type inference, since they can be overridden on
a subclass. To illustrate, consider the following example:

```py
class Base:
    def method(self) -> int | str:
        return 1

class Derived(Base):
    def method(self) -> int | str:
        return "a"
```

This is perfectly valid code. But now consider what happens if we remove the return type
annotations. If we were to infer `Literal[1]` or `int` as the return type of `Base.method`, just
like we do for free functions, we would consider `Derived.method` to be an invalid override, since
it returns a `str`. To maintain the gradual guarantee, we would need to infer the return type of
`Base.method` as `Literal[1] | Unknown`. This might be fine in practice, but if users don't like
seeing those unions with `Unknown`, we might also consider just inferring `int` as the return type
of `Base.method`, accepting the fact that it will lead to some false positives. We should definitely
promote to `int` though (instead of `Literal[1]`), or otherwise we would even get errors on an
override that returns `2`.

So here is the example without return type annotations:

```py
class BaseNA:
    def method(self):
        return 1

class DerivedNA(BaseNA):
    def method(self):
        return "a"

def _(base: BaseNA, derived: DerivedNA):
    reveal_type(base.method())  # revealed: Literal[1] | Unknown
    reveal_type(derived.method())  # revealed: Literal["a"] | Unknown
```

### Final classes and methods

A method on a final class, or a final method, cannot be overridden. So its inferred return type can
be precise and does not need to be widened:

```py
from typing import final

@final
class FinalClass:
    def method(self):
        return 1

class SomeClass:
    @final
    def final_method(self):
        return "a"

reveal_type(FinalClass().method())  # revealed: Literal[1]
reveal_type(SomeClass().final_method())  # revealed: Literal["a"]
```

### Overriding annotated base class methods

Another interesting case is when the base class method has an explicit return type annotation, but
the child class does not:

```py
class Parent:
    def method(self) -> int | None:
        return None

class Child(Parent):
    def method(self):
        return 1
```

In this case, we let the child class "inherit" the base class annotation:

```py
reveal_type(Child().method())  # revealed: int | None
```

This also works for subclasses further down:

```py
class GrandChild(Child):
    def method(self):
        return 2

reveal_type(GrandChild().method())  # revealed: int | None
```

The inherited return annotation takes precedence over the inferred body return type, even if a
subclass method returns an incompatible value:

```py
class IncompatibleChild(Parent):
    def method(self):
        # TODO: This should be an invalid-explicit-return error.
        return "a"

reveal_type(IncompatibleChild().method())  # revealed: int | None
```

### Methods that return `None` or `Never`

If a method returns `None` (explicitly or implicitly), or always raises, it seems particularly
important to widen the return type to `None | Unknown` and `Unknown`, respectively, since those
might just be base class implementations which are meant to be specialized in subclasses.

```py
class Task:
    def compute(self):
        return None

class IntTask(Task):
    def compute(self):
        return 1

class Job:
    def run(self):
        raise NotImplementedError

class IntJob(Job):
    def run(self):
        return 1

def _(task: Task, job: Job):
    reveal_type(task.compute())  # revealed: None | Unknown
    reveal_type(job.run())  # revealed: Unknown
```

For the child classes, we can infer a stricter (wider) return type based on their own
implementations. Unioning in the inferred return type of the child method body seems appropriate:

```py
# Here, the return types could plausibly also include `None` from the base class method, but since we
# union with `Unknown` right now, we don't impose any strict constraints on child classes of `IntTask`
# and `IntJob`, so maybe just returning `Literal[1] | Unknown` is even better, because including `None`
# could also lead to false positives (the actual methods here cannot actually return `None).
reveal_type(IntTask().compute())  # revealed: Literal[1] | Unknown
reveal_type(IntJob().run())  # revealed: Literal[1] | Unknown
```

### Abstract methods

Abstract methods often have a no-op body, and even if they contain an implementation, we treat their
return type as unknown, based on the assumption that these default implementations are often not a
reliable indicator of the actual contract that subclass methods are expected to fulfill.

```py
from abc import ABC, abstractmethod

class Abstract(ABC):
    @abstractmethod
    def get(self): ...
    @abstractmethod
    def get_with_default_implementation(self):
        return 1

def _(abstract: Abstract):
    reveal_type(abstract.get())  # revealed: Unknown
    reveal_type(abstract.get_with_default_implementation())  # revealed: Unknown
```

Concrete overrides still infer their own return types:

```py
class Concrete(Abstract):
    def get(self):
        return 1

    def get_with_default_implementation(self):
        return "a string"

def _(concrete: Concrete):
    reveal_type(concrete.get())  # revealed: Literal[1] | Unknown
    reveal_type(concrete.get_with_default_implementation())  # revealed: Literal["a string"] | Unknown
```

### Protocol methods

The same reasoning applies for methods on protocols.

```py
from typing import Protocol

class Abstract(Protocol):
    def get(self): ...
    def get_with_default_implementation(self):
        return 1

def _(abstract: Abstract):
    reveal_type(abstract.get())  # revealed: Unknown
    reveal_type(abstract.get_with_default_implementation())  # revealed: Unknown

class Concrete(Abstract):
    def get(self):
        return 1

    def get_with_default_implementation(self):
        return 1

def _(concrete: Concrete):
    reveal_type(concrete.get())  # revealed: Literal[1] | Unknown
    reveal_type(concrete.get_with_default_implementation())  # revealed: Literal[1] | Unknown
```

### `__new__`

`__new__` methods are currently excluded from return type inference, for two reasons. First, there
is very little gain from inferring the return type, as most `__new__` methods simply return an
instance of the class. This common case is already handled by a heuristic that makes this
assumption. And second, `__new__` is such a special method that inferring imprecise or
overly-precise types can lead to downstream problems in constructor call inference.

So *in principle*, we could infer `Literal["special"]` as the return type here, but we currently do
not.

```py
class Special:
    def __new__(cls):
        return "special"

# Could ideally be `Literal["special"]` or `Literal["special"] | Unknown`
reveal_type(Special())  # revealed: Special
```

Whether we support return type inference on `__new__` or not, the following constructor calls should
be inferred as creating an instance of the class:

```py
class Normal:
    def __new__(cls):
        return super().__new__(cls)

reveal_type(Normal())  # revealed: Normal

class Direct:
    def __new__(cls):
        return object.__new__(cls)

reveal_type(Direct())  # revealed: Direct
```

### `__init__`

`__init__` methods are expected to return `None`, and if they don't, the runtime will raise a
`TypeError`. So there is very little gain from inferring the return type of `__init__`, and we
currently exclude them explicitly:

```py
class StrangeInit:
    def __init__(self):
        return "strange"

# This raises a `TypeError` at runtime:
instance = StrangeInit()

# This returns `"strange"` at runtime (with whatever argument you pass in), but we
# do not attempt to infer the return type of `__init__`, so it's just `Unknown`:
reveal_type(StrangeInit.__init__(instance))  # revealed: Unknown
```

### Methods returning `self`

A method that returns `self` should have its return type inferred as `Self`, so that subclasses get
the return type specialized accordingly:

```py
class Fluent:
    def set_value(self, value: int):
        self.value = value
        return self

Fluent().set_value(1).set_value(2)

reveal_type(Fluent().set_value(1))  # revealed: Fluent | Unknown

class FluentSub(Fluent): ...

FluentSub().set_value(1).set_value(2)

reveal_type(FluentSub().set_value(1))  # revealed: FluentSub | Unknown
```

This also works when the type of `self` has been widened or narrowed:

```py
class WidenedReceiver:
    def method(self: object):
        return self

class NarrowedReceiver:
    def method(self: NarrowedReceiverSub):
        return self

class NarrowedReceiverSub(NarrowedReceiver): ...

# TODO: Should be `def method(self: object) -> object`
reveal_type(WidenedReceiver.method)  # revealed: def method(self: object) -> Unknown

# TODO: Should be `def method(self: NarrowedReceiverSub) -> NarrowedReceiverSub`
reveal_type(NarrowedReceiver.method)  # revealed: def method(self: NarrowedReceiverSub) -> Unknown
```

### Methods returning `cls`

Similar to the above, a classmethod that returns `cls` should have its return type inferred as
`type[Self]`:

```py
class Factory:
    @classmethod
    def reference(cls):
        return cls

    @classmethod
    def create(cls):
        return cls()

class FactorySub(Factory): ...

reveal_type(Factory.reference())  # revealed: type[Factory] | Unknown
reveal_type(Factory.create())  # revealed: Factory | Unknown
reveal_type(FactorySub.reference())  # revealed: type[FactorySub] | Unknown
reveal_type(FactorySub.create())  # revealed: FactorySub | Unknown
```

### Methods returning class-scoped type variables

If the inferred return type refers to a class-scoped type variable, it should be specialized
accordingly.

```py
class Pair[X, Y]:
    def __init__(self, first: X, second: Y):
        self.first = first
        self.second = second

    def get_first(self):
        return self.first

    def get_second(self):
        return self.second

    def get_both(self):
        return self.first, self.second

def _(pair_int_str: Pair[int, str]):
    reveal_type(pair_int_str.get_first())  # revealed: int | Unknown
    reveal_type(pair_int_str.get_second())  # revealed: str | Unknown
    reveal_type(pair_int_str.get_both())  # revealed: tuple[int, str] | Unknown
```

This also works for classmethods:

```py
class Factory[T]:
    @classmethod
    def identity(cls, value: T):
        return value

reveal_type(Factory[int].identity(1))  # revealed: int | Unknown
```

Static methods also retain the class's type arguments:

```py
class Box[T]:
    @staticmethod
    def identity(value: T):
        return value

reveal_type(Box[int].identity(1))  # revealed: int | Unknown
value: int = Box[int].identity(1)  # ok
```

## Overloaded functions

Return type inference (on the actual implementation function) should not influence the return type
of the overload set somehow:

```py
from typing import overload

@overload
def func(x: int) -> int: ...
@overload
def func(x: str) -> str: ...
def func(x):
    # This wrong return type should not affect the overall return type
    # TODO: Ideally, this would be an error
    return b"wrong"

reveal_type(func(1))  # revealed: int
reveal_type(func("a"))  # revealed: str
```

## Stub files and `TYPE_CHECKING` blocks

### Stub files

Stub bodies do not provide return type information. An omitted annotation remains `Unknown`, even
when the body contains an actual `return` statement:

`library.pyi`:

```pyi
def value(): ...
def seems_to_return_1():
    return 1
```

`main.py`:

```py
from library import seems_to_return_1, value

reveal_type(value())  # revealed: Unknown
reveal_type(seems_to_return_1())  # revealed: Unknown
```

### `TYPE_CHECKING` blocks

We treat `if TYPE_CHECKING` blocks in the same way as stubs, and disable return type inference
completely for functions defined within such blocks:

```py
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    def seems_to_return_1():
        return 1

reveal_type(seems_to_return_1())  # revealed: Unknown
```

## Recursive functions

### Basic

Recursive functions can make return type inference more interesting, since type inference of the
returned expression can be self-referential:

```py
def factorial(n: int):
    if n == 0:
        return 1
    return n * factorial(n - 1)

# TODO: Should ideally be `def factorial(n: int) -> int`
reveal_type(factorial)  # revealed: def factorial(n: int) -> Unknown
reveal_type(factorial(5))  # revealed: int

def fibonacci(n: int):
    if n == 0:
        return 0
    if n == 1:
        return 1
    return fibonacci(n - 1) + fibonacci(n - 2)

# TODO: Should ideally be `def fibonacci(n: int) -> int`
reveal_type(fibonacci)  # revealed: def fibonacci(n: int) -> Unknown
reveal_type(fibonacci(5))  # revealed: int
```

In some cases, fixed-point iteration might be able to determine a precise return type:

```py
def alternating(n: int):
    if n <= 0:
        return 1
    return -alternating(n - 1)

# TODO: Should ideally be `Literal[-1, 1]`, or at least `Literal[-1, 1] | Unknown`
reveal_type(alternating(3))  # revealed: int
```

### Divergent

A function that would never return normally should still be analyzed without errors:

```py
def divergent():
    return divergent()

# Should ideally be `Never`
reveal_type(divergent())  # revealed: Divergent

def expanding(x):
    return (expanding(x), expanding(x))

# Should ideally be `Never` or `tuple[Never, Never]`
reveal_type(expanding(5))  # revealed: tuple[Divergent, Divergent]
```

### Mutual recursion

Functions that mutually depend on each others' return values can also be analyzed:

```py
def left(n: int):
    if n <= 0:
        return 1
    return right(n - 1)

def right(n: int):
    if n <= 0:
        return "a"
    return left(n - 1)

reveal_type(left(3))  # revealed: Literal[1, "a"]
reveal_type(right(3))  # revealed: Literal["a", 1]
```

### Recursive mapping unpacking

Unpacking a child node inside `__getitem__` depends on the return type we are inferring.

```py
class Node:
    child: Node | None = None

    def keys(self) -> list[str]:
        return ["child"]

    def __getitem__(self, key: str):
        if self.child is None:
            return None
        return {**self.child}

reveal_type({**Node()})  # revealed: dict[str, None | dict[str, Divergent] | Unknown]
```

## Edge cases

### `functools.wraps`

Consider this untyped decorator using `functools.wraps`:

```py
from functools import wraps

def logged(func):
    @wraps(func)
    def wrapper(arg):
        print("Calling", func.__name__)
        return func(arg)
    return wrapper
```

typeshed annotates `functools.wraps` as returning an instance of `_Wrapper`, which when applied as a
decorator to a function returns an instance of `_Wrapped`. This is a typeshed helper that can be
called like the original function, and adds attributes like `__wrapped__` that exist on the wrapped
function at runtime. With return type inference, those `_Wrapped` instances can show up as the
return type of `logged(..)` calls. For example:

```py
logging_len = logged(len)

reveal_type(logging_len)  # revealed: _Wrapped[(...), Unknown, (arg), Unknown]
```

The wrapped function can be called, and the `__wrapped__` attribute can be accessed:

```py
logging_len([1, 2, 3])
logging_len.__wrapped__
```

When a method is decorated with `logged`, the descriptor behavior of the method should be preserved,
i.e. `method` should be callable with an implicitly bound `self` argument:

```py
class C:
    @logged
    def method(self):
        return 42

instance = C()
instance.method()
```

Calling `method` on the class object itself is also possible:

```py
C.method(instance)  # also no diagnostic
```

### `NotImplemented`

An unannotated `__eq__` method inherits the `bool` return annotation from `object.__eq__`, so
returning `NotImplemented` does not affect the inferred return type, which remains `bool`:

```py
class C:
    def __init__(self, x):
        self.x = x

    def __eq__(self, other):
        if not isinstance(other, C):
            return NotImplemented
        return self.x == other.x

reveal_type(C.__eq__(C(1), C(2)))  # revealed: bool
```

Consequently, the following two comparisons, which implicitly call `C.__eq__`, also have a `bool`
result:

```py
reveal_type(C(1) == C(2))  # revealed: bool
reveal_type(C(1) == "something else")  # revealed: bool
```
