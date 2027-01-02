# Generic functions: PEP 695 syntax

```toml
[environment]
python-version = "3.12"
```

## Typevar must be used at least twice

If you're only using a typevar for a single parameter, you don't need the typevar — just use
`object` (or the typevar's upper bound):

```py
# TODO: error, should be (x: object)
def typevar_not_needed[T](x: T) -> None:
    pass

# TODO: error, should be (x: int)
def bounded_typevar_not_needed[T: int](x: T) -> None:
    pass
```

Typevars are only needed if you use them more than once. For instance, to specify that two
parameters must both have the same type:

```py
def two_params[T](x: T, y: T) -> T:
    return x
```

or to specify that a return value is the same as a parameter:

```py
def return_value[T](x: T) -> T:
    return x
```

## Inferring generic typed-dictionary parameters

A type variable that appears only inside a typed dictionary still makes the function generic, so
specialized typed dictionaries can be passed to it.

```py
from typing import TypedDict

class Item[T](TypedDict):
    value: T

def accept[T](value: Item[T]) -> None: ...

item: Item[int] = {"value": 1}

reveal_type(accept)  # revealed: def accept[T](value: Item[T]) -> None
accept(item)
```

The field type also determines the return type of a generic call.

```py
def get_value[T](item: Item[T]) -> T:
    return item["value"]

reveal_type(get_value(item))  # revealed: int
```

## Compatibility with legacy type variables

A function with its own PEP 695 type parameter list cannot also introduce a legacy type variable.
Functions without a PEP 695 list can still use the traditional implicit generic-function syntax.

```py
from typing import TypeVar

K = TypeVar("K")
L = TypeVar("L")

def identity(value: K) -> K:
    return value

class C[V]:
    def legacy(self, value: V, other: K) -> V | K:
        raise NotImplementedError

    # error: [unbound-type-variable] "Legacy type variable `K` cannot be used in a function with PEP 695 type parameters"
    # error: [unbound-type-variable] "Legacy type variable `L` cannot be used in a function with PEP 695 type parameters"
    def mixed[M](self, value: M, other: K, another: L) -> M | K | L:
        raise NotImplementedError
```

Each typevar must also appear _somewhere_ in the parameter list:

```py
def absurd[T]() -> T:
    # There's no way to construct a T!
    raise ValueError("absurd")
```

## Inferring generic function parameter types

If the type of a generic function parameter is a typevar, then we can infer what type that typevar
is bound to at each call site.

```py
def f[T](x: T) -> T:
    return x

reveal_type(f(1))  # revealed: Literal[1]
reveal_type(f(1.0))  # revealed: float*
reveal_type(f(True))  # revealed: Literal[True]
reveal_type(f("string"))  # revealed: Literal["string"]
```

An inferred specialization preserves a PEP 695 type alias when it is the only inferred lower bound.
This keeps diagnostics expressed in terms of the alias instead of expanding it to the underlying
type.

```py
type Scalar = int

def takes_str(value: str) -> None:
    pass

def check_alias(value: Scalar) -> None:
    # error: [invalid-argument-type] "Argument to function `takes_str` is incorrect: Expected `str`, found `Scalar`"
    takes_str(f(value))
```

A PEP 695 type alias is also preserved when relating one generic function to a generic callback.
This lets us infer the callback's return type from the members of the alias.

```py
from collections.abc import Callable

type Items = tuple[int] | tuple[str]

def identity[T](value: T) -> T:
    return value

def extract[T](callback: Callable[[Items], tuple[T]]) -> T:
    raise NotImplementedError

result = extract(identity)

# revealed: str | int
reveal_type(result)

# error: [missing-attribute] "Object of type `str | int` has no attribute `nonexistent`"
result.nonexistent()
```

## Inferring a type variable through an identity alias

The expected callback return type `Id[R]` expands to `R`, so a callback returning the caller's type
variable `T` lets us infer `T` for `R`.

```py
from collections.abc import Callable

type Id[T] = T

def run[R](callback: Callable[[], Id[R]]) -> R:
    return callback()

def check[T](callback: Callable[[], T]):
    reveal_type(run(callback))  # revealed: T@check
```

## Conditional imports of `Type`

Either binding of `Type` lets ty infer `T` from the class passed to `make`.

```py
try:
    from typing import Type
except ImportError:
    Type = type

def make[T](cls: Type[T]) -> T:
    reveal_type(cls)  # revealed: type[T@make]
    return cls()

reveal_type(make(int))  # revealed: int
```

## Inferring “deep” generic parameter types

The matching up of call arguments and discovery of constraints on typevars can be a recursive
process for arbitrarily-nested generic classes and protocols in parameters.

TODO: Note that we can currently only infer a specialization for a generic protocol when the
argument _explicitly_ implements the protocol by listing it as a base class.

```py
from typing import Protocol, TypeVar

S = TypeVar("S", covariant=True)

class CanIndex(Protocol[S]):
    def __getitem__(self, index: int, /) -> S: ...

class ExplicitlyImplements[T](CanIndex[T]):
    def __getitem__(self, index: int, /) -> T:
        raise NotImplementedError

class SubProtocol[T](CanIndex[T], Protocol): ...

def takes_in_list[T](x: list[T]) -> list[T]:
    return x

def takes_in_protocol[T](x: CanIndex[T]) -> T:
    return x[0]

def deep_list(x: list[str]) -> None:
    reveal_type(takes_in_list(x))  # revealed: list[str]
    reveal_type(takes_in_protocol(x))  # revealed: str

def deeper_list(x: list[set[str]]) -> None:
    reveal_type(takes_in_list(x))  # revealed: list[set[str]]
    reveal_type(takes_in_protocol(x))  # revealed: set[str]

def deep_explicit(x: ExplicitlyImplements[str]) -> None:
    reveal_type(takes_in_protocol(x))  # revealed: str

def deeper_explicit(x: ExplicitlyImplements[set[str]]) -> None:
    reveal_type(takes_in_protocol(x))  # revealed: set[str]

def deep_subprotocol(x: SubProtocol[str]) -> None:
    reveal_type(takes_in_protocol(x))  # revealed: str

def deeper_subprotocol(x: SubProtocol[set[str]]) -> None:
    reveal_type(takes_in_protocol(x))  # revealed: set[str]

def itself(x: CanIndex[str]) -> None:
    reveal_type(takes_in_protocol(x))  # revealed: str

def deep_itself(x: CanIndex[set[str]]) -> None:
    reveal_type(takes_in_protocol(x))  # revealed: set[str]

def takes_in_type[T](x: type[T]) -> type[T]:
    return x

reveal_type(takes_in_type(int))  # revealed: type[int]
```

This also works when passing in arguments that are subclasses of the parameter type.

```py
class Sub(list[int]): ...
class GenericSub[T](list[T]): ...

reveal_type(takes_in_list(Sub()))  # revealed: list[int]
reveal_type(takes_in_protocol(Sub()))  # revealed: int

reveal_type(takes_in_list(GenericSub[str]()))  # revealed: list[str]
reveal_type(takes_in_protocol(GenericSub[str]()))  # revealed: str

class ExplicitSub(ExplicitlyImplements[int]): ...
class ExplicitGenericSub[T](ExplicitlyImplements[T]): ...

reveal_type(takes_in_protocol(ExplicitSub()))  # revealed: int
reveal_type(takes_in_protocol(ExplicitGenericSub[str]()))  # revealed: str
```

Protocol inference should also preserve unions of structurally matching arguments:

```py
from typing import Protocol

class A:
    def foo(self) -> "A":
        raise NotImplementedError

class B:
    def foo(self) -> "B":
        raise NotImplementedError

class SupportsFoo[T](Protocol):
    def foo(self) -> T: ...

def takes_in_supports_foo[T](obj: SupportsFoo[T]) -> T:
    raise NotImplementedError

def _(a: A, b: B, x: A | B):
    reveal_type(takes_in_supports_foo(a))  # revealed: A
    reveal_type(takes_in_supports_foo(b))  # revealed: B
    reveal_type(takes_in_supports_foo(x))  # revealed: A | B
```

## Inferring through nested nominal generic classes

When a nominal generic class is nested inside another, the outer class determines whether the inner
specialization contributes a lower bound, an upper bound, or both.

```py
class Covariant[T]:
    def get(self) -> T:
        raise NotImplementedError

class Contravariant[T]:
    def put(self, value: T) -> None: ...

class Invariant[T]:
    value: T

class Producer[T]:
    def get(self) -> T:
        raise NotImplementedError

def covariant[T](container: Covariant[Producer[T]], value: T) -> T:
    return value

def contravariant[T](container: Contravariant[Producer[T]], value: T) -> T:
    return value

def invariant[T](container: Invariant[Producer[T]], value: T) -> T:
    return value
```

Covariance permits the broader `Base`, contravariance accepts the narrower `Derived`, and invariance
preserves `Middle`.

```py
class Base: ...
class Middle(Base): ...
class Derived(Middle): ...

reveal_type(covariant(Covariant[Producer[Middle]](), Base()))  # revealed: Base
reveal_type(contravariant(Contravariant[Producer[Middle]](), Derived()))  # revealed: Derived
reveal_type(invariant(Invariant[Producer[Middle]](), Middle()))  # revealed: Middle
```

## Inferring through nested generic protocols

Generic protocols must preserve the variance of the outer class when constructing their structural
constraints, just as nominal generic classes do.

```py
from typing import Protocol

class Covariant[T]:
    def get(self) -> T:
        raise NotImplementedError

class Contravariant[T]:
    def put(self, value: T) -> None: ...

class Invariant[T]:
    value: T

class Producer[T](Protocol):
    def get(self) -> T: ...

def covariant[T](container: Covariant[Producer[T]], value: T) -> T:
    return value

def contravariant[T](container: Contravariant[Producer[T]], value: T) -> T:
    return value

def invariant[T](container: Invariant[Producer[T]], value: T) -> T:
    return value
```

A covariant outer class permits the broader `Base`, a contravariant class accepts the narrower
`Derived`, and an invariant class requires exactly `Middle`.

```py
class Base: ...
class Middle(Base): ...
class Derived(Middle): ...

reveal_type(covariant(Covariant[Producer[Middle]](), Base()))  # revealed: Base
reveal_type(contravariant(Contravariant[Producer[Middle]](), Derived()))  # revealed: Derived
reveal_type(invariant(Invariant[Producer[Middle]](), Middle()))  # revealed: Middle
invariant(Invariant[Producer[Middle]](), Base())  # error: [invalid-argument-type]
```

When the same protocol specialization appears first contravariantly and then covariantly, both
relationships contribute their constraints even though the formal and actual types are identical.

```py
class MixedVariance[First, Second]:
    def put(self, value: First) -> None: ...
    def get(self) -> Second:
        raise NotImplementedError

def repeated_polarity[T](container: MixedVariance[Producer[T], Producer[T]], witness: T) -> T:
    return witness

reveal_type(repeated_polarity(MixedVariance[Producer[Middle], Producer[Middle]](), Derived()))  # revealed: Middle
```

A consuming protocol reverses the relationship once more. Nesting that protocol inside a
contravariant class therefore turns its upper bound back into a lower bound.

```py
class Consumer[T](Protocol):
    def put(self, value: T) -> None: ...

def consumer[T](container: Covariant[Consumer[T]], value: T) -> T:
    return value

def double_contravariant[T](container: Contravariant[Consumer[T]], value: T) -> T:
    return value

reveal_type(consumer(Covariant[Consumer[Middle]](), Derived()))  # revealed: Derived
reveal_type(double_contravariant(Contravariant[Consumer[Middle]](), Derived()))  # revealed: Middle
```

A structural protocol method must also preserve its inferred parameters under either outer variance,
even when its nominal implementation is rejected by the wrapper.

```py
from typing import Callable

class Runner[**P](Protocol):
    def run(self, *args: P.args, **kwargs: P.kwargs) -> None: ...

class StringRunner:
    def run(self, value: str) -> None: ...

def invariant_runner[**P](container: Invariant[Runner[P]]) -> Callable[P, None]:
    raise NotImplementedError

def contravariant_runner[**P](container: Contravariant[Runner[P]]) -> Callable[P, None]:
    raise NotImplementedError

invariant_run = invariant_runner(Invariant[StringRunner]())  # error: [invalid-argument-type]
reveal_type(invariant_run)  # revealed: (value: str) -> None
invariant_run(1)  # error: [invalid-argument-type]

contravariant_run = contravariant_runner(Contravariant[StringRunner]())  # error: [invalid-argument-type]
reveal_type(contravariant_run)  # revealed: (value: str) -> None
contravariant_run(1)  # error: [invalid-argument-type]
```

## Inferring through nested generic callables

Callable return types are covariant, but nesting a callable inside a contravariant or invariant
generic class changes which constraints its return type supplies.

```py
from typing import Callable, overload

class Covariant[T]:
    def __init__(self, *values: T) -> None: ...
    def get(self) -> T:
        raise NotImplementedError

class Contravariant[T]:
    def __init__(self, *values: T) -> None: ...
    def put(self, value: T) -> None: ...

class Invariant[T]:
    def __init__(self, *values: T) -> None: ...
    value: T

def covariant[T](container: Covariant[Callable[[], T]], value: T) -> T:
    return value

def contravariant[T](container: Contravariant[Callable[[], T]], value: T) -> T:
    return value

def invariant[T](container: Invariant[Callable[[], T]], value: T) -> T:
    return value

class Base: ...
class Middle(Base): ...
class Derived(Middle): ...

reveal_type(covariant(Covariant[Callable[[], Middle]](), Base()))  # revealed: Base
reveal_type(contravariant(Contravariant[Callable[[], Middle]](), Derived()))  # revealed: Derived
reveal_type(invariant(Invariant[Callable[[], Middle]](), Middle()))  # revealed: Middle
invariant(Invariant[Callable[[], Middle]](), Base())  # error: [invalid-argument-type]
```

The same callable specialization can contribute both an upper and a lower bound when it appears
first in a contravariant position and then in a covariant position.

```py
class MixedVariance[First, Second]:
    def put(self, value: First) -> None: ...
    def get(self) -> Second:
        raise NotImplementedError

def repeated_polarity[T](container: MixedVariance[Callable[[], T], Callable[[], T]], witness: T) -> T:
    return witness

reveal_type(repeated_polarity(MixedVariance[Callable[[], Middle], Callable[[], Middle]](), Derived()))  # revealed: Middle
```

An unrelated ParamSpec preserves contravariance; TypeVarTuples still lose it through legacy
inference.

```py
def with_paramspec[T, **P](container: Contravariant[Callable[[], T]], value: T, unrelated: Callable[P, None]) -> T:
    return value

def with_typevartuple[T, *Ts](container: Contravariant[Callable[[], T]], value: T, unrelated: tuple[*Ts]) -> T:
    return value

def unrelated(value: str) -> None: ...

reveal_type(with_paramspec(Contravariant[Callable[[], Middle]](), Derived(), unrelated))  # revealed: Derived
# TODO: Should reveal `Derived` when an unrelated TypeVarTuple no longer disables contravariance.
reveal_type(with_typevartuple(Contravariant[Callable[[], Middle]](), Derived(), ("value",)))  # revealed: Middle
```

A union of callable return types offers alternative upper bounds; a compatible arm must not be
rejected just because another arm is incompatible.

```py
reveal_type(contravariant(Contravariant[Callable[[], Middle] | Callable[[], str]](), Derived()))  # revealed: Derived
```

Covariance accepts an overloaded callable when one overload matches. Contravariance and invariance
additionally require the formal callable to cover every overload, so an extra `str` overload is
incompatible with a callable accepting only `int`.

```py
@overload
def overloaded(value: int, /) -> Middle: ...
@overload
def overloaded(value: str, /) -> Middle: ...
def overloaded(value: int | str, /) -> Middle:
    raise NotImplementedError

def covariant_overload[T](container: Covariant[Callable[[int], T]]) -> T:
    raise NotImplementedError

def contravariant_overload[T](container: Contravariant[Callable[[int], T]]) -> T:
    raise NotImplementedError

def invariant_overload[T](container: Invariant[Callable[[int], T]]) -> T:
    raise NotImplementedError

reveal_type(covariant_overload(Covariant(overloaded)))  # revealed: Middle
contravariant_overload(Contravariant(overloaded))  # error: [invalid-argument-type]
invariant_overload(Invariant(overloaded))  # error: [invalid-argument-type]
```

When every overload is covered by the formal `int` parameter, all three wrapper variances accept it.

```py
@overload
def covered(value: bool, /) -> Middle: ...
@overload
def covered(value: int, /) -> Middle: ...
def covered(value: int, /) -> Middle:
    raise NotImplementedError

reveal_type(covariant_overload(Covariant(covered)))  # revealed: Middle
reveal_type(contravariant_overload(Contravariant(covered)))  # revealed: Middle
reveal_type(invariant_overload(Invariant(covered)))  # revealed: Middle
```

Callable parameter types are already contravariant. An outer contravariant class reverses their
relationship a second time, producing the same lower bound as a covariant callable return type.

```py
def consumer[T](container: Covariant[Callable[[T], None]], value: T) -> T:
    return value

def double_contravariant[T](container: Contravariant[Callable[[T], None]], value: T) -> T:
    return value

reveal_type(consumer(Covariant[Callable[[Middle], None]](), Derived()))  # revealed: Derived
reveal_type(double_contravariant(Contravariant[Callable[[Middle], None]](), Derived()))  # revealed: Middle
```

A `Concatenate` prefix is positional-only, so these wrapped callbacks do not match the formal
parameter exactly. Their remaining parameters and ordinary return type variable must still be
inferred precisely under either outer polarity.

```py
from typing import Concatenate

class InvariantCallback[T]:
    def __init__(self, callback: T) -> None: ...
    callback: T

class ContravariantCallback[T]:
    def __init__(self, callback: T) -> None: ...
    def put(self, callback: T) -> None: ...

def invariant_tail[**P, R](
    container: InvariantCallback[Callable[Concatenate[object, P], R]],
) -> Callable[P, R]:
    raise NotImplementedError

def contravariant_tail[**P, R](
    container: ContravariantCallback[Callable[Concatenate[object, P], R]],
) -> Callable[P, R]:
    raise NotImplementedError

def original(first: object, value: str) -> int:
    return len(value)

invariant_callback = InvariantCallback(original)
invariant_remaining = invariant_tail(invariant_callback)  # error: [invalid-argument-type]
reveal_type(invariant_remaining)  # revealed: (value: str) -> int
invariant_remaining(1)  # error: [invalid-argument-type]
invariant_remaining("valid").missing_attribute  # error: [missing-attribute]

contravariant_callback = ContravariantCallback(original)
contravariant_remaining = contravariant_tail(contravariant_callback)  # error: [invalid-argument-type]
reveal_type(contravariant_remaining)  # revealed: (value: str) -> int
contravariant_remaining(1)  # error: [invalid-argument-type]
contravariant_remaining("valid").missing_attribute  # error: [missing-attribute]
```

A higher-order callback must retain its inferred parameter list under both outer variances, even
when assigning the result causes the outer argument to be rejected. Its callback parameter can
accept either the declared prefix or a narrower derived prefix.

```py
def accepts_exact(callback: Callable[[Base, str], None]) -> None: ...
def accepts_narrower(callback: Callable[[Derived, str], None]) -> None: ...
def invariant_higher_order[**P](
    container: InvariantCallback[Callable[[Callable[Concatenate[Base, P], None]], None]],
) -> Callable[P, None]:
    raise NotImplementedError

def contravariant_higher_order[**P](
    container: ContravariantCallback[Callable[[Callable[Concatenate[Base, P], None]], None]],
) -> Callable[P, None]:
    raise NotImplementedError

invariant_exact_callback = InvariantCallback(accepts_exact)
invariant_exact = invariant_higher_order(invariant_exact_callback)  # error: [invalid-argument-type]
reveal_type(invariant_exact)  # revealed: (str, /) -> None
invariant_exact(1)  # error: [invalid-argument-type]

invariant_narrower_callback = InvariantCallback(accepts_narrower)
invariant_narrower = invariant_higher_order(invariant_narrower_callback)  # error: [invalid-argument-type]
reveal_type(invariant_narrower)  # revealed: (str, /) -> None

contravariant_exact_callback = ContravariantCallback(accepts_exact)
contravariant_exact = contravariant_higher_order(contravariant_exact_callback)  # error: [invalid-argument-type]
reveal_type(contravariant_exact)  # revealed: (str, /) -> None
contravariant_exact(1)  # error: [invalid-argument-type]

contravariant_narrower_callback = ContravariantCallback(accepts_narrower)
contravariant_narrower = contravariant_higher_order(contravariant_narrower_callback)  # error: [invalid-argument-type]
reveal_type(contravariant_narrower)  # revealed: (str, /) -> None
```

When constructed inline, the wrappers infer the positional-only prefix based on the outer type
context:

```py
reveal_type(invariant_tail(InvariantCallback(original)))  # revealed: (value: str) -> int
reveal_type(contravariant_tail(ContravariantCallback(original)))  # revealed: (value: str) -> int

reveal_type(invariant_higher_order(InvariantCallback(accepts_exact)))  # revealed: (str, /) -> None
reveal_type(invariant_higher_order(InvariantCallback(accepts_narrower)))  # revealed: (str, /) -> None
reveal_type(contravariant_higher_order(ContravariantCallback(accepts_exact)))  # revealed: (str, /) -> None
reveal_type(contravariant_higher_order(ContravariantCallback(accepts_narrower)))  # revealed: (str, /) -> None
```

## Inferring through nested callable protocols

A callable assigned to a callback protocol contributes the same return-type constraints through its
signature, including when an outer generic class reverses their direction.

```py
from typing import Callable, Protocol

class Covariant[T]:
    def get(self) -> T:
        raise NotImplementedError

class Contravariant[T]:
    def put(self, value: T) -> None: ...

class Callback[T](Protocol):
    def __call__(self) -> T: ...

def covariant[T](container: Covariant[Callback[T]], value: T) -> T:
    return value

def contravariant[T](container: Contravariant[Callback[T]], value: T) -> T:
    return value

class Base: ...
class Middle(Base): ...
class Derived(Middle): ...

reveal_type(covariant(Covariant[Callable[[], Middle]](), Base()))  # revealed: Base
reveal_type(contravariant(Contravariant[Callable[[], Middle]](), Derived()))  # revealed: Derived
```

A callback protocol with a positional-only prefix must likewise preserve its inferred parameter
tail, even when the wrapped callable is rejected.

```py
class InvariantCallback[T]:
    def __init__(self, callback: T) -> None: ...
    callback: T

class ContravariantCallback[T]:
    def __init__(self, callback: T) -> None: ...
    def put(self, callback: T) -> None: ...

class VariadicCallback[**P](Protocol):
    def __call__(self, first: object, /, *args: P.args, **kwargs: P.kwargs) -> None: ...

def invariant_tail[**P](container: InvariantCallback[VariadicCallback[P]]) -> Callable[P, None]:
    raise NotImplementedError

def contravariant_tail[**P](container: ContravariantCallback[VariadicCallback[P]]) -> Callable[P, None]:
    raise NotImplementedError

def original(first: object, value: str) -> None: ...

invariant_callback = InvariantCallback(original)
invariant_remaining = invariant_tail(invariant_callback)  # error: [invalid-argument-type]
reveal_type(invariant_remaining)  # revealed: (value: str) -> None
invariant_remaining(1)  # error: [invalid-argument-type]

contravariant_callback = ContravariantCallback(original)
contravariant_remaining = contravariant_tail(contravariant_callback)  # error: [invalid-argument-type]
reveal_type(contravariant_remaining)  # revealed: (value: str) -> None
contravariant_remaining(1)  # error: [invalid-argument-type]
```

When constructed inline, the wrappers infer the positional-only prefix based on the outer type
context:

```py
reveal_type(invariant_tail(InvariantCallback(original)))  # revealed: (value: str) -> None
reveal_type(contravariant_tail(ContravariantCallback(original)))  # revealed: (value: str) -> None
```

A nominal callable object's `__call__` method must likewise preserve the callback protocol's
inferred parameters under both wrapper variances.

```py
class CallableObject:
    def __call__(self, first: object, value: str) -> None: ...

invariant_callback = InvariantCallback(CallableObject())
invariant_object = invariant_tail(invariant_callback)  # error: [invalid-argument-type]
reveal_type(invariant_object)  # revealed: (value: str) -> None
invariant_object(1)  # error: [invalid-argument-type]

contravariant_callback = ContravariantCallback(CallableObject())
contravariant_object = contravariant_tail(contravariant_callback)  # error: [invalid-argument-type]
reveal_type(contravariant_object)  # revealed: (value: str) -> None
contravariant_object(1)  # error: [invalid-argument-type]
```

Similarly, constructing the wrappers inline lets them use the `VariadicCallback` type from context:

```py
reveal_type(invariant_tail(InvariantCallback(CallableObject())))  # revealed: (value: str) -> None
reveal_type(contravariant_tail(ContravariantCallback(CallableObject())))  # revealed: (value: str) -> None
```

## Bound violations inferred through protocols

If matching a protocol argument infers a type that violates a type variable's bound, the call should
report that violation once. Another argument may independently infer a valid type for the same type
variable, but should not cause a second error for the protocol argument.

```py
from typing import Protocol

class A: ...
class B(A): ...
class C: ...

class P[T, U](Protocol):
    def put(self, value: T) -> None: ...
    def get(self) -> U: ...

class Bad:
    def put(self, value: B) -> None: ...
    def get(self) -> C:
        return C()

def f[T: A](x: P[T, T], value: T) -> None:
    raise NotImplementedError

# TODO: This isn't a great error message, since `P[B, B]` doesn't appear anywhere in the source.
# Rework this to show how we got to that point, and what assumptions were made, that led to the
# error.
# error: [invalid-argument-type] "Argument to function `f` is incorrect: Expected `P[B, B]`, found `Bad`"
f(Bad(), B())
```

## Intersection alternatives with contravariant constraints

Because `Sink` is contravariant, passing a `Sink[A]` to a `Sink[T]` parameter requires `T` to be
assignable to `A`. The intersection offers two alternative constraints: `T` is assignable to `A` or
to `B`. The value argument selects the compatible alternative, regardless of argument order:

```py
from ty_extensions import Intersection

class Sink[T]:
    def put(self, value: T) -> None: ...

class A: ...
class B: ...
class C: ...

def choose[T](sink: Sink[T], value: T) -> T:
    return value

def choose_reversed[T](value: T, sink: Sink[T]) -> T:
    return value

def _(sink: Intersection[Sink[A], Sink[B]], value: A) -> None:
    reveal_type(choose(sink, value))  # revealed: A
    reveal_type(choose_reversed(value, sink))  # revealed: A
```

An unrelated value is incompatible with both alternatives:

```py
def _(sink: Intersection[Sink[A], Sink[B]], value: C) -> None:
    # error: [invalid-argument-type]
    choose(sink, value)
    # error: [invalid-argument-type]
    choose_reversed(value, sink)
```

With no second argument, both alternatives accept the sink. Inference validates each specialization
separately and intersects their return types:

```py
def element[T](sink: Sink[T]) -> T:
    raise NotImplementedError

def _(sink: Intersection[Sink[A], Sink[B]]) -> None:
    reveal_type(element(sink))  # revealed: A & B
```

If multiple distinct alternatives are valid but their intersection is not, the compatible return
types are unioned:

```py
from collections.abc import Sequence

def make_list[T](sink: Sink[list[T]]) -> list[T]:
    return []

def _(sink: Intersection[Sink[list[A]], Sink[list[B]], Sink[list[C]]]) -> None:
    inferred = make_list(sink)
    reveal_type(inferred)  # revealed: list[A] | list[B] | list[C]

    result: Sequence[A | B] = make_list(sink)
    reveal_type(result)  # revealed: list[A] | list[B]

    # error: [invalid-assignment] "Object of type `list[A] | list[B] | list[C]` is not assignable to `int`"
    bad: int = make_list(sink)
```

Assignments to different type variables remain correlated within an alternative: the choices here
are `(T = A, U = B)` and `(T = B, U = C)`. The contravariant `Sink[A]` selects the first pair, so
the result is `B`:

```py
class Pair[T, U]:
    def get(self) -> tuple[T, U]:
        raise NotImplementedError

def select[T, U](source: Pair[T, U], sink: Sink[T]) -> U:
    return source.get()[1]

def _(source: Intersection[Pair[A, B], Pair[B, C]], sink: Sink[A]) -> None:
    reveal_type(select(source, sink))  # revealed: B
```

## Nested variance in intersection inference

A covariant source nested inside a contravariant sink reverses the direction of the constraint. The
value must satisfy both source element types:

```py
from ty_extensions import Intersection

class Source[T]:
    def get(self) -> T:
        raise NotImplementedError

class Sink[T]:
    def put(self, value: T) -> None: ...

class A: ...
class B: ...
class C(A, B): ...

def choose[T](value: T, sink: Sink[Source[T]]) -> T:
    return value

def _(both: C, only_a: A, sink: Sink[Intersection[Source[A], Source[B]]]) -> None:
    reveal_type(choose(both, sink))  # revealed: C
    # error: [invalid-argument-type]
    choose(only_a, sink)
```

## Bounds and constraints on intersection alternatives

An intersection in actual-argument positions can result in multiple valid specializations of a
generic call. In this case, we intersect the specialized return types.

Only alternatives satisfying a declared bound or constraint contribute to inference:

```py
from ty_extensions import Intersection

class Source[T]:
    def get(self) -> T:
        raise NotImplementedError

class Base: ...
class A(Base): ...
class B(Base): ...
class C: ...
class D: ...

def bounded[T: Base](source: Source[T]) -> T:
    return source.get()

def constrained[T: (A, B)](source: Source[T]) -> T:
    return source.get()

def _(both: Intersection[Source[A], Source[B]], mixed: Intersection[Source[A], Source[C]]) -> None:
    reveal_type(bounded(both))  # revealed: A & B
    reveal_type(constrained(both))  # revealed: A & B
    reveal_type(bounded(mixed))  # revealed: A
    reveal_type(constrained(mixed))  # revealed: A
```

An incompatible third element does not discard either valid specialization:

```py
def _(source: Intersection[Source[A], Source[B], Source[C]]) -> None:
    reveal_type(bounded(source))  # revealed: A & B
```

If no covariant source alternative satisfies an upper bound, the diagnostic intersects their
rejected lower bounds. For declared constraints, it reports the first rejected alternative:

```py
def _(source: Intersection[Source[C], Source[D]]) -> None:
    # error: [invalid-argument-type] "Argument type `C & D` does not satisfy upper bound `Base`"
    reveal_type(bounded(source))  # revealed: Unknown
    # error: [invalid-argument-type] "Inferred lower bound `C` does not satisfy constraints (`A`, `B`)"
    reveal_type(constrained(source))  # revealed: Unknown
```

For a contravariant sink, the declared constraint must be a subtype of the sink's element type. Each
valid specialization contributes its return type:

```py
class Sink[T]:
    def put(self, value: T) -> None: ...

class SubA(A): ...
class Marker: ...

def constrained_sink[T: (A, B)](sink: Sink[T]) -> T:
    raise NotImplementedError

def _(sink: Intersection[Sink[A], Sink[B]]) -> None:
    reveal_type(constrained_sink(sink))  # revealed: A & B
```

A sink accepting only a strict subclass of `A` cannot select `A`; neither unrelated sink can select
any declared constraint. When both alternatives fail, the diagnostic reports the upper bound from
the first rejected alternative:

```py
def _(narrow: Intersection[Sink[SubA], Marker], unrelated: Intersection[Sink[C], Sink[D]]) -> None:
    # error: [invalid-argument-type] "No allowed specialization of `T` satisfies the inferred upper bound `SubA`"
    reveal_type(constrained_sink(narrow))  # revealed: Unknown
    # error: [invalid-argument-type] "No allowed specialization of `T` satisfies the inferred upper bounds"
    reveal_type(constrained_sink(unrelated))  # revealed: Unknown
```

## Fixed outer variables in intersection inference

A caller's type variable must satisfy the callee's declaration for every type the caller permits. An
unrelated intersection member cannot make an unrestricted type variable satisfy a bound or make
incompatible declared constraints compatible:

```py
from ty_extensions import Intersection

class Source[T]:
    def get(self) -> T:
        raise NotImplementedError

class Marker: ...

def bounded[T: str](source: Source[T]) -> T:
    return source.get()

def constrained[T: (int, str)](source: Source[T]) -> T:
    return source.get()

def unrestricted[S](source: Intersection[Source[S], Marker]) -> None:
    # error: [invalid-argument-type]
    reveal_type(bounded(source))  # revealed: Unknown

def incompatible[S: (int, bytes)](source: Intersection[Source[S], Marker]) -> None:
    # error: [invalid-argument-type]
    reveal_type(constrained(source))  # revealed: Unknown
```

A compatible outer variable keeps its identity. A separate valid intersection member can satisfy the
parameter independently of the outer variable:

```py
def compatible[S: str](source: Intersection[Source[S], Marker]) -> None:
    reveal_type(bounded(source))  # revealed: S@compatible

def compatible_constraints[S: (int, str)](source: Intersection[Source[S], Marker]) -> None:
    reveal_type(constrained(source))  # revealed: S@compatible_constraints

def independent[S](source: Intersection[Source[S], Source[str]]) -> None:
    reveal_type(bounded(source))  # revealed: str
```

An unrestricted parameter accepts both the caller's type variable and a separate string element.
Both specializations contribute to the intersection of return types:

```py
def unbounded[T](value: Source[T]) -> T:
    return value.get()

def intersected_outer[S](value: Intersection[Source[S], Source[str]]) -> None:
    reveal_type(unbounded(value))  # revealed: S@intersected_outer & str
```

## Gradual evidence in intersection inference

Narrowing a gradual argument to a source retains the source's known element type during inference.
The result currently loses its gradual component, but cannot discard the string contribution and
claim that the returned value supports integer-only methods:

```py
from typing import Any

class Source[T]:
    def get(self) -> T:
        raise NotImplementedError

class StrSource(Source[str]): ...

def choose[T](value: T, source: Source[T]) -> T:
    return source.get()

def _(unknown, any_: Any) -> None:
    assert isinstance(unknown, StrSource)
    assert isinstance(any_, StrSource)
    unknown_result = choose(1, unknown)
    any_result = choose(1, any_)
    # TODO: revealed: Literal[1] | (Unknown & str)
    reveal_type(unknown_result)  # revealed: Literal[1] | str
    # TODO: revealed: Literal[1] | (Any & str)
    reveal_type(any_result)  # revealed: Literal[1] | str
    unknown_result.bit_length()  # error: [missing-union-attribute]
    any_result.bit_length()  # error: [missing-union-attribute]
```

Gradual specializations inherited through concrete subclasses can satisfy bounds and constraints
even when another intersection member has an incompatible static specialization:

```py
from ty_extensions import Intersection
from ty_extensions._internal import Unknown

class AnySource(Source[Any]): ...
class UnknownSource(Source[Unknown]): ...

def bounded[T: int](source: Source[T]) -> T:
    return source.get()

def constrained[T: (int, bytes)](source: Source[T]) -> T:
    return source.get()

def _(any_: Intersection[AnySource, StrSource], unknown: Intersection[UnknownSource, StrSource]) -> None:
    reveal_type(bounded(any_))  # revealed: Any
    reveal_type(constrained(any_))  # revealed: Any
    reveal_type(bounded(unknown))  # revealed: Unknown
    reveal_type(constrained(unknown))  # revealed: Unknown
```

## Inherited specializations in intersection arguments

Inference finds and combines generic specializations through the MRO of intersected concrete
subclasses:

```py
class Source[T]:
    def get(self) -> T:
        raise NotImplementedError

class A: ...
class B: ...
class ASource(Source[A]): ...
class BSource(Source[B]): ...

def element[T](x: Source[T]) -> T:
    return x.get()

def f(x: ASource) -> None:
    if isinstance(x, BSource):
        reveal_type(x)  # revealed: ASource & BSource
        reveal_type(element(x))  # revealed: A & B
```

## Uninferred return type variables with intersection arguments

A type variable used only in the return annotation can remain uninferred without preventing
refinement of an independent type variable, even through a type alias.

```py
from ty_extensions import Intersection

class Source[T]:
    def get(self) -> T:
        raise NotImplementedError

class A: ...
class B: ...

type Pair[T, U] = tuple[T, U]

def aliased_pair[T, U](value: Source[T]) -> Pair[T, U]:
    raise NotImplementedError

def _(value: Intersection[Source[A], Source[B]]) -> None:
    # `U` becomes `Unknown` in both specializations; `T` is inferred separately as `A` and `B`
    reveal_type(aliased_pair(value))  # revealed: tuple[A, Unknown] & tuple[B, Unknown]
```

## Constructor inference from intersection arguments

```py
from ty_extensions import Intersection

class Source[T]:
    def get(self) -> T:
        raise NotImplementedError

class A: ...
class ConcreteElement: ...

class FixedReceiverConstructor[T]:
    item: T

    def __new__(
        cls: "type[FixedReceiverConstructor[ConcreteElement]]",
        value: Source[T],
    ) -> "FixedReceiverConstructor[T]":
        raise NotImplementedError

def _(value: Intersection[Source[A], Source[ConcreteElement]]) -> None:
    # Either intersection element type satisfies the parameter type, but the explicit annotation
    # of `cls` on `__new__` above restricts the constructor to
    # `FixedReceiverConstructor[ConcreteElement]`
    reveal_type(FixedReceiverConstructor(value))  # revealed: FixedReceiverConstructor[ConcreteElement]
```

## Covariant return types need not preserve intersections

Intersecting covariant return types does not generally allow intersecting their type arguments. A
meet-preserving generic would satisfy `F[A & B] == F[A] & F[B]`; covariance only guarantees
`F[A & B] <: F[A] & F[B]`, not the reverse.

Generic inference does not distinguish meet-preserving from non-meet-preserving covariant types. It
conservatively treats all covariant types as potentially non-meet-preserving, intersecting their
specialized return types rather than their type arguments.

Here, an object usable as both `F[A]` and `F[B]` can call its callback with an `A` or a `B`,
respectively. It cannot safely accept a callback that only handles values that are both `A` and `B`,
as `F[A & B]` would allow. Thus `F` is not meet-preserving, and inferring `F[A & B]` from
`F[A] & F[B]` would be unsound:

```py
from collections.abc import Callable
from ty_extensions import Intersection

class A: ...
class B: ...

class F[T]:
    def use(self, callback: Callable[[T], int]) -> int:
        raise NotImplementedError

def return_f[T](x: F[T]) -> F[T]:
    return x

def takes_f_intersection(x: F[Intersection[A, B]]) -> None: ...
def _(x: Intersection[F[A], F[B]]) -> None:
    # `F[A] & F[B]` is not assignable to `F[A & B]`.
    # error: [invalid-argument-type]
    takes_f_intersection(x)
    # This cannot safely be `F[A & B]`.
    reveal_type(return_f(x))  # revealed: F[A] & F[B]
```

## Correlated inference from multiple intersection arguments

Constraints from every argument are solved together. Both sources in this function must supply
values compatible with the same `T`:

```py
from ty_extensions import Intersection

class Source[T]:
    def get(self) -> T:
        raise NotImplementedError

class A: ...
class B: ...
class D: ...

def correlated[T](x: Source[T], y: Source[T]) -> T:
    raise NotImplementedError
```

Since `Source` is covariant, `T` can be a union containing the element types selected from both
arguments. Selecting `A` or `B` from `x` and `B` or `D` from `y` gives four valid specializations:
`A | B`, `A | D`, `B`, and `B | D`. Intersecting these return types gives `(B & A) | (B & D)`.

This also describes a result obtained from either source: a value from `x` satisfies `A & B`, while
a value from `y` satisfies `B & D`. Either result satisfies `B`, but need not satisfy both `A` and
`D`:

```py
def _(
    x: Intersection[Source[A], Source[B]],
    y: Intersection[Source[B], Source[D]],
) -> None:
    reveal_type(correlated(x, y))  # revealed: (B & A) | (B & D)
```

An invariant `Box` requires the same element type from both arguments. When both intersections
contain `Box[A]`, inference selects `T = A`:

```py
class Box[T]:
    value: T

class Marker: ...

def invariant_correlated[T](x: Box[T], y: Box[T]) -> T:
    raise NotImplementedError

def _(
    x: Intersection[Box[A], Marker],
    y: Intersection[Box[A], D],
) -> None:
    reveal_type(invariant_correlated(x, y))  # revealed: A
```

The first argument below requires `T = A`, while the second requires `T = B`. The unrelated `Marker`
and `D` intersection elements do not resolve that conflict, so no specialization accepts both
arguments. For error recovery, inference merges `A` and `B`; neither argument matches the resulting
`Box[A | B]` parameter type:

```py
def _(
    x: Intersection[Box[A], Marker],
    y: Intersection[Box[B], D],
) -> None:
    # The revealed `A | B` is for error recovery, not the return type of a valid call.
    # error: [invalid-argument-type] "Argument to function `invariant_correlated` is incorrect: Expected `Box[A | B]`, found `Box[A] & Marker`"
    # error: [invalid-argument-type] "Argument to function `invariant_correlated` is incorrect: Expected `Box[A | B]`, found `Box[B] & D`"
    reveal_type(invariant_correlated(x, y))  # revealed: A | B
```

## Returning an overloaded callback with a gradual parameter

A gradual parameter in one overload does not prevent calling the other overload with an `int`.

```py
from typing import Any, Callable, overload

def keep[T, R](f: Callable[[T], R]) -> Callable[[T], R]:
    return f

@overload
def f(x: list[Any], /) -> str: ...
@overload
def f(x: int, /) -> bytes: ...
def f(x: list[Any] | int, /) -> str | bytes:
    return str(x) if isinstance(x, list) else bytes(x)

reveal_type(keep(f)(1))  # revealed: bytes
```

The same holds when `T` is the first parameter and `P` captures an empty list in both overloads.

```py
from typing import Concatenate

def keep_with_tail[T, **P, R](f: Callable[Concatenate[T, P], R]) -> Callable[Concatenate[T, P], R]:
    return f

reveal_type(keep_with_tail(f)(1))  # revealed: bytes
```

## Overlapping overloads in generic callbacks

Overlapping overloads do not promise all of their return types simultaneously. A generic wrapper
should infer the return type of the first applicable overload, just like a direct call:

```py
from collections.abc import Callable
from typing import overload
from ty_extensions import Intersection

class A: ...
class B: ...
class Both(A, B): ...

def invoke[T, R](callback: Callable[[T], R], value: T) -> R:
    return callback(value)

@overload
def convert(value: A) -> int: ...
@overload
def convert(value: B) -> str: ...
def convert(value: A | B) -> int | str:
    raise NotImplementedError

def _(value: Both) -> None:
    reveal_type(convert(value))  # revealed: int
    # TODO: Infer `int` from the first applicable overload instead of intersecting `int` and `str`.
    reveal_type(invoke(convert, value))  # revealed: Never
```

In contrast, an explicit intersection of callable types does promise both results for the same
input. Its return types can still be intersected:

```py
def _(callback: Intersection[Callable[[object], A], Callable[[object], B]]) -> None:
    reveal_type(invoke(callback, object()))  # revealed: A & B
```

## Intersection arguments with variadic parameters

Homogeneous unpacked tuple annotations on starred parameters can be validated for each
specialization, just like `*args: T`. Both direct and unpacked arguments contribute to the inferred
return type:

```py
from typing import Unpack
from ty_extensions import Intersection

class Source[T]:
    def get(self) -> T:
        raise NotImplementedError

class A: ...
class B: ...
class D: ...

def with_starred[T](x: Source[T], *args: Unpack[tuple[T, ...]]) -> T:
    raise NotImplementedError

def _(x: Intersection[Source[A], Source[B]], value: D, values: tuple[D, ...]) -> None:
    reveal_type(with_starred(x, value))  # revealed: (A & B) | D
    reveal_type(with_starred(x, *values))  # revealed: (A & B) | D
```

## Gradual intersection arguments

A gradually narrowed source contributes its known element types to inference:

```py
from typing import Any
from ty_extensions import Intersection

class Source[T]:
    def get(self) -> T:
        raise NotImplementedError

class A: ...
class B: ...
class ASource(Source[A]): ...
class BSource(Source[B]): ...

def element[T](x: Source[T]) -> T:
    return x.get()

def _(x: Any) -> None:
    assert isinstance(x, ASource)
    assert isinstance(x, BSource)
    # TODO: revealed: Any & A & B
    reveal_type(element(x))  # revealed: A | B
```

Its known element type also contributes when another argument supplies static alternatives:

```py
class D: ...
class DSource(Source[D]): ...

def correlated[T](x: Source[T], y: Source[T]) -> T:
    raise NotImplementedError

def _(x: Intersection[Source[A], Source[B]], other: Any) -> None:
    if isinstance(other, DSource):
        # TODO: revealed: (A & B) | (Any & D)
        reveal_type(correlated(x, other))  # revealed: (A & B) | D

    reveal_type(correlated(x, other))  # revealed: A | B

    result: B = correlated(x, other)
    reveal_type(result)  # revealed: B
```

A gradual component in the return annotation is preserved in both specialized return types:

```py
def element_with_other[T](x: Source[T], other: object) -> tuple[T, Any]:
    return x.get(), other

def _(x: Intersection[Source[A], Source[B]], other) -> None:
    reveal_type(element_with_other(x, other))  # revealed: tuple[A, Any] & tuple[B, Any]
```

## Intersection arguments do not hide argument errors

Every specialization of a generic call must accept all of its arguments, including parameters
without type variables. The intersection below provides two choices for `T`, but neither choice
makes a string a valid `int` argument.

```py
from ty_extensions import Intersection

class Source[T]:
    def get(self) -> T:
        raise NotImplementedError

class A: ...
class B: ...

def with_fixed[T](source: Source[T], other: int) -> T:
    return source.get()

def _(source: Intersection[Source[A], Source[B]]) -> None:
    # The revealed return type comes from error recovery, not from a valid call specialization.
    # error: [invalid-argument-type]
    reveal_type(with_fixed(source, "bad"))  # revealed: A | B
```

An invalid union member still makes an argument incompatible, even when its other member provides a
type-variable assignment. Neither choice for `T` makes `None` a valid `list[U]` argument:

```py
def with_list[T, U](source: Source[T], values: list[U]) -> tuple[T, U]:
    return source.get(), values[0]

def _(source: Intersection[Source[A], Source[B]], values: list[int] | None) -> None:
    # error: [invalid-argument-type]
    reveal_type(with_list(source, values))  # revealed: tuple[A | B, int]
```

## Invariant components in return intersections

Return intersections describe properties that hold simultaneously for one value. Mutable state can
make independently valid specializations incompatible: a fresh `[]` can be typed as `list[A]` or
`list[B]`, but cannot safely expose both mutable views at once. Their intersection simplifies to
`Never`, which would incorrectly imply that allocating the list cannot return.

We handle this conservatively: if an invariant component differs across valid specializations, we do
not intersect their return types. (But if one valid specialization results in a return type that is
a subtype of all others, we select that one.)

### Mutable returns from intersection arguments

```py
from collections.abc import Sequence
from ty_extensions import Intersection

class Source[T]:
    def get(self) -> T:
        raise NotImplementedError

class A: ...
class B: ...

def make_list[T](source: Source[T]) -> list[T]:
    return []

def _(source: Intersection[Source[A], Source[B]]) -> None:
    # `make_list` can accept this argument with `T = A` or `T = B`. Because `Source` is covariant,
    # the argument also fits `Source[A | B]`. Inference uses `T = A | B`, producing `list[A | B]`
    # instead of intersecting `list[A]` and `list[B]`.
    reveal_type(make_list(source))  # revealed: list[A | B]

    # Only `T = B` is assignable to the declared type.
    result: Sequence[B] = make_list(source)
    reveal_type(result)  # revealed: list[B]
```

The same applies when an alias hides the mutable result:

```py
type Mutable[T] = list[T]

def aliased_list[T](source: Source[T]) -> Mutable[T]:
    return []

def _(source: Intersection[Source[A], Source[B]]) -> None:
    reveal_type(aliased_list(source))  # revealed: list[A | B]
```

An invariant parameter that has the same inferred type in every specialization does not prevent the
independent, covariant part of the return type from being intersected:

```py
def with_fixed_list[T, U](source: Source[T], value: U) -> tuple[T, list[U]]:
    return source.get(), [value]

def _(source: Intersection[Source[A], Source[B]], value: str) -> None:
    reveal_type(with_fixed_list(source, value))  # revealed: tuple[A, list[str]] & tuple[B, list[str]]
```

### Defaulted return type variables

A fixed default gives the same type in every specialization. Even an invariant `list[int]` default
therefore allows the independently inferred `T` to be refined:

```toml
[environment]
python-version = "3.13"
```

```py
from ty_extensions import Intersection

class Source[T]:
    def get(self) -> T:
        raise NotImplementedError

class A: ...
class B: ...

def fixed_default[T, U = list[int]](value: Source[T]) -> tuple[T, U]:
    raise NotImplementedError

def _(value: Intersection[Source[A], Source[B]]) -> None:
    reveal_type(fixed_default(value))  # revealed: tuple[A, list[int]] & tuple[B, list[int]]
```

A default that depends on an inferred variable can produce varying invariant types. Applying
`U = list[T]` separately produces incompatible `list[A]` and `list[B]` specializations, so inference
retains the merged `list[A | B]` result instead of intersecting them to `Never`:

```py
def defaulted[T, U = list[T]](value: Source[T]) -> U:
    raise NotImplementedError

def _(value: Intersection[Source[A], Source[B]]) -> None:
    reveal_type(defaulted(value))  # revealed: list[A | B]
```

### Mutable returns from alternative specializations

```toml
[environment]
python-version = "3.13"
```

Each sink accepts one of the two possible element types. Both complete specializations can return a
mutable list, but merging their element types does not produce a specialization accepted by either
sink. The call retains the union of the separately specialized list types:

```py
from ty_extensions import Intersection

class Sink[T]:
    def put(self, value: T) -> None: ...

class A: ...
class B: ...
class ASink(Sink[A]): ...
class BSink(Sink[B]): ...

def make_list[T](sink: Sink[T]) -> list[T]:
    return []

def _(sink: Intersection[ASink, BSink]) -> None:
    reveal_type(make_list(sink))  # revealed: list[A] | list[B]

    result: list[A] | list[B] = make_list(sink)
    reveal_type(result)  # revealed: list[A] | list[B]
```

A call with an unbound type variable retains the separately specialized list types:

```py
def collect_pairs[T, U = bytes](items: tuple[list[T], list[U]] | tuple[list[int], list[T]]) -> list[tuple[T, U]]:
    return []

def _(items: tuple[list[int], list[str]]) -> None:
    reveal_type(collect_pairs(items))  # revealed: list[tuple[int, str]] | list[tuple[str, bytes]]
```

Evidence from another argument can leave only one valid specialization. A supplied value of type `A`
selects the `A` specialization:

```py
def with_value[T](sink: Sink[T], value: T) -> list[T]:
    return [value]

def _(sink: Intersection[ASink, BSink], value: A) -> None:
    reveal_type(with_value(sink, value))  # revealed: list[A]
```

If a nested callback accepts each distinct specialization of the list but not the merged
`list[A | B]`, we retain the union of the separately specialized list types:

```py
from collections.abc import Callable, Sequence
from typing import Unpack, overload

class Source[T]:
    def get(self) -> T:
        raise NotImplementedError

def consume_lists(items: list[A] | list[B]) -> None: ...
@overload
def collect[T](
    source: Source[T],
    *args: Unpack[tuple[Sequence[Callable[[list[T]], None]]]],
) -> list[T]: ...
@overload
def collect(source: None, arg: list[object], /) -> None: ...
def collect(source: object, *args: object) -> object:
    raise NotImplementedError

def _(source: Intersection[Source[A], Source[B]]) -> None:
    reveal_type(collect(source, [consume_lists]))  # revealed: list[A] | list[B]
```

### Return specializations in a collection literal

Either list type in `Row` can hold `None`. Since `list` is invariant, `list[int | str | None]` would
fit neither alternative. We use the type of `rows` to keep `row(None)` compatible with `Row`. When
no specialization fits, as with `row(b"x")`, only the fresh list widens.

```py
def row[T](value: T) -> tuple[list[T]]:
    return ([value],)

type Row = tuple[list[int | None] | list[str | None]]

def _(rows: list[Row], flag: bool):
    compatible = [row(None)] if flag else rows
    reveal_type(compatible)  # revealed: list[Row]

    widened = [row(b"x")] if flag else rows
    # revealed: list[tuple[list[int | None] | list[str | None]] | tuple[list[bytes]]] | list[Row]
    reveal_type(widened)
```

### Mutable components in inferred return types

Invariant components also matter when the return annotation is just a type variable. Inferring
`R = list[A]` and `R = list[B]` from callback signatures does not make those returns safe to
intersect. Inference retains `list[A] | list[B]`:

```py
from collections.abc import Callable
from ty_extensions import Intersection

class A: ...
class B: ...

def invoke[R](callback: Callable[[object], R], value: object) -> R:
    return callback(value)

def _(callback: Intersection[Callable[[object], list[A]], Callable[[object], list[B]]]) -> None:
    reveal_type(invoke(callback, object()))  # revealed: list[A] | list[B]
```

If the declared type excludes a given element of the intersection, the result is inferred from the
remaining alternatives.

```py
def _(callback: Intersection[Callable[[object], A], Callable[[object], B], Callable[[object], list[int]]]) -> None:
    result: A | B = invoke(callback, object())
    # TODO: We could infer `A & B` here.
    reveal_type(result)  # revealed: A | B
```

An inferred tuple can still be refined when its mutable component has the same type in both
alternatives:

```py
def _(
    callback: Intersection[Callable[[object], tuple[A, list[int]]], Callable[[object], tuple[B, list[int]]]],
) -> None:
    reveal_type(invoke(callback, object()))  # revealed: tuple[A, list[int]] & tuple[B, list[int]]
```

The same applies to unions whose mutable members agree:

```py
def _(callback: Intersection[Callable[[object], list[int] | A], Callable[[object], list[int] | B]]) -> None:
    reveal_type(invoke(callback, object()))  # revealed: list[int] | (A & B)
```

The order of the callable types should not affect whether their returns can be intersected,
including when one return alternative is a union:

```py
class C: ...
class All(A, B, C): ...

def invoke_all[T, R](callback: Callable[[T], R], value: T) -> R:
    return callback(value)

def _(
    first: Intersection[
        Callable[[A], tuple[A, list[int]]],
        Callable[[B], tuple[B, list[int]]],
        Callable[[C], tuple[A, list[int]] | int],
    ],
    reordered: Intersection[
        Callable[[B], tuple[B, list[int]]],
        Callable[[A], tuple[A, list[int]]],
        Callable[[C], tuple[A, list[int]] | int],
    ],
) -> None:
    # TODO: revealed: tuple[A, list[int]] & tuple[B, list[int]]
    reveal_type(invoke_all(first, All()))  # revealed: tuple[A, list[int]] | int | tuple[B, list[int]]
    # TODO: revealed: tuple[B, list[int]] & tuple[A, list[int]]
    reveal_type(invoke_all(reordered, All()))  # revealed: tuple[B, list[int]] | tuple[A, list[int]] | int
```

The call to `invoke_all` below can infer three different types for `R`, one from each callback
signature. Each choice gives a possible return type for the call. Inference selects `list[B]`
because it is a subtype of both other return types, `list[A] | list[B]` and `list[B] | list[C]`:

```py
def _(
    callback: Intersection[
        Callable[[A], list[A] | list[B]],
        Callable[[B], list[B] | list[C]],
        Callable[[C], list[B]],
    ],
) -> None:
    reveal_type(invoke_all(callback, All()))  # revealed: list[B]
```

Being a subtype of just one other return type is insufficient. Here `list[A]` and `list[B]` are both
subtypes of `list[A] | list[B]`, but neither is a subtype of the other. Inference retains
`list[A] | list[B]`:

```py
def _(
    callback: Intersection[
        Callable[[A], list[A] | list[B]],
        Callable[[B], list[A]],
        Callable[[C], list[B]],
    ],
) -> None:
    reveal_type(invoke_all(callback, All()))  # revealed: list[A] | list[B]
```

For generic classes with both covariant and invariant parameters, refinement depends on which
parameters vary. `Wrapper` only produces `T`, while its writable `value` attribute makes `U`
invariant:

```py
class Wrapper[T, U]:
    value: U

    def get(self) -> T:
        raise NotImplementedError
```

When the signatures agree on `U = int`, their return types can be intersected. If `U` varies between
`int` and `str`, inference retains the union:

```py
def _(
    fixed: Intersection[Callable[[object], Wrapper[A, int]], Callable[[object], Wrapper[B, int]]],
    varying: Intersection[Callable[[object], Wrapper[A, int]], Callable[[object], Wrapper[B, str]]],
) -> None:
    reveal_type(invoke(fixed, object()))  # revealed: Wrapper[A, int] & Wrapper[B, int]
    reveal_type(invoke(varying, object()))  # revealed: Wrapper[A, int] | Wrapper[B, str]
```

### Returning values from mixed-variance unions

Inference finds two valid specializations for the call to `first_value` below, returning `V@forward`
and `V@forward | Invariant[V@forward]`. The first return type is a subtype of the second, so
inference selects `V@forward`:

```py
from typing import Callable

class Covariant[V]:
    def get(self) -> V:
        raise NotImplementedError

class Invariant[V]:
    value: V

def first_value[V](mapping: Callable[[], V | Invariant[V] | Covariant[V]]) -> V:
    raise NotImplementedError

def forward[V](mapping: V | Invariant[V] | Covariant[V]) -> V:
    value = first_value(lambda: mapping)
    reveal_type(value)  # revealed: V@forward
    return value
```

The comparison uses the complete return types after substituting the inferred type arguments. For
`make_list`, the two choices produce `list[V]` and `list[V | Invariant[V]]`. Neither is a subtype of
the other, because lists are invariant, so inference keeps the merged result below. Both choices
accept the caller's `Covariant[V]` through the covariant arm of the parameter.

For `make_sink`, a callable accepting `V | Invariant[V]` is a subtype of one accepting only `V`: it
accepts every input the latter accepts. The wider parameter type therefore produces the narrower
callable type, which inference selects:

```py
def make_list[V](mapping: Callable[[], V | Invariant[V] | Covariant[V]]) -> list[V]:
    return []

def make_sink[V](mapping: Callable[[], V | Invariant[V] | Covariant[V]]) -> Callable[[V], None]:
    return lambda value: None

def wrapped_returns[V](mapping: V | Invariant[V] | Covariant[V]) -> None:
    # revealed: list[V@wrapped_returns | Invariant[V@wrapped_returns]]
    reveal_type(make_list(lambda: mapping))
    reveal_type(make_sink(lambda: mapping))  # revealed: (V@wrapped_returns | Invariant[V@wrapped_returns], /) -> None
```

### Inferred TypedDict return alternatives

Writable `TypedDict` fields are invariant even when the dictionaries have no type parameters. A
fresh `{}` can be typed as either dictionary below because their fields are optional. Inference
retains the union of these return types rather than their disjoint intersection, `Never`:

```py
from typing import Callable, TypedDict
from ty_extensions import Intersection

class IntDict(TypedDict, total=False):
    value: int

class StrDict(TypedDict, total=False):
    value: str

def invoke[R](callback: Callable[[], R]) -> R:
    return callback()

def _(callback: Intersection[Callable[[], IntDict], Callable[[], StrDict]]) -> None:
    reveal_type(invoke(callback))  # revealed: IntDict | StrDict
```

### Inferred protocol return alternatives

Even without type parameters, protocol returns can contain incompatible invariant members. Inference
retains the union when the callback signatures expose different mutable list types:

```py
from typing import Callable, Protocol
from ty_extensions import Intersection

class A: ...
class B: ...
class Both(A, B): ...

class IntList(Protocol):
    value: list[int]

class StrList(Protocol):
    value: list[str]

def invoke[T, R](callback: Callable[[T], R], value: T) -> R:
    return callback(value)

def _(callback: Intersection[Callable[[A], IntList], Callable[[B], StrList]]) -> None:
    reveal_type(invoke(callback, Both()))  # revealed: IntList | StrList
```

### Inferred stateful callable return alternatives

A returned callable can capture mutable state. Giving the same callable both signatures could allow
an `A` to be stored and later returned as a `B`. Inference retains separate callable return
alternatives instead of exposing both signatures through the same potentially stateful result:

```py
from typing import Callable
from ty_extensions import Intersection

class A: ...
class B: ...
class Both(A, B): ...

def invoke[R](callback: Callable[[object], R], value: object) -> R:
    return callback(value)

def _(
    factory: Intersection[Callable[[object], Callable[[A], A]], Callable[[object], Callable[[B], B]]],
) -> None:
    result = invoke(factory, object())
    reveal_type(result)  # revealed: ((A, /) -> A) | ((B, /) -> B)
    # error: [invalid-argument-type]
    result(A())
    reveal_type(result(Both()))  # revealed: A | B
```

The same behavior applies when a generic callback protocol describes the returned callable:

```py
from typing import Protocol

class Stateful[I, O](Protocol):
    def __call__(self, value: I, /) -> O: ...

def _(
    factory: Intersection[
        Callable[[object], Stateful[A, A]],
        Callable[[object], Stateful[B, B]],
    ],
) -> None:
    result = invoke(factory, object())
    reveal_type(result)  # revealed: Stateful[A, A] | Stateful[B, B]
    result(A())  # error: [invalid-argument-type]
    result(B())  # error: [invalid-argument-type]
    reveal_type(result(Both()))  # revealed: A | B
```

Separate input and output type variables do not make a stateful callable safe to specialize
independently for each call. The closure below can return a value produced by an earlier call, so
its return type includes both `A` and `B` even when its latest argument is a `B`. The callback
explicitly accepts `A | B` as well as each narrower input, so the merged specialization is valid:

```py
def remember_first[T, U](convert: Callable[[T], U]) -> Callable[[T], U]:
    values: list[U] = []

    def first(value: T) -> U:
        values.append(convert(value))
        return values[0]

    return first

def _(
    identity: Intersection[Callable[[A], A], Callable[[B], B], Callable[[A | B], A | B]],
) -> None:
    result = remember_first(identity)
    reveal_type(result)  # revealed: (A | B, /) -> A | B
    result(A())  # ok
    reveal_type(result(B()))  # revealed: A | B
```

In contrast, a deferred call exposes only its output type. Capturing an argument accepted by both
narrower callable contracts lets the returned callable produce a value satisfying both return types:

```py
def defer[T, U](convert: Callable[[T], U], value: T) -> Callable[[], U]:
    return lambda: convert(value)

def _(
    identity: Intersection[Callable[[A], A], Callable[[B], B], Callable[[A | B], A | B]],
) -> None:
    result = defer(identity, Both())
    reveal_type(result())  # revealed: A & B
```

### Stateful callable returns with `ParamSpec`

A callable returned through `ParamSpec` can also retain values from earlier calls. We conservatively
keep the first parameter list and combine the possible return types, rather than promise a separate
return type for each input type:

```py
from typing import Callable, Concatenate, overload

def remember_first[**P, R](convert: Callable[Concatenate[int, P], R]) -> Callable[P, R]:
    values: list[R] = []

    def first(*args: P.args, **kwargs: P.kwargs) -> R:
        values.append(convert(0, *args, **kwargs))
        return values[0]

    return first

@overload
def convert(prefix: int, value: str) -> str: ...
@overload
def convert(prefix: int, value: int) -> int: ...
def convert(prefix: int, value: str | int) -> str | int:
    return value

result = remember_first(convert)
reveal_type(result)  # revealed: (value: str) -> str | int
result("first")  # ok
# A cached `str` must not be returned as `int` on a later call.
# error: [invalid-argument-type]
reveal_type(result(1))  # revealed: str | int
```

## Inferring tuple parameter types

```py
def takes_mixed_tuple_suffix[T](x: tuple[int, bytes, *tuple[str, ...], T, int]) -> T:
    return x[-2]

def takes_mixed_tuple_prefix[T](x: tuple[int, T, *tuple[str, ...], bool, int]) -> T:
    return x[1]

def _(x: tuple[int, bytes, *tuple[str, ...], bool, int]):
    reveal_type(takes_mixed_tuple_suffix(x))  # revealed: bool
    reveal_type(takes_mixed_tuple_prefix(x))  # revealed: bytes

reveal_type(takes_mixed_tuple_suffix((1, b"foo", "bar", "baz", True, 42)))  # revealed: Literal[True]
reveal_type(takes_mixed_tuple_prefix((1, b"foo", "bar", "baz", True, 42)))  # revealed: Literal[b"foo"]

def takes_fixed_tuple[T](x: tuple[T, int]) -> T:
    return x[0]

def _(x: tuple[str, int]):
    reveal_type(takes_fixed_tuple(x))  # revealed: str

reveal_type(takes_fixed_tuple((True, 42)))  # revealed: Literal[True]

def takes_homogeneous_tuple[T](x: tuple[T, ...]) -> T:
    return x[0]

def _(x: tuple[str, int], y: tuple[bool, ...], z: tuple[int, str, *tuple[range, ...], bytes]):
    reveal_type(takes_homogeneous_tuple(x))  # revealed: str | int
    reveal_type(takes_homogeneous_tuple(y))  # revealed: bool
    reveal_type(takes_homogeneous_tuple(z))  # revealed: int | str | range | bytes

reveal_type(takes_homogeneous_tuple((42,)))  # revealed: Literal[42]
reveal_type(takes_homogeneous_tuple((42, 43)))  # revealed: Literal[42, 43]
```

## Inferring tuple parameter types from unions

Every member of a union argument contributes to the inferred element type of a homogeneous tuple
parameter. Different tuple lengths do not prevent inference, and an empty tuple contributes no
element types.

```py
class A: ...
class B: ...
class C: ...
class D: ...

def elements[T](values: tuple[T, ...]) -> tuple[T, ...]:
    return values

def _(
    same: tuple[A, A] | tuple[A, A, A],
    mixed: tuple[A] | tuple[B, B],
    possibly_empty: tuple[()] | tuple[A, A],
):
    reveal_type(elements(same))  # revealed: tuple[A, ...]
    reveal_type(elements(mixed))  # revealed: tuple[A | B, ...]
    reveal_type(elements(possibly_empty))  # revealed: tuple[A, ...]
```

Fixed-length and mixed tuples infer type parameters from their corresponding element positions.

```py
def swap[T, U](values: tuple[U, T]) -> tuple[T, U]:
    return values[1], values[0]

def _(pairs: tuple[A, B] | tuple[C, D]):
    reveal_type(swap(pairs))  # revealed: tuple[B | D, A | C]

def tail[T](values: tuple[A, *tuple[T, ...]]) -> tuple[T, ...]:
    return values[1:]

def _(tails: tuple[A, B] | tuple[A, C, C]):
    reveal_type(tail(tails))  # revealed: tuple[B | C, ...]
```

## Inferring a bound typevar

```py
from typing_extensions import reveal_type

def f[T: int](x: T) -> T:
    return x

reveal_type(f(1))  # revealed: Literal[1]
reveal_type(f(True))  # revealed: Literal[True]
# snapshot: invalid-argument-type
reveal_type(f("string"))  # revealed: Unknown
```

```snapshot
error[invalid-argument-type]: Argument to function `f` is incorrect
 --> src/mdtest_snippet.py:9:15
  |
9 | reveal_type(f("string"))  # revealed: Unknown
  |               ^^^^^^^^ Argument type `Literal["string"]` does not satisfy upper bound `int` of type variable `T`
info: Type variable defined here
 --> src/mdtest_snippet.py:3:7
  |
3 | def f[T: int](x: T) -> T:
  |       ^^^^^^
```

## Widening a lower bound to a hashable type

The first tuple element can contribute `object` as a lower bound for `T`. Its union with the second
element's `list[Any]` is `object`, which satisfies the `Hashable` bound.

```py
from collections.abc import Callable, Hashable
from typing import Any

def consume[T: Hashable](callback: Callable[[], tuple[tuple[T] | T, T]]) -> T:
    return callback()[1]

def check(callback: Callable[[], tuple[tuple[object], list[Any]]]) -> None:
    # TODO: Reject this call because the callback's second tuple element, `list[Any]`, is unhashable.
    reveal_type(consume(callback))  # revealed: object
```

## Inferring a bound from a caller's type variable

An argument whose type is fixed by an enclosing function must satisfy the callee's bound for every
specialization of that type variable.

```py
from collections.abc import Callable
from typing import Any

def box[T: str](value: T) -> list[T]:
    return [value]

def unrestricted[S](value: S) -> None:
    # error: [invalid-argument-type] "Argument type `S@unrestricted` does not satisfy upper bound `str` of type variable `T`"
    box(value)

def bounded[S: str](value: S) -> None:
    reveal_type(box(value))  # revealed: list[S@bounded]

def contextual[S](value: str, existing: S) -> list[S]:
    return box(value)  # error: [invalid-explicit-return]

def compatible_context[S: str](value: S) -> list[S]:
    return box(value)  # ok

def gradual_context[S](value: Any) -> list[S]:
    return box(value)  # ok

def box_callable[T: str](value: Callable[[], T]) -> list[T]:
    return [value()]

def invalid_argument_with_context[S](value: Callable[[], S]) -> list[str]:
    return box_callable(value)  # error: [invalid-argument-type]
```

`consume` expects to read a `str` from `source.value`. A caller of `wrapper` can pass a
`Source[object]` whose `value` is `42`.

```py
from typing import Protocol

class Source[U](Protocol):
    value: U

def consume[T: str](source: Source[T]) -> str:
    return source.value

def wrapper[S: Source[object]](source: S) -> None:
    consume(source)  # error: [invalid-argument-type]
```

## Preserving the caller's type variable with an aliased union bound

The invariant list and the callback's input and output both require `T` to match `U`. Every
specialization of `U` satisfies the shared `Scalar` bound.

```py
from collections.abc import Callable

type Scalar = int | str

def first[T: Scalar](items: list[T] | None) -> T | None:
    return items[0] if items is not None and items else None

def apply[T: Scalar](fn: Callable[[T], T], value: T) -> T:
    return fn(value)

def forward[U: Scalar](items: list[U], fn: Callable[[U], U], value: U) -> None:
    reveal_type(first(items))  # revealed: U@forward | None
    reveal_type(apply(fn, value))  # revealed: U@forward
```

## Preserving an argument through a gradual upper bound

For every caller specialization of `T`, `list[T]` satisfies the bound `list[Any]`. Returning the
argument preserves its element type.

```py
from typing import Any

def keep[L: list[Any]](items: L) -> L:
    return items

def forward[T](items: list[T]) -> list[T]:
    return reveal_type(keep(items))  # revealed: list[T@forward]
```

## Matching a narrowed type variable against union arms

After narrowing, `list[T]` fixes `T` to `Choices`, even with an extra type-variable arm. Testing for
overlap with `Mixed[S, T]` can exhaust the budget by partitioning the literals between `S` and `T`.

```py
from typing import Literal
from typing_extensions import assert_type

type Choices = Literal[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]

class Mixed[S, T](list[S | T]): ...

def infer[S, T](x: list[T] | Mixed[S, T]) -> T:
    raise NotImplementedError

def infer_with_extra[S, T, V: str](x: list[T] | Mixed[S, T] | V) -> T:
    raise NotImplementedError

def infer_reversed[S, T, V: str](x: Mixed[S, T] | list[T] | V) -> T:
    raise NotImplementedError

def check[U: list[Choices] | None](x: U):
    if x is not None:
        assert_type(infer(x), Choices)
        assert_type(infer_with_extra(x), Choices)
        assert_type(infer_reversed(x), Choices)
```

If no arm overlaps the narrowed argument, both bound violations should still be reported.

```py
def reject[V: str, W: bytes](x: V | W | None) -> None: ...
def check_disjoint[X: Choices | None](x: X):
    if x is not None:
        # error: [invalid-argument-type] "does not satisfy upper bound `str`"
        # error: [invalid-argument-type] "does not satisfy upper bound `bytes`"
        reject(x)
```

## Inferring a bound from a narrowed protocol

Narrowing to `Text` supplies a `str` return type that satisfies the bound, even when the original
`Source[S]` does not.

```py
from typing import Protocol

class Source[T](Protocol):
    def get(self) -> T: ...

class Text:
    def get(self) -> str:
        return ""

def require_text[T: str](value: Source[T]) -> T:
    return value.get()

def narrowed[S](value: Source[S]) -> None:
    if isinstance(value, Text):
        reveal_type(require_text(value))  # revealed: str
```

## Inferring a constrained typevar

```py
from typing_extensions import reveal_type

def f[T: (int, None)](x: T) -> T:
    return x

reveal_type(f(1))  # revealed: int
reveal_type(f(True))  # revealed: int
reveal_type(f(None))  # revealed: None
# snapshot: invalid-argument-type
reveal_type(f("string"))  # revealed: Unknown
```

```snapshot
error[invalid-argument-type]: Argument to function `f` is incorrect
  --> src/mdtest_snippet.py:10:15
   |
10 | reveal_type(f("string"))  # revealed: Unknown
   |               ^^^^^^^^ Expected `T@f`, found `Literal["string"]`
info: Inferred lower bound `Literal["string"]` does not satisfy constraints (`int`, `None`) of type variable `T`
info: Parameter declared here
 --> src/mdtest_snippet.py:3:23
  |
3 | def f[T: (int, None)](x: T) -> T:
  |                       ^^^^
info: Type variable defined here
 --> src/mdtest_snippet.py:3:7
  |
3 | def f[T: (int, None)](x: T) -> T:
  |       ^^^^^^^^^^^^^^
```

## Inferring a constrained typevar from a covariant container

The element type of a covariant container contributes to the inferred type variable. Here, `bytes`
does not fit either constraint, so the `Sequence[bytes]` argument is rejected.

```py
from typing import Sequence

def constrained[T: (int, str)](values: Sequence[T]) -> None: ...
def f(values: Sequence[bytes]) -> None:
    # snapshot: invalid-argument-type
    constrained(values)
```

```snapshot
error[invalid-argument-type]: Argument to function `constrained` is incorrect
 --> src/mdtest_snippet.py:6:17
  |
6 |     constrained(values)
  |                 ^^^^^^ Expected `Sequence[T@constrained]`, found `Sequence[bytes]`
info: Inferred lower bound `bytes` does not satisfy constraints (`int`, `str`) of type variable `T`
info: Parameter declared here
 --> src/mdtest_snippet.py:3:32
  |
3 | def constrained[T: (int, str)](values: Sequence[T]) -> None: ...
  |                                ^^^^^^^^^^^^^^^^^^^
info: Type variable defined here
 --> src/mdtest_snippet.py:3:17
  |
3 | def constrained[T: (int, str)](values: Sequence[T]) -> None: ...
  |                 ^^^^^^^^^^^^^
```

## Inferring a constrained typevar from a callback parameter

A callback must accept every value of at least one declared constraint. A callback accepting only
`bool` is too narrow for both `int` and `str`, even though `bool` is a subtype of `int`.

```py
from typing import Callable

def constrained[T: (int, str)](consumer: Callable[[T], None]) -> T:
    raise NotImplementedError

def accepts_int(value: int) -> None: ...
def accepts_str(value: str) -> None: ...
def accepts_bool(value: bool) -> None: ...

reveal_type(constrained(accepts_int))  # revealed: int
reveal_type(constrained(accepts_str))  # revealed: str
# snapshot: invalid-argument-type
reveal_type(constrained(accepts_bool))  # revealed: Unknown
```

```snapshot
error[invalid-argument-type]: Argument to function `constrained` is incorrect
  --> src/mdtest_snippet.py:13:25
   |
13 | reveal_type(constrained(accepts_bool))  # revealed: Unknown
   |                         ^^^^^^^^^^^^ Expected `(T@constrained, /) -> None`, found `def accepts_bool(value: bool) -> None`
info: No allowed specialization of `T` satisfies the inferred upper bound `bool`
info: Parameter declared here
 --> src/mdtest_snippet.py:3:32
  |
3 | def constrained[T: (int, str)](consumer: Callable[[T], None]) -> T:
  |                                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
info: Type variable defined here
 --> src/mdtest_snippet.py:3:17
  |
3 | def constrained[T: (int, str)](consumer: Callable[[T], None]) -> T:
  |                 ^^^^^^^^^^^^^
```

## Constrained callback factories

Binding `1` requires the callback returned by `factory` to accept `int`, so at least one argument to
`factory` must be an `int`.

```pyi
from typing import Callable

def factory[U: (int, str, bytes), V: (int, str)](x: U, y: V) -> Callable[[U | V], None]: ...
def bind[T: (int, str), **P](f: Callable[P, Callable[[T], None]], item: T) -> Callable[P, None]: ...
def bind_with_bytes[T: (int, str, bytes), **P](f: Callable[P, Callable[[T], None]], item: T) -> Callable[P, None]: ...

bind(factory, 1)("a", 1)  # ok
# TODO: Some constraint orders still allow two strings.
bind_with_bytes(factory, 1)("a", "b")  # error: [invalid-argument-type]
```

## Constrained callback results with a literal union

Even when several choices match, the result should be assignable to their union.

```pyi
from typing import Any, Callable, Literal

type Pair = tuple[int, Literal[0, 1, 2, 3, 4, 5, 6, 7]]

def pick[T: (str, int, Pair), **P](f: Callable[P, Callable[[T], None]]) -> Callable[P, T]: ...
def factory[A, B, C](x: A | B | C) -> Callable[[tuple[Any, A | B | C] | str | int], None]: ...

result: str | int | Pair = pick(factory)("x")  # ok
```

## Constraint diagnostics across modules

The diagnostic points to the parameter and type variable in the module where they are declared. It
also distinguishes the method's defining class from the argument's type when they share a name.

```py
from definitions import Handler as ImportedHandler

class Handler: ...

def accepts(value: Handler) -> None: ...

# snapshot: invalid-argument-type
ImportedHandler().constrained(accepts)
```

```snapshot
error[invalid-argument-type]: Argument to bound method `definitions.Handler.constrained` is incorrect
 --> src/mdtest_snippet.py:8:31
  |
8 | ImportedHandler().constrained(accepts)
  |                               ^^^^^^^ Expected `(T@constrained, /) -> None`, found `def accepts(value: mdtest_snippet.Handler) -> None`
info: No allowed specialization of `T` satisfies the inferred upper bound `mdtest_snippet.Handler`
info: Parameter declared here
 --> src/definitions.py:4:42
  |
4 |     def constrained[T: (int, str)](self, consumer: Callable[[T], None]) -> None: ...
  |                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
info: Type variable defined here
 --> src/definitions.py:4:21
  |
4 |     def constrained[T: (int, str)](self, consumer: Callable[[T], None]) -> None: ...
  |                     ^^^^^^^^^^^^^
```

`definitions.py`:

```py
from typing import Callable

class Handler:
    def constrained[T: (int, str)](self, consumer: Callable[[T], None]) -> None: ...
```

## Constraint diagnostics with identically named classes

The inferred type and a declared constraint have the same name but refer to different classes. The
diagnostic distinguishes them by module.

```py
from definitions import constrained

class Value: ...

def produce() -> Value:
    return Value()

# snapshot: invalid-argument-type
constrained(produce)
```

```snapshot
error[invalid-argument-type]: Argument to function `constrained` is incorrect
 --> src/mdtest_snippet.py:9:13
  |
9 | constrained(produce)
  |             ^^^^^^^ Expected `() -> T@constrained`, found `def produce() -> mdtest_snippet.Value`
info: Inferred lower bound `mdtest_snippet.Value` does not satisfy constraints (`definitions.Value`, `int`) of type variable `T`
info: Parameter declared here
 --> src/definitions.py:5:34
  |
5 | def constrained[T: (Value, int)](producer: Callable[[], T]) -> None: ...
  |                                  ^^^^^^^^^^^^^^^^^^^^^^^^^
info: Type variable defined here
 --> src/definitions.py:5:17
  |
5 | def constrained[T: (Value, int)](producer: Callable[[], T]) -> None: ...
  |                 ^^^^^^^^^^^^^^^
```

`definitions.py`:

```py
from typing import Callable

class Value: ...

def constrained[T: (Value, int)](producer: Callable[[], T]) -> None: ...
```

## Inferring a constrained typevar from a union of protocols

A union of text and binary writers requires one specialization that both writers accept. The
inferred upper bounds are `str` and `bytes`; neither allowed specialization satisfies both. Each
writer alone accepts one of the declared constraints.

```py
from typing import Protocol

class Writer[T](Protocol):
    def write(self, value: T) -> None: ...

def constrained[T: (str, bytes)](writer: Writer[T]) -> None: ...
def f(text: Writer[str], binary: Writer[bytes], either: Writer[str] | Writer[bytes]):
    constrained(text)  # ok
    constrained(binary)  # ok
    # snapshot: invalid-argument-type
    constrained(either)
```

```snapshot
error[invalid-argument-type]: Argument to function `constrained` is incorrect
  --> src/mdtest_snippet.py:11:17
   |
11 |     constrained(either)
   |                 ^^^^^^ Expected `Writer[T@constrained]`, found `Writer[str] | Writer[bytes]`
info: No allowed specialization of `T` satisfies all inferred upper bounds: `str`, `bytes`
info: Parameter declared here
 --> src/mdtest_snippet.py:6:34
  |
6 | def constrained[T: (str, bytes)](writer: Writer[T]) -> None: ...
  |                                  ^^^^^^^^^^^^^^^^^
info: Type variable defined here
 --> src/mdtest_snippet.py:6:17
  |
6 | def constrained[T: (str, bytes)](writer: Writer[T]) -> None: ...
  |                 ^^^^^^^^^^^^^^^
```

## Constraint diagnostics for unpacked parameters

When an unpacked tuple parameter accepts several arguments, a constraint error points to the
original parameter annotation even if a later tuple element causes the failure.

```py
from typing import Protocol

class Writer[T](Protocol):
    def write(self, value: T) -> None: ...

def constrained[T: (str, bytes)](prefix: int, *writers: *tuple[Writer[T], Writer[T]]) -> None: ...
def f(text: Writer[str], either: Writer[str] | Writer[bytes]):
    # snapshot: invalid-argument-type
    constrained(0, text, either)
```

```snapshot
error[invalid-argument-type]: Argument to function `constrained` is incorrect
 --> src/mdtest_snippet.py:9:26
  |
9 |     constrained(0, text, either)
  |                          ^^^^^^ Expected `Writer[T@constrained]`, found `Writer[str] | Writer[bytes]`
info: No allowed specialization of `T` satisfies all inferred upper bounds: `str`, `bytes`
info: Parameter declared here
 --> src/mdtest_snippet.py:6:47
  |
6 | def constrained[T: (str, bytes)](prefix: int, *writers: *tuple[Writer[T], Writer[T]]) -> None: ...
  |                                               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
info: Type variable defined here
 --> src/mdtest_snippet.py:6:17
  |
6 | def constrained[T: (str, bytes)](prefix: int, *writers: *tuple[Writer[T], Writer[T]]) -> None: ...
  |                 ^^^^^^^^^^^^^^^
```

## Constrained typevar inferred from both callback input and output

Both the callback's input and its output constrain `T`. For a callback from `bool` to `bool`, the
output fits the `int` constraint, but the input is too narrow. For a callback from `bytes` to
`bytes`, the output does not fit either constraint.

```py
from typing import Callable

def constrained[T: (int, str)](callback: Callable[[T], T]) -> T:
    raise NotImplementedError

def bool_identity(value: bool) -> bool:
    return value

# snapshot: invalid-argument-type
reveal_type(constrained(bool_identity))  # revealed: Unknown
```

```snapshot
error[invalid-argument-type]: Argument to function `constrained` is incorrect
  --> src/mdtest_snippet.py:10:25
   |
10 | reveal_type(constrained(bool_identity))  # revealed: Unknown
   |                         ^^^^^^^^^^^^^ Expected `(T@constrained, /) -> T@constrained`, found `def bool_identity(value: bool) -> bool`
info: No allowed specialization of `T` satisfies the inferred upper bound `bool`
info: Parameter declared here
 --> src/mdtest_snippet.py:3:32
  |
3 | def constrained[T: (int, str)](callback: Callable[[T], T]) -> T:
  |                                ^^^^^^^^^^^^^^^^^^^^^^^^^^
info: Type variable defined here
 --> src/mdtest_snippet.py:3:17
  |
3 | def constrained[T: (int, str)](callback: Callable[[T], T]) -> T:
  |                 ^^^^^^^^^^^^^
```

```py
def bytes_identity(value: bytes) -> bytes:
    return value

# snapshot: invalid-argument-type
reveal_type(constrained(bytes_identity))  # revealed: Unknown
```

```snapshot
error[invalid-argument-type]: Argument to function `constrained` is incorrect
  --> src/mdtest_snippet.py:15:25
   |
15 | reveal_type(constrained(bytes_identity))  # revealed: Unknown
   |                         ^^^^^^^^^^^^^^ Expected `(T@constrained, /) -> T@constrained`, found `def bytes_identity(value: bytes) -> bytes`
info: Inferred lower bound `bytes` does not satisfy constraints (`int`, `str`) of type variable `T`
info: Parameter declared here
 --> src/mdtest_snippet.py:3:32
  |
3 | def constrained[T: (int, str)](callback: Callable[[T], T]) -> T:
  |                                ^^^^^^^^^^^^^^^^^^^^^^^^^^
info: Type variable defined here
 --> src/mdtest_snippet.py:3:17
  |
3 | def constrained[T: (int, str)](callback: Callable[[T], T]) -> T:
  |                 ^^^^^^^^^^^^^
```

## Inferring a constrained typevar through alternative callback types

The callback accepts a consumer of either `bytes` or `float`. Neither alternative matches the
declared constraints of `T`, so the call is rejected.

```py
from typing import Callable

def constrained[T: (int, str)](callback: Callable[[Callable[[T], None]], None]) -> None: ...
def accepts_both(consumer: Callable[[bytes], None] | Callable[[float], None]) -> None: ...

# snapshot: invalid-argument-type
constrained(accepts_both)
```

```snapshot
error[invalid-argument-type]: Argument to function `constrained` is incorrect
 --> src/mdtest_snippet.py:7:13
  |
7 | constrained(accepts_both)
  |             ^^^^^^^^^^^^ Expected `((T@constrained, /) -> None, /) -> None`, found `def accepts_both(consumer: ((bytes, /) -> None) | ((float, /) -> None)) -> None`
info: Inferred lower bound `bytes` does not satisfy constraints (`int`, `str`) of type variable `T`
info: Parameter declared here
 --> src/mdtest_snippet.py:3:32
  |
3 | def constrained[T: (int, str)](callback: Callable[[Callable[[T], None]], None]) -> None: ...
  |                                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
info: Type variable defined here
 --> src/mdtest_snippet.py:3:17
  |
3 | def constrained[T: (int, str)](callback: Callable[[Callable[[T], None]], None]) -> None: ...
  |                 ^^^^^^^^^^^^^
```

Even when the alternatives overlap on `int`, neither is compatible with a consumer of an allowed
specialization of `T`.

```py
def accepts_overlapping(consumer: Callable[[int | bytes], None] | Callable[[int | float], None]) -> None: ...

# snapshot: invalid-argument-type
constrained(accepts_overlapping)
```

```snapshot
error[invalid-argument-type]: Argument to function `constrained` is incorrect
  --> src/mdtest_snippet.py:11:13
   |
11 | constrained(accepts_overlapping)
   |             ^^^^^^^^^^^^^^^^^^^ Expected `((T@constrained, /) -> None, /) -> None`, found `def accepts_overlapping(consumer: ((int | bytes, /) -> None) | ((float, /) -> None)) -> None`
info: Inferred lower bound `int | bytes` does not satisfy constraints (`int`, `str`) of type variable `T`
info: Parameter declared here
 --> src/mdtest_snippet.py:3:32
  |
3 | def constrained[T: (int, str)](callback: Callable[[Callable[[T], None]], None]) -> None: ...
  |                                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
info: Type variable defined here
 --> src/mdtest_snippet.py:3:17
  |
3 | def constrained[T: (int, str)](callback: Callable[[Callable[[T], None]], None]) -> None: ...
  |                 ^^^^^^^^^^^^^
```

## No common specialization for lower and upper bounds

A callback from `int` to `int` requires `int <= T <= int`. Of the declared constraints
`(object, bool)`, `object` satisfies the lower bound and `bool` satisfies the upper bound, but
neither satisfies both. The failure cannot be attributed to either bound alone.

```py
from typing import Callable

def constrained[T: (object, bool)](callback: Callable[[T], T]) -> T:
    raise NotImplementedError

def identity(value: int) -> int:
    return value

# TODO: Report that no allowed specialization satisfies both bounds.
reveal_type(constrained(identity))  # revealed: Unknown
```

## Conflicting arguments against a constrained typevar

All arguments of a generic call must be assignable to the chosen bound of a constrained type
variable. If call inference falls back to a union that violates the constraints of a given type
variable, the failure diagnostic will still be reported:

```py
def f[T: (int, str)](x: T, y: T) -> T:
    return x

def _(x: int, y: str) -> None:
    reveal_type(f(x, x))  # revealed: int

    # snapshot: invalid-argument-type
    reveal_type(f(x, y))  # revealed: int | str
    # error: [invalid-argument-type]
    reveal_type(f(y, x))  # revealed: str | int
```

```snapshot
error[invalid-argument-type]: Argument to function `f` is incorrect
 --> src/mdtest_snippet.py:8:17
  |
8 |     reveal_type(f(x, y))  # revealed: int | str
  |                 ^^^^^^^ Inferred lower bound `int | str` does not satisfy constraints (`int`, `str`) of type variable `T`
info: Type variable defined here
 --> src/mdtest_snippet.py:1:7
  |
1 | def f[T: (int, str)](x: T, y: T) -> T:
  |       ^^^^^^^^^^^^^
```

The same applies when the type variable is inferred through a covariant wrapper:

```py
class Covariant[T]:
    def get(self) -> T:
        raise NotImplementedError

def combine[T: (int, str)](box: Covariant[T], value: T) -> T:
    return value

def _(box: Covariant[int], value: str) -> None:
    # error: [invalid-argument-type]
    reveal_type(combine(box, value))  # revealed: int | str
```

Or through a type alias:

```py
type Alias[T] = Covariant[T]

def combine_alias[T: (int, str)](box: Alias[T], value: T) -> T:
    return value

def _(box: Covariant[int], value: str) -> None:
    # error: [invalid-argument-type]
    reveal_type(combine_alias(box, value))  # revealed: int | str
```

If arguments disagree on the constraints of multiple type variables, a diagnostic for each
unsatisfied constraint will be reported:

```py
def g[T: (int, str), U: (bytes, float)](a: T, b: T, c: U, d: U) -> None:
    pass

def _(x: int, y: str, z: bytes, w: float) -> None:
    # error: [invalid-argument-type] "Inferred lower bound `int | str` does not satisfy constraints (`int`, `str`) of type variable `T`"
    # error: [invalid-argument-type] "Inferred lower bound `bytes | float` does not satisfy constraints (`bytes`, `float`) of type variable `U`"
    g(x, y, z, w)
```

Note that a gradual type is compatible with any declared constraint:

```py
from typing import Any

def _(value: Any, text: str) -> None:
    reveal_type(f(value, text))  # revealed: str
```

## Diagnostic recovery with conflicting bounds

If conflicting invariant arguments create an unsatisfiable set of constraints for a given
constrained type variable, a diagnostic should still be reported for the unsatisfied declared
constraint:

```py
def f[T: (int, str)](x: list[T], y: list[T]) -> T:
    return x[0]

def _(x: list[int], y: list[str]) -> None:
    # TODO: error: [invalid-argument-type] "Inferred lower bound `int | str` does not satisfy constraints (`int`, `str`) of type variable `T`"
    # error: [invalid-argument-type] "Expected `list[int | str]`, found `list[int]`"
    # error: [invalid-argument-type] "Expected `list[int | str]`, found `list[str]`"
    reveal_type(f(x, y))  # revealed: int | str
```

Similarly, the unsatisfiable constraints of a given type variable should not suppress diagnostics
from an unrelated type variable whose declared constraints are not satisfied:

```py
def g[T: (int, str), U](x: T, y: T, a: list[U], b: list[U]) -> T:
    return x

def _(x: int, y: str, a: list[int], b: list[str]) -> None:
    # TODO: error: [invalid-argument-type] "Inferred lower bound `int | str` does not satisfy constraints (`int`, `str`) of type variable `T`"
    # error: [invalid-argument-type] "Expected `list[int | str]`, found `list[int]`"
    # error: [invalid-argument-type] "Expected `list[int | str]`, found `list[str]`"
    reveal_type(g(x, y, a, b))  # revealed: int | str
```

## Diagnostic recovery preserves gradual evidence

The middle tuple element can match either `U` or `tuple[U]`. In both cases the last element
contributes an incompatible `int` for `T`. The diagnostic also includes the `Any` inferred from the
first element's `list[Any]`.

```py
from collections.abc import Callable
from typing import Any

def consume[T: list[Any], U](producer: Callable[[], tuple[list[T], U | tuple[U], T]]) -> None: ...
def check(callback: Callable[[], tuple[list[Any], tuple[str], int]]) -> None:
    # error: [invalid-argument-type] "Argument type `Any | int` does not satisfy upper bound `list[Any]` of type variable `T`"
    consume(callback)
```

## Diagnostic recovery reports the shared lower bound

Matching the first element against `T | tuple[T]` contributes either `tuple[str]` or `str`. The
diagnostic reports the `int` from the second element, which violates the bound in both cases.

```py
from collections.abc import Callable
from typing import Any

def consume[T: list[Any]](callback: Callable[[], tuple[T | tuple[T], T]]) -> None: ...
def check(callback: Callable[[], tuple[tuple[str], int]]) -> None:
    # error: [invalid-argument-type] "Argument type `int` does not satisfy upper bound `list[Any]` of type variable `T`"
    consume(callback)
```

## Diagnostic recovery preserves independent type-variable evidence

Both choices for the middle element violate `T`'s bound once the last `int` is included. The
diagnostic identifies the violation in the first tuple element, where `U` is inferred as `bytes`.

```py
from collections.abc import Callable
from typing import Any

def consume[T: list[Any], U: list[Any]](producer: Callable[[], tuple[U, T | tuple[T], T]]) -> None: ...
def check(callback: Callable[[], tuple[bytes, tuple[str], int]]) -> None:
    # error: [invalid-argument-type] "Argument type `bytes` does not satisfy upper bound `list[Any]` of type variable `U`"
    consume(callback)
```

## Diagnostic recovery with outer typevars

If a failed argument relation involves an outer bounded type variable, we report the incompatible
argument without reporting the outer type variable as unsatisfiable:

```py
from typing import Callable

type Nested[T] = list[Nested[T]]

def f[T](callback: Callable[[T], None], value: T) -> None:
    pass

def outer[U: int](value: list[U], callback: Callable[[Nested[U]], None]) -> None:
    # error: [invalid-argument-type] "Expected `(list[Nested[U@outer]] | list[U@outer], /) -> None`, found `(Nested[U@outer], /) -> None`"
    f(callback, value)
```

## Overload selection with conflicting constrained arguments

An overload arm which does not satisfy the bounds of a constrained type variable should not be
chosen through a recovery specialization:

```py
from typing import Literal, overload

@overload
def f[T: (int, str)](x: T, y: T) -> Literal[True]: ...
@overload
def f(x: object, y: object) -> Literal[False]: ...
def f(x: object, y: object) -> bool:
    return True

reveal_type(f(1, 2))  # revealed: Literal[True]
reveal_type(f("a", "b"))  # revealed: Literal[True]

reveal_type(f(1, "a"))  # revealed: Literal[False]
reveal_type(f("a", 1))  # revealed: Literal[False]
```

## Conflicting overloads against a constrained typevar

If every overload conflicts with the bounds of a constrained type variable, we report the diagnostic
from a single failing alternative:

```py
from typing import Callable, overload

@overload
def source(value: int) -> int: ...
@overload
def source(value: bytes) -> bytes: ...
def source(value: int | bytes) -> int | bytes:
    return value

def f[T: (int, str, bytes)](callback: Callable[..., T], value: T) -> T:
    return value

def _(value: str) -> None:
    reveal_type(f(source, 1))  # revealed: int
    reveal_type(f(source, b"a"))  # revealed: bytes

    # error: [invalid-argument-type] "Inferred lower bound `int | str` does not satisfy constraints (`int`, `str`, `bytes`)"
    f(source, value)
```

If the overloads fail due to the constraints of different type variables, we report a single failure
for each type variable:

```py
@overload
def source_pair(value: int) -> tuple[int, str]: ...
@overload
def source_pair(value: str) -> tuple[str, int]: ...
def source_pair(value: int | str) -> tuple[int, str] | tuple[str, int]:
    raise NotImplementedError

def g[U: (int, str), V: (int, str)](callback: Callable[..., tuple[U, V]], x: U, y: V) -> None:
    pass

# error: [invalid-argument-type] "of type variable `U`"
# error: [invalid-argument-type] "of type variable `V`"
g(source_pair, 1, 1)
```

## Typevar constraints

If a type parameter has an upper bound, that upper bound constrains which types can be used for that
typevar. This effectively adds the upper bound as an intersection to every appearance of the typevar
in the function.

```py
def good_param[T: int](x: T) -> None:
    reveal_type(x)  # revealed: T@good_param
```

If the function is annotated as returning the typevar, this means that the upper bound is _not_
assignable to that typevar, since return types are contravariant. In `bad`, we can infer that
`x + 1` has type `int`. But `T` might be instantiated with a narrower type than `int`, and so the
return value is not guaranteed to be compatible for all `T: int`.

```py
def good_return[T: int](x: T) -> T:
    return x

def bad_return[T: int](x: T) -> T:
    # error: [invalid-explicit-return] "Return type does not match returned value: expected `T@bad_return`, found `int`"
    return x + 1
```

## Using float as an upper bound

An upper bound of `float` is internally treated as if the bound would be `float | int`. Normal
arithmetic operations are available on that type:

```py
def f[T: float](value: T):
    reveal_type(value + 1)  # revealed: float
    reveal_type(value + 1.0)  # revealed: float
    # TODO: Adding two values of the bounded type variable should be supported.
    # error: [unsupported-operator]
    reveal_type(value + value)  # revealed: Unknown
```

## A bounded receiver implementing an operator protocol

The bound defines the available operators. Their generic receiver is the caller's `R`, so the
products and their sum retain that type.

```py
from operator import mul
from typing import Protocol

class Ring(Protocol):
    def __mul__[T](self: T, other: T, /) -> T: ...
    def __add__[T](self: T, other: T, /) -> T: ...

def dot[R: Ring](left: list[R], right: list[R], start: R) -> R:
    reveal_type(mul(start, start))  # revealed: R@dot
    result = sum(map(mul, left, right), start)
    reveal_type(result)  # revealed: R@dot
    return result
```

An alias for a nominal bound also preserves the receiver type, even when the protocol parameter is
optional. The bound still restricts the other operand to `int`.

```py
from _typeshed import SupportsMul

class Scalable:
    def __mul__[T](self: T, factor: int, /) -> T:
        return self

type ScalableAlias = Scalable

def twice[T](value: SupportsMul[int, T] | None) -> T:
    assert value is not None
    return value * 2

def scale[S: ScalableAlias](value: S) -> S:
    mul(value, "bad")  # error: [no-matching-overload]
    reveal_type(twice(value))  # revealed: S@scale
    return mul(value, 2)
```

## Unary operators on bounded type variables

When a unary method returns `Self`, the operator preserves the operand's type variable.

```py
from typing import Self, assert_type

class Number:
    def __neg__(self) -> Self:
        return self

    __pos__ = __neg__
    __invert__ = __neg__

def check[T: Number](value: T):
    assert_type(+value, T)
    assert_type(-value, T)
    assert_type(~value, T)
```

The result is also assignable to the type variable when each member of a union bound implements the
operator with a `Self` return type.

```py
class Other:
    def __neg__(self) -> Self:
        return self

def negate[U: Number | Other](value: U) -> U:
    # TODO: Since U is bounded by Number | Other, the revealed union could simplify to U@negate.
    return reveal_type(-value)  # revealed: (U@negate & Number) | (U@negate & Other)
```

## Unary operators on intersection bounds

The result of a unary operator must satisfy the return type of each implementation on the bound. A
method returning `Self` preserves the original type variable.

```py
from typing import Self, assert_type
from ty_extensions import Intersection

class Left:
    @staticmethod
    def __neg__() -> object:
        return 1

    def __pos__(self) -> Self:
        return self

class Right:
    @staticmethod
    def __neg__() -> int:
        return 1

def check[T: Intersection[Left, Right]](value: T):
    assert_type(-value, int)
    assert_type(+value, T)
```

If a component has several possible implementations, its return type is their union.

```py
from typing import Callable, ClassVar

class Alternative:
    __neg__: ClassVar[Callable[[], int] | Callable[[], str]]

def check_alternatives[T: Intersection[Left, Alternative]](value: T):
    assert_type(-value, int | str)
```

## Unary operators on literal bounds

An integer literal bound determines the exact value of each unary operation.

```py
from typing import Literal

type Three = Literal[3]

def check[T: Three](value: T):
    reveal_type(+value)  # revealed: Literal[3]
    reveal_type(-value)  # revealed: Literal[-3]
    reveal_type(~value)  # revealed: Literal[-4]
```

## All occurrences of the same typevar have the same type

If a typevar appears multiple times in a function signature, all occurrences have the same type.

```py
def different_types[T, S](cond: bool, t: T, s: S) -> T:
    if cond:
        return t
    else:
        # error: [invalid-explicit-return] "Return type does not match returned value: expected `T@different_types`, found `S@different_types`"
        return s

def same_types[T](cond: bool, t1: T, t2: T) -> T:
    if cond:
        return t1
    else:
        return t2
```

## All occurrences of the same constrained typevar have the same type

The above is true even when the typevars are constrained. Here, both `int` and `str` have `__add__`
methods that are compatible with the return type, so the `return` expression is always well-typed:

```py
def same_constrained_types[T: (int, str)](t1: T, t2: T) -> T:
    return t1 + t2

def chained_constrained_types[T: (int, float)](t1: T, t2: T, t3: T) -> T:
    return (t1 + t2) * t3

def typevar_times_literal[T: (int, float)](t: T) -> T:
    return t * 2

def literal_times_typevar[T: (int, float)](t: T) -> T:
    return 2 * t

def negate_typevar[T: (int, float)](t: T) -> T:
    return -t

def positive_typevar[T: (int, float)](t: T) -> T:
    return +t
```

Unary operations that are not supported by all constraints should error:

```py
def invert_typevar[T: (int, float)](t: T) -> int:
    # error: [unsupported-operator] "Unary operator `~` is not supported for object of type `T@invert_typevar`"
    return ~t
```

This is _not_ the same as a union type, because of this additional constraint that the two
occurrences have the same type. In `unions_are_different`, `t1` and `t2` might have different types,
and an `int` and a `str` cannot be added together:

```py
def unions_are_different(t1: int | str, t2: int | str) -> int | str:
    # error: [unsupported-operator] "Operator `+` is not supported between two objects of type `int | str`"
    return t1 + t2
```

## Equality with constrained typevars

`False` compares equal to `0` without belonging to `Literal[0]`. Comparing it with a constrained
type variable therefore does not imply that it has the same type as that variable:

```py
from typing import Literal, TypedDict

def equal_values[T: (Literal[0], Literal[2])](value: Literal[False, 2], other: T):
    if value == other:
        reveal_type(value)  # revealed: Literal[False, 2]
```

Both tuple tags can match one of the type variable's constraints, so equality preserves both tuples.
The same applies when an inequality comparison is false:

```py
def equal_tuple_tags[T: (Literal[0], Literal[2])](
    value: tuple[Literal[False], str] | tuple[Literal[2], int],
    other: T,
):
    if value[0] == other:
        reveal_type(value)  # revealed: tuple[Literal[False], str] | tuple[Literal[2], int]

    if value[0] != other:
        reveal_type(value)  # revealed: tuple[Literal[False], str] | tuple[Literal[2], int]
    else:
        reveal_type(value)  # revealed: tuple[Literal[False], str] | tuple[Literal[2], int]
```

Equality likewise preserves both `TypedDict` variants. Since `FalseTag` can match when `other` is
`0`, the comparison does not make a field exclusive to `TwoTag` available:

```py
class FalseTag(TypedDict):
    tag: Literal[False]

class TwoTag(TypedDict):
    tag: Literal[2]
    two_only: int

def equal_dictionary_tags[T: (Literal[0], Literal[2])](value: FalseTag | TwoTag, other: T):
    if value["tag"] == other:
        reveal_type(value)  # revealed: FalseTag | TwoTag
        value["two_only"]  # error: [invalid-typed-dict-key] "Unknown key "two_only" for TypedDict `FalseTag`"
```

## Fixed-length starred parameters on generic methods

```py
class Base:
    def run[T](self, value: T, *args: *tuple[int, str]) -> None: ...

class A(Base): ...
class B(Base): ...

def check(receiver: A | B, ints: list[int]) -> None:
    receiver.run(0, 1, "ok")  # ok
    receiver.run(0, *ints)  # error: [invalid-argument-type]
```

## Overload resolution with a union upper bound

If no overload accepts `T` directly, we try each member of its union bound. Every member must match.
Here, the `bytearray` overload returns `bytes`, so the combined result is `str | bytes` and we can't
promise to return `T`.

`overloaded.pyi`:

```pyi
from typing import overload

@overload
def freeze(x: str) -> str: ...
@overload
def freeze(x: bytearray) -> bytes: ...
```

```py
from overloaded import freeze

def good[T: str | bytearray](x: T) -> tuple[T, str | bytes]:
    reveal_type(freeze(x))  # revealed: str | bytes
    return x, freeze(x)  # ok

def bad[T: str | bytearray](x: T) -> T:
    # error: [invalid-explicit-return] "expected `T@bad`, found `str | bytes`"
    return freeze(x)

def unsupported[U: str | int](x: U) -> None:
    freeze(x)  # error: [no-matching-overload]
```

## Union bounds after alias expansion and narrowing

A union alias inside a bound and a bounded type variable inside a union can both contribute
alternatives. If the argument has been narrowed, only the remaining alternatives need to match.

```py
from typing import overload

@overload
def size(x: str) -> int: ...
@overload
def size(x: bytes) -> int: ...
@overload
def size(x: None) -> int: ...
def size(x):
    return 0 if x is None else len(x)

type Text = str | bytes

def nested[T: Text | None](x: T) -> None:
    reveal_type(size(x))  # revealed: int

def mixed[U: Text](x: U | None) -> None:
    reveal_type(size(x))  # revealed: int

def narrowed[V: str | bytes | int](x: V) -> None:
    size(x)  # error: [no-matching-overload]
    if not isinstance(x, int):
        reveal_type(size(x))  # revealed: int
```

## Preserving a type variable during overload argument expansion

In `or_default(x, value)`, expanding `value` alone lets us keep the original type `T` for the
default. In `or_default(None, value=x)`, we need to split `T` itself. The string case still returns
`x`, so its type is `T & str`.

`overloaded.pyi`:

```pyi
from typing import overload

@overload
def or_default[T](default: T, value: None) -> T: ...
@overload
def or_default[S: str](default: object, value: S) -> S: ...
```

```py
from overloaded import or_default

def check[T: str | None](x: T, value: str | None) -> None:
    reveal_type(or_default(x, None))  # revealed: T@check
    reveal_type(or_default(x, value))  # revealed: str | T@check
    reveal_type(or_default(None, value=x))  # revealed: (T@check & str) | None
```

## Preserving unrelated arguments when expanding a bound

Only `key` determines which overload matches. Expanding it first lets us infer a single list type
for the whole union in `value`. When `value` comes first, we split off `None` but can still keep `T`
intact, whether the key is a union or a type variable with that bound.

```py
from typing import overload

@overload
def collect[V](key: str, value: V) -> list[V]: ...
@overload
def collect[V](key: bytes, value: V) -> list[V]: ...
def collect(key, value):
    return [value]

def check[K: str | bytes, T: str | bytes](key: K, plain: str | bytes, value: T | None) -> None:
    reveal_type(collect(key, value))  # revealed: list[T@check | None]
    reveal_type(collect(value=value, key=plain))  # revealed: list[T@check] | list[None]
    reveal_type(collect(value=value, key=key))  # revealed: list[T@check] | list[None]
```

If `None` has its own overload, each argument can match an overload independently. Once we split
`value` into `T` and `None`, splitting `key` is enough. Splitting `T` as well would lose the
`list[T]` result.

```py
@overload
def maybe_collect[V: str | bytes](value: V, key: str) -> list[V]: ...
@overload
def maybe_collect[V: str | bytes](value: V, key: bytes) -> list[V]: ...
@overload
def maybe_collect(value: None, key: str | bytes) -> None: ...
def maybe_collect(value, key):
    return None if value is None else [value]

def optional[T: str | bytes, K: str | bytes](value: T | None, key: K) -> None:
    reveal_type(maybe_collect(value, key))  # revealed: list[T@optional] | None
```

## Retrying with a union bound after reaching the expansion limit

Expanding the two tuples would produce 1,024 argument lists. Splitting the bound of `key` resolves
the call in just two cases, with both tuples left intact.

```py
from typing import overload

@overload
def lookup(key: str, a: object, b: object) -> str: ...
@overload
def lookup(key: bytes, a: object, b: object) -> bytes: ...
def lookup(key, a, b):
    return key

Flags = tuple[bool, bool, bool, bool, bool]

def check[K: str | bytes](key: K, flags: Flags) -> None:
    reveal_type(lookup(key, flags, flags))  # revealed: str | bytes
```

## Independent specializations during overload argument expansion

Expanding a union can evaluate the same generic overload with different type arguments.

`overloaded.pyi`:

```pyi
from typing import overload

@overload
def unpack[T](value: list[T]) -> T: ...
@overload
def unpack(value: bytes, count: int) -> bytes: ...
```

`valid.py`:

```py
from overloaded import unpack

def _(values: tuple[list[int]] | tuple[list[str]] | tuple[bytes, int]):
    reveal_type(values)  # revealed: tuple[list[int]] | tuple[list[str]] | tuple[bytes, int]
    reveal_type(unpack(*values))  # revealed: int | str | bytes
    reveal_type(unpack(value=[1]))  # revealed: int
```

Every union member must match an overload for the call to succeed.

`invalid.py`:

```py
from overloaded import unpack

def _(values: tuple[list[int]] | tuple[bytes, str]):
    unpack(*values)  # error: [no-matching-overload]
```

## Typevar inference is a unification problem

When inferring typevar assignments in a generic function call, we cannot simply solve constraints
eagerly for each parameter in turn. We must solve a unification problem involving all of the
parameters simultaneously.

```py
def two_params[T](x: T, y: T) -> T:
    return x

reveal_type(two_params("a", "b"))  # revealed: Literal["a", "b"]
reveal_type(two_params("a", 1))  # revealed: Literal["a", 1]
```

Recursive occurrences of a generic function should be treated as fresh generic callable occurrences.
The recursive call's typevars are inferable at the call site, even though the function body's own
typevars are non-inferable.

```py
def recursive_identity[T](t: T) -> T:
    reveal_type(recursive_identity(t))  # revealed: T@recursive_identity
    return t

def pair[A, B](a: A, b: B) -> tuple[A, B]:
    return (a, b)

def recursive_pair[T](t: T) -> T:
    reveal_type(pair(recursive_pair(t), recursive_pair(1)))  # revealed: tuple[T@recursive_pair, Literal[1]]
    return t
```

When one of the parameters is a union, we attempt to find the smallest specialization that satisfies
all of the constraints.

```py
def union_param[T](x: T | None) -> T:
    if x is None:
        raise ValueError
    return x

reveal_type(union_param("a"))  # revealed: Literal["a"]
reveal_type(union_param(1))  # revealed: Literal[1]
reveal_type(union_param(None))  # revealed: Unknown

def _(x: int | None):
    reveal_type(union_param(x))  # revealed: int
```

```py
def union_and_nonunion_params[T](x: T | int, y: T) -> T:
    return y

reveal_type(union_and_nonunion_params(1, "a"))  # revealed: Literal["a"]
reveal_type(union_and_nonunion_params("a", "a"))  # revealed: Literal["a"]
reveal_type(union_and_nonunion_params(1, 1))  # revealed: Literal[1]
reveal_type(union_and_nonunion_params(3, 1))  # revealed: Literal[1]
reveal_type(union_and_nonunion_params("a", 1))  # revealed: Literal["a", 1]
```

This also works if the typevar has a bound:

```py
def accepts_t_or_int[T_str: str](x: T_str | int) -> T_str:
    raise NotImplementedError

reveal_type(accepts_t_or_int("a"))  # revealed: Literal["a"]
reveal_type(accepts_t_or_int(1))  # revealed: Unknown

class Unrelated: ...

# error: [invalid-argument-type] "Argument type `Unrelated` does not satisfy upper bound `str` of type variable `T_str`"
reveal_type(accepts_t_or_int(Unrelated()))  # revealed: Unknown

def accepts_t_or_list_of_t[T: str](x: T | list[T]) -> T:
    raise NotImplementedError

reveal_type(accepts_t_or_list_of_t("a"))  # revealed: Literal["a"]
# error: [invalid-argument-type] "Argument type `Literal[1]` does not satisfy upper bound `str` of type variable `T`"
reveal_type(accepts_t_or_list_of_t(1))  # revealed: Unknown

def _(list_ofstr: list[str], list_of_int: list[int]):
    reveal_type(accepts_t_or_list_of_t(list_ofstr))  # revealed: str

    # TODO: the error message here could be improved by referring to the second union element
    # error: [invalid-argument-type] "Argument type `list[int]` does not satisfy upper bound `str` of type variable `T`"
    reveal_type(accepts_t_or_list_of_t(list_of_int))  # revealed: Unknown
```

A union argument must not widen a bounded type variable with an incompatible union element:

```py
class MyClass: ...

def accepts_instance_or_int[T: MyClass](instance: T, x: T | int) -> T:
    return instance

def _(x: int | None, valid: MyClass | int) -> MyClass:
    # error: [invalid-argument-type] "Argument type `None` does not satisfy upper bound `MyClass` of type variable `T`"
    result = accepts_instance_or_int(MyClass(), x)
    reveal_type(result)  # revealed: MyClass
    reveal_type(accepts_instance_or_int(MyClass(), valid))  # revealed: MyClass
    return result
```

Here, we make sure that `S` is solved as `Literal[1]` instead of a union of the two literals, which
would also be a valid solution:

```py
def tuple_param[T, S](x: T | S, y: tuple[T, S]) -> tuple[T, S]:
    return y

reveal_type(tuple_param("a", ("a", 1)))  # revealed: tuple[Literal["a"], Literal[1]]
reveal_type(tuple_param(1, ("a", 1)))  # revealed: tuple[Literal["a"], Literal[1]]
```

Inference combines evidence from all arguments before choosing how to match a union. A tuple
argument can determine each variable separately, regardless of keyword argument order:

```py
def separate(value: int | str, pair: tuple[int, str]):
    reveal_type(tuple_param(value, pair))  # revealed: tuple[int, str]
    reveal_type(tuple_param(y=pair, x=value))  # revealed: tuple[int, str]
```

When a union parameter contains generic classes like `P[T] | Q[T]`, we can infer the typevar from
the actual argument even for non-final classes.

```py
class P[T]:
    p: T  # invariant

class Q[T]:
    q: T  # invariant

def extract_t[T](x: P[T] | Q[T]) -> T:
    raise NotImplementedError

reveal_type(extract_t(P[int]()))  # revealed: int
reveal_type(extract_t(Q[str]()))  # revealed: str
```

Every member of a union argument must match a member of the parameter union with the same
specialization. Inference preserves that specialization regardless of member order or nesting:

```py
def union_arguments(value: P[int] | Q[int], reverse: Q[int] | P[int], nested: P[list[int]] | Q[list[int]]):
    reveal_type(extract_t(value))  # revealed: int
    reveal_type(extract_t(reverse))  # revealed: int
    reveal_type(extract_t(nested))  # revealed: list[int]
```

Invariant members must agree on one specialization; inferring `int | str` would satisfy neither
member of this argument:

```py
def incompatible_members(value: P[int] | Q[str]):
    extract_t(value)  # error: [invalid-argument-type]
```

Passing anything else results in an error:

```py
# error: [invalid-argument-type]
reveal_type(extract_t([1, 2]))  # revealed: Unknown
```

This also works when different union elements have different typevars:

```py
def extract_both[T, S](x: P[T] | Q[S]) -> tuple[T, S]:
    raise NotImplementedError

reveal_type(extract_both(P[int]()))  # revealed: tuple[int, Unknown]
reveal_type(extract_both(Q[str]()))  # revealed: tuple[Unknown, str]
```

Different union members can determine different type variables. Reordering the members preserves
both inferred types:

```py
def distinct_variables(value: P[int] | Q[str], reverse: Q[str] | P[int]):
    reveal_type(extract_both(value))  # revealed: tuple[int, str]
    reveal_type(extract_both(reverse))  # revealed: tuple[int, str]
```

Inference also works when passing subclasses of the generic classes in the union.

```py
class SubP[T](P[T]):
    pass

class SubQ[T](Q[T]):
    pass

reveal_type(extract_t(SubP[int]()))  # revealed: int
reveal_type(extract_t(SubQ[str]()))  # revealed: str

reveal_type(extract_both(SubP[int]()))  # revealed: tuple[int, Unknown]
reveal_type(extract_both(SubQ[str]()))  # revealed: tuple[Unknown, str]
```

When a type is a subclass of both `P` and `Q` with different specializations, both `T = int` and
`T = str` satisfy `extract_t` independently. Its result must satisfy both return types, whose
intersection is `Never`. Separate variables in `extract_both` retain both specializations:

```py
class PandQ(P[int], Q[str]):
    pass

# Isolate the non-returning call so the following examples remain reachable.
def both_members():
    reveal_type(extract_t(PandQ()))  # revealed: Never

reveal_type(extract_both(PandQ()))  # revealed: tuple[int, str]
```

Another argument can rule out a specialization that a union parameter permits. The invariant list
requires `T = str`, eliminating `T = int` regardless of keyword argument order:

```py
def extract_with_hint[T](value: P[T] | Q[T], hint: list[T]) -> list[T]:
    return hint

def with_hint(value: PandQ, hint: list[str]):
    reveal_type(extract_with_hint(value, hint))  # revealed: list[str]
    reveal_type(extract_with_hint(hint=hint, value=value))  # revealed: list[str]
```

When non-generic types are part of the union, we can still infer typevars for the remaining generic
types:

```py
def extract_optional_t[T](x: None | P[T]) -> T:
    raise NotImplementedError

reveal_type(extract_optional_t(None))  # revealed: Unknown
reveal_type(extract_optional_t(P[int]()))  # revealed: int
```

Passing anything else results in an error:

```py
# error: [invalid-argument-type]
reveal_type(extract_optional_t(Q[str]()))  # revealed: Unknown
```

A concrete union member nested in a subclass does not need to widen the inferred type variable:

```py
class Base[T]:
    x: T

class Sub[T](Base[T]): ...

def f[T](t: Base[T] | Sub[T | None]) -> T:
    raise NotImplementedError

reveal_type(f(Base[int]()))  # revealed: int
reveal_type(f(Sub[str | None]()))  # revealed: str
```

If we have a case like the following, where only one of the union elements matches due to the
typevar bound, we do not emit a specialization error:

```py
class P[T]:
    value: T

def f[I: int, S: str](t: P[I] | P[S]) -> tuple[I, S]:
    raise NotImplementedError

reveal_type(f(P[int]()))  # revealed: tuple[int, Unknown]
reveal_type(f(P[str]()))  # revealed: tuple[Unknown, str]
```

However, if we pass something that does not match _any_ union element, we do emit an error:

```py
# error: [invalid-argument-type] "Argument type `bytes` does not satisfy upper bound `int` of type variable `I`"
# error: [invalid-argument-type]
reveal_type(f(P[bytes]()))  # revealed: tuple[Unknown, Unknown]
```

## Bounds apply to the matching union member

A type variable's bound applies only to argument members matched to that variable. `Any` nested
inside another union member does not change which evidence is subject to the bound.

```py
from typing import Any

def extract[T: int](value: T | list[Any]) -> T:
    raise NotImplementedError

def check(value: int | list[Any]):
    reveal_type(extract(value))  # revealed: int
```

## An iterable matching a concrete union member

Iterating over `([1],)` yields a list, so the tuple cannot match `Iterable[T]` for any `T` bounded
by `str`. The call is valid because the tuple matches `tuple[list[Any], ...]`. This covers
<https://github.com/astral-sh/ty/issues/4695>.

```py
from collections.abc import Iterable
from typing import Any

def accept[T: str](value: Iterable[T] | tuple[list[Any], ...]) -> None: ...

accept(([1],))  # ok
```

## Invalid members of a bounded union argument

Every member of an argument union must satisfy the parameter type, including any bounds. The call is
invalid if no member matches, or if only some members match. This covers
<https://github.com/astral-sh/ty/issues/4277>.

```py
class Box[T]: ...

def unbox[T: bytes](value: Box[T] | T) -> T:
    raise NotImplementedError

def invalid_union(value: int | str, partly_valid: Box[bytes] | int):
    unbox(value)  # error: [invalid-argument-type]
    unbox(partly_valid)  # error: [invalid-argument-type]
```

The same check excludes a generic overload whose bound cannot be satisfied, allowing another
overload to match:

```py
from typing import overload

@overload
def select[T: bytes](value: Box[T] | T) -> T: ...
@overload
def select(value: int | str) -> bool: ...
def select(value: object) -> object: ...
def check_overload(value: int | str):
    reveal_type(select(value))  # revealed: bool
```

## Constrained variables shared by union members

All members of an argument union must select the same declared constraint. That constraint also
determines the result's element type.

```py
def collect[Text: (str, bytes)](value: Text | list[Text]) -> list[Text]:
    raise NotImplementedError

def check(value: str | list[str], mixed: str | list[bytes]):
    result = collect(value)
    reveal_type(result)  # revealed: list[str]
    result.append(1)  # error: [invalid-argument-type]
    collect(mixed)  # error: [invalid-argument-type]
```

## Concrete union members preserve type variable defaults

Matching a concrete union member contributes no evidence for the type variable. Inference uses the
variable's default unless another argument determines its type.

```toml
[environment]
python-version = "3.13"
```

```py
def optional[T = str](value: T | None) -> T:
    raise NotImplementedError

def with_evidence[T = str](value: T | None, other: T) -> T:
    return other

reveal_type(optional(None))  # revealed: str
reveal_type(with_evidence(None, 1))  # revealed: Literal[1]
```

## Recovery from an invalid union argument

Rejecting an argument union does not discard inference from its valid members. The call retains that
information in its return type for error recovery.

```py
def element[T](value: list[T] | str) -> T:
    raise NotImplementedError

def check(value: list[int] | None):
    # error: [invalid-argument-type]
    reveal_type(element(value))  # revealed: int
```

## Gradual evidence in union arguments

A gradual argument retains its gradual type when matched to the variable member of a union. Concrete
members of the argument still contribute their own evidence.

```py
from typing import Any

def optional[T](value: T | None) -> T:
    raise NotImplementedError

def check(value: Any, mixed: Any | str):
    reveal_type(optional(value))  # revealed: Any
    reveal_type(optional(mixed))  # revealed: Any | str
```

Aliases preserve the same evidence in both the argument and parameter types:

```py
type OptionalValue[T] = T | None
type Gradual = Any | str

def aliased_optional[T](value: OptionalValue[T]) -> T:
    raise NotImplementedError

def check_alias(value: Gradual, static: OptionalValue[str]):
    reveal_type(aliased_optional(value))  # revealed: Any | str
    reveal_type(aliased_optional(static))  # revealed: str
```

A gradual intersection or an `Any` base does not discard the known specialization of another member
or base:

```py
from ty_extensions import Intersection

class Source[T]:
    value: T

class DynamicSource(Source[str], Any): ...

def from_source[T](value: Source[T] | None) -> T:
    raise NotImplementedError

def check_source(narrowed: Intersection[Any, Source[str]], inherited: DynamicSource):
    reveal_type(from_source(narrowed))  # revealed: str
    reveal_type(from_source(inherited))  # revealed: str
```

## Nested gradual evidence in unions

A gradual type argument remains evidence for a type variable inside a nested union. Inference
preserves `Any` instead of using the variable's default.

```toml
[environment]
python-version = "3.13"
```

```py
from typing import Any

class Box[T]:
    def get(self) -> T:
        raise NotImplementedError

def unbox[T = str](value: Box[T | None] | int) -> T:
    raise NotImplementedError

reveal_type(unbox(Box[Any]()))  # revealed: Any
```

Gradual evidence from a generic base is also preserved, including when that base is nested inside
another generic argument:

```py
class AnyBox(Box[Any]): ...
class WrappedBox(Box[AnyBox]): ...

def nested_unbox[T = str](value: Box[Box[T | None]] | int) -> T:
    raise NotImplementedError

reveal_type(unbox(AnyBox()))  # revealed: Any
reveal_type(nested_unbox(Box[AnyBox]()))  # revealed: Any
reveal_type(nested_unbox(WrappedBox()))  # revealed: Any
```

The same holds when the parameter names the generic base through a type alias:

```py
type OptionalBox[T] = Box[T | None]

def unbox_alias[T = str](value: OptionalBox[T] | int) -> T:
    raise NotImplementedError

reveal_type(unbox_alias(AnyBox()))  # revealed: Any
```

Recursively specialized bases still allow a finite result: extracting the element type does not
require expanding that element's own bases indefinitely.

```py
class Growing[T](Box["Growing[list[T]]"]): ...

reveal_type(unbox(Growing[int]()))  # revealed: Growing[list[int]]
```

## Variance when matching union arguments

For a covariant parameter, the inferred type must include the element type of every argument union
member. The result is the union of those types, regardless of member order.

```py
from typing import assert_type

class Source[T]:
    def get(self) -> T:
        raise NotImplementedError

def from_source[T](value: Source[T] | None) -> T:
    raise NotImplementedError

def check_source(value: Source[int] | Source[str], reverse: Source[str] | Source[int]):
    assert_type(from_source(value), int | str)
    assert_type(from_source(reverse), int | str)
```

For a contravariant parameter, the inferred type must be accepted by every argument union member.
Only `Never` satisfies both `int` and `str` consumers.

```py
class Sink[T]:
    def put(self, value: T) -> None: ...

def from_sink[T](value: Sink[T] | None) -> T:
    raise NotImplementedError

def check_sink(value: Sink[int] | Sink[str]):
    reveal_type(from_sink(value))  # revealed: Never
```

## Union inference preserves outer type variables

Matching a union preserves an outer type variable's identity. Evidence from another argument can
select that variable even when the union also permits a less precise specialization.

```py
class Pair[A, B]:
    def get(self) -> tuple[A, B]:
        raise NotImplementedError

def choose[T](value: Pair[T, object] | Pair[object, T], hint: T) -> T:
    return hint

def forward[U](value: Pair[U, object], hint: U):
    reveal_type(choose(value, hint))  # revealed: U@forward
    reveal_type(choose(hint=hint, value=value))  # revealed: U@forward
```

An `isinstance` check can narrow an `int` to an intersection with the caller's type variable.
Passing the narrowed argument to a generic optional parameter preserves that intersection.

```py
def unwrap[T](value: T | None) -> T:
    raise NotImplementedError

def checked_int[U](value: int, kind: type[U]) -> U:
    assert isinstance(value, kind)
    result = unwrap(value)
    reveal_type(result)  # revealed: int & U@checked_int
    return unwrap(value)
```

Excluding `None` preserves the caller's type variable as the inferred list element type, including
when the parameter uses a type variable bounded by `None`.

```py
def singleton[T](value: T | None) -> list[T]:
    raise NotImplementedError

def singleton_with_sentinel[T, N: None](value: T | N) -> list[T]:
    raise NotImplementedError

def non_none[U](value: U) -> list[U]:
    assert value is not None
    result = singleton(value)
    reveal_type(result)  # revealed: list[U@non_none]
    reveal_type(singleton_with_sentinel(value))  # revealed: list[U@non_none]
    return singleton(value)
```

## Preserving type variables when forwarding a generic union

Forwarding a union to a helper with the same parameter type preserves the caller's type variable. A
broader alternative specialization does not widen the return type: the result must satisfy every
valid specialization. This example is reduced from Werkzeug.

```py
class Batch[V]:
    value: V  # invariant

def first_value[V](mapping: V | Batch[V]) -> V:
    raise NotImplementedError

class MultiDict[V]:
    def add(self, value: V): ...
    def extend_values(self, mapping: V | Batch[V]):
        self.add(first_value(mapping))  # ok
```

## Unions nested in covariant type arguments

Constraints on a nested union are solved together with constraints from other arguments. The call is
valid if an assignment satisfies both, even when a type variable defaults to `Never`.

```toml
[environment]
python-version = "3.13"
```

```py
from typing import Never

class Box[T]:
    def get(self) -> T:
        raise NotImplementedError

def provide[T, R = Never](box: Box[T | R], value: T) -> Box[R]:
    raise NotImplementedError

def check(box: Box[int | str], value: int):
    reveal_type(provide(box, value))  # revealed: Box[str]
```

## Declared type matching multiple type variables

Regression test for <https://github.com/astral-sh/ty/issues/3236>.

```toml
[environment]
python-version = "3.13"
```

```py
from typing import Never

def concat[T, U](left: list[T], right: list[U]) -> list[T | U]:
    return [*left, *right]

def concat_wider[T, U, V = Never](left: list[T], right: list[U]) -> list[T | U | V]:
    return [*left, *right]

def _(left: list[int], right: list[str]):
    result: list[int | str] = concat(left, right)  # ok
    wider: list[int | str | bytes] = concat_wider(left, right)  # ok
```

## Inferring nested generic function calls

We can infer type assignments in nested calls to multiple generic functions. If they use the same
type variable, we do not confuse the two; `T@f` and `T@g` have separate types in each example below.

```py
def f[T](x: T) -> tuple[T, int]:
    return (x, 1)

def g[T](x: T) -> T | None:
    return x

reveal_type(f(g("a")))  # revealed: tuple[Literal["a"] | None, int]
reveal_type(g(f("a")))  # revealed: tuple[Literal["a"], int] | None
```

Inside `find`, `wrap(value)` has type `list[T]` for any `T` the caller chooses. Calling `first` on
that list gives `T | None`, which matches `find`'s return annotation.

```py
def wrap[T](value: T) -> list[T]:
    return [value]

def first[T](items: list[T]) -> T | None:
    return next(iter(items), None)

def find[T](value: T) -> T | None:
    return first(wrap(value))  # ok
```

The two arguments to `next` contribute separately to its return type. `iter(items)` yields the
caller's subtype of `int`, and the `None` default covers the empty-list case.

```py
def first_int[T: int](items: list[T]) -> T | None:
    return reveal_type(next(iter(items), None))  # revealed: T@first_int | None
```

## List literals with ambiguous union parameters

When a type variable appears at different nesting levels in a union parameter, an argument can
provide more than one binding for it. In `as_list([1])`, the literal initially has type `list[int]`.
Matching it against `T` gives `T = list[int]`, and matching it against `list[T]` gives `T = int`.

When a type variable occurs more than once, we can revisit the call's arguments using the
specialized parameter types from the previous pass as context. This lets one argument help determine
the type of another. For example, in `map(lambda s: s.upper(), ["foo"])`, the list of strings tells
us that `s` is a `str`. See [Unified call inference](../../bidirectional.md#unified-call-inference).

If we used both bindings to specialize the `list[T]` arm, it would become `list[list[int] | int]`.
On the second pass, the bare arm would still allow `list[int]`, so the inferred type of `[1]` would
be `list[int] | list[list[int] | int]`. Matching that union against the parameter again would give
`T = list[list[int] | int] | list[int] | int`. Each pass would add another list layer until we hit
the iteration limit.

We prefer matching `[1]` against `list[T]` when `T = int` works for the whole call. An expected
return type of `list[list[int]]` requires the bare arm with `T = list[int]`.

```py
def as_list[T](value: T | list[T]) -> list[T]:
    raise NotImplementedError

result = as_list(reveal_type([1]))  # revealed: list[int]
reveal_type(result)  # revealed: list[int]

nested: list[list[int]] = reveal_type(as_list([1]))  # revealed: list[list[int]]
```

An empty sibling takes its element type from `[1]`. If the element types conflict, the whole second
list can still match `T`. We keep both bindings, even for literals that could be widened together.

```py
def items[T](xs: list[T], x: T | list[T]) -> list[T]:
    return xs

reveal_type(items([], [1]))  # revealed: list[int]
reveal_type(items([1, "x"], [1]))  # revealed: list[int | str | list[int]]

def _(xs: list[int], value: int | list[int]):
    items(["x"], xs)  # ok
    items(["x"], value)  # ok
```

If the same list matches both `list[T]` and `list[U]`, its elements contribute to both bindings. The
empty lists also contribute `Unknown`.

```py
def pair[T, U](x: T | U | list[T] | list[U], a: list[T], b: list[U]) -> tuple[T, U]:
    return a[0], b[0]

reveal_type(pair([1], [], []))  # revealed: tuple[int | Unknown, Unknown | int]
```

Preferring `list[T]` over `T` still lets the same list bind `U`, even if `U` has no bare arm.

```py
def both[T, U](x: T | list[T] | list[U]) -> tuple[T, U]:
    raise NotImplementedError

reveal_type(both([1]))  # revealed: tuple[int, int]
```

Conflicting element types for `T` don't affect the hint for `list[U]`.

```py
def collect[T, U](xs: list[U], ys: list[U], *values: T | list[T]) -> None: ...
def _(xs: list[int | str], ints: list[int], strs: list[str]):
    collect(xs, [1], ints, strs, [])  # ok
```

Narrowing `T` would make a returned callback accept fewer inputs, so we keep both bindings.

```py
from collections.abc import Callable

def sink[T](x: T | list[T]) -> Callable[[T], None]:
    raise NotImplementedError

reveal_type(sink([1]))  # revealed: (list[int] | int, /) -> None
```

A callback passed to the function can use the element type. If it returns a different type, the
whole list can match `T`.

```py
def transform[T](x: T | list[T], fn: Callable[[T], T]) -> T:
    raise NotImplementedError

reveal_type(transform([1], lambda x: x.bit_length()))  # revealed: int
reveal_type(transform([1], lambda _: "x"))  # revealed: list[int] | Literal["x"]
```

When the ambiguous union is inside a tuple, both bindings contribute to the result. A callback in
the tuple can also take either type as input.

```py
def unpack[T](arg: tuple[T | list[T]]) -> T:
    raise NotImplementedError

reveal_type(unpack(([1],)))  # revealed: list[int] | int

def apply[T](args: tuple[T | list[T], Callable[[T], object]]) -> T:
    raise NotImplementedError

reveal_type(apply(([], lambda _: 0)))  # revealed: list[Unknown] | Unknown

def _(value: int | str, values: list[int]):
    apply((value, lambda x: reveal_type(x)))  # revealed: int | str
    apply((values, lambda x: reveal_type(x)))  # revealed: list[int] | int
```

The return annotation also constrains the nested `Sequence[T]` arm. Widening its element type to
`tuple[str]` would lose the literal required by the assignment.

```py
from collections.abc import Sequence
from typing import Literal

def pick[T](items: T | Sequence[T]) -> T:
    raise NotImplementedError

red = ("red",)
result: tuple[Literal["red"], ...] = pick([red])  # ok
```

## Incomplete match for a callable union arm

The callback itself is a valid choice for `T`. Matching both arguments against `Callable[[T], None]`
would give `T` the upper bound `(int | str) & (A | B | Callback)`. If solving that intersection
exceeds the solver's budget, we keep the bare `T` match so we can still check calls to the result.

```py
from collections.abc import Callable

class A: ...
class B: ...

type Callback = Callable[[int | str], None]

def pick[T](x: T | Callable[[T], None], sink: Callable[[T], None]) -> T:
    raise NotImplementedError

def _(x: Callback, sink: Callable[[A | B | Callback], None]):
    result = pick(x, sink)
    reveal_type(result)  # revealed: (int | str, /) -> None
    result(None)  # error: [invalid-argument-type]
```

## List literals with intersection parameters

For `[1]`, invariance fixes `T` to `int`, but the list itself must also satisfy `T`.

```py
from ty_extensions import Intersection

def f[T](x: Intersection[T, list[T]]) -> T:
    return x

reveal_type(f([]))  # revealed: list[Unknown] | Unknown
f([1])  # error: [invalid-argument-type]
```

## Nested calls with ambiguous union parameters

Each outer call to `choose` can use `T = None`. Its nested call returns `list[None]`, which matches
`list[T]`, while its other argument, `None`, matches the bare `T` arm.

```py
def choose[T](left: T | list[T], right: T | list[T]) -> list[T]:
    raise NotImplementedError

result: list[None] | list[int] = choose(choose(choose(None, None), None), None)
reveal_type(result)  # revealed: list[None]
```

With `T = int`, `value` can use both arms and `[1]` can match `list[T]`.

```py
def _(value: int | list[int]):
    reveal_type(choose([1], value))  # revealed: list[int]
```

`collect` must return `list[U]` for any `U`. Both calls to `choose` can use `T = U`. The inner call
takes `value` twice and returns `list[U]`. In the outer call, that list matches `list[T]` and
`value` matches `T`, so the result is again `list[U]`.

```py
def collect[U](value: U) -> list[U]:
    return reveal_type(choose(choose(value, value), value))  # revealed: list[U@collect]
```

The empty list in `first(xs, [])` initially contributes `Unknown`, but `xs` supplies the return type
`list[int]` for `first`. Both arguments to `choose` can then match the bare `T` arm with
`T = list[list[str]] | list[int]`.

```py
def first[T](value: T, alternatives: list[T]) -> T:
    return value

def _(xs: list[int]):
    result = choose([["x"]], first(xs, []))  # ok
    # TODO: Matching [["x"]] against list[T] also adds list[str] to T.
    expected: list[list[list[str]] | list[int]] = result  # error: [invalid-assignment]
```

`first(xs, [])` can return `list[int]`, which fits both parameters of `store` with `T = int`. The
empty `list()` can also use `int` as its element type.

```py
from collections.abc import Iterable

def store[T](values: T | Iterable[T | None], output: list[T]) -> T:
    return output[0]

def _(xs: list[int]):
    reveal_type(store(first(xs, []), first(xs, [])))  # revealed: int
    # TODO: Infer int from the output argument. See https://github.com/astral-sh/ty/issues/4909
    reveal_type(store(list(), first(xs, [])))  # revealed: Unknown
```

## Nested constructors with recursive union parameters

In `Tree(Tree(Branch()), value)`, we use `value` alone to get a hint for the inner `Tree`. When
checking a child, we still allow it to match either `T` or `Tree[T]`.

```py
from typing import Any, Literal

class Tree[T]:
    def __init__(self, *children: "T | Tree[T]"): ...

class Branch[T](Tree[T]): ...

def build(value: int, other: str, flag: bool):
    reveal_type(Tree(Branch(value)))  # revealed: Tree[int]
    reveal_type(Tree(Tree(Branch()), value))  # revealed: Tree[int]
    reveal_type(Tree(Branch(), value if flag else other))  # revealed: Tree[int | str]
    leaf: Tree[Branch[int]] = Tree(Branch(value))  # ok
    subtree: Tree[int] = Tree(Branch(value))  # ok
```

An invariant `list[U]` argument supplies a hint even when `Node` inherits its constructor and has an
unused type parameter. `Any` inside `Branch[Any]` doesn't make arbitrary leaves valid.

```py
class Node[Unused, T](Tree[T]): ...

def select[U](values: list[U], tree: Tree[U]) -> list[U]:
    return values

def nested(xs: list[int]):
    reveal_type(select(xs, Tree(Branch())))  # revealed: list[int]

def sibling(xs: list[Branch[Any] | int], ys: list[Branch[Any] | int | Any]):
    values = select(xs, Tree(Node(Branch()), 1))
    values.append("bad")  # error: [invalid-argument-type]
    select(xs, Tree(Node(Branch()), "bad"))  # error: [invalid-argument-type]
    select(ys, Tree(Node(Branch()), 1)).append("ok")  # ok
```

The expected return type can further constrain `U` or explicitly include a bare `Any`.

```py
def red(xs: list[Any | int]) -> list[Branch[Literal["red"]] | int]:
    return select(xs, Tree(Branch("red")))  # ok

def blue(xs: list[Any | int]) -> list[Branch[Literal["red"]] | int]:
    return select(xs, Tree(Branch("blue")))  # error: [invalid-explicit-return]

def gradual_leaf() -> Tree[Branch[Any] | int]:
    return Tree(Tree(Branch()), 1)  # ok

def any_leaf() -> Tree[Branch[Any] | Any]:
    return Tree(reveal_type(Tree()))  # revealed: Tree[Branch[Any] | Any]
```

The expected leaf type supplies `Tag` even when `Tagged` also matches the subtree arm.

```py
from ty_extensions._internal import Unknown

class Tagged[T, Tag: Literal["red"]](Tree[T]):
    def __init__(self, tags: list[Tag]): ...

def tagged() -> Tree[Tagged[Unknown, Literal["red"]] | Unknown]:
    return Tree(Branch(Tagged(reveal_type(["red"]))))  # revealed: list[Literal["red"]]

def with_sibling[U](values: list[U], child: U | Tree[U]) -> None: ...
def _(values: list[Tagged[Unknown, Literal["red"]] | Unknown]):
    with_sibling(values, Tagged(reveal_type(["red"])))  # revealed: list[Literal["red"]]
```

## Inferring a union parameter from other arguments

Matching `items` against `source: list[T]` fixes `T` to `int | list[str]`. The empty list can
therefore match the bare `T` arm as a `list[str]` or the `list[T]` arm as a `list[int | list[str]]`.

```py
def pick[T](source: list[T], *others: T | list[T]) -> T:
    return source[0]

def _(items: list[int | list[str]]):
    reveal_type(pick(items, []))  # revealed: int | list[str]
```

With `T = list[int]`, the empty list can take the `list[T]` arm and `items` can take the `T` arm.

```py
def _(nested: list[list[int]], items: list[int]):
    reveal_type(pick(nested, [], items))  # revealed: list[int]
```

The element type can also come from an argument matched to a bare type variable.

```py
from collections.abc import Iterable

def first[T](value: T, fallback: T | Iterable[T | None]) -> T:
    return value

def _(value: int):
    reveal_type(first(value, list()))  # revealed: int
```

## Contextual typing of callbacks with ambiguous union parameters

The two ways to match `shape` give different return types for the callback. In either case, `value`
determines that the callback receives a `str`.

```py
from collections.abc import Callable

def visit[T, U, V](shape: T | tuple[T], value: U, seed: V, callback: Callable[[U], list[T | V]]) -> None:
    callback(value)

# error: [invalid-argument-type] "Argument to bound method `str.index`"
visit((1,), "x", "", lambda x: [x.index(3)])
```

A callable supplied by the bare `T` arm can also provide the parameter type of a lambda.

```py
def register[T](handlers: list[T] | T, handler: T | Callable[[object], str]) -> None: ...
def _(handlers: list[Callable[[str], str]]):
    register(handlers, lambda s: reveal_type(s))  # revealed: str
```

## Nested calls with fixed and generic parameter types

The `chunks` parameter gives the empty list its `bytes` element type. The annotation on `pair`
determines the first tuple element type for `cls`, taking precedence over the `str` default in
`pair_type`.

```toml
[environment]
python-version = "3.13"
```

```py
def pair_type[U = str]() -> type[tuple[U, object]]:
    raise NotImplementedError

def decode[T](chunks: list[bytes], cls: type[tuple[T, object]]) -> tuple[T, object]:
    raise NotImplementedError

pair: tuple[int, object] = decode(
    reveal_type([]),  # revealed: list[bytes]
    reveal_type(pair_type()),  # revealed: type[tuple[int, object]]
)
```

## Nested calls with optional return context

When checking a nested call like `first(wrap(value))`, we use the expected return type to infer a
provisional specialization for the call, which we use to guide the inference of the call's
arguments. If that expected return type is a union, we check each union element separately and only
fall back to the union as a whole if no element succeeds.

In this example, `T@find` is non-inferable, so the entire `first(wrap(value))` call needs to be
valid for all possible specializations of `T@find`. The expected return type is `T | None` (from the
assignment annotation), so we check a narrowed return type of `None`. With that narrowed type,
`wrap(value)` would have a return type of `list[None]`, which is only valid when `T@find ≤ None`.
The caller can choose (among many other choices) `T@find = int`, so the `None` attempt should fail.
We should therefore _not_ use the narrowed return type to choose the provisional specialization for
the inferred `T@wrap` and `T@first`.

```py
def first[T](items: list[T]) -> T | None:
    return items[0] if items else None

def wrap[T](value: T) -> list[T]:
    return [value]

def find[T](value: T) -> T | None:
    result: T | None = reveal_type(first(wrap(value)))  # revealed: T@find | None
    return result
```

The same applies to the iterator passed to `next` when the caller's type variable has a bound.

```py
def first_int[T: int](values: list[T]) -> T | None:
    return reveal_type(next(iter(values), None))  # revealed: T@first_int | None
```

## Nested `TypedDict` constructors with optional return context

A failed specialization of a generic `TypedDict` constructor cannot justify narrowing the outer
call's return type to `None`.

```py
from typing import TypedDict

class Box[T](TypedDict):
    value: T

def get[T](box: Box[T]) -> T | None:
    return box["value"]

def read[T](value: T) -> T | None:
    return reveal_type(get(Box(value=value)))  # revealed: T@read | None
```

## Nested calls through a callable union

Both callbacks accept the list with the caller's element type and return either an element or
`None`.

```py
def wrap[T](value: T) -> list[T]:
    return [value]

def first[T](items: list[T]) -> T | None:
    return items[0] if items else None

def last[T](items: list[T]) -> T | None:
    return items[-1] if items else None

def choose[T](value: T, reverse: bool) -> None:
    pick = last if reverse else first
    result: T | None = reveal_type(pick(wrap(value)))  # revealed: T@choose | None
```

## Failed calls in arguments unrelated to specialization

A failed call in a non-generic parameter does not prevent narrowing an otherwise valid
specialization. A failure in an argument that constrains the type variable still prevents narrowing.

```py
def head[T](items: list[T], note: object) -> T:
    return items[0]

def unrelated(value: object) -> int:
    result: int | None = head([1], len(value))  # ty: ignore[invalid-argument-type]
    reveal_type(result)  # revealed: int
    return result + 1

def related(value: object) -> int | None:
    result: int | None = head([len(value)], None)  # ty: ignore[invalid-argument-type]
    return reveal_type(result)  # revealed: int | None
```

## Suppressed argument errors do not justify union narrowing

Disabling an argument diagnostic does not make a failed speculative specialization valid.

```toml
[environment]
python-version = "3.12"

[rules]
invalid-argument-type = "ignore"
```

```py
def first[T](items: list[T]) -> T | None:
    return items[0] if items else None

def wrap[T](value: T) -> list[T]:
    return [value]

def find[T](value: T) -> T | None:
    result: T | None = reveal_type(first(wrap(value)))  # revealed: T@find | None
    return result
```

## Passing generic functions to generic functions

`functions.pyi`:

```pyi
from typing import Callable

def invoke[A, B](fn: Callable[[A], B], value: A) -> B: ...
def identity[T](x: T) -> T: ...

class Covariant[T]:
    def get(self) -> T:
        raise NotImplementedError

def head_covariant[T](xs: Covariant[T]) -> T: ...
def lift_covariant[T](xs: T) -> Covariant[T]: ...

class Contravariant[T]:
    def receive(self, input: T): ...

def head_contravariant[T](xs: Contravariant[T]) -> T: ...
def lift_contravariant[T](xs: T) -> Contravariant[T]: ...

class Invariant[T]:
    mutable_attribute: T

def head_invariant[T](xs: Invariant[T]) -> T: ...
def lift_invariant[T](xs: T) -> Invariant[T]: ...
```

A simple function that passes through its parameter type unchanged:

`simple.py`:

```py
from functions import invoke, identity

reveal_type(invoke(identity, 1))  # revealed: Literal[1]
```

When the either the parameter or the return type is a generic alias referring to the typevar, we
should still be able to propagate the specializations through. This should work regardless of the
typevar's variance in the generic alias.

TODO: This currently only works for the `lift` functions (TODO: and only currently for the covariant
case). For the `lift` functions, the parameter type is a bare typevar, resulting in us inferring a
type mapping of `A = int, B = Class[A]`. When specializing, we can substitute the mapping of `A`
into the mapping of `B`, giving the correct return type.

For the `head` functions, the parameter type is a generic alias, resulting in us inferring a type
mapping of `A = Class[int], A = Class[B]`. At this point, the old solver is not able to unify the
two mappings for `A`, and we have no mapping for `B`. As a result, we infer `Unknown` for the return
type.

As part of migrating to the new solver, we will generate a single constraint set combining all of
the facts that we learn while checking the arguments. And the constraint set implementation should
be able to unify the two assignments to `A`.

`covariant.py`:

```py
from functions import invoke, Covariant, head_covariant, lift_covariant

# revealed: int
reveal_type(invoke(head_covariant, Covariant[int]()))
# revealed: Covariant[Literal[1]]
reveal_type(invoke(lift_covariant, 1))
```

`contravariant.py`:

```py
from functions import invoke, Contravariant, head_contravariant, lift_contravariant

# TODO: revealed: `int`
# revealed: Unknown
reveal_type(invoke(head_contravariant, Contravariant[int]()))
# TODO: revealed: Contravariant[int]
# revealed: Unknown
reveal_type(invoke(lift_contravariant, 1))
```

`invariant.py`:

```py
from functions import invoke, Invariant, head_invariant, lift_invariant

# TODO: revealed: `int`
# revealed: Unknown
reveal_type(invoke(head_invariant, Invariant[int]()))
# TODO: revealed: `Invariant[int]`
# revealed: Unknown
reveal_type(invoke(lift_invariant, 1))
```

## Passing unbound generic methods to generic functions

An unbound method accessed through a bare generic class uses the class's default specialization. The
higher-order function can still infer its own type parameter from its other arguments.

```py
from __future__ import annotations

from collections.abc import Callable

class Box[T]:
    def merge(self, other: Box[T]) -> Box[T]:
        return self

reveal_type(Box.merge)  # revealed: def merge(self, other: Box[Unknown]) -> Box[Unknown]
reveal_type(Box[str].merge)  # revealed: def merge(self, other: Box[str]) -> Box[str]

def fold[T](function: Callable[[T, T], T], values: list[T]) -> T:
    return values[0]

def merge_boxes(values: list[Box[str]]) -> Box[str]:
    return fold(Box.merge, values)
```

The same applies to the standard-library `set.union` method passed to `functools.reduce`: `reduce`
infers its result from the iterable rather than reopening `set`'s default specialization.

```py
from functools import reduce

reveal_type(reduce(set.union, [set[str]()]))  # revealed: set[str]
```

## Protocols as TypeVar bounds

Protocol types can be used as TypeVar bounds, just like nominal types.

```py
from typing import Any, Protocol
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to

class SupportsClose(Protocol):
    def close(self) -> None: ...

class ClosableFullyStaticProtocol(Protocol):
    x: int
    def close(self) -> None: ...

class ClosableNonFullyStaticProtocol(Protocol):
    x: Any
    def close(self) -> None: ...

class ClosableFullyStaticNominal:
    x: int
    def close(self) -> None: ...

class ClosableNonFullyStaticNominal:
    x: int
    def close(self) -> None: ...

class NotClosableProtocol(Protocol): ...
class NotClosableNominal: ...

def close_and_return[T: SupportsClose](x: T) -> T:
    x.close()
    return x

def f(
    a: SupportsClose,
    b: ClosableFullyStaticProtocol,
    c: ClosableNonFullyStaticProtocol,
    d: ClosableFullyStaticNominal,
    e: ClosableNonFullyStaticNominal,
    f: NotClosableProtocol,
    g: NotClosableNominal,
):
    reveal_type(close_and_return(a))  # revealed: SupportsClose
    reveal_type(close_and_return(b))  # revealed: ClosableFullyStaticProtocol
    reveal_type(close_and_return(c))  # revealed: ClosableNonFullyStaticProtocol
    reveal_type(close_and_return(d))  # revealed: ClosableFullyStaticNominal
    reveal_type(close_and_return(e))  # revealed: ClosableNonFullyStaticNominal

    # error: [invalid-argument-type] "does not satisfy upper bound"
    reveal_type(close_and_return(f))  # revealed: Unknown
    # error: [invalid-argument-type] "does not satisfy upper bound"
    reveal_type(close_and_return(g))  # revealed: Unknown
```

## Generic decorators on methods returning `Self`

A method returning `Self` can pass through a generic decorator. Calling the decorated method accepts
the bound instance.

```py
from collections.abc import Callable
from typing import Self

def identity[T, R](callback: Callable[[T], R]) -> Callable[[T], R]:
    return callback

class Chart:
    @identity
    def mark_point(self) -> Self:
        return self

# TODO: Infer `Chart` (https://github.com/astral-sh/ty/issues/3186).
reveal_type(Chart().mark_point())  # revealed: Unknown
```

## Opaque decorators don't affect typevar binding

Inside the body of a generic function, we should be able to see that the typevars bound by that
function are in fact bound by that function. This requires being able to see the enclosing
function's _undecorated_ type and signature, especially in the case where a gradually typed
decorator "hides" the function type from outside callers.

```py
from typing import cast, Any, Callable

def opaque_decorator(f: Any) -> Any:
    return f

def transparent_decorator[F: Callable[..., Any]](f: F) -> F:
    return f

# error: [dynamic-function-decorator-return]
@opaque_decorator
def decorated[T](t: T) -> None:
    # error: [redundant-cast]
    reveal_type(cast(T, t))  # revealed: T@decorated

@transparent_decorator
def decorated[T](t: T) -> None:
    # error: [redundant-cast]
    reveal_type(cast(T, t))  # revealed: T@decorated
```

## Attribute access on `Callable`-bounded TypeVars

```py
from typing import Any, Callable

def my_decorator[T: Callable[..., Any]](f: T) -> None:
    # error: [missing-attribute]
    f.whatever
    # error: [missing-attribute]
    f.whatever = 1

class Box[T: Callable[..., Any]]:
    cls: type[T]

def specialized(box: Box[Callable[..., Any]]) -> None:
    # error: [missing-attribute]
    box.cls.whatever
```

## Object metadata writes on TypeVars bounded by `object`

Typeshed annotates some metadata attributes (`__module__`, `__doc__`, `__annotations__`) as if they
were normal writable instance attributes (e.g. `__module__: str`), but `object` itself does not
provide any instance attribute storage and does not allow writes to these attributes. So an implicit
or explicit `object` bound does not guarantee that these are writable, even after narrowing by
truthiness. A more precise bound with instance storage does permit these writes.

```py
from typing import NewType

class Writable: ...

def implicit[T](obj: T):
    obj.__module__ = "custom"  # error: [invalid-assignment]
    if obj:
        obj.__module__ = "custom"  # error: [invalid-assignment]
    else:
        obj.__module__ = "custom"  # error: [invalid-assignment]

def explicit[T: object](obj: T):
    obj.__module__ = "custom"  # error: [invalid-assignment]

def constrained[T: (object, Writable)](obj: T):
    obj.__module__ = "custom"  # error: [invalid-assignment]

WrappedObject = NewType("WrappedObject", object)

def union_bound[T: WrappedObject | Writable](obj: T):
    obj.__module__ = "custom"  # error: [invalid-assignment]

def writable[T: Writable](obj: T):
    obj.__module__ = "custom"  # no diagnostic
```

## Class-object writes after narrowing

Narrowing a type variable to a class object permits replacing its initializer, including when the
type variable is bounded by `Callable`. The initializer still requires a callable value.

```py
from collections.abc import Callable

def narrowed[T](obj: T) -> None:
    if isinstance(obj, type):
        reveal_type(obj.__init__)  # revealed: def __init__(self) -> None
        obj.__init__ = obj.__init__  # ok
        obj.__init__ = None  # error: [invalid-assignment]

def narrowed_callable[F: Callable[..., object]](obj: F) -> None:
    if isinstance(obj, type):
        reveal_type(obj.__init__)  # revealed: def __init__(self) -> None
        obj.__init__ = obj.__init__  # ok
        obj.__init__ = None  # error: [invalid-assignment]

def class_object[T](cls: type[T]) -> None:
    cls.__init__ = cls.__init__  # ok
    cls.__init__ = None  # error: [invalid-assignment]
```

A metaclass bound already establishes that the receiver is a class object:

```py
class Meta(type): ...

def metaclass_bound[M: Meta](cls: M) -> None:
    reveal_type(cls.__init__)  # revealed: def __init__(self) -> None
    cls.__init__ = cls.__init__  # ok
    cls.__init__ = None  # error: [invalid-assignment]
```

An `Any` bound does not erase the known class metadata after narrowing:

```py
from typing import Any

def dynamic_bound[T: Any](cls: T) -> str:
    if isinstance(cls, type):
        reveal_type(cls.__name__)  # revealed: Any & str
        return cls.__name__
    return str(cls)

class Known: ...

def union_bound_name[T: Any | type[Known]](cls: T) -> str:
    if isinstance(cls, type):
        reveal_type(cls.__name__)  # revealed: str
        return cls.__name__
    return str(cls)

def constrained_name[T: (Any, type[Known])](cls: T) -> str:
    if isinstance(cls, type):
        reveal_type(cls.__name__)  # revealed: str
        return cls.__name__
    return str(cls)
```

Dynamic type arguments inside a known generic class remain dynamic:

```py
class Box[T]:
    @classmethod
    def value(cls) -> T:
        raise NotImplementedError

def generic_argument(cls: type[Box[Any]]) -> None:
    if isinstance(cls, Meta):
        reveal_type(cls.value())  # revealed: Any
```

## Attribute access after excluding a union-bound alternative

An excluded member of a type variable's bound does not supply a class namespace merely because its
narrowed receiver is `Never`. A successful `hasattr` check establishes an `object` attribute.

```py
class Command: ...

def check[T: int | Command](value: T) -> None:
    if isinstance(value, Command):
        pass
    elif hasattr(value, "checks"):
        reveal_type(value.checks)  # revealed: object
        value.checks.append(None)  # error: [missing-attribute]
```

## Attribute access on TypeVars bounded by `type[...]`

Regression test for <https://github.com/astral-sh/ty/issues/3782>.

```py
from typing import ClassVar, Self

class A:
    attr: ClassVar[str]
    current: ClassVar[Self]

    @classmethod
    def create(cls) -> Self:
        return cls()

class B:
    attr: ClassVar[int]

def single_bound[T: type[A]](cls: T) -> None:
    reveal_type(cls.attr)  # revealed: str
    reveal_type(cls.current)  # revealed: T'instance@single_bound
    reveal_type(cls.create())  # revealed: T'instance@single_bound

def union_bound[T: type[A] | type[B]](cls: T) -> None:
    reveal_type(cls.attr)  # revealed: str | int
```

## Class patterns after narrowing a class object

Inside the identity check, `A` is known to be both the exact class object and a `type[T]`. A
successful class pattern lets us return the subject as `T`. The pattern covers every `A` instance.

```py
class A: ...

def match_exact_class[T](value: A, cls: type[T]) -> T:
    if cls is A:
        match value:
            case A():
                return value
            case _:
                reveal_type(value)  # revealed: Never
    else:
        raise AssertionError
```

## Assignment narrowing of dynamic attributes

An upper bound can provide an attribute through `__getattr__`. Assigning to that attribute does not
change the type of later reads:

```py
class Dynamic:
    def __getattr__(self, name: str) -> int | str:
        return 0

    def __setattr__(self, name: str, value: object) -> None: ...

def update_bound[T: Dynamic](obj: T) -> None:
    obj.value = 1
    reveal_type(obj.value)  # revealed: int | str
```

A constrained type variable may also refer to a class that uses `__getattr__`. Assignment cannot
narrow the attribute even if another permitted class declares it:

```py
class Declared:
    value: int | str

def update_constrained[T: (Dynamic, Declared)](obj: T) -> None:
    obj.value = 1
    reveal_type(obj.value)  # revealed: int | str
```

## Solving TypeVars with upper bounds in unions

```py
class A: ...

class B[T: A]:
    x: T

def f[T: A](c: T | None):
    return None

def g[T: A](b: B[T]):
    return f(b.x)  # Fine
```

## Inferred upper bounds restrict the range of gradual solutions

Gradual lower bounds are intersected with their inferred upper bounds.

```py
from collections.abc import Iterable, Sequence
from typing import Any, Callable, TypeAlias
from ty_extensions._internal import Unknown

def infer[T](lower: T, upper: Callable[[T], None]) -> T:
    return lower

def _(any_value: Any, unknown_value: Unknown, upper: Callable[[int], None]):
    reveal_type(infer(any_value, upper))  # revealed: int & Any
    reveal_type(infer(unknown_value, upper))  # revealed: int & Unknown
```

All inferred upper bounds contribute to the intersection, whether they are static or gradual:

```py
def infer_multiple[T](
    value: T,
    first: Callable[[T], None],
    second: Callable[[T], None],
) -> T:
    return value

def _(
    any_value: Any,
    unknown_value: Unknown,
    static: Callable[[int], None],
    first: Callable[[int | list[Any]], None],
    second: Callable[[int | dict[str, Any]], None],
):
    reveal_type(infer_multiple(any_value, static, first))  # revealed: int & Any
    reveal_type(infer_multiple(any_value, first, second))  # revealed: int & Any
    reveal_type(infer_multiple(unknown_value, first, second))  # revealed: int & Unknown
```

An unsatisfiable gradual range falls back to unioning the inferred bounds for diagnostic recovery:

```py
def _(
    unknown_value: Unknown,
    static: Callable[[int], None],
    incompatible: Callable[[list[Any]], None],
):
    result = infer_multiple(
        unknown_value,
        static,  # error: [invalid-argument-type]
        incompatible,  # error: [invalid-argument-type]
    )
    reveal_type(result)  # revealed: Unknown | int | list[Any]
```

A gradual upper bound contributes its top materialization without replacing the gradual lower bound:

```py
def _(
    any_value: Any,
    unknown_value: Unknown,
    list_upper: Callable[[list[Any]], None],
    tuple_upper: Callable[[tuple[Any, ...]], None],
    callable_upper: Callable[[Callable[[Any], int]], None],
):
    reveal_type(infer(any_value, list_upper))  # revealed: Top[list[Any]] & Any
    reveal_type(infer(unknown_value, list_upper))  # revealed: Top[list[Any]] & Unknown
    reveal_type(infer(any_value, tuple_upper))  # revealed: tuple[object, ...] & Any
    reveal_type(infer(any_value, callable_upper))  # revealed: ((Never, /) -> int) & Any
```

The inferred upper bound is also retained when an invariant return type triggers promotion:

```py
def infer_list[T](lower: T, upper: Callable[[T], None]) -> list[T]:
    return [lower]

def _(any_value: Any, upper: Callable[[int], None]):
    reveal_type(infer_list(any_value, upper))  # revealed: list[int & Any]
```

Promotion must also preserve the upper bound when a gradual solution contains promotable literals:

```py
def infer_promoted[T](static: T, gradual: T, upper: Callable[[T], None]) -> list[T]:
    return [static, gradual]

def _(any_value: Any, unknown_value: Unknown, upper: Callable[[int | str], None]):
    reveal_type(infer_promoted(1, any_value, upper))  # revealed: list[int | (str & Any)]
    reveal_type(infer_promoted(1, unknown_value, upper))  # revealed: list[int | (str & Unknown)]
```

The same restriction applies when a type variable occurs in a callable's parameter and return types:

```py
class Base: ...
class Derived(Base): ...

def predicate(value: Derived) -> bool:
    return True

def gradual_rule(value: Derived) -> Unknown:
    raise NotImplementedError

def condition[T](predicate: Callable[[T], bool], rule: Callable[[T], T]) -> Callable[[T], T]:
    raise NotImplementedError

reveal_type(condition(predicate, gradual_rule))  # revealed: (Derived & Unknown, /) -> Derived & Unknown
```

If the upper bound is a union, it is distributed across the gradual lower bound:

```py
class A: ...
class B: ...
class Result(A): ...

def reduce[T](function: Callable[[T, T], T], values: Iterable[T]) -> T:
    raise NotImplementedError

def combine(left: A | B, right: A | B) -> Result:
    raise NotImplementedError

def _(values: Iterable[Any]):
    # revealed: Result | (A & Any) | (B & Any)
    reveal_type(reduce(combine, values))
```

Declared upper bounds validate a gradual solution but do not restrict its range on their own:

```py
def bounded[T: A | B](value: T) -> T:
    return value

def bounded_with_upper[T: A | B](value: T, upper: Callable[[T], None]) -> T:
    return value

def _(any_value: Any, upper: Callable[[object], None]):
    reveal_type(bounded(any_value))  # revealed: Any
    reveal_type(bounded_with_upper(any_value, upper))  # revealed: Any
```

An inferred upper bound cannot introduce materializations outside the declared upper bound:

```py
def bounded_range[T: int | str](value: T, upper: Callable[[T], None]) -> T:
    return value

def _(any_value: Any, unknown_value: Unknown, upper: Callable[[int | bytes], None]):
    reveal_type(bounded_range(any_value, upper))  # revealed: int & Any
    reveal_type(bounded_range(unknown_value, upper))  # revealed: int & Unknown

def _(any_value: Any, upper: Callable[[bytes], None]):
    reveal_type(bounded_range(any_value, upper))  # revealed: Any
```

Declared gradual bounds preserve the gradual type inferred from the lower bound:

```py
def bounded_any[T: Any](value: T, upper: Callable[[T], None]) -> T:
    return value

def bounded_gradual[T: list[Any]](value: T, upper: Callable[[T], None]) -> T:
    return value

def _(
    unknown_value: Unknown,
    int_upper: Callable[[int], None],
    list_upper: Callable[[list[int]], None],
):
    reveal_type(bounded_any(unknown_value, int_upper))  # revealed: int & Unknown
    reveal_type(bounded_gradual(unknown_value, list_upper))  # revealed: list[int] & Unknown
```

`list[int]` does not satisfy the bound `int | list[Recursive]`: `list` is invariant. The declared
bound and upper bound therefore do not select a concrete type from gradual input.

```py
Recursive: TypeAlias = int | list["Recursive"]

def bounded_recursive[T: Recursive](value: T, upper: Callable[[T], None]) -> T:
    return value

def _(any_value: Any, unknown_value: Unknown, upper: Callable[[list[int]], None]):
    any_result = bounded_recursive(any_value, upper)
    unknown_result = bounded_recursive(unknown_value, upper)

    reveal_type(any_result)  # revealed: Any
    reveal_type(any_result[0])  # revealed: Any
    reveal_type(unknown_result)  # revealed: Unknown
    reveal_type(unknown_result[0])  # revealed: Unknown
```

`list[int]` satisfies the recursive bound formed with covariant `Sequence`. The inferred upper bound
therefore restricts the gradual result to `list[int]`, and indexing preserves its element type.

```py
CovariantRecursive: TypeAlias = int | Sequence["CovariantRecursive"]

def bounded_covariant_recursive[T: CovariantRecursive](value: T, upper: Callable[[T], None]) -> T:
    return value

def _(any_value: Any, unknown_value: Unknown, upper: Callable[[list[int]], None]):
    any_result = bounded_covariant_recursive(any_value, upper)
    unknown_result = bounded_covariant_recursive(unknown_value, upper)

    reveal_type(any_result)  # revealed: list[int] & Any
    reveal_type(any_result[0])  # revealed: int & Any
    reveal_type(unknown_result)  # revealed: list[int] & Unknown
    reveal_type(unknown_result[0])  # revealed: int & Unknown
```

The same restriction applies when `Unknown` is inferred from a lambda call:

```py
identity = lambda value: value

def _(value: Unknown, upper: Callable[[int], None]):
    reveal_type(infer(identity(value), upper))  # revealed: int & Unknown
```

## Redundant upper bounds preserve large gradual unions

The invariant list fixes `T` to the entire union, while the callback adds the redundant upper bound
`object`. Restricting the inferred gradual type by these bounds must preserve all five union
members.

```py
from collections.abc import Callable, Mapping, Sequence
from typing import Any

Bound = None | int | set[int] | Sequence[Any] | Mapping[str, Any]

def first[T: Bound](values: list[T], sink: Callable[[T], None]) -> T:
    return values[0]

def _(values: list[Bound], sink: Callable[[object], None]) -> None:
    # revealed: None | int | set[int] | Sequence[Any] | Mapping[str, Any]
    reveal_type(first(values, sink))
```

The same holds for recursive aliases. This is a reduced regression test for
[ty#4335](https://github.com/astral-sh/ty/issues/4335).

```py
Recursive = None | int | set[int] | Sequence["Recursive"] | Mapping[str, "Recursive"]

def first_recursive[T: Recursive](values: list[T], sink: Callable[[T], None]) -> T:
    return values[0]

def _(values: list[Recursive], sink: Callable[[object], None]) -> None:
    # revealed: None | int | set[int] | Sequence[Recursive] | Mapping[str, Recursive]
    reveal_type(first_recursive(values, sink))
```

## Inferring from multiple intersection arguments

Each argument below satisfies `Source[T]` in two ways. Combining independent alternatives must
remain bounded, and the merged inference result retains evidence from all four arguments. Reordering
the arguments does not change that result.

```py
from typing import assert_type
from ty_extensions import Intersection

class Source[T]:
    def get(self) -> T:
        raise NotImplementedError

class A: ...
class B: ...
class C: ...
class D: ...
class E: ...
class F: ...
class G: ...
class H: ...

def first[T](a: Source[T], b: Source[T], c: Source[T], d: Source[T]) -> T:
    return a.get()

def _(
    a: Intersection[Source[A], Source[B]],
    b: Intersection[Source[C], Source[D]],
    c: Intersection[Source[E], Source[F]],
    d: Intersection[Source[G], Source[H]],
) -> None:
    assert_type(first(a, b, c, d), A | B | C | D | E | F | G | H)
    assert_type(first(d, c, b, a), A | B | C | D | E | F | G | H)
```

## Typevars in a union

```py
def takes_in_union[T](t: T | None) -> T:
    raise NotImplementedError

def takes_in_bigger_union[T](t: T | int | None) -> T:
    raise NotImplementedError

def _(x: str | None) -> None:
    reveal_type(takes_in_union(x))  # revealed: str
    reveal_type(takes_in_bigger_union(x))  # revealed: str

def _(x: str | int | None) -> None:
    reveal_type(takes_in_union(x))  # revealed: str | int
    reveal_type(takes_in_bigger_union(x))  # revealed: str
```

This is a regression test for an issue that surfaced in the primer report of an early version of
<https://github.com/astral-sh/ruff/pull/19811>, where we failed to solve the `TypeVar` here due to
the fact that it only appears in the function's type annotations as part of a union:

```py
def f[T: (str, bytes)](suffix: T | None, prefix: T | None):
    return None

def g(x: str):
    f(prefix=x, suffix=".tar.gz")
```

If the type variable is present multiple times in the union, we choose the correct union element to
infer against based on the argument type:

```py
def h[T](x: list[T] | dict[T, T]) -> T | None: ...
def _(x: list[int], y: dict[int, int]):
    reveal_type(h(x))  # revealed: int | None
    reveal_type(h(y))  # revealed: int | None
```

## Unmatched union members do not constrain other arguments

When assigning to a declared union type, only members to which the source type is assignable
contribute to the inferred constraints. Unsatisfied members are ignored, and do not contribute any
constraints.

```py
from typing import Any, Callable, Protocol

class HasMethod(Protocol):
    def method(self) -> int: ...

def f[T](callback: Callable[[T], None], value: T, other: Any | HasMethod) -> T:
    return value

def g[T](callback: Callable[[T], None], value: T, other: HasMethod | Any) -> T:
    return value

def accepts_object(value: object) -> None: ...
def _(other: object):
    reveal_type(f(accepts_object, 1, other))  # revealed: Literal[1]
    reveal_type(g(accepts_object, 1, other))  # revealed: Literal[1]
```

## A single generic member of a union

Inference through a container in an optional parameter preserves the type variable's bounds and
constraints. Invariant containers also constrain the other arguments.

```py
from collections.abc import Sequence

def bounded[T: str](value: Sequence[T] | None) -> T:
    raise NotImplementedError

def constrained[T: (str, bytes)](value: Sequence[T] | None) -> T:
    raise NotImplementedError

def invariant[T](value: list[T] | None, other: list[T]) -> T:
    raise NotImplementedError

def _(strings: list[str] | None, integers: list[int] | None, other: list[int]):
    reveal_type(bounded(strings))  # revealed: str
    reveal_type(constrained(strings))  # revealed: str
    bounded(integers)  # error: [invalid-argument-type]
    constrained(integers)  # error: [invalid-argument-type]
    # error: [invalid-argument-type]
    # error: [invalid-argument-type]
    invariant(strings, other)

reveal_type(bounded(None))  # revealed: Unknown
reveal_type(constrained(None))  # revealed: Unknown
```

## Gradual bounds in generic union members

A gradual bound does not prevent inference from an invariant union member: `str` satisfies `Any`,
and `list[str]` satisfies `list[Any]`.

```py
from typing import Any

class Other: ...

def infer_any_bound[T: Any](value: list[T] | Other) -> T:
    raise NotImplementedError

def infer_list_bound[T: list[Any]](value: list[T] | Other) -> T:
    raise NotImplementedError

reveal_type(infer_any_bound(list[str]()))  # revealed: str
reveal_type(infer_list_bound(list[list[str]]()))  # revealed: list[str]
```

## Gradual specializations in callable union returns

A callable's return type only needs to match one member of an expected union, even when the match
relies on a gradual type argument. If several declared constraints remain possible, inference
preserves the gradual type argument.

```py
from typing import Any, Callable

class Box[T: (str, bytes)]:
    value: T

def infer[T: (str, bytes)](callback: Callable[[], T | Box[T]]) -> T:
    raise NotImplementedError

unknown = Box()
any_ = Box[Any]()

unknown_result = infer(lambda: unknown)  # ok
reveal_type(unknown_result)  # revealed: Unknown
any_result = infer(lambda: any_)  # ok
reveal_type(any_result)  # revealed: Any
```

Other arguments must still satisfy the type variable's declared constraints. Gradual evidence from a
callback does not make an incompatible argument valid:

```py
def consume[T: (str, bytes)](callback: Callable[[], Box[T]], other: T) -> None: ...

# The callback returns a box, as required by `Box[T]`. The second argument must instead
# be `str` or `bytes`, but is also a box: only its type argument is gradual.
consume(lambda: unknown, unknown)  # error: [invalid-argument-type] "does not satisfy constraints"
consume(lambda: any_, any_)  # error: [invalid-argument-type] "does not satisfy constraints"
```

## Invalid bounds in generic union members

An argument that violates a type variable's bound is rejected even when another union member is not
disjoint from the argument. `list[object]` and `Other` can have a common subclass, but
`list[object]` is not assignable to `Other`, and `object` does not satisfy the bound of `T`.

```py
class Other: ...

def accept[T: str](value: list[T] | Other) -> None:
    pass

accept([])
accept(["valid"])
accept(Other())

accept([object()])  # error: [invalid-argument-type] "does not satisfy upper bound `str`"
accept([1])  # error: [invalid-argument-type] "does not satisfy upper bound `str`"
```

## Disjoint generic union members

The `list[T]` member cannot match a string or `None`. Inference through the remaining `T` member
rejects `None`, which satisfies neither of its constraints.

```py
def accept[T: (str, bytes)](value: T | list[T]) -> None:
    pass

def _(value: str | None):
    accept(value)  # error: [invalid-argument-type] "does not satisfy constraints"
```

## Bounded typevar call context through a union

Regression test for an `invalid-assignment` false positive: `list(items)` should be assignable to
`list[str] | list[int]` when `items` has type `list[T]` and `T: int`.

```py
def test[T: int](items: list[T]) -> list[T]:
    ok1: list[str] | list[int] = list(items)
    ok2: list[int] | list[str] = list(items)

    bad: list[str] | list[bytes] = list(items)  # error: [invalid-assignment]
    return items
```

## Nested functions see typevars bound in outer function

```py
from typing import overload

def outer[T](t: T) -> None:
    def inner[T](t: T) -> None: ...  # error: [shadowed-type-variable]

    inner(t)

@overload
def overloaded_outer() -> None: ...
@overload
def overloaded_outer[T](t: T) -> None: ...
def overloaded_outer[T](t: T | None = None) -> None:
    def inner(t: T) -> None: ...

    if t is not None:
        inner(t)

def outer[T](t: T) -> None:
    def inner[S](inner_t: T, s: S) -> tuple[T, S]:
        return inner_t, s
    reveal_type(inner(t, 1))  # revealed: tuple[T@outer, Literal[1]]

    inner("wrong", 1)  # error: [invalid-argument-type]
```

## Unpacking a TypeVar

We can infer precise heterogeneous types from the result of an unpacking operation applied to a
TypeVar if the TypeVar's upper bound is a type with a precise tuple spec:

```py
from dataclasses import dataclass
from typing import NamedTuple, Final

def f[T: tuple[int, str]](x: T) -> T:
    a, b = x
    reveal_type(a)  # revealed: int
    reveal_type(b)  # revealed: str
    return x

@dataclass
class Team[T: tuple[int, str]]:
    employees: list[T]

def x[T: tuple[int, str]](team: Team[T]) -> Team[T]:
    age, name = team.employees[0]
    reveal_type(age)  # revealed: int
    reveal_type(name)  # revealed: str
    return team

class Age(int): ...
class Name(str): ...

class Employee(NamedTuple):
    age: Age
    name: Name

EMPLOYEES: Final = (Employee(name=Name("alice"), age=Age(42)),)
team = Team(employees=list(EMPLOYEES))
reveal_type(team.employees)  # revealed: list[Employee]
age, name = team.employees[0]
reveal_type(age)  # revealed: Age
reveal_type(name)  # revealed: Name
```

## `self` in PEP 695 generic methods

When a generic method uses a PEP 695 generic context, an implicit or explicit annotation of
`self: Self` is still part of the full generic context:

```py
from typing import Self

class C:
    def explicit_self[T](self: Self, x: T) -> tuple[Self, T]:
        return self, x

    def implicit_self[T](self, x: T) -> tuple[Self, T]:
        return self, x

def _(x: int):
    reveal_type(C().explicit_self(x))  # revealed: tuple[C, int]

    reveal_type(C().implicit_self(x))  # revealed: tuple[C, int]
```

## Generic method errors account for the implicit receiver

An implicit `self` participates in generic inference but is absent from the call-site argument list.
Bound violations must still identify the correct positional or keyword argument.

```py
class Box:
    def accept[T: int](self, value: T, *, other: T) -> T:
        return value

box = Box()

reveal_type(box.accept(1, other=2))  # revealed: Literal[1, 2]

# error: 12 [invalid-argument-type] "does not satisfy upper bound `int`"
box.accept("invalid", other=1)

# error: 15 [invalid-argument-type] "does not satisfy upper bound `int`"
box.accept(1, other="invalid")
```

## Constrained type variables in bound method receivers

The argument to `list.extend` must be valid for every possible element type of the receiver,
including when a type alias refers to that element type.

```py
def extend[T: (int, str)](values: list[T], other: list[T]) -> None:
    values.extend(other)

    # error: [invalid-argument-type] "Expected `Iterable[T@extend]`, found `list[int]`"
    values.extend([1])

    type Item = T
    aliased: list[Item] = values
    # error: 20 [invalid-argument-type] "Expected `Iterable[Item]`, found `list[int]`"
    aliased.extend([1])
```

## Passing bound methods with a specialized receiver

A method restricted to `Box[int]` is a valid callback when the receiver has that specialization. A
caller with a `Box[T]` cannot assume its element type is `int`.

```py
from collections.abc import Callable

class Box[T]:
    value: T

    def get_int(self: "Box[int]") -> int:
        return self.value

def invoke[T](callback: Callable[[], T]) -> T:
    return callback()

def forward[T](box: Box[T], ints: Box[int]) -> None:
    invoke(box.get_int)  # error: [invalid-argument-type]
    reveal_type(invoke(ints.get_int))  # revealed: int
```

## Generic callbacks in bound method calls

A callback registered for an arbitrary `T` must return that `T` for every input. The identity
function returns its input, which can be any `object`, so it is not a valid callback here.

```py
from collections.abc import Callable

def identity[V](value: V) -> V:
    return value

def register[T](callbacks: list[Callable[[object], T]], callback: Callable[[object], T]) -> None:
    callbacks.append(callback)  # ok
    # TODO: should report invalid-argument-type (https://github.com/astral-sh/ty/issues/3114)
    callbacks.append(identity)

    type Callback = Callable[[object], T]
    aliased: list[Callback] = callbacks
    aliased.append(identity)  # TODO: should report invalid-argument-type
```

When a dictionary lookup uses `identity` as its default, it can return either kind of callback.

```py
def lookup[T](callbacks: dict[str, Callable[[object], T]]) -> None:
    # TODO: The result should be a union of the stored callback type and the type of `identity`.
    reveal_type(callbacks.get("key", identity))  # revealed: (object, /) -> T@lookup
```

## Nested overloads capture enclosing type variables

Overload signatures and their implementation refer to the same type variables captured from an
enclosing function.

```py
from typing import overload

def outer[T](value: T) -> None:
    @overload
    def inner(value: T) -> T: ...
    @overload
    def inner(value: T, count: int) -> T: ...
    def inner(value: T, count: int = 1) -> T:
        return value

    first: T = inner(value)  # ok
    second: T = inner(value, 2)  # ok
```

## `~T` is never assignable to `T`

```py
from ty_extensions import Not

def f[T](x: T, y: Not[T]) -> T:
    x = y  # error: [invalid-assignment]
    y = x  # error: [invalid-assignment]
    return x
```

## Invalid assignments preserve type variable bindings

After an invalid assignment, a local variable retains its declared type, including references to the
enclosing function's type variables.

```py
def recover[T](value: list[T]) -> list[T]:
    result: list[T] = value
    result = None  # error: [invalid-assignment]
    return result  # ok
```

## `Callable` parameters

### Return type inference from object-variadic callbacks

Object-variadic callbacks must preserve `Callable[..., T]` return constraints.

```py
from collections.abc import Callable

def call[T](callback: Callable[..., T]) -> T:
    return callback()

def bounded[T: int](callback: Callable[..., T]) -> T:
    return callback()

def callback(*args: object, **kwargs: object) -> int:
    return 1

reveal_type(call(callback))  # revealed: int
reveal_type(bounded(callback))  # revealed: int
```

### Return type inference from top callables

Top callable parameters must preserve return-type constraints.

```py
from collections.abc import Callable
from ty_extensions import Top

def accept_top[T](callback: Top[Callable[..., T]]) -> T:
    raise NotImplementedError

def ordinary() -> int:
    return 1

reveal_type(accept_top(ordinary))  # revealed: int
```

### Gradual callable parameters with a required prefix

```py
from collections.abc import Callable
from typing import Concatenate

def invoke[T](callback: Callable[Concatenate[int, ...], T]) -> T:
    return callback(1)

def accepts_int(value: int, *args: object, **kwargs: object) -> int:
    return value

def needs_str(value: str, *args: object, **kwargs: object) -> int:
    return len(value)

reveal_type(invoke(accepts_int))  # revealed: int
# error: [invalid-argument-type]
reveal_type(invoke(needs_str))  # revealed: int
```

A compatible callback can also determine the type of the required parameter.

```py
def infer_prefix[T](callback: Callable[Concatenate[T, ...], int]) -> T:
    raise NotImplementedError

reveal_type(infer_prefix(needs_str))  # revealed: str
```

### Inferring uninhabited keyword types

Inferring a keyword type as `Never` can eliminate a collision with an occupied positional parameter.

The callback's return type must still contribute its own inference constraint.

```py
from typing import Protocol

class Callback[T, R](Protocol):
    def __call__(self, x: int, /, *args: *tuple[*tuple[int, ...], int], **kwargs: T) -> R: ...

def infer[T, R](callback: Callback[T, R]) -> tuple[list[T], R]:
    raise NotImplementedError

def source(a: int, *args: *tuple[*tuple[int, ...], int], **kwargs: int) -> str:
    return ""

reveal_type(infer(source))  # revealed: tuple[list[Never], str]
```

### Class constructors

We can recurse into the parameters and return values of `Callable` parameters to infer
specializations of a generic function.

```py
from typing import Any, Callable, NoReturn, overload, Self
from ty_extensions._internal import generic_context, into_regular_callable

def accepts_callable[**P, R](callable: Callable[P, R]) -> Callable[P, R]:
    return callable

def returns_int() -> int:
    raise NotImplementedError

# revealed: () -> int
reveal_type(into_regular_callable(returns_int))
# revealed: () -> int
reveal_type(accepts_callable(returns_int))
# revealed: int
reveal_type(accepts_callable(returns_int)())

class ClassWithoutConstructor: ...

# revealed: () -> ClassWithoutConstructor
reveal_type(into_regular_callable(ClassWithoutConstructor))
# revealed: () -> ClassWithoutConstructor
reveal_type(accepts_callable(ClassWithoutConstructor))
# revealed: ClassWithoutConstructor
reveal_type(accepts_callable(ClassWithoutConstructor)())

class ClassWithNew:
    def __new__(cls, *args, **kwargs) -> Self:
        raise NotImplementedError

# revealed: (...) -> ClassWithNew
reveal_type(into_regular_callable(ClassWithNew))
# revealed: (...) -> ClassWithNew
reveal_type(accepts_callable(ClassWithNew))
# revealed: ClassWithNew
reveal_type(accepts_callable(ClassWithNew)())

class ClassWithInit:
    def __init__(self) -> None: ...

# revealed: () -> ClassWithInit
reveal_type(into_regular_callable(ClassWithInit))
# revealed: () -> ClassWithInit
reveal_type(accepts_callable(ClassWithInit))
# revealed: ClassWithInit
reveal_type(accepts_callable(ClassWithInit)())

class ClassWithNewAndInit:
    def __new__(cls, *args, **kwargs) -> Self:
        raise NotImplementedError

    def __init__(self, x: int) -> None: ...

# revealed: ((...) -> ClassWithNewAndInit) | ((x: int) -> ClassWithNewAndInit)
reveal_type(into_regular_callable(ClassWithNewAndInit))
# revealed: (...) -> ClassWithNewAndInit
reveal_type(accepts_callable(ClassWithNewAndInit))
# revealed: ClassWithNewAndInit
reveal_type(accepts_callable(ClassWithNewAndInit)(1))
# TODO: error: [missing-argument]
# revealed: ClassWithNewAndInit
reveal_type(accepts_callable(ClassWithNewAndInit)())

class Meta(type):
    def __call__(cls, *args: Any, **kwargs: Any) -> NoReturn:
        raise NotImplementedError

class ClassWithNoReturnMetatype(metaclass=Meta):
    def __new__(cls, *args: Any, **kwargs: Any) -> Self:
        raise NotImplementedError

# revealed: (...) -> Never
reveal_type(into_regular_callable(ClassWithNoReturnMetatype))
# revealed: (...) -> Never
reveal_type(accepts_callable(ClassWithNoReturnMetatype))

# Keep this in a function so the top-level mdtest block remains reachable after revealing `Never`.
def _():
    # revealed: Never
    reveal_type(accepts_callable(ClassWithNoReturnMetatype)())

class Proxy: ...

class ClassWithIgnoredInit:
    def __new__(cls) -> Proxy:
        return Proxy()

    def __init__(self, x: int) -> None: ...

# revealed: () -> Proxy
reveal_type(into_regular_callable(ClassWithIgnoredInit))
# revealed: () -> Proxy
reveal_type(accepts_callable(ClassWithIgnoredInit))
# revealed: Proxy
reveal_type(accepts_callable(ClassWithIgnoredInit)())

class ClassWithOverloadedInit[T]:
    t: T  # invariant

    @overload
    def __init__(self: "ClassWithOverloadedInit[int]", x: int) -> None: ...
    @overload
    def __init__(self: "ClassWithOverloadedInit[str]", x: str) -> None: ...
    def __init__(self, x: int | str) -> None: ...

# TODO: The old solver cannot handle this overloaded constructor. The ideal solution is that we
# would solve **P once, and map it to the entire overloaded signature of the constructor. This
# mapping would have to include the return types, since there are different return types for each
# overload. We would then also have to determine that R must be equal to the return type of **P's
# solution.

# revealed: Overload[[T](x: int) -> ClassWithOverloadedInit[int], [T](x: str) -> ClassWithOverloadedInit[str]]
reveal_type(into_regular_callable(ClassWithOverloadedInit))
# TODO: revealed: Overload[(x: int) -> ClassWithOverloadedInit[int], (x: str) -> ClassWithOverloadedInit[str]]
# revealed: Overload[[T](x: int) -> ClassWithOverloadedInit[int] | ClassWithOverloadedInit[str], [T](x: str) -> ClassWithOverloadedInit[int] | ClassWithOverloadedInit[str]]
reveal_type(accepts_callable(ClassWithOverloadedInit))
# TODO: revealed: ClassWithOverloadedInit[int]
# revealed: ClassWithOverloadedInit[int] | ClassWithOverloadedInit[str]
reveal_type(accepts_callable(ClassWithOverloadedInit)(0))
# TODO: revealed: ClassWithOverloadedInit[str]
# revealed: ClassWithOverloadedInit[int] | ClassWithOverloadedInit[str]
reveal_type(accepts_callable(ClassWithOverloadedInit)(""))

class GenericClass[T]:
    t: T  # invariant

    def __new__(cls, x: list[T], y: list[T]) -> Self:
        raise NotImplementedError

def _(x: list[str]):
    # revealed: [T](x: list[T], y: list[T]) -> GenericClass[T]
    reveal_type(into_regular_callable(GenericClass))
    # revealed: ty_extensions._internal.GenericContext[T@GenericClass]
    reveal_type(generic_context(into_regular_callable(GenericClass)))

    # revealed: [T](x: list[T], y: list[T]) -> GenericClass[T]
    reveal_type(accepts_callable(GenericClass))
    # revealed: ty_extensions._internal.GenericContext[T@GenericClass]
    reveal_type(generic_context(accepts_callable(GenericClass)))

    # revealed: GenericClass[str]
    reveal_type(accepts_callable(GenericClass)(x, x))
```

### Callable instances

Generic parameters can be inferred from the `__call__` method of a class instance.

```py
from typing import Callable

def call[R](callable: Callable[[], R]) -> R:
    return callable()

class MyCallable:
    def __call__(self) -> int:
        return 1

reveal_type(call(MyCallable()))  # revealed: int
```

### `Callable`s that return union types

```py
from typing import Callable

class Box[T]:
    def get(self) -> T:
        raise NotImplementedError

def my_iter[T](f: Callable[[], T | None]) -> Box[T]:
    return Box()

def get_int() -> int | None: ...

reveal_type(my_iter(get_int))  # revealed: Box[int]
```

### Callable return union order does not affect inference

```py
from typing import Callable

class Box[T]:
    def get(self) -> T:
        raise NotImplementedError

def ensure_tuple[T](func: Callable[[], tuple[T, ...] | T]) -> tuple[T, ...]:
    raise NotImplementedError

def ensure_tuple_reversed[T](func: Callable[[], T | tuple[T, ...]]) -> tuple[T, ...]:
    raise NotImplementedError

def ensure_box[T](func: Callable[[], Box[T] | T]) -> Box[T]:
    raise NotImplementedError

def ensure_box_reversed[T](func: Callable[[], T | Box[T]]) -> Box[T]:
    raise NotImplementedError

def check(
    scalar_first: Callable[[], str | tuple[str, ...]],
    tuple_first: Callable[[], tuple[str, ...] | str],
    nested_member_first: Callable[[], Box[str] | tuple[Box[str], ...]],
    nested_tuple_first: Callable[[], tuple[Box[str], ...] | Box[str]],
    box_scalar_first: Callable[[], str | Box[str]],
    box_first: Callable[[], Box[str] | str],
) -> None:
    reveal_type(ensure_tuple(scalar_first))  # revealed: tuple[str, ...]
    reveal_type(ensure_tuple(tuple_first))  # revealed: tuple[str, ...]
    reveal_type(ensure_tuple_reversed(scalar_first))  # revealed: tuple[str, ...]
    reveal_type(ensure_tuple_reversed(tuple_first))  # revealed: tuple[str, ...]
    reveal_type(ensure_tuple(nested_member_first))  # revealed: tuple[Box[str], ...]
    reveal_type(ensure_tuple(nested_tuple_first))  # revealed: tuple[Box[str], ...]
    reveal_type(ensure_tuple_reversed(nested_member_first))  # revealed: tuple[Box[str], ...]
    reveal_type(ensure_tuple_reversed(nested_tuple_first))  # revealed: tuple[Box[str], ...]
    reveal_type(ensure_box(box_scalar_first))  # revealed: Box[str]
    reveal_type(ensure_box(box_first))  # revealed: Box[str]
    reveal_type(ensure_box_reversed(box_scalar_first))  # revealed: Box[str]
    reveal_type(ensure_box_reversed(box_first))  # revealed: Box[str]
```

### Fixed outer variables in unions

TODO: After #29236 lands, simplify these tests to use direct union annotations instead of `Callable`
types, which are currently needed to exercise the full constraints.

A caller's type variable contributes to the inferred return type even when the callee's type also
accepts a concrete union member:

```py
from collections.abc import Callable

def helper[T](value: Callable[[], T | int]) -> T:
    raise NotImplementedError

def outer[U](value: Callable[[], U | str]) -> None:
    reveal_type(helper(value))  # revealed: (U@outer & ~int) | str
```

A disjoint bound also preserves the caller's variable. When the variable's entire bound fits the
concrete `int` member, only the remaining `str` member contributes to inference:

```py
def disjoint[U: bytes](value: Callable[[], U | str]) -> None:
    reveal_type(helper(value))  # revealed: U@disjoint | str

def covered[U: int](value: Callable[[], U | str]) -> None:
    reveal_type(helper(value))  # revealed: str
```

The caller's variable also supplies inference evidence without a separate union member:

```py
def only_outer[U: str](value: Callable[[], U]) -> None:
    # Since str and int are disjoint, U & ~int simplifies to U.
    reveal_type(helper(value))  # revealed: U@only_outer
```

A literal union member excludes only that literal from the caller's contribution:

```py
from typing import Literal

def helper_literal[T](value: Callable[[], T | Literal[1]]) -> T:
    raise NotImplementedError

def outer_literal[U](value: Callable[[], U | str]) -> None:
    reveal_type(helper_literal(value))  # revealed: (U@outer_literal & ~Literal[1]) | str
```

### Fully covered outer variables in unions

When the concrete union member covers the caller's entire variable, it contributes no inference
evidence. We use the callee's default, or `Unknown` if there is none.

```toml
[environment]
python-version = "3.13"
```

```py
from collections.abc import Callable

def helper[T](value: Callable[[], T | int]) -> T:
    raise NotImplementedError

def defaulted[T = str](value: Callable[[], T | int]) -> T:
    raise NotImplementedError

def covered[U: int](value: Callable[[], U]):
    reveal_type(helper(value))  # revealed: Unknown
    result = defaulted(value)
    reveal_type(result)  # revealed: str
```

### Invariant arguments with unions

When a union annotation contains two inferred variables (e.g. `T | V`), invariant arguments can
determine which variable accepts each union member:

```py
from collections.abc import Callable

def helper[T, V](value: Callable[[], T | V], first: list[T], second: list[V]) -> tuple[T, V]:
    raise NotImplementedError

def outer[U](value: Callable[[], U | str], variables: list[U], strings: list[str]) -> None:
    reveal_type(helper(value, variables, strings))  # revealed: tuple[U@outer, str]
    reveal_type(helper(value, strings, variables))  # revealed: tuple[str, U@outer]
```

### Forwarding unions of invariant containers

Passing a union of `list[U]` and `list[U | str]` to the same annotation with an inferred `T`
preserves `U`: choosing `T = U` makes the two annotations identical.

```py
from collections.abc import Callable

def inner[T](value: Callable[[], list[T] | list[T | str]]) -> T:
    raise NotImplementedError

def outer[U](value: Callable[[], list[U] | list[U | str]]) -> None:
    reveal_type(inner(value))  # revealed: U@outer

def invalid[U](value: Callable[[], list[U] | list[U | str] | int]) -> None:
    inner(value)  # error: [invalid-argument-type]
```

### Bounds and constraints with fixed outer union members

When the caller's type variable is constrained to `int` or `str`, the `int` arm of `T | int` covers
the first choice. That leaves `str` for `T`.

```py
def remove_int[T](value: T | int) -> T:
    raise NotImplementedError

def split_value[U: (int, str)](value: U) -> None:
    reveal_type(remove_int(value))  # revealed: str
```

The return annotation on `collect` fixes `T` to the caller's type variable because `list` is
invariant. With that specialization, `skip_int` accepts either choice as its argument.

```py
def skip_int[T](value: T | int) -> list[T]:
    return [] if isinstance(value, int) else [value]

def collect[U: (int, str)](value: U) -> list[U]:
    reveal_type(skip_int(value))  # revealed: list[str]
    return reveal_type(skip_int(value))  # revealed: list[U@collect]
```

The `bool` arm of `T | bool` covers only part of the `int` choice. Both choices still contribute
values, so the return type preserves the caller's type variable with `bool` excluded.

```py
def remove_bool[T](value: T | bool) -> T:
    assert not isinstance(value, bool)
    return value

def validate[U: (int, str)](value: U) -> U:
    return reveal_type(remove_bool(value))  # revealed: U@validate & ~bool
```

If the callee's type variable has a bound or constraints of its own, only the part left over by the
`int` arm needs to satisfy them.

```py
from collections.abc import Callable

def bounded[T: str](value: Callable[[], T | int]) -> T:
    raise NotImplementedError

def constrained[T: (str, bytes)](value: Callable[[], T | int]) -> T:
    raise NotImplementedError

def split_constraints[U: (int, str)](value: Callable[[], U | str]) -> None:
    reveal_type(bounded(value))  # revealed: str
    reveal_type(constrained(value))  # revealed: str
```

A caller variable with the upper bound `int | str` can also specialize to a subtype of `str`.
Inference preserves the part of that variable outside `int`. A constrained callee selects the
compatible declared constraint.

```py
def only_bound[U: int | str](value: Callable[[], U]) -> None:
    reveal_type(bounded(value))  # revealed: U@only_bound & ~int
    reveal_type(constrained(value))  # revealed: str
```

The caller's variable remains fixed. An unrestricted variable, or one permitting an incompatible
type, cannot be specialized just to make the call succeed:

```py
def invalid_bound[U](value: Callable[[], U | str]) -> None:
    bounded(value)  # error: [invalid-argument-type]

def invalid_constraints[U: (int, complex)](value: Callable[[], U | str]) -> None:
    constrained(value)  # error: [invalid-argument-type]
```

### Passing the same constrained argument to `T | None` and `T`

The second argument in `collect(x, x)` supplies `U` as a lower bound on `T`. Choosing `T = U`
satisfies both parameters for either choice of `U`.

```py
def collect[T](first: T | None, second: T) -> list[T]:
    return [second] if first is None else [first, second]

def repeat[U: (None, str)](x: U) -> list[U]:
    # TODO: Infer list[U] from the arguments alone.
    result = collect(x, x)
    reveal_type(result)  # revealed: list[str | U@repeat]
    return result  # error: [invalid-explicit-return]
```

### Gradual types in union arms

When matching the caller's `U` against `T | A`, we infer `T` from the part of `U` outside the top
materialization of `A`: `U & ~Top[A]`.

```toml
[environment]
python-version = "3.13"
```

```py
from collections.abc import Callable
from typing import Any

type Gradual = list[Any]

def aliased[T = bytes](value: Callable[[], T | tuple[Gradual]]) -> T:
    raise NotImplementedError

def inline[T = bytes](value: Callable[[], T | tuple[list[Any]]]) -> T:
    raise NotImplementedError

def unrestricted[U](value: Callable[[], U | str]) -> None:
    reveal_type(inline(value))  # revealed: (U@unrestricted & ~tuple[Top[list[Any]]]) | str

def disjoint[U: int](value: Callable[[], U | str]) -> None:
    reveal_type(inline(value))  # revealed: U@disjoint | str
```

Here, `U` is assignable to `tuple[list[Any]]`, so only `str` contributes to the inferred `T`. This
holds whether `list[Any]` is written inline or wrapped in a lazy alias.

```py
def outer[U: tuple[list[int]]](value: Callable[[], U | str]) -> None:
    reveal_type(aliased(value))  # revealed: str
    reveal_type(inline(value))  # revealed: str
```

Without the separate `str` member, the gradual arm covers the entire caller variable, so we use
`T`'s default.

```py
def covered_default[U: tuple[list[int]]](value: Callable[[], U]) -> None:
    reveal_type(inline(value))  # revealed: bytes
```

The uncovered portion of the caller's variable must still satisfy the callee's bound.

```py
def bounded[T: str](value: Callable[[], T | tuple[list[Any]]]) -> T:
    raise NotImplementedError

def invalid[U: int](value: Callable[[], U | str]) -> None:
    bounded(value)  # error: [invalid-argument-type]
```

### Gradual overload alternatives remain compatible with other arguments

An overload returning `Any` can satisfy a concrete callback return type independently of other
overloads.

```py
from collections.abc import Callable
from typing import Any, overload

@overload
def source(key: int) -> Any: ...
@overload
def source(key: object) -> object: ...
def source(key: object) -> object:
    raise NotImplementedError

def consume(value: int) -> None:
    pass

def relay[T](source: Callable[[int], T], consume: Callable[[T], None]) -> None:
    consume(source(0))

relay(source, consume)
```

### Gradual container constraints preserve inference evidence

`Collection` inherits from `Container[Any]`, so inferring a type variable from a collection passed
to a contravariant `Container` must preserve the gradual constraint.

```py
from collections.abc import Container
from typing import Any

def value[T](items: Container[T]) -> T:
    raise NotImplementedError

items: list[str] = []
reveal_type(value(items))  # revealed: Any
```

### Don't include identical lower/upper bounds in type mapping multiple times

This is was a performance regression reported in
[ty#1968](https://github.com/astral-sh/ty/issues/1968). Before fixing this, we would see the
`U ≤ M1 | ... | M7` upper bound 7 times. Since we intersect upper bounds before recording a single
type mapping, we would perform 7 intersections. Each intersection would require 7^2 comparisons of
the `Mx` types. We now have a simple heuristics that avoids processing any identical lower or upper
bound more than once, since we know the extra copies cannot affect the result.

```py
from typing import Callable, Generic, TypeVar, Union

class M1: ...
class M2: ...
class M3: ...
class M4: ...
class M5: ...
class M6: ...
class M7: ...

Msg = Union[M1, M2, M3, M4, M5, M6, M7]

T = TypeVar("T")
U_co = TypeVar("U_co", covariant=True)

class Stream(Generic[T]):
    def apply(self, func: Callable[["Stream[T]"], "Stream[U_co]"]) -> "Stream[U_co]":
        return func(self)

TMsg = TypeVar("TMsg", bound=Msg)

class Builder(Generic[TMsg]):
    def build(self) -> Stream[TMsg]:
        stream: Stream[TMsg] = Stream()
        # `Stream` is invariant, so `Stream[Msg]` is not a supertype of `Stream[TMsg]`;
        # therefore `_handler` is not compatible with `apply` here.
        # error: [invalid-argument-type]
        stream = stream.apply(self._handler)
        return stream

    def _handler(self, stream: Stream[Msg]) -> Stream[Msg]:
        return stream
```

## Regressions

### Only consider fully static types as pivots for transitivity

This is a regression test for [ty#2371]. When working with constraint sets, we track transitive
relationships between the constraints in the set. For instance, in `S ≤ int ∧ int ≤ T`, we can infer
that `S ≤ T`. However, we should only consider fully static types when looking for a "pivot" for
this kind of transitive relationship. The same pattern does not hold for `S ≤ Any ∧ Any ≤ T`;
because the two `Any`s can materialize to different types, we cannot infer that `S ≤ T`.

We have lower level tests of this in [`type_properties/implies_subtype_of.md`][implies_subtype_of].
`functools.reduce` has a signature that exercises this behavior, as well, so we also include this
regression test.

```py
from functools import reduce

def _(keys: list[str]):
    # TODO: revealed: int
    # revealed: Unknown | Literal[0]
    reveal_type(reduce(lambda total, k: total + len(k), keys, 0))
```

### Transitive constraints preserve typevar domains

A variadic call can infer both a TypeVarTuple and an ordinary return TypeVar from tuple types. Even
when those tuple types are equivalent, transitivity cannot introduce a direct relationship between
typevars from different domains.

```py
from collections.abc import Callable
from typing import TypeVar, TypeVarTuple, Unpack

P = TypeVarTuple("P")
B = TypeVar("B")
A = TypeVar("A")
C = TypeVar("C")

def starpipe(args: tuple[Unpack[P]], fn: Callable[[Unpack[P]], B], /) -> B:
    raise NotImplementedError

def pair(first: A, second: C) -> tuple[A, C]:
    return first, second

starpipe((1, 2), pair)
```

### Receiver evidence does not determine constrained TypeVar solutions

Binding the method adds the lower bound `ConstrainedReceiver ≤ T`. Selecting `str` while binding its
receiver only validates that bound; it does not turn the evidence into an equality. The argument can
therefore make `object` the final solution.

```py
class ConstrainedReceiver(str):
    def method[T: (str, object)](self: T, value: T) -> T:
        return value

# revealed: str
reveal_type(ConstrainedReceiver().method("foo"))
# revealed: object
reveal_type(ConstrainedReceiver().method(1))
```

### Nested generic calls preserve constrained TypeVar solutions

Solving a constrained TypeVar as part of a nested generic call should produce the same
specialization as solving the inner call first. The outer call must not make an incompatible
declared constraint viable.

```py
def choose[T: (str, bytes)](value: T) -> list[T]:
    return [value]

values = choose("x")
# revealed: list[str]
reveal_type(values)
# revealed: set[str]
reveal_type(set(values))
# revealed: set[str]
reveal_type(set(choose("x")))
```

### Prefer a constraint that is more specific than incomparable alternatives

Encountering two incomparable constraints does not make the result ambiguous when a later constraint
is more specific than both. The preferred result should not depend on which incomparable constraint
was declared first.

```py
def choose_str_first[T: (int | str, int | bytes, int)](value: T) -> T:
    return value

def choose_bytes_first[T: (int | bytes, int | str, int)](value: T) -> T:
    return value

# revealed: int
reveal_type(choose_str_first(1))
# revealed: int
reveal_type(choose_bytes_first(1))
```

### Prune preferred constraints before combining independent TypeVars

When each constrained TypeVar has one preferred solution, inference should select those solutions
without exhausting the path budget on combinations that will eventually be discarded.

```py
def choose_independent[
    T1: (int, object),
    T2: (int, object),
    T3: (int, object),
    T4: (int, object),
    T5: (int, object),
    T6: (int, object),
    T7: (int, object),
    T8: (int, object),
    T9: (int, object),
    T10: (int, object),
    T11: (int, object),
    T12: (int, object),
    T13: (int, object),
](
    x1: T1,
    x2: T2,
    x3: T3,
    x4: T4,
    x5: T5,
    x6: T6,
    x7: T7,
    x8: T8,
    x9: T9,
    x10: T10,
    x11: T11,
    x12: T12,
    x13: T13,
) -> tuple[T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12, T13]:
    raise NotImplementedError

# revealed: tuple[int, int, int, int, int, int, int, int, int, int, int, int, int]
reveal_type(choose_independent(1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1))
```

## Ambiguous constrained TypeVar inference from a partial constraint family

Non-concrete evidence can rule out some declared constraints while remaining ambiguous among others.
In that case, we preserve the evidence instead of choosing or unioning the compatible constraints.

```py
from typing import Any

def preserve_shape[
    Shape: (
        tuple[()],
        tuple[int],
        tuple[int, int],
        tuple[int, int, int],
        tuple[int, ...],
    )
](value: Shape) -> Shape:
    return value

def check_shape(value: tuple[Any, Any]) -> None:
    # revealed: tuple[Any, Any]
    reveal_type(preserve_shape(value))
```

## Passing a constrained TypeVar to a function expecting a compatible constrained TypeVar

A constrained TypeVar should be assignable to a different constrained TypeVar if each constraint of
the actual TypeVar is equivalent to at least one constraint of the formal TypeVar. This commonly
arises when wrapping functions from external packages that define private TypeVars with the same
constraints.

See: <https://github.com/astral-sh/ty/issues/2728>

```py
def callee[T: (int, str)](x: T) -> T:
    return x

def caller[S: (int, str)](x: S) -> S:
    return callee(x)

reveal_type(caller(1))  # revealed: int
reveal_type(caller("hello"))  # revealed: str
```

A constrained TypeVar with a subset of constraints is also compatible:

```py
def wide[T: (int, str, bytes)](x: T) -> T:
    return x

def narrow[S: (int, str)](x: S) -> S:
    return wide(x)

reveal_type(narrow(1))  # revealed: int
reveal_type(narrow("hello"))  # revealed: str
```

Equivalent constraints also match when their union members appear in a different order. The caller's
type variable is preserved through the call:

```py
def union_callee[T: (int | str, bytes)](value: T) -> T:
    return value

def union_caller[S: (str | int, bytes)](value: S) -> S:
    result = union_callee(value)
    reveal_type(result)  # revealed: S@union_caller
    return result  # ok
```

Two caller variables can also contribute bounds. Every choice for `Lower` is assignable to every
choice for `Upper`, so the two values together fit `Upper`. When the callback supplies only an upper
bound, the value alone determines the result.

```py
from typing import Callable

def combine[Result: (bool, int, object)](x: Result, y: Result) -> Result:
    return x

def apply[Result: (bool, int, object)](x: Result, accept: Callable[[Result], None]) -> Result:
    accept(x)
    return x

def check_bounds[Lower: (bool, int), Upper: (int, object)](low: Lower, high: Upper, accept: Callable[[Upper], None]) -> None:
    reveal_type(combine(low, high))  # revealed: Upper@check_bounds
    reveal_type(combine(high, low))  # revealed: Upper@check_bounds
    reveal_type(apply(low, accept))  # revealed: Lower@check_bounds
```

Both choices of `Upper` let the callback accept a `bool`, so we infer `bool` for `Result`.

```py
def check_bool[Upper: (int, object)](flag: bool, accept: Callable[[Upper], None]) -> bool:
    result = apply(flag, accept)
    reveal_type(result)  # revealed: bool
    reveal_type(apply(True, accept))  # revealed: bool
    return result
```

When `V` is bounded by `int`, the narrowest declared choice that covers every `V` is `int`.

```py
def check_bounded[V: int, Upper: (int, object)](value: V, accept: Callable[[Upper], None]) -> None:
    reveal_type(apply(value, accept))  # revealed: int
```

A fixed constrained typevar and a gradual argument can provide separate bounds for another
constrained typevar. Both bounds are non-concrete, so we preserve their combined family solution
rather than adding the individual constraints `A` and `B` to it.

```py
from typing import Any

# It is important that this function takes in multiple parameters of type `Result`, so that we
# exercise a constraint set with multiple constraints in it.
def merge[T: (int, str)](left: T, right: T) -> T:
    return left

def check[S: (int, str)](marker: S, value: Any) -> None:
    result = merge(marker, value)
    # revealed: S@check | Any
    reveal_type(result)
```

But a constrained TypeVar with constraints not satisfied by the formal TypeVar should still error:

```py
def target[T: (int, str)](x: T) -> T:
    return x

def source[U: (int, bytes)](x: U) -> U:
    return target(x)  # error: [invalid-argument-type]
```

We require equivalence rather than mere assignability when matching constraints. Constrained
TypeVars allow narrowing via `isinstance` checks in the function body, so a constraint that is a
strict subtype would be unsound. For example, a function constrained to `(int, str)` may narrow `T`
to `int` and return `int(x)`, which would violate a caller's `bool` constraint:

```py
def f[T: (int, str)](x: T) -> T:
    return x

def g[S: (bool, str)](x: S) -> S:
    return f(x)  # error: [invalid-argument-type]
```

## Promoting constrained arguments to a declared choice

`int` is the narrowest choice for `T` that accepts both `bool` and `int`. When `U` and `V` are both
`bool`, even `U | V` excludes the plain `int` returned by `zero`.

```py
def zero[T: (int, object)](x: T, *rest: T) -> T:
    return 0

def one[U: (bool, int)](x: U) -> U:
    result = zero(x)
    reveal_type(result)  # revealed: int
    return result  # error: [invalid-explicit-return]

def two[U: (bool, int), V: (bool, int)](x: U, y: V) -> U | V:
    result = zero(x, y)
    reveal_type(result)  # revealed: int
    return result  # error: [invalid-explicit-return]
```

## Inferring a constrained type variable from a callback's union parameter

Neither `str` nor `bytes` works for every specialization of `U`. Taking `T = U` lets us forward a
callback that also accepts `None`.

```py
from typing import Callable, Literal

def send[T: (str, bytes)](f: Callable[[T | None], None]) -> T:
    raise NotImplementedError

def forward[U: (str, bytes)](f: Callable[[U | None], None]):
    reveal_type(send(f))  # revealed: U@forward
```

Accepting `""` in addition to `U` still doesn't guarantee the callback accepts every `str`. If it
accepts every `int`, we prefer that declared choice over `U`.

```py
def choose[S: (str, bytes, int)](f: Callable[[S], None]) -> S:
    raise NotImplementedError

def check[U: (str, bytes)](f: Callable[[U | Literal[""]], None], g: Callable[[U | int], None]):
    reveal_type(choose(f))  # revealed: U@check
    reveal_type(choose(g))  # revealed: int
```

## Inferring a constrained type variable from a common subclass and a callback

`Both` fits all three constraints on `T`. The callback may accept only `A` or only `B`, so no single
declared choice works for every specialization of `U`. Taking `T = U` satisfies both arguments.

```py
from typing import Callable

class A: ...
class B: ...
class Both(A, B): ...

def apply[T: (A, B, object)](x: T, accept: Callable[[T], None]) -> T:
    accept(x)
    return x

def check[U: (A, B)](x: Both, accept: Callable[[U], None]) -> U:
    result = apply(x, accept)
    reveal_type(result)  # revealed: U@check
    return result
```

When `Wide` is either `A` or `object`, the callback always accepts an `A`. Choosing `B` or `object`
for `T` would fail when `Wide` is `A`.

```py
def check_wide[Wide: (A, object)](x: Both, accept: Callable[[Wide], None]) -> A:
    result = apply(x, accept)
    reveal_type(result)  # revealed: A
    return result
```

## Inferring a constrained typevar from a bounded typevar

If the constraints of the caller's type variable are a subset of the callee's, we preserve it
through the generic call:

```py
def double[T: (int, str, bytes)](value: T) -> T:
    return value + value

def matching_constraints[U: (int, str)](value: U) -> U:
    result = double(value)
    reveal_type(result)  # revealed: U@matching_constraints
    return result
```

If the caller's type variable is bounded, however, we solve to a compatible callee constraint, and
so the caller's type variable is not preserved. Note that even if the caller's upper bound matches a
callee's constraint exactly, the caller may be specialized to a subtype of its upper bound, and so
preserving the type variable through the constrained call would be unsound.

```py
def bounded[U: bool](value: U) -> U:
    reveal_type(double(value))  # revealed: int
    return double(value)  # error: [invalid-explicit-return]

def same_bound[U: int](value: U) -> None:
    reveal_type(double(value))  # revealed: int
```

This also applies when the caller's type variable is nested in a wrapper type:

```py
def first[T: (int, str, bytes)](values: tuple[T]) -> T:
    return values[0]

def nested[U: bool](values: tuple[U]) -> None:
    reveal_type(first(values))  # revealed: int
```

A bounded type variable may represent any subtype of its bound. In an invariant or contravariant
position, matching it to a constrained type variable could require accepting a value outside that
subtype, even if the bound matches one of the declared constraints:

```py
from collections.abc import Callable

def invariant[T: (int, str, bytes)](values: list[T]) -> T:
    return values[0]

def contravariant[T: (int, str, bytes)](consume: Callable[[T], None]) -> T:
    raise NotImplementedError

def caller[U: int](values: list[U], consume: Callable[[U], None]) -> None:
    # error: [invalid-argument-type] "No allowed specialization of `T` satisfies the inferred upper bound `U@caller`"
    # error: [invalid-argument-type] "Expected `list[int]`, found `list[U@caller]`"
    invariant(values)
    # error: [invalid-argument-type] "No allowed specialization of `T` satisfies the inferred upper bound `U@caller`"
    reveal_type(contravariant(consume))  # revealed: Unknown
```

If a type variable with a gradual upper bound matches multiple constraints, we solve to the gradual
type. The caller's type variable is similarly not preserved.

```py
from typing import Any

def gradual_bound[U: Any](value: U) -> None:
    # TODO: This should reveal Any.
    reveal_type(double(value))  # revealed: U@gradual_bound
    # TODO: This should reveal Any.
    reveal_type(first((value,)))  # revealed: U@gradual_bound
```

This also applies with a nested gradual type:

```py
def constrained_list[T: (list[int], list[str])](value: T) -> T:
    return value

def gradual_list_bound[U: list[Any]](value: U) -> None:
    # TODO: This should reveal list[Any].
    reveal_type(constrained_list(value))  # revealed: U@gradual_list_bound
```

If a type variable with a gradual upper bound matches a single constraint, however, we solve to that
constraint instead of the gradual type:

```py
def single_constraint[T: (list[int], str)](value: T) -> T:
    return value

def single_matching_constraint[U: list[Any]](value: U) -> None:
    reveal_type(single_constraint(value))  # revealed: list[int]
```

## Selecting constraints for narrowed caller type variables

Caller type variables are not inferable when selecting a constraint for a callee's type variable:

```py
def constrained[T: (int, str)](value: T) -> T:
    return value

def reversed_constraints[T: (str, int)](value: T) -> T:
    return value

def narrowed[S](value: S) -> None:
    if isinstance(value, str):
        reveal_type(constrained(value))  # revealed: str
        reveal_type(reversed_constraints(value))  # revealed: str
```

The caller's variable also remains fixed when the narrowed value is nested in a tuple:

```py
def constrained_tuple[T: (int, str)](value: tuple[T]) -> T:
    return value[0]

def narrowed_tuple[S](value: S) -> None:
    if isinstance(value, str):
        reveal_type(constrained_tuple((value,)))  # revealed: str
```

## Redundant callback bounds preserve constrained type-variable relationships

A contravariant callback can contribute both another constrained type variable and a redundant
`object` upper bound. The inferred result must retain the other type variable in either callback
order.

```py
from collections.abc import Callable

def select[T: (int, str)](
    first: Callable[[T], None],
    second: Callable[[T], None],
) -> T:
    raise NotImplementedError

def forward_object[S: (int, str)](
    specific: Callable[[S], None],
    redundant: Callable[[object], None],
) -> S:
    result = select(specific, redundant)
    reveal_type(result)  # revealed: S@forward_object
    return result

def forward_object_reversed[S: (int, str)](
    specific: Callable[[S], None],
    redundant: Callable[[object], None],
) -> S:
    result = select(redundant, specific)
    reveal_type(result)  # revealed: S@forward_object_reversed
    return result
```

A union of the type variable's constraints is also a redundant upper bound, even though it is not
`object`.

```py
def forward_union[S: (int, str)](
    specific: Callable[[S], None],
    redundant: Callable[[int | str], None],
) -> S:
    result = select(specific, redundant)
    reveal_type(result)  # revealed: S@forward_union
    return result

def forward_union_reversed[S: (int, str)](
    specific: Callable[[S], None],
    redundant: Callable[[int | str], None],
) -> S:
    result = select(redundant, specific)
    reveal_type(result)  # revealed: S@forward_union_reversed
    return result
```

The same relationship must survive a redundant, non-`object` nominal superclass shared by both
constraints.

```py
class Base: ...
class Left(Base): ...
class Right(Base): ...

def select_nominal[T: (Left, Right)](
    first: Callable[[T], None],
    second: Callable[[T], None],
) -> T:
    raise NotImplementedError

def forward_nominal[S: (Left, Right)](
    specific: Callable[[S], None],
    redundant: Callable[[Base], None],
) -> S:
    result = select_nominal(specific, redundant)
    reveal_type(result)  # revealed: S@forward_nominal
    return result

def forward_nominal_reversed[S: (Left, Right)](
    specific: Callable[[S], None],
    redundant: Callable[[Base], None],
) -> S:
    result = select_nominal(redundant, specific)
    reveal_type(result)  # revealed: S@forward_nominal_reversed
    return result
```

## Display ordering

Where possible, we want the types that appear in inferred specializations to line up with the types
that are listed in the source code. We don't want arbitrarily reorder e.g. union elements as part of
finding a solution.

```py
from typing import Any

def f(l: list[tuple[Any | str, Any | str]]) -> None:
    # revealed: dict[Any | str, Any | str]
    reveal_type(dict(l))
```

## Inferring type arguments through recursive aliases

Generic calls infer leaf types from already-annotated recursive values. The argument can use a
structurally equivalent alias or spell out the outer tuple. A tuple parameter can also receive a
recursive alias, and separate occurrences of an alias contribute their own leaf types.

```py
type Tree[T] = tuple[T, Tree[T] | None]
type OtherTree[T] = tuple[T, OtherTree[T] | None]

def leaf[U](value: Tree[U]) -> U:
    return value[0]

def first[U](value: tuple[U, object]) -> U:
    return value[0]

def either_leaf[U](value: tuple[Tree[U], Tree[U]]) -> U:
    return value[0][0]

def probe(value: Tree[int], other: OtherTree[str], plain: tuple[bytes, Tree[bytes] | None]):
    reveal_type(leaf(value))  # revealed: int
    reveal_type(leaf(other))  # revealed: str
    reveal_type(leaf(plain))  # revealed: bytes
    reveal_type(first(value))  # revealed: int
    reveal_type(either_leaf((value, other)))  # revealed: int | str
```

## Inferring type arguments from deeper recursive levels

These trees have distinct types at their first three levels and integer values at every level
afterward. A function selecting a grandchild infers its type from the third level, even though its
parameter does not constrain the first two levels.

```py
from collections.abc import Sequence

type Levels[T, U, V] = tuple[T, Sequence[Levels[U, V, int]]]

def grandchild_value[U](value: Levels[object, object, U]) -> U:
    return value[1][0][1][0][0]

def probe(value: Levels[int, str, bytes]):
    reveal_type(grandchild_value(value))  # revealed: bytes
```

## Recursive alias in a generic call's return type

We infer `Tree[V]` for `subtree(entry)` even when the caller expects `V`. This call used to
[overflow the stack](https://github.com/astral-sh/ty/issues/4972).

```py
from typing import cast

type Tree[T] = T | tuple[Tree[T], ...]

def subtree[K, T](entry: tuple[K, Tree[T]]) -> Tree[T]:
    return entry[1]

def cast_leaf[V](entry: tuple[V, V]) -> V:
    return cast(V, subtree(entry))  # ok

def leaf[V](entry: tuple[V, V]) -> V:
    # error: [invalid-explicit-return] "expected `V@leaf`, found `Tree[V@leaf]`"
    return subtree(entry)
```

## Recursive alias in a generic return union

Checking `g(x)` against the caller's return annotation used to
[overflow the stack](https://github.com/astral-sh/ty/issues/5114). Passing a string to `g` is valid,
but its result need not match the caller's `T | Tree[T]`.

```py
type Tree[T] = list[list[list[T]] | Tree[T]]

def g[T](x: T) -> T | Tree[T]:
    return x

def good[T](x: T) -> T | Tree[T]:
    return g(x)  # ok

def bad[T](x: T) -> T | Tree[T]:
    # error: [invalid-explicit-return]
    return g("s")
```

## Recursive protocol bound with a generic method

`Node.label` accepts a `str` and returns another `Node` with its label. Matching `Tree.label`
specializes its method variable `V` to `str` and checks `Tree` against `Node` again. `Twig.label`
returns the wrong label type even though the recursive part matches.

```py
from typing import Protocol

class Node(Protocol):
    def label(self, value: str) -> tuple["Node", str]: ...

class Tree:
    def label[V](self, value: V) -> tuple["Tree", V]:
        return self, value

class Twig:
    def label[V](self, value: V) -> tuple["Twig", bytes]:
        return self, b""

def keep[T: Node](node: T) -> T:
    return node

reveal_type(keep(Tree()))  # revealed: Tree
keep(Twig())  # error: [invalid-argument-type]
```

## Generic property setters implementing protocols

These deliberately contrived setters could use `object` and `int` directly instead of method-scoped
type variables. They check that protocol compatibility agrees with ordinary assignment even when a
setter uses an unnecessary type variable. A class-scoped type variable would test a different
contract: it would be fixed by the instance's specialization.

A setter's method-scoped type variable is inferred separately for each assignment. An unconstrained
setter accepts every value of `object`, including writes through a protocol. A bounded setter still
rejects values outside its bound.

```py
from typing import Protocol

class GenericSetter:
    @property
    def value(self) -> object:
        return None

    @value.setter
    def value[T](self, value: T) -> None: ...

class BoundedSetter:
    @property
    def value(self) -> object:
        return None

    @value.setter
    def value[I: int](self, value: I) -> None: ...

class HasValue(Protocol):
    value: object

def check(generic: GenericSetter, bounded: BoundedSetter, value: object) -> None:
    generic.value = value
    writable: HasValue = generic
    bounded.value = 1
    bounded.value = value  # error: [invalid-assignment]
    writable = bounded  # error: [invalid-assignment]
```

## Generic list property setters implementing protocols

A setter accepting `list[T]` can infer a new element type for each assignment, but it still rejects
non-list values. It therefore cannot implement a protocol that permits writing any `object`.

```py
from typing import Protocol

class ListSetter:
    @property
    def value(self) -> object:
        return None

    @value.setter
    def value[T](self, value: list[T]) -> None: ...

class HasValue(Protocol):
    value: object

def check(setter: ListSetter) -> None:
    setter.value = [1]
    setter.value = ["a"]
    setter.value = 1  # error: [invalid-assignment]
    writable: HasValue = setter  # error: [invalid-assignment]
```

## Constrained property setters implementing protocols

A setter with a method-scoped type variable constrained to `int` and `str` accepts either type, but
rejects values such as `bytes`. It therefore cannot implement a protocol that permits writing any
`object`.

```py
from typing import Protocol

class ConstrainedSetter:
    @property
    def value(self) -> object:
        return None

    @value.setter
    def value[T: (int, str)](self, value: T) -> None: ...

class HasValue(Protocol):
    value: object

def check(setter: ConstrainedSetter) -> None:
    setter.value = 1
    setter.value = "a"
    setter.value = b"wrong"  # error: [invalid-assignment]
    writable: HasValue = setter  # error: [invalid-assignment]
```

## Return-context preferences across alternatives

When forwarding a generic call, an upper-only bound from one return-context alternative must not
widen the argument's type just because another alternative provides invariant evidence.

```py
from collections.abc import Sequence

def inner[I](value: I) -> list[I] | I | None:
    raise NotImplementedError

def outer[O](value: O) -> list[O] | O | None:
    # revealed: list[O@outer] | O@outer | None
    return reveal_type(inner(value))

def sequence_inner[I](value: I) -> Sequence[I] | I | None:
    raise NotImplementedError

def sequence_outer[O](value: O) -> Sequence[O] | O | None:
    # revealed: Sequence[O@sequence_outer] | O@sequence_outer | None
    return reveal_type(sequence_inner(value))
```

An invariant context can still widen the element type when needed to match the enclosing return
annotation.

```py
def singleton[I](value: I) -> list[I]:
    return [value]

def optional_singleton[O](value: O) -> list[O | None]:
    # revealed: list[O@optional_singleton | None]
    return reveal_type(singleton(value))
```

A callable context contributes both parameter and return constraints on the same path. Their
combined evidence must still determine an invariant preference.

```py
from collections.abc import Callable

def identity_callback[I](value: I) -> Callable[[I], I]:
    return lambda item: item

def optional_callback[O](value: O) -> Callable[[O | None], O | None]:
    # revealed: (O@optional_callback | None, /) -> O@optional_callback | None
    return reveal_type(identity_callback(value))
```

When the second item is a string, the pair fits `tuple[object, str]`, so the callback's parameter
can widen to `str`. An integer second item rules out that alternative, so the first item must retain
its literal type.

```py
from typing import Literal

def pair[T, U](first: T, second: U, visit: Callable[[T, U], object]) -> tuple[tuple[T, U]]:
    visit(first, second)
    return ((first, second),)

Result = tuple[tuple[Literal["a"] | None, object] | tuple[object, str]]

def example(text: str, number: int):
    a: Result = pair("a", text, lambda first, _: reveal_type(first))  # revealed: str
    b: Result = pair("a", number, lambda first, _: reveal_type(first))  # revealed: Literal["a"]
```

When each alternative allows a different item to widen, the callback receives both literal types
regardless of the order of the type variables.

```py
def pair_reversed[U, T](first: T, second: U, visit: Callable[[T, U], object]) -> tuple[tuple[T, U]]:
    return pair(first, second, visit)

Either = tuple[tuple[Literal["a"] | None, object] | tuple[object, Literal["b"] | None]]

# revealed: tuple[Literal["a"], Literal["b"]]
xy: Either = pair(first="a", second="b", visit=lambda x, y: reveal_type((x, y)))
# revealed: tuple[Literal["a"], Literal["b"]]
yx: Either = pair_reversed(first="a", second="b", visit=lambda x, y: reveal_type((x, y)))
```

Both alternatives allow the third item to widen to `str`, even though they disagree on which of the
first two items can widen.

```py
def triple[T, U, V](a: T, b: U, c: V, visit: Callable[[T, U, V], object]) -> tuple[tuple[T, U, V]]:
    visit(a, b, c)
    return ((a, b, c),)

Left = tuple[Literal["a"] | None, object, str]
Right = tuple[object, Literal["b"] | None, str]

# revealed: tuple[Literal["a"], Literal["b"], str]
result: tuple[Left | Right] = triple("a", "b", "c", lambda a, b, c: reveal_type((a, b, c)))
```

## Related type variables in a callback's return context

`Wrap` returns a list with the same element type as its argument. For a runner to accept a `Wrap`,
the input type `X` must therefore be assignable to the output element type `Y`. Widening `"a"` to
`str` would break that relationship when the output only accepts two literals.

```py
from collections.abc import Callable
from typing import Literal, Protocol

class Wrap(Protocol):
    def __call__[V](self, value: V, /) -> list[V]: ...

type Runner[X, Y] = Callable[[Callable[[X], list[Y]]], None]

def make_runner[X, Y](value: X, output: list[Y], visit: Callable[[X], None]) -> Runner[X, Y]:
    def run(wrap: Callable[[X], list[Y]]) -> None:
        visit(value)
        output.extend(wrap(value))

    return run

def example(output: list[Literal["a", "b"]]):
    run: Callable[[Wrap], None] = make_runner("a", output, lambda item: output.append(item))
```

## Inferring both ends of a callable

When a wrapper returns the result of a generic callback, the inputs we infer for the wrapper can
also constrain its return type.

```py
from collections.abc import Callable

def identity[T](x: T) -> T:
    return x

def consume(x: int) -> None: ...
def decorate[T, R](sink: Callable[[T], None], fn: Callable[[T], R], default: R) -> Callable[[T], R]:
    def wrapped(x: T) -> R:
        sink(x)
        try:
            return fn(x)
        except ValueError:
            return default
    return wrapped

def check(default: str):
    # Passing identity requires T ≤ R. If we choose int for T, then R must
    # include both the int returned by identity and the str default.
    wrapped = decorate(consume, identity, default)
    # revealed: (int, /) -> int | str
    reveal_type(wrapped)
```

Using a type alias for the input should give us the same return type.

```py
type Number = int

def consume_number(x: Number) -> None: ...
def check_alias(default: str):
    wrapped = decorate(consume_number, identity, default)
    # revealed: int | str
    reveal_type(wrapped(1))
    wrapped(1).upper()  # error: [missing-union-attribute]
```

When the wrapper passes the same argument to two callbacks, the argument must satisfy both
callbacks' parameter types. This includes any upper bound on a callback's typevar.

```py
def log(x: object) -> None: ...
def nonnegative[V: int](x: V) -> V:
    if x < 0:
        raise ValueError
    return x

# log accepts any object, but nonnegative requires an integer. Choosing int
# for both T and R also accommodates the default.
# TODO(#29027): Accept this call and infer (int, /) -> int.
checked = decorate(log, nonnegative, 0)  # error: [invalid-argument-type]
# revealed: (object, /) -> object
reveal_type(checked)
checked(1)
```

The same applies to a callback's declared constraints.

```py
def twice[V: (int, str)](x: V) -> V:
    return x + x

# Only integers and strings satisfy the constraints on the input to twice.
doubled = decorate(log, twice, 0)
# revealed: (object, /) -> object
reveal_type(doubled)
# TODO(#29027): Reject this call. Neither choice for V allows None.
doubled(None)
```

Restricting the callback's return type can also limit which inputs the wrapper accepts.

```py
def consume_text(x: str) -> None: ...
def ratio[T, N: (int, float)](sink: Callable[[T], None], fn: Callable[[T], N]) -> Callable[[T], tuple[int, int]]:
    def wrapped(x: T) -> tuple[int, int]:
        sink(x)
        return fn(x).as_integer_ratio()
    return wrapped

# Passing identity requires T ≤ N. Neither int nor float allows T to be str.
wrapped = ratio(consume_text, identity)
wrapped("text")  # error: [invalid-argument-type]
```

The same restriction applies when two inputs independently constrain the result of the callback.

```py
def first[T](x: T, y: T) -> T:
    return x

def consume_pair(x: str, y: str) -> None: ...
def pair_ratio[X, Y, N: (int, float)](sink: Callable[[X, Y], None], fn: Callable[[X, Y], N]) -> Callable[[X, Y], tuple[int, int]]:
    def wrapped(x: X, y: Y) -> tuple[int, int]:
        sink(x, y)
        return fn(x, y).as_integer_ratio()
    return wrapped

# Passing first requires X ≤ N and Y ≤ N.
pair = pair_ratio(consume_pair, first)
# error: [invalid-argument-type]
# error: [invalid-argument-type]
pair("a", "b")
```

Conversely, a callback can constrain both outputs. Widening the outputs to accommodate a fallback
must still respect the declared choices for the input.

```py
def duplicate[T](value: T) -> tuple[T, T]:
    return value, value

def nonnegative_pair[X, Y, N: (int, float)](fn: Callable[[N], tuple[X, Y]], fallback: tuple[X, Y]) -> Callable[[N], tuple[X, Y]]:
    def wrapped(value: N) -> tuple[X, Y]:
        return fn(value) if value >= 0 else fallback
    return wrapped

def check_pair(fallback: tuple[object, object]) -> None:
    # Passing duplicate requires N ≤ X and N ≤ Y.
    pair = nonnegative_pair(duplicate, fallback)
    pair(1)  # ok
    pair("a")  # error: [invalid-argument-type]
```

## Chaining generic callbacks

When we pass the result of each callback to the next, we need a specialization of each callback that
works for both its input and its output.

```py
from collections.abc import Callable

def identity[T](x: T) -> T:
    return x

def pipe[A: (str, object), B: str | bytes, C](x: A, f: Callable[[A], B], g: Callable[[B], C], h: Callable[[C], bytes]) -> bytes:
    return h(g(f(x)))

pipe("ok", identity, identity, str.encode)  # ok
# TODO: Reject this call. Both identity calls pass the bytes through unchanged,
# so str.encode receives bytes. No specialization satisfies bytes ≤ A ≤ B ≤ C ≤ str.
pipe(b"no", identity, identity, str.encode)
```

## Independent constrained callbacks

When we pass in independent callbacks, which use different unrelated typevars, the solution we
choose for one cannot affect the solution we choose for the others. We should be able to solve them
independently, and not have to check all combinations of per-callback solutions.

```py
from collections.abc import Callable

def identity[X](x: X) -> X:
    return x

def wrap[
    W,
    A: (int, str, bytes, tuple[()]),
    B: (int, str, bytes, tuple[()]),
    C: (int, str, bytes, tuple[()]),
    D: (int, str, bytes, tuple[()]),
    E: (int, str, bytes, tuple[()]),
    R,
    S,
    T,
    U,
    V,
](
    x: W,
    cb0: Callable[[A], R],
    cb1: Callable[[B], S],
    cb2: Callable[[C], T],
    cb3: Callable[[D], U],
    cb4: Callable[[E], V],
) -> W:
    return x

# Each callback has four possible input types. The choice for one callback has no bearing
# on the others or on the return type of `wrap`, which depends only on `x`.
#
# TODO: Infer Literal[42]. Projecting the Cartesian product of the callbacks' choices
# exhausts the type-term budget and loses the solution for W.
# revealed: Unknown
reveal_type(wrap(42, identity, identity, identity, identity, identity))
```

## Merging specializations of a constrained type variable

When two parameters share a constrained typevar, we need a single choice that works for both
arguments. Taking the union of the choices for each parameter independently loses that relationship.

```py
from collections.abc import Callable

def identity[V](value: V) -> V:
    return value

def combine[T: (int, str), R](fn: Callable[[T], R], default: R) -> Callable[[T, T], R]:
    def run(x: T, y: T) -> R:
        try:
            return fn(x + y)
        except ValueError:
            return default
    return run

def check(default: int) -> None:
    # We can add two integers or concatenate two strings. The inferred
    # signature also lets us mix the two.
    add = combine(identity, default)
    # revealed: (int | str, int | str, /) -> int | str
    reveal_type(add)
    add(1, 2)  # ok
    # TODO(ty#4903): Reject this call. No specialization of T accepts both arguments.
    add(1, "x")
```

When a factory specializes a typevar for a closure, that choice must hold across calls to the same
closure. The closure can save a value from one call and use it in the next.

```py
def combine_with_first[T: (int, str), R](fn: Callable[[T], R], default: R) -> Callable[[T], R]:
    first: list[T] = []

    def run(x: T) -> R:
        first.append(x)
        return fn(first[0] + x)
    return run

def check_closure(default: int) -> None:
    add = combine_with_first(identity, default)
    # revealed: (int | str, /) -> int | str
    reveal_type(add)
    add(1)  # ok
    # TODO(ty#4903): Reject this call. The closure saved 1 on the first call, so this
    # call tries to evaluate 1 + "b".
    add("b")
```

## Related type parameters in higher-order functions

Both declaration orders preserve the output bound when the input tuple is empty.

```py
from collections.abc import Callable

type Transform[A, B] = Callable[[tuple[A, ...]], tuple[B, ...]]

def result_first[B: int, A](f: Transform[A, B]) -> Transform[A, B]:
    return f

def argument_first[A, B: int](f: Transform[A, B]) -> Transform[A, B]:
    return f

def identity[T](items: tuple[T, ...]) -> tuple[T, ...]:
    return items

ints1: tuple[int, ...] = result_first(identity)(())
ints2: tuple[int, ...] = argument_first(identity)(())
```

The input bound `list[Any]` permits `list[int]`, so the output still accepts only integer elements.

```py
from typing import Any

def bounded_lists[B: list[int], A: list[Any]](f: Transform[A, B]) -> Transform[A, B]:
    return f

for item in bounded_lists(identity)(()):
    item.append(1)
    item.append("bad")  # error: [invalid-argument-type]
```

The identity function uses the same element type for its input and output. When both type parameters
are constrained, the only choice they share is `int`.

```py
from typing import assert_type

def first[B: (int, str), A: (int, bytes)](f: Transform[A, B]) -> Transform[A, B]:
    return f

def swapped[A: (int, bytes), B: (int, str)](f: Transform[A, B]) -> Transform[A, B]:
    return f

out = first(identity)(())
swapped_out = swapped(identity)(())
assert_type(out, tuple[int, ...])
assert_type(swapped_out, tuple[int, ...])
```

A decorator accepts a callback with an integer input and a result constrained to `int` or `str`.

```py
def decorate_value[A: int, B: (int, str)](f: Callable[[A], B]) -> Callable[[A], B]:
    return f

def identity_value[T](value: T) -> T:
    return value

# TODO: Since identity_value returns its argument, the decorated call should infer int.
reveal_type(decorate_value(identity_value)(1))  # revealed: int | str
```

Composing two identity functions relates three type parameters without fixing a concrete element
type.

```py
def compose[A, B, C](f: Transform[A, B], g: Transform[B, C]) -> Transform[A, C]:
    return lambda items: g(f(items))

def compose_reversed[C, B, A](f: Transform[A, B], g: Transform[B, C]) -> Transform[A, C]:
    return lambda items: g(f(items))

# TODO: The shared element type should be bound by the returned callable.
# revealed: (tuple[B@compose, ...], /) -> tuple[B@compose, ...]
reveal_type(compose(identity, identity))
# revealed: (tuple[A@compose_reversed, ...], /) -> tuple[A@compose_reversed, ...]
reveal_type(compose_reversed(identity, identity))
```

## Dictionary value context containing a bounded type variable

The return annotation lets `dict.fromkeys` initialize a dictionary of `T | str` with a string. An
arbitrary `int` is an invalid initial value because the caller can specialize `T` to a narrower
type.

```py
from typing import assert_type

def defaults[T: int](keys: list[str]) -> dict[str, T | str]:
    return assert_type(dict.fromkeys(keys, ""), dict[str, T | str])

def int_defaults[T: int](keys: list[str], value: int) -> dict[str, T | str]:
    return dict.fromkeys(keys, value)  # error: [invalid-explicit-return]
```

## Contextual key type for a dictionary copy

The return annotation supplies `str | int` as the key type for the dictionary constructed inside
`MappingProxyType`. Every key copied from `rows` fits that type, even when `K` is narrower.

```py
from collections.abc import Mapping
from types import MappingProxyType

def copy_proxy[K: str | int](rows: Mapping[K, int]) -> Mapping[str | int, int]:
    return MappingProxyType(dict(rows.items()))
```

## Inferring a recursive protocol from a factory's return context

The annotated assignment supplies `Stream[int]` as the type argument to `make_result`. Comparing the
return types of `first_or` reaches `Stream`, whose `window` method adds the layer of nesting that
`flatten` removes.

```py
from typing import Protocol

class Result[T](Protocol):
    def first_or[U](self, default: U) -> T | U: ...

class Stream[T](Protocol):
    def flatten[U](self: "Stream[Stream[U]]") -> "Stream[U]": ...
    def window(self) -> "Stream[Stream[T]]": ...

def make_result[T]() -> Result[T]:
    raise NotImplementedError

result: Result[Stream[int]] = make_result()
reveal_type(result)  # revealed: Result[Stream[int]]
```

## Generic property setter overrides

A method-scoped type variable is inferred for each write, so an unconstrained setter preserves an
inherited `object` write contract. A setter bounded by `int` rejects some inherited writes.

```py
class Base:
    @property
    def value(self) -> object:
        return None

    @value.setter
    def value(self, value: object) -> None: ...

class GenericSetter(Base):
    @property
    def value(self) -> object:
        return None

    @value.setter
    def value[T](self, value: T) -> None: ...

class BoundedSetter(Base):
    @property
    def value(self) -> object:
        return None

    @value.setter
    def value[I: int](self, value: I) -> None: ...  # error: [incompatible-property-override]
```

## Type variables in instance attributes

Even though `Record` matches `Base`, matching its inferred `value` attribute against `HasValue` also
constrains `T`.

```py
from typing import Protocol

class HasValue(Protocol):
    @property
    def value(self) -> int: ...

class Base: ...

type Source = Base | HasValue | list[Source]

class Record(Base):
    def update[T](self, source: Source, value: T | None = None) -> T | None:
        if value is not None:
            self.value = value
        return value

reveal_type(Record().update(Record()))  # revealed: int | None
```

## Enum literals as protocol arguments

`Color.RED` satisfies `Red`, but its fallback type `Color` has a less precise name. Inference
therefore uses error recovery and preserves the literal type of `item`.

```py
from enum import Enum
from typing import Literal, Protocol

class Color(Enum):
    RED = 1
    BLUE = 2

class Red(Protocol):
    @property
    def name(self) -> Literal["RED"]: ...

def collect[T](item: T, color: Red) -> list[T]:
    return [item]

def check(red: Red):
    reveal_type(collect(42, red))  # revealed: list[int]
    reveal_type(collect(42, Color.RED))  # revealed: list[Literal[42]]
    collect(42, Color.BLUE)  # error: [invalid-argument-type]
```

## Recursive calls preserve captured type variables

A recursive call can infer a new specialization of the function's type parameter. A nested function
that captures that parameter still refers to the original argument's type. Comparing a generic
callback with that captured type also leaves the original parameter unchanged.

```py
from collections.abc import Callable

def recursive[T](value: T) -> T:
    def captured(other: T) -> T:
        return other

    def generic[U](other: U) -> U:
        return other

    def accepts(callback: Callable[[T], T]) -> None: ...

    accepts(generic)  # ok
    captured(1)  # error: [invalid-argument-type]
    # revealed: Literal[1]
    reveal_type(recursive(1))
    # revealed: T@recursive
    reveal_type(captured(value))
    return recursive(value)  # ok
```

## Type parameter defaults referring to other parameters

Defaults use the type arguments inferred for the same call, including when the argument's type is
fixed by an enclosing generic function.

```toml
[environment]
python-version = "3.13"
```

```py
def defaults[T, U = list[T], V = tuple[U, T]](value: T) -> tuple[U, V]:
    raise NotImplementedError

def check[T](value: T) -> tuple[list[T], tuple[list[T], T]]:
    result = defaults(value)
    return result  # ok

def concrete(value: int):
    # revealed: tuple[list[int], tuple[list[int], int]]
    reveal_type(defaults(value))
```

The default also uses the recursive call's type argument inside a recursive alias.

```py
type Node[T] = tuple[T, Node[T] | None]

def make[T, U = Node[T]](value: T) -> U:
    result: Node[int] = make(1)  # ok
    raise NotImplementedError
```

## Type arguments in annotation metadata

Expressions in `Annotated` metadata can call constructors specialized with the enclosing function's
type parameters.

```py
from typing import Annotated

def metadata[T](value: T) -> None:
    annotated: Annotated[int, list[T]([value])]  # ok
```

[implies_subtype_of]: ../../type_properties/implies_subtype_of.md
[ty#2371]: https://github.com/astral-sh/ty/issues/2371
