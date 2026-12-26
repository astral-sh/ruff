# Generic functions: Legacy syntax

## Typevar must be used at least twice

If you're only using a typevar for a single parameter, you don't need the typevar — just use
`object` (or the typevar's upper bound):

```py
from typing import TypeVar

T = TypeVar("T")

# TODO: error, should be (x: object)
def typevar_not_needed(x: T) -> None:
    pass

BoundedT = TypeVar("BoundedT", bound=int)

# TODO: error, should be (x: int)
def bounded_typevar_not_needed(x: BoundedT) -> None:
    pass
```

Typevars are only needed if you use them more than once. For instance, to specify that two
parameters must both have the same type:

```py
def two_params(x: T, y: T) -> T:
    return x
```

or to specify that a return value is the same as a parameter:

```py
def return_value(x: T) -> T:
    return x
```

Each typevar must also appear _somewhere_ in the parameter list:

```py
def absurd() -> T:
    # There's no way to construct a T!
    raise ValueError("absurd")
```

## Inferring generic function parameter types

If the type of a generic function parameter is a typevar, then we can infer what type that typevar
is bound to at each call site.

```py
from typing import TypeVar

T = TypeVar("T")

def f(x: T) -> T:
    return x

reveal_type(f(1))  # revealed: Literal[1]
reveal_type(f(1.0))  # revealed: float*
reveal_type(f(True))  # revealed: Literal[True]
reveal_type(f("string"))  # revealed: Literal["string"]
```

## Inferring a type variable through an identity alias

The expected callback return type `Id[R]` expands to `R`, so a callback returning the caller's type
variable `T` lets us infer `T` for `R`.

```py
from typing import Callable, TypeVar
from typing_extensions import TypeAliasType

T = TypeVar("T")
R = TypeVar("R")
Id = TypeAliasType("Id", T, type_params=(T,))

def run(callback: Callable[[], Id[R]]) -> R:
    return callback()

def check(callback: Callable[[], T]):
    reveal_type(run(callback))  # revealed: T@check
```

## Conditional imports of `Type`

Either binding of `Type` lets ty infer `T` from the class passed to `make`.

```py
from typing import TypeVar

T = TypeVar("T")

try:
    from typing import Type
except ImportError:
    Type = type

def make(cls: Type[T]) -> T:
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

T = TypeVar("T")
T_co = TypeVar("T_co", covariant=True)

class CanIndex(Protocol[T_co]):
    def __getitem__(self, index: int, /) -> T_co: ...

class ExplicitlyImplements(CanIndex[T]):
    def __getitem__(self, index: int, /) -> T:
        raise NotImplementedError

class SubProtocol(CanIndex[T], Protocol): ...

def takes_in_list(x: list[T]) -> list[T]:
    return x

def takes_in_protocol(x: CanIndex[T]) -> T:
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

def takes_in_type(x: type[T]) -> type[T]:
    return x

reveal_type(takes_in_type(int))  # revealed: type[int]

def takes_in_type_of_list(x: type[list[T]]) -> T:
    raise NotImplementedError

reveal_type(takes_in_type_of_list(list[int]))  # revealed: int
```

This also works when passing in arguments that are subclasses of the parameter type.

```py
class Sub(list[int]): ...
class GenericSub(list[T]): ...

reveal_type(takes_in_list(Sub()))  # revealed: list[int]
reveal_type(takes_in_protocol(Sub()))  # revealed: int

reveal_type(takes_in_list(GenericSub[str]()))  # revealed: list[str]
reveal_type(takes_in_protocol(GenericSub[str]()))  # revealed: str

reveal_type(takes_in_type_of_list(Sub))  # revealed: int
reveal_type(takes_in_type_of_list(GenericSub[str]))  # revealed: str

class ExplicitSub(ExplicitlyImplements[int]): ...
class ExplicitGenericSub(ExplicitlyImplements[T]): ...

reveal_type(takes_in_protocol(ExplicitSub()))  # revealed: int
reveal_type(takes_in_protocol(ExplicitGenericSub[str]()))  # revealed: str
```

An overload is not a match if it requires a type-variable solution that violates the declared bound.
Here, the first overload would require `T_str` to be `int`, which does not satisfy the bound `str`,
so the second overload is selected.

```py
from collections.abc import Iterable
from typing import TypeVar, overload

T_str = TypeVar("T_str", bound=str)

@overload
def pick(x: Iterable[T_str]) -> T_str: ...
@overload
def pick(x: Iterable[int]) -> bool: ...
def pick(x: object) -> str | bool:
    raise NotImplementedError

reveal_type(pick([1]))  # revealed: bool
```

## Inferring generic typed-dictionary parameters

A type variable that appears only inside a typed dictionary still makes the function generic, so
specialized typed dictionaries can be passed to it.

```py
from typing import Generic, TypeVar, TypedDict

T = TypeVar("T")

class Item(TypedDict, Generic[T]):
    value: T

def accept(value: Item[T]) -> None: ...

item: Item[int] = {"value": 1}

reveal_type(accept)  # revealed: def accept[T](value: Item[T]) -> None
accept(item)
```

The field type also determines the return type of a generic call.

```py
def get_value(item: Item[T]) -> T:
    return item["value"]

reveal_type(get_value(item))  # revealed: int
```

## Inferring a class-object parameter through a generic factory

A factory can infer its type arguments from a specialized subclass of its class-object parameter.

```py
from typing import Generic, TypeVar

T = TypeVar("T")
U = TypeVar("U")

class Base(Generic[T, U]): ...
class Specialized(Base[int, str]): ...

def create(cls: type[Base[T, U]]) -> tuple[T, U]:
    raise NotImplementedError

reveal_type(create(Specialized))  # revealed: tuple[int, str]
```

## Inferring a class-object parameter through a generic method

A method can likewise infer a type argument from the specialized bases of its class-object
parameter.

```py
from typing import Generic, TypeVar

T = TypeVar("T")

class Option(Generic[T]): ...
class StringOption(Option[str]): ...

class Options:
    def get_value_for(self, option: type[Option[T]]) -> T:
        raise NotImplementedError

reveal_type(Options().get_value_for(StringOption))  # revealed: str
```

## Inferring a class-object parameter in a contravariant position

A class-object parameter inside a contravariant generic places an upper bound on its inferred type
argument. A more specific witness should determine the result, including when the type variable has
its own declared upper bound.

```py
from typing import Generic, TypeVar

T = TypeVar("T")
StrT = TypeVar("StrT", bound=str)
T_co = TypeVar("T_co", covariant=True)
T_contra = TypeVar("T_contra", contravariant=True)

class Covariant(Generic[T_co]): ...
class Sink(Generic[T_contra]): ...

def infer(sink: Sink[type[Covariant[T]]], witness: T) -> T:
    return witness

def infer_bounded(sink: Sink[type[Covariant[StrT]]], witness: StrT) -> StrT:
    return witness

def _(sink: Sink[type[Covariant[object]]]) -> None:
    reveal_type(infer(sink, 1))  # revealed: Literal[1]
    reveal_type(infer_bounded(sink, "ok"))  # revealed: Literal["ok"]
```

## Inferring a class-object parameter for a final generic class

A final generic class has no subclasses, so its class-object parameter is an exact generic alias.
Its type arguments should still participate in inference.

```py
from typing import Generic, TypeVar, final

T = TypeVar("T")

@final
class Final(Generic[T]): ...

def infer(cls: type[Final[T]]) -> T:
    raise NotImplementedError

reveal_type(infer(Final[int]))  # revealed: int
```

## Inferring tuple parameter types

```toml
[environment]
python-version = "3.12"
```

```py
from typing import TypeVar

T = TypeVar("T")

def takes_mixed_tuple_suffix(x: tuple[int, bytes, *tuple[str, ...], T, int]) -> T:
    return x[-2]

def takes_mixed_tuple_prefix(x: tuple[int, T, *tuple[str, ...], bool, int]) -> T:
    return x[1]

def _(x: tuple[int, bytes, *tuple[str, ...], bool, int]):
    reveal_type(takes_mixed_tuple_suffix(x))  # revealed: bool
    reveal_type(takes_mixed_tuple_prefix(x))  # revealed: bytes

reveal_type(takes_mixed_tuple_suffix((1, b"foo", "bar", "baz", True, 42)))  # revealed: Literal[True]
reveal_type(takes_mixed_tuple_prefix((1, b"foo", "bar", "baz", True, 42)))  # revealed: Literal[b"foo"]

def takes_fixed_tuple(x: tuple[T, int]) -> T:
    return x[0]

def _(x: tuple[str, int]):
    reveal_type(takes_fixed_tuple(x))  # revealed: str

reveal_type(takes_fixed_tuple((True, 42)))  # revealed: Literal[True]

def takes_homogeneous_tuple(x: tuple[T, ...]) -> T:
    return x[0]

def _(x: tuple[str, int], y: tuple[bool, ...], z: tuple[int, str, *tuple[range, ...], bytes]):
    reveal_type(takes_homogeneous_tuple(x))  # revealed: str | int
    reveal_type(takes_homogeneous_tuple(y))  # revealed: bool
    reveal_type(takes_homogeneous_tuple(z))  # revealed: int | str | range | bytes

reveal_type(takes_homogeneous_tuple((42,)))  # revealed: Literal[42]
reveal_type(takes_homogeneous_tuple((42, 43)))  # revealed: Literal[42, 43]
```

## Inferring tuple parameter types from unions

```toml
[environment]
python-version = "3.11"
```

Every member of a union argument contributes to the inferred element type of a homogeneous tuple
parameter. Different tuple lengths do not prevent inference, and an empty tuple contributes no
element types.

```py
from typing import TypeVar

class A: ...
class B: ...
class C: ...
class D: ...

T = TypeVar("T")

def elements(values: tuple[T, ...]) -> tuple[T, ...]:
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
U = TypeVar("U")

def swap(values: tuple[U, T]) -> tuple[T, U]:
    return values[1], values[0]

def _(pairs: tuple[A, B] | tuple[C, D]):
    reveal_type(swap(pairs))  # revealed: tuple[B | D, A | C]

def tail(values: tuple[A, *tuple[T, ...]]) -> tuple[T, ...]:
    return values[1:]

def _(tails: tuple[A, B] | tuple[A, C, C]):
    reveal_type(tail(tails))  # revealed: tuple[B | C, ...]
```

## Inferring a bound typevar

```py
from typing import TypeVar

T = TypeVar("T", bound=int)

def f(x: T) -> T:
    return x

reveal_type(f(1))  # revealed: Literal[1]
reveal_type(f(True))  # revealed: Literal[True]
# snapshot: invalid-argument-type
reveal_type(f("string"))  # revealed: Unknown
```

```snapshot
error[invalid-argument-type]: Argument to function `f` is incorrect
  --> src/mdtest_snippet.py:11:15
   |
11 | reveal_type(f("string"))  # revealed: Unknown
   |               ^^^^^^^^ Argument type `Literal["string"]` does not satisfy upper bound `int` of type variable `T`
info: Type variable defined here
 --> src/mdtest_snippet.py:3:1
  |
3 | T = TypeVar("T", bound=int)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

A bound can also be a union of protocols. If inference produces a union for the type variable, each
member must satisfy at least one protocol in the bound. `int` supports ordering, but `None` does
not, so `None | int` is invalid.

```py
from collections.abc import Iterable
from typing import Any, Protocol, TypeVar

class SupportsLT(Protocol):
    def __lt__(self, other: Any, /) -> object: ...

class SupportsGT(Protocol):
    def __gt__(self, other: Any, /) -> object: ...

ComparableT = TypeVar("ComparableT", bound=SupportsLT | SupportsGT)

def consume_comparable(values: Iterable[ComparableT]) -> None: ...

consume_comparable([None, 2])  # error: [invalid-argument-type]
```

## Widening a lower bound to a hashable type

The first tuple element can contribute `object` as a lower bound for `T`. Its union with the second
element's `list[Any]` is `object`, which satisfies the `Hashable` bound.

```py
from collections.abc import Callable, Hashable
from typing import Any, TypeVar

T = TypeVar("T", bound=Hashable)

def consume(callback: Callable[[], tuple[tuple[T] | T, T]]) -> T:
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
from typing import Any, TypeVar

T = TypeVar("T", bound=str)
S = TypeVar("S")
BoundedS = TypeVar("BoundedS", bound=str)

def box(value: T) -> list[T]:
    return [value]

def unrestricted(value: S) -> None:
    # error: [invalid-argument-type] "Argument type `S@unrestricted` does not satisfy upper bound `str` of type variable `T`"
    box(value)

def bounded(value: BoundedS) -> None:
    reveal_type(box(value))  # revealed: list[BoundedS@bounded]

def contextual(value: str, existing: S) -> list[S]:
    return box(value)  # error: [invalid-explicit-return]

def compatible_context(value: BoundedS) -> list[BoundedS]:
    return box(value)  # ok

def gradual_context(value: Any) -> list[S]:
    return box(value)  # ok

def box_callable(value: Callable[[], T]) -> list[T]:
    return [value()]

def invalid_argument_with_context(value: Callable[[], S]) -> list[str]:
    return box_callable(value)  # error: [invalid-argument-type]
```

`consume` expects to read a `str` from `source.value`. We can't assume a compatible specialization
of `Source[T]`: a caller of `wrapper` could pass a `Source[object]` whose `value` is `42`.

```py
from typing import Protocol, TypeVar

Element = TypeVar("Element")

class Source(Protocol[Element]):
    value: Element

SourceT = TypeVar("SourceT", bound=Source[object])
Text = TypeVar("Text", bound=str)

def consume(source: Source[Text]) -> str:
    return source.value

def wrapper(source: SourceT) -> None:
    consume(source)  # error: [invalid-argument-type]
```

## Preserving the caller's type variable with an aliased union bound

The invariant list and the callback's input and output both require `T` to match `U`. Every
specialization of `U` satisfies the shared `Scalar` bound.

```py
from collections.abc import Callable
from typing import TypeVar
from typing_extensions import TypeAliasType

Scalar = TypeAliasType("Scalar", int | str)
T = TypeVar("T", bound=Scalar)
U = TypeVar("U", bound=Scalar)

def first(items: list[T] | None) -> T | None:
    return items[0] if items is not None and items else None

def apply(fn: Callable[[T], T], value: T) -> T:
    return fn(value)

def forward(items: list[U], fn: Callable[[U], U], value: U) -> None:
    reveal_type(first(items))  # revealed: U@forward | None
    reveal_type(apply(fn, value))  # revealed: U@forward
```

## Preserving an argument through a gradual upper bound

In the call on the last line of this example, we should infer `list[T]`, not substitute `Any` for
`T` (due to the `list[Any]` upper bound) and infer `list[Any]`:

```py
from typing import Any, TypeVar

L = TypeVar("L", bound=list[Any])
T = TypeVar("T")

def keep(items: L) -> L:
    return items

def forward(items: list[T]) -> list[T]:
    return reveal_type(keep(items))  # revealed: list[T@forward]
```

## Matching a narrowed type variable against union arms

After narrowing, `list[T]` fixes `T` to `Choices`, even with an extra type-variable arm. Testing for
overlap with `Mixed[S, T]` can exhaust the budget by partitioning the literals between `S` and `T`.

```py
from typing import Literal, TypeVar
from typing_extensions import assert_type

Choices = Literal[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]
S = TypeVar("S")
T = TypeVar("T")
U = TypeVar("U", bound=list[Choices] | None)
V = TypeVar("V", bound=str)

class Mixed(list[S | T]): ...

def infer(x: list[T] | Mixed[S, T]) -> T:
    raise NotImplementedError

def infer_with_extra(x: list[T] | Mixed[S, T] | V) -> T:
    raise NotImplementedError

def infer_reversed(x: Mixed[S, T] | list[T] | V) -> T:
    raise NotImplementedError

def check(x: U):
    if x is not None:
        assert_type(infer(x), Choices)
        assert_type(infer_with_extra(x), Choices)
        assert_type(infer_reversed(x), Choices)
```

If no arm overlaps the narrowed argument, both bound violations should still be reported.

```py
W = TypeVar("W", bound=bytes)
X = TypeVar("X", bound=Choices | None)

def reject(x: V | W | None) -> None: ...
def check_disjoint(x: X):
    if x is not None:
        # error: [invalid-argument-type] "does not satisfy upper bound `str`"
        # error: [invalid-argument-type] "does not satisfy upper bound `bytes`"
        reject(x)
```

## Inferring a bound from a narrowed protocol

Narrowing to `Text` supplies a `str` return type that satisfies the bound, even when the original
`Source[S]` does not.

```py
from typing import Protocol, TypeVar

S = TypeVar("S")
T = TypeVar("T", bound=str)
SourceT = TypeVar("SourceT", covariant=True)

class Source(Protocol[SourceT]):
    def get(self) -> SourceT: ...

class Text:
    def get(self) -> str:
        return ""

def require_text(value: Source[T]) -> T:
    return value.get()

def narrowed(value: Source[S]) -> None:
    if isinstance(value, Text):
        reveal_type(require_text(value))  # revealed: str
```

## Inferring a constrained typevar

```py
from typing import TypeVar

T = TypeVar("T", int, None)

def f(x: T) -> T:
    return x

reveal_type(f(1))  # revealed: int
reveal_type(f(True))  # revealed: int
reveal_type(f(None))  # revealed: None
# snapshot: invalid-argument-type
reveal_type(f("string"))  # revealed: Unknown
```

```snapshot
error[invalid-argument-type]: Argument to function `f` is incorrect
  --> src/mdtest_snippet.py:12:15
   |
12 | reveal_type(f("string"))  # revealed: Unknown
   |               ^^^^^^^^ Expected `T@f`, found `Literal["string"]`
info: Inferred lower bound `Literal["string"]` does not satisfy constraints (`int`, `None`) of type variable `T`
info: Parameter declared here
 --> src/mdtest_snippet.py:5:7
  |
5 | def f(x: T) -> T:
  |       ^^^^
info: Type variable defined here
 --> src/mdtest_snippet.py:3:1
  |
3 | T = TypeVar("T", int, None)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Inferring a constrained typevar from a covariant container

The element type of a covariant container contributes to the inferred type variable. Here, `bytes`
does not fit either constraint, so the `Sequence[bytes]` argument is rejected.

```py
from typing import Sequence, TypeVar

T = TypeVar("T", int, str)

def constrained(values: Sequence[T]) -> None: ...
def f(values: Sequence[bytes]) -> None:
    # snapshot: invalid-argument-type
    constrained(values)
```

```snapshot
error[invalid-argument-type]: Argument to function `constrained` is incorrect
 --> src/mdtest_snippet.py:8:17
  |
8 |     constrained(values)
  |                 ^^^^^^ Expected `Sequence[T@constrained]`, found `Sequence[bytes]`
info: Inferred lower bound `bytes` does not satisfy constraints (`int`, `str`) of type variable `T`
info: Parameter declared here
 --> src/mdtest_snippet.py:5:17
  |
5 | def constrained(values: Sequence[T]) -> None: ...
  |                 ^^^^^^^^^^^^^^^^^^^
info: Type variable defined here
 --> src/mdtest_snippet.py:3:1
  |
3 | T = TypeVar("T", int, str)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Constrained type variables in bound method receivers

The argument to `list.extend` must be valid for every possible element type of the receiver.

```py
from typing import TypeVar

T = TypeVar("T", int, str)

def extend(values: list[T], other: list[T]) -> None:
    values.extend(other)

    # error: [invalid-argument-type] "Expected `Iterable[T@extend]`, found `list[int]`"
    values.extend([1])
```

## Passing bound methods with a specialized receiver

A method restricted to `Box[int]` is a valid callback when the receiver has that specialization. A
caller with a `Box[T]` cannot assume its element type is `int`.

```py
from collections.abc import Callable
from typing import Generic, TypeVar

T = TypeVar("T")

class Box(Generic[T]):
    value: T

    def get_int(self: "Box[int]") -> int:
        return self.value

def invoke(callback: Callable[[], T]) -> T:
    return callback()

def forward(box: Box[T], ints: Box[int]) -> None:
    invoke(box.get_int)  # error: [invalid-argument-type]
    reveal_type(invoke(ints.get_int))  # revealed: int
```

## Generic callbacks in bound method calls

A callback registered for an arbitrary `T` must return that `T` for every input. The identity
function returns its input, which can be any `object`, so it is not a valid callback here.

```py
from collections.abc import Callable
from typing import TypeVar

V = TypeVar("V")
T = TypeVar("T")

def identity(value: V) -> V:
    return value

def register(callbacks: list[Callable[[object], T]], callback: Callable[[object], T]) -> None:
    callbacks.append(callback)  # ok
    # TODO: should report invalid-argument-type (https://github.com/astral-sh/ty/issues/3114)
    callbacks.append(identity)
```

When a dictionary lookup uses `identity` as its default, it can return either kind of callback.

```py
Callback = Callable[[object], T]

def lookup(callbacks: dict[str, Callback[T]]) -> None:
    # TODO: The result should be a union of the stored callback type and the type of `identity`.
    reveal_type(callbacks.get("key", identity))  # revealed: (object, /) -> T@lookup
```

## Inferring a constrained typevar from a callback parameter

A callback must accept every value of at least one declared constraint. A callback accepting only
`bool` is too narrow for both `int` and `str`, even though `bool` is a subtype of `int`.

```py
from typing import Callable, TypeVar

T = TypeVar("T", int, str)

def constrained(consumer: Callable[[T], None]) -> T:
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
  --> src/mdtest_snippet.py:15:25
   |
15 | reveal_type(constrained(accepts_bool))  # revealed: Unknown
   |                         ^^^^^^^^^^^^ Expected `(T@constrained, /) -> None`, found `def accepts_bool(value: bool) -> None`
info: No allowed specialization of `T` satisfies the inferred upper bound `bool`
info: Parameter declared here
 --> src/mdtest_snippet.py:5:17
  |
5 | def constrained(consumer: Callable[[T], None]) -> T:
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
info: Type variable defined here
 --> src/mdtest_snippet.py:3:1
  |
3 | T = TypeVar("T", int, str)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Constrained callback factories

Binding `1` requires the callback returned by `factory` to accept `int`, so at least one argument to
`factory` must be an `int`.

```pyi
from typing import Callable, ParamSpec, TypeVar

P = ParamSpec("P")
T = TypeVar("T", int, str)
U = TypeVar("U", int, str, bytes)

def factory(x: U, y: T) -> Callable[[U | T], None]: ...
def bind(f: Callable[P, Callable[[T], None]], item: T) -> Callable[P, None]: ...
def bind_with_bytes(f: Callable[P, Callable[[U], None]], item: U) -> Callable[P, None]: ...

bind(factory, 1)("a", 1)  # ok
# TODO: Some constraint orders still allow two strings.
bind_with_bytes(factory, 1)("a", "b")  # error: [invalid-argument-type]
```

## Constrained callback results with a literal union

Even when several choices match, the result should be assignable to their union.

```pyi
from typing import Any, Callable, Literal, ParamSpec, TypeVar

Pair = tuple[int, Literal[0, 1, 2, 3, 4, 5, 6, 7]]
T = TypeVar("T", str, int, Pair)
P = ParamSpec("P")
A = TypeVar("A")
B = TypeVar("B")
C = TypeVar("C")

def pick(f: Callable[P, Callable[[T], None]]) -> Callable[P, T]: ...
def factory(x: A | B | C) -> Callable[[tuple[Any, A | B | C] | str | int], None]: ...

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
 --> src/definitions.py:6:27
  |
6 |     def constrained(self, consumer: Callable[[T], None]) -> None: ...
  |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
info: Type variable defined here
 --> src/definitions.py:3:1
  |
3 | T = TypeVar("T", int, str)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
```

`definitions.py`:

```py
from typing import Callable, TypeVar

T = TypeVar("T", int, str)

class Handler:
    def constrained(self, consumer: Callable[[T], None]) -> None: ...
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
 --> src/definitions.py:7:17
  |
7 | def constrained(producer: Callable[[], T]) -> None: ...
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^
info: Type variable defined here
 --> src/definitions.py:5:1
  |
5 | T = TypeVar("T", Value, int)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

`definitions.py`:

```py
from typing import Callable, TypeVar

class Value: ...

T = TypeVar("T", Value, int)

def constrained(producer: Callable[[], T]) -> None: ...
```

## Inferring a constrained typevar from a union of protocols

A union of text and binary writers requires one specialization that both writers accept. The
inferred upper bounds are `str` and `bytes`; neither allowed specialization satisfies both. Each
writer alone accepts one of the declared constraints.

```py
from typing import Protocol, TypeVar

T_contra = TypeVar("T_contra", contravariant=True)
T = TypeVar("T", str, bytes)

class Writer(Protocol[T_contra]):
    def write(self, value: T_contra) -> None: ...

def constrained(writer: Writer[T]) -> None: ...
def f(text: Writer[str], binary: Writer[bytes], either: Writer[str] | Writer[bytes]):
    constrained(text)  # ok
    constrained(binary)  # ok
    # snapshot: invalid-argument-type
    constrained(either)
```

```snapshot
error[invalid-argument-type]: Argument to function `constrained` is incorrect
  --> src/mdtest_snippet.py:14:17
   |
14 |     constrained(either)
   |                 ^^^^^^ Expected `Writer[T@constrained]`, found `Writer[str] | Writer[bytes]`
info: No allowed specialization of `T` satisfies all inferred upper bounds: `str`, `bytes`
info: Parameter declared here
 --> src/mdtest_snippet.py:9:17
  |
9 | def constrained(writer: Writer[T]) -> None: ...
  |                 ^^^^^^^^^^^^^^^^^
info: Type variable defined here
 --> src/mdtest_snippet.py:4:1
  |
4 | T = TypeVar("T", str, bytes)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Constraint diagnostics for unpacked parameters

When an unpacked tuple parameter accepts several arguments, a constraint error points to the
original parameter annotation even if a later tuple element causes the failure.

```toml
[environment]
python-version = "3.11"
```

```py
from typing import Protocol, TypeVar

T_contra = TypeVar("T_contra", contravariant=True)
T = TypeVar("T", str, bytes)

class Writer(Protocol[T_contra]):
    def write(self, value: T_contra) -> None: ...

def constrained(prefix: int, *writers: *tuple[Writer[T], Writer[T]]) -> None: ...
def f(text: Writer[str], either: Writer[str] | Writer[bytes]):
    # snapshot: invalid-argument-type
    constrained(0, text, either)
```

```snapshot
error[invalid-argument-type]: Argument to function `constrained` is incorrect
  --> src/mdtest_snippet.py:12:26
   |
12 |     constrained(0, text, either)
   |                          ^^^^^^ Expected `Writer[T@constrained]`, found `Writer[str] | Writer[bytes]`
info: No allowed specialization of `T` satisfies all inferred upper bounds: `str`, `bytes`
info: Parameter declared here
 --> src/mdtest_snippet.py:9:30
  |
9 | def constrained(prefix: int, *writers: *tuple[Writer[T], Writer[T]]) -> None: ...
  |                              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
info: Type variable defined here
 --> src/mdtest_snippet.py:4:1
  |
4 | T = TypeVar("T", str, bytes)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Constrained typevar inferred from both callback input and output

Both the callback's input and its output constrain `T`. For a callback from `bool` to `bool`, the
output fits the `int` constraint, but the input is too narrow. For a callback from `bytes` to
`bytes`, the output does not fit either constraint.

```py
from typing import Callable, TypeVar

T = TypeVar("T", int, str)

def constrained(callback: Callable[[T], T]) -> T:
    raise NotImplementedError

def bool_identity(value: bool) -> bool:
    return value

# snapshot: invalid-argument-type
reveal_type(constrained(bool_identity))  # revealed: Unknown
```

```snapshot
error[invalid-argument-type]: Argument to function `constrained` is incorrect
  --> src/mdtest_snippet.py:12:25
   |
12 | reveal_type(constrained(bool_identity))  # revealed: Unknown
   |                         ^^^^^^^^^^^^^ Expected `(T@constrained, /) -> T@constrained`, found `def bool_identity(value: bool) -> bool`
info: No allowed specialization of `T` satisfies the inferred upper bound `bool`
info: Parameter declared here
 --> src/mdtest_snippet.py:5:17
  |
5 | def constrained(callback: Callable[[T], T]) -> T:
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^
info: Type variable defined here
 --> src/mdtest_snippet.py:3:1
  |
3 | T = TypeVar("T", int, str)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
def bytes_identity(value: bytes) -> bytes:
    return value

# snapshot: invalid-argument-type
reveal_type(constrained(bytes_identity))  # revealed: Unknown
```

```snapshot
error[invalid-argument-type]: Argument to function `constrained` is incorrect
  --> src/mdtest_snippet.py:17:25
   |
17 | reveal_type(constrained(bytes_identity))  # revealed: Unknown
   |                         ^^^^^^^^^^^^^^ Expected `(T@constrained, /) -> T@constrained`, found `def bytes_identity(value: bytes) -> bytes`
info: Inferred lower bound `bytes` does not satisfy constraints (`int`, `str`) of type variable `T`
info: Parameter declared here
 --> src/mdtest_snippet.py:5:17
  |
5 | def constrained(callback: Callable[[T], T]) -> T:
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^
info: Type variable defined here
 --> src/mdtest_snippet.py:3:1
  |
3 | T = TypeVar("T", int, str)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Inferring a constrained typevar through alternative callback types

The callback accepts a consumer of either `bytes` or `float`. Neither alternative matches the
declared constraints of `T`, so the call is rejected.

```py
from typing import Callable, TypeVar

T = TypeVar("T", int, str)

def constrained(callback: Callable[[Callable[[T], None]], None]) -> None: ...
def accepts_both(consumer: Callable[[bytes], None] | Callable[[float], None]) -> None: ...

# snapshot: invalid-argument-type
constrained(accepts_both)
```

```snapshot
error[invalid-argument-type]: Argument to function `constrained` is incorrect
 --> src/mdtest_snippet.py:9:13
  |
9 | constrained(accepts_both)
  |             ^^^^^^^^^^^^ Expected `((T@constrained, /) -> None, /) -> None`, found `def accepts_both(consumer: ((bytes, /) -> None) | ((float, /) -> None)) -> None`
info: Inferred lower bound `bytes` does not satisfy constraints (`int`, `str`) of type variable `T`
info: Parameter declared here
 --> src/mdtest_snippet.py:5:17
  |
5 | def constrained(callback: Callable[[Callable[[T], None]], None]) -> None: ...
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
info: Type variable defined here
 --> src/mdtest_snippet.py:3:1
  |
3 | T = TypeVar("T", int, str)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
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
  --> src/mdtest_snippet.py:13:13
   |
13 | constrained(accepts_overlapping)
   |             ^^^^^^^^^^^^^^^^^^^ Expected `((T@constrained, /) -> None, /) -> None`, found `def accepts_overlapping(consumer: ((int | bytes, /) -> None) | ((float, /) -> None)) -> None`
info: Inferred lower bound `int | bytes` does not satisfy constraints (`int`, `str`) of type variable `T`
info: Parameter declared here
 --> src/mdtest_snippet.py:5:17
  |
5 | def constrained(callback: Callable[[Callable[[T], None]], None]) -> None: ...
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
info: Type variable defined here
 --> src/mdtest_snippet.py:3:1
  |
3 | T = TypeVar("T", int, str)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## No common specialization for lower and upper bounds

A callback from `int` to `int` requires `int <= T <= int`. Of the declared constraints
`(object, bool)`, `object` satisfies the lower bound and `bool` satisfies the upper bound, but
neither satisfies both. The failure cannot be attributed to either bound alone.

```py
from typing import Callable, TypeVar

T = TypeVar("T", object, bool)

def constrained(callback: Callable[[T], T]) -> T:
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
from typing import TypeVar

T = TypeVar("T", int, str)

def f(x: T, y: T) -> T:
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
  --> src/mdtest_snippet.py:12:17
   |
12 |     reveal_type(f(x, y))  # revealed: int | str
   |                 ^^^^^^^ Inferred lower bound `int | str` does not satisfy constraints (`int`, `str`) of type variable `T`
info: Type variable defined here
 --> src/mdtest_snippet.py:3:1
  |
3 | T = TypeVar("T", int, str)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
```

The same applies when the type variable is inferred through a covariant wrapper:

```py
from typing import Generic

T_co = TypeVar("T_co", covariant=True)

class Covariant(Generic[T_co]):
    def get(self) -> T_co:
        raise NotImplementedError

def combine(box: Covariant[T], value: T) -> T:
    return value

def _(box: Covariant[int], value: str) -> None:
    # error: [invalid-argument-type]
    reveal_type(combine(box, value))  # revealed: int | str
```

Or through a type alias:

```py
Alias = Covariant[T_co]

def combine_alias(box: Alias[T], value: T) -> T:
    return value

def _(box: Covariant[int], value: str) -> None:
    # error: [invalid-argument-type]
    reveal_type(combine_alias(box, value))  # revealed: int | str
```

If arguments disagree on the constraints of multiple type variables, a diagnostic for each
unsatisfied constraint will be reported:

```py
U = TypeVar("U", bytes, float)

def g(a: T, b: T, c: U, d: U) -> None:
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
from typing import TypeVar

T = TypeVar("T", int, str)

def f(x: list[T], y: list[T]) -> T:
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
U = TypeVar("U")

def g(x: T, y: T, a: list[U], b: list[U]) -> T:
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
from typing import Any, TypeVar

T = TypeVar("T", bound=list[Any])
U = TypeVar("U")

def consume(producer: Callable[[], tuple[list[T], U | tuple[U], T]]) -> None: ...
def check(callback: Callable[[], tuple[list[Any], tuple[str], int]]) -> None:
    # error: [invalid-argument-type] "Argument type `Any | int` does not satisfy upper bound `list[Any]` of type variable `T`"
    consume(callback)
```

## Diagnostic recovery reports the shared lower bound

Matching the first element against `T | tuple[T]` contributes either `tuple[str]` or `str`. The
diagnostic reports the `int` from the second element, which violates the bound in both cases.

```py
from collections.abc import Callable
from typing import Any, TypeVar

T = TypeVar("T", bound=list[Any])

def consume(callback: Callable[[], tuple[T | tuple[T], T]]) -> None: ...
def check(callback: Callable[[], tuple[tuple[str], int]]) -> None:
    # error: [invalid-argument-type] "Argument type `int` does not satisfy upper bound `list[Any]` of type variable `T`"
    consume(callback)
```

## Diagnostic recovery preserves independent type-variable evidence

Both choices for the middle element violate `T`'s bound once the last `int` is included. The
diagnostic identifies the violation in the first tuple element, where `U` is inferred as `bytes`.

```py
from collections.abc import Callable
from typing import Any, TypeVar

T = TypeVar("T", bound=list[Any])
U = TypeVar("U", bound=list[Any])

def consume(producer: Callable[[], tuple[U, T | tuple[T], T]]) -> None: ...
def check(callback: Callable[[], tuple[bytes, tuple[str], int]]) -> None:
    # error: [invalid-argument-type] "Argument type `bytes` does not satisfy upper bound `list[Any]` of type variable `U`"
    consume(callback)
```

## Diagnostic recovery with outer typevars

If a failed argument relation involves an outer bounded type variable, we report the incompatible
argument without reporting the outer type variable as unsatisfiable:

```py
from typing import Callable, TypeAlias, TypeVar

T = TypeVar("T")
U = TypeVar("U", bound=int)
Nested: TypeAlias = "list[Nested[T]]"

def f(callback: Callable[[T], None], value: T) -> None:
    pass

def outer(value: list[U], callback: Callable[[Nested[U]], None]) -> None:
    # error: [invalid-argument-type] "Expected `(Nested[U@outer] | list[U@outer], /) -> None`, found `(Nested[U@outer], /) -> None`"
    f(callback, value)
```

## Overload selection with conflicting constrained arguments

An overload arm which does not satisfy the bounds of a constrained type variable should not be
chosen through a recovery specialization:

```py
from typing import Literal, TypeVar, overload

T = TypeVar("T", int, str)

@overload
def f(x: T, y: T) -> Literal[True]: ...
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
from typing import Callable, TypeVar, overload

T = TypeVar("T", int, str, bytes)

@overload
def source(value: int) -> int: ...
@overload
def source(value: bytes) -> bytes: ...
def source(value: int | bytes) -> int | bytes:
    return value

def f(callback: Callable[..., T], value: T) -> T:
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
U = TypeVar("U", int, str)
V = TypeVar("V", int, str)

@overload
def source_pair(value: int) -> tuple[int, str]: ...
@overload
def source_pair(value: str) -> tuple[str, int]: ...
def source_pair(value: int | str) -> tuple[int, str] | tuple[str, int]:
    raise NotImplementedError

def g(callback: Callable[..., tuple[U, V]], x: U, y: V) -> None:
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
from typing import TypeVar

T = TypeVar("T", bound=int)

def good_param(x: T) -> None:
    reveal_type(x)  # revealed: T@good_param
```

If the function is annotated as returning the typevar, this means that the upper bound is _not_
assignable to that typevar, since return types are contravariant. In `bad`, we can infer that
`x + 1` has type `int`. But `T` might be instantiated with a narrower type than `int`, and so the
return value is not guaranteed to be compatible for all `T: int`.

```py
def good_return(x: T) -> T:
    return x

def bad_return(x: T) -> T:
    # error: [invalid-explicit-return] "Return type does not match returned value: expected `T@bad_return`, found `int`"
    return x + 1
```

## Using float as an upper bound

An upper bound of `float` is internally treated as if the bound would be `float | int`. Normal
arithmetic operations are available on that type:

```py
from typing_extensions import TypeVar

T = TypeVar("T", bound=float)

def f(value: T):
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
from typing import Protocol, TypeVar

T = TypeVar("T")

class Ring(Protocol):
    def __mul__(self: T, other: T, /) -> T: ...
    def __add__(self: T, other: T, /) -> T: ...

R = TypeVar("R", bound=Ring)

def dot(left: list[R], right: list[R], start: R) -> R:
    reveal_type(mul(start, start))  # revealed: R@dot
    result = sum(map(mul, left, right), start)
    reveal_type(result)  # revealed: R@dot
    return result
```

An alias for a nominal bound also preserves the receiver type, even when the protocol parameter is
optional. The bound still restricts the other operand to `int`.

```py
from _typeshed import SupportsMul
from typing_extensions import TypeAliasType

class Scalable:
    def __mul__(self: T, factor: int, /) -> T:
        return self

ScalableAlias = TypeAliasType("ScalableAlias", Scalable)
S = TypeVar("S", bound=ScalableAlias)

def twice(value: SupportsMul[int, T] | None) -> T:
    assert value is not None
    return value * 2

def scale(value: S) -> S:
    mul(value, "bad")  # error: [no-matching-overload]
    reveal_type(twice(value))  # revealed: S@scale
    return mul(value, 2)
```

## Unary operators on bounded type variables

When a unary method returns `Self`, the operator preserves the operand's type variable.

```py
from typing import TypeVar
from typing_extensions import Self, assert_type

class Number:
    def __neg__(self) -> Self:
        return self

    __pos__ = __neg__
    __invert__ = __neg__

T = TypeVar("T", bound=Number)

def check(value: T):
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

U = TypeVar("U", bound=Number | Other)

def negate(value: U) -> U:
    # TODO: Since U is bounded by Number | Other, the revealed union could simplify to U@negate.
    return reveal_type(-value)  # revealed: (U@negate & Number) | (U@negate & Other)
```

## Unary operators on intersection bounds

The result of a unary operator must satisfy the return type of each implementation on the bound. A
method returning `Self` preserves the original type variable.

```py
from typing import TypeVar
from typing_extensions import Self, assert_type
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

T = TypeVar("T", bound=Intersection[Left, Right])

def check(value: T):
    assert_type(-value, int)
    assert_type(+value, T)
```

If a component has several possible implementations, its return type is their union.

```py
from typing import Callable, ClassVar

class Alternative:
    __neg__: ClassVar[Callable[[], int] | Callable[[], str]]

U = TypeVar("U", bound=Intersection[Left, Alternative])

def check_alternatives(value: U):
    assert_type(-value, int | str)
```

## Unary operators on literal bounds

An integer literal bound determines the exact value of each unary operation.

```py
from typing import Literal, TypeVar

T = TypeVar("T", bound=Literal[3])

def check(value: T):
    reveal_type(+value)  # revealed: Literal[3]
    reveal_type(-value)  # revealed: Literal[-3]
    reveal_type(~value)  # revealed: Literal[-4]
```

## All occurrences of the same typevar have the same type

If a typevar appears multiple times in a function signature, all occurrences have the same type.

```py
from typing import TypeVar

T = TypeVar("T")
S = TypeVar("S")

def different_types(cond: bool, t: T, s: S) -> T:
    if cond:
        return t
    else:
        # error: [invalid-explicit-return] "Return type does not match returned value: expected `T@different_types`, found `S@different_types`"
        return s

def same_types(cond: bool, t1: T, t2: T) -> T:
    if cond:
        return t1
    else:
        return t2
```

## All occurrences of the same constrained typevar have the same type

The above is true even when the typevars are constrained. Here, both `int` and `str` have `__add__`
methods that are compatible with the return type, so the `return` expression is always well-typed:

```py
from typing import TypeVar

T = TypeVar("T", int, str)

def same_constrained_types(t1: T, t2: T) -> T:
    return t1 + t2

S = TypeVar("S", int, float)

def chained_constrained_types(t1: S, t2: S, t3: S) -> S:
    return (t1 + t2) * t3

def typevar_times_literal(t: S) -> S:
    return t * 2

def literal_times_typevar(t: S) -> S:
    return 2 * t

def negate_typevar(t: S) -> S:
    return -t

def positive_typevar(t: S) -> S:
    return +t
```

Narrowing should preserve the constrained typevar identity so the narrowed value remains assignable
to the function's return type:

```py
from typing import TypeVar

class P: ...
class Q: ...

NarrowedT = TypeVar("NarrowedT", P, Q)

def return_narrowed_typevar(x: NarrowedT) -> NarrowedT:
    if isinstance(x, P):
        return x
    return x
```

Unary operations that are not supported by all constraints should error:

```py
from typing import TypeVar

U = TypeVar("U", int, float)

def invert_typevar(t: U) -> int:
    # error: [unsupported-operator] "Unary operator `~` is not supported for object of type `U@invert_typevar`"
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
from typing import Literal, TypedDict, TypeVar

T = TypeVar("T", Literal[0], Literal[2])

def equal_values(value: Literal[False, 2], other: T):
    if value == other:
        reveal_type(value)  # revealed: Literal[False, 2]
```

Both tuple tags can match one of the type variable's constraints, so equality preserves both tuples.
The same applies when an inequality comparison is false:

```py
def equal_tuple_tags(value: tuple[Literal[False], str] | tuple[Literal[2], int], other: T):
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

def equal_dictionary_tags(value: FalseTag | TwoTag, other: T):
    if value["tag"] == other:
        reveal_type(value)  # revealed: FalseTag | TwoTag
        value["two_only"]  # error: [invalid-typed-dict-key] "Unknown key "two_only" for TypedDict `FalseTag`"
```

## Constraints containing `Any`

A heterogeneous collection can infer a union of tuple types. If every member of that union is
compatible with `tuple[Any, ...]`, a constrained type variable can use that constraint.

```py
from collections.abc import Callable, Iterable
from typing import Any, TypeVar

Row = TypeVar("Row", list[Any], tuple[Any, ...])

class Dense: ...
class Sparse: ...

def consume(rows: Iterable[Row]) -> Row:
    raise NotImplementedError

reveal_type(consume([(1.0, Dense()), (0.0, Sparse())]))  # revealed: tuple[Any, ...]

def callback(row: tuple[int, ...]) -> None: ...
def consume_callback(callback: Callable[[Row], None]) -> Row:
    raise NotImplementedError

reveal_type(consume_callback(callback))  # revealed: tuple[Any, ...]
```

## Gradual invariant protocol members

When the same inferred type variable appears in multiple invariant protocol members, fully static
member types must agree on one exact specialization. Gradual members remain conservative
alternatives because their equality cannot justify a transitive sequent proof.

```py
from typing import Any, Generic, Protocol, TypeVar

T = TypeVar("T")
U = TypeVar("U")

class Pair(Protocol[T]):
    first: T
    second: T

class GradualPair(Generic[U]):
    first: tuple[U, Any]
    second: tuple[U, int]

def infer_pair(value: Pair[T]) -> T:
    raise NotImplementedError

def check_pair(value: GradualPair[U]) -> None:
    # TODO: error: [invalid-argument-type] "Argument to function `infer_pair` is incorrect"
    reveal_type(infer_pair(value))  # revealed: tuple[U@check_pair, Any] | tuple[U@check_pair, int]
```

## Prefer specific compatible constraints over gradual constraints

A gradual constraint can be compatible with a concrete argument and a more specific declared
constraint. We prefer the more specific constraint regardless of declaration order.

```py
from typing import Any, TypeVar

class Row(tuple[Any, ...]):
    def asDict(self) -> dict[str, Any]:
        raise NotImplementedError

GradualFirst = TypeVar("GradualFirst", list[Any], tuple[Any, ...], Row)
RowFirst = TypeVar("RowFirst", Row, tuple[Any, ...], list[Any])
AnyFirst = TypeVar("AnyFirst", Any, int)
IntFirst = TypeVar("IntFirst", int, Any)

def gradual_first(row: GradualFirst) -> GradualFirst:
    return row

def row_first(row: RowFirst) -> RowFirst:
    return row

def any_first(value: AnyFirst) -> AnyFirst:
    return value

def int_first(value: IntFirst) -> IntFirst:
    return value

gradual = gradual_first(Row())
reveal_type(gradual)  # revealed: Row
gradual.asDict()

specific = row_first(Row())
reveal_type(specific)  # revealed: Row
specific.asDict()

reveal_type(any_first(1))  # revealed: int
reveal_type(int_first(1))  # revealed: int
```

## Fixed-length starred parameters on generic methods

```py
from typing import TypeVar

T = TypeVar("T")

class Base:
    def run(self, value: T, *args: *tuple[int, str]) -> None: ...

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
from typing import TypeVar
from overloaded import freeze

T = TypeVar("T", bound=str | bytearray)

def good(x: T) -> tuple[T, str | bytes]:
    reveal_type(freeze(x))  # revealed: str | bytes
    return x, freeze(x)  # ok

def bad(x: T) -> T:
    # error: [invalid-explicit-return] "expected `T@bad`, found `str | bytes`"
    return freeze(x)

U = TypeVar("U", bound=str | int)

def unsupported(x: U) -> None:
    freeze(x)  # error: [no-matching-overload]
```

## Union bounds after alias expansion and narrowing

A union alias inside a bound and a bounded type variable inside a union can both contribute
alternatives. If the argument has been narrowed, only the remaining alternatives need to match.

```py
from typing import TypeVar, overload
from typing_extensions import TypeAliasType

@overload
def size(x: str) -> int: ...
@overload
def size(x: bytes) -> int: ...
@overload
def size(x: None) -> int: ...
def size(x):
    return 0 if x is None else len(x)

Text = TypeAliasType("Text", str | bytes)
T = TypeVar("T", bound=Text | None)
U = TypeVar("U", bound=Text)
V = TypeVar("V", bound=str | bytes | int)

def nested(x: T) -> None:
    reveal_type(size(x))  # revealed: int

def mixed(x: U | None) -> None:
    reveal_type(size(x))  # revealed: int

def narrowed(x: V) -> None:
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
from typing import TypeVar, overload

T = TypeVar("T")
S = TypeVar("S", bound=str)

@overload
def or_default(default: T, value: None) -> T: ...
@overload
def or_default(default: object, value: S) -> S: ...
```

```py
from typing import TypeVar
from overloaded import or_default

T = TypeVar("T", bound=str | None)

def check(x: T, value: str | None) -> None:
    reveal_type(or_default(x, None))  # revealed: T@check
    reveal_type(or_default(x, value))  # revealed: str | T@check
    reveal_type(or_default(None, value=x))  # revealed: (T@check & str) | None
```

## Preserving unrelated arguments when expanding a bound

Only `key` determines which overload matches. Expanding it first lets us infer a single list type
for the whole union in `value`. When `value` comes first, we split off `None` but can still keep `T`
intact, whether the key is a union or a type variable with that bound.

```py
from typing import TypeVar, overload

V = TypeVar("V")

@overload
def collect(key: str, value: V) -> list[V]: ...
@overload
def collect(key: bytes, value: V) -> list[V]: ...
def collect(key, value):
    return [value]

K = TypeVar("K", bound=str | bytes)
T = TypeVar("T", bound=str | bytes)

def check(key: K, plain: str | bytes, value: T | None) -> None:
    reveal_type(collect(key, value))  # revealed: list[T@check | None]
    reveal_type(collect(value=value, key=plain))  # revealed: list[T@check] | list[None]
    reveal_type(collect(value=value, key=key))  # revealed: list[T@check] | list[None]
```

If `None` has its own overload, each argument can match an overload independently. Once we split
`value` into `T` and `None`, splitting `key` is enough. Splitting `T` as well would lose the
`list[T]` result.

```py
S = TypeVar("S", bound=str | bytes)

@overload
def maybe_collect(value: S, key: str) -> list[S]: ...
@overload
def maybe_collect(value: S, key: bytes) -> list[S]: ...
@overload
def maybe_collect(value: None, key: str | bytes) -> None: ...
def maybe_collect(value, key):
    return None if value is None else [value]

def optional(value: T | None, key: K) -> None:
    reveal_type(maybe_collect(value, key))  # revealed: list[T@optional] | None
```

## Retrying with a union bound after reaching the expansion limit

Expanding the two tuples would produce 1,024 argument lists. Splitting the bound of `key` resolves
the call in just two cases, with both tuples left intact.

```py
from typing import TypeVar, overload

@overload
def lookup(key: str, a: object, b: object) -> str: ...
@overload
def lookup(key: bytes, a: object, b: object) -> bytes: ...
def lookup(key, a, b):
    return key

Flags = tuple[bool, bool, bool, bool, bool]
K = TypeVar("K", bound=str | bytes)

def check(key: K, flags: Flags) -> None:
    reveal_type(lookup(key, flags, flags))  # revealed: str | bytes
```

## Independent specializations during overload argument expansion

Expanding a union can evaluate the same generic overload with different type arguments.

`overloaded.pyi`:

```pyi
from typing import TypeVar, overload

T = TypeVar("T")

@overload
def unpack(value: list[T]) -> T: ...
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
from typing import TypeVar

T = TypeVar("T")

def two_params(x: T, y: T) -> T:
    return x

reveal_type(two_params("a", "b"))  # revealed: Literal["a", "b"]
reveal_type(two_params("a", 1))  # revealed: Literal["a", 1]
```

## Upper-bound inference preserves intersection order

When a typevar occurs contravariantly, argument matching can provide only upper bounds for its
solution. Multiple upper bounds are intersected in the order in which they occur at the call site.

```py
from typing import Callable, Protocol, TypeVar

class P(Protocol):
    def p(self) -> None: ...

class Q(Protocol):
    def q(self) -> None: ...

T = TypeVar("T")

def accepts_p(value: P) -> None: ...
def accepts_q(value: Q) -> None: ...
def infer_from_callbacks(first: Callable[[T], None], second: Callable[[T], None]) -> T:
    raise NotImplementedError

reveal_type(infer_from_callbacks(accepts_p, accepts_q))  # revealed: P & Q
reveal_type(infer_from_callbacks(accepts_q, accepts_p))  # revealed: Q & P
```

## Recursive generic calls

Recursive occurrences of a generic function should be treated as fresh generic callable occurrences.
The recursive call's typevars are inferable at the call site, even though the function body's own
typevars are non-inferable.

```py
from typing import TypeVar

T = TypeVar("T")
A = TypeVar("A")
B = TypeVar("B")

def recursive_identity(t: T) -> T:
    reveal_type(recursive_identity(t))  # revealed: T@recursive_identity
    return t

def pair(a: A, b: B) -> tuple[A, B]:
    return (a, b)

def recursive_pair(t: T) -> T:
    reveal_type(pair(recursive_pair(t), recursive_pair(1)))  # revealed: tuple[T@recursive_pair, Literal[1]]
    return t
```

## Union parameter inference

When one of the parameters is a union, we attempt to find the smallest specialization that satisfies
all of the constraints.

```py
from typing import TypeVar

T = TypeVar("T")

def union_param(x: T | None) -> T:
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
def union_and_nonunion_params(x: T | int, y: T) -> T:
    return y

reveal_type(union_and_nonunion_params(1, "a"))  # revealed: Literal["a"]
reveal_type(union_and_nonunion_params("a", "a"))  # revealed: Literal["a"]
reveal_type(union_and_nonunion_params(1, 1))  # revealed: Literal[1]
reveal_type(union_and_nonunion_params(3, 1))  # revealed: Literal[1]
reveal_type(union_and_nonunion_params("a", 1))  # revealed: Literal["a", 1]
```

This also works if the typevar has a bound:

```py
T_str = TypeVar("T_str", bound=str)

def accepts_t_or_int(x: T_str | int) -> T_str:
    raise NotImplementedError

reveal_type(accepts_t_or_int("a"))  # revealed: Literal["a"]
reveal_type(accepts_t_or_int(1))  # revealed: Unknown

class Unrelated: ...

# error: [invalid-argument-type] "Argument type `Unrelated` does not satisfy upper bound `str` of type variable `T_str`"
reveal_type(accepts_t_or_int(Unrelated()))  # revealed: Unknown
```

```py
T_str2 = TypeVar("T_str2", bound=str)

def accepts_t_or_list_of_t(x: T_str2 | list[T_str2]) -> T_str2:
    raise NotImplementedError

reveal_type(accepts_t_or_list_of_t("a"))  # revealed: Literal["a"]
# error: [invalid-argument-type] "Argument type `Literal[1]` does not satisfy upper bound `str` of type variable `T_str2`"
reveal_type(accepts_t_or_list_of_t(1))  # revealed: Unknown

def _(list_ofstr: list[str], list_of_int: list[int]):
    reveal_type(accepts_t_or_list_of_t(list_ofstr))  # revealed: str

    # TODO: the error message here could be improved by referring to the second union element
    # error: [invalid-argument-type] "Argument type `list[int]` does not satisfy upper bound `str` of type variable `T_str2`"
    reveal_type(accepts_t_or_list_of_t(list_of_int))  # revealed: Unknown
```

A union argument must not widen a bounded type variable with an incompatible union element:

```py
class MyClass: ...

T_bounded = TypeVar("T_bounded", bound=MyClass)

def accepts_instance_or_int(instance: T_bounded, x: T_bounded | int) -> T_bounded:
    return instance

def _(x: int | None, valid: MyClass | int) -> MyClass:
    # error: [invalid-argument-type] "Argument type `None` does not satisfy upper bound `MyClass` of type variable `T_bounded`"
    result = accepts_instance_or_int(MyClass(), x)
    reveal_type(result)  # revealed: MyClass
    reveal_type(accepts_instance_or_int(MyClass(), valid))  # revealed: MyClass
    return result
```

Here, we make sure that `S` is solved as `Literal[1]` instead of a union of the two literals, which
would also be a valid solution:

```py
S = TypeVar("S")

def tuple_param(x: T | S, y: tuple[T, S]) -> tuple[T, S]:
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

## Unmatched union members do not constrain other arguments

When assigning to a declared union type, only members to which the source type is assignable
contribute to the inferred constraints. Unsatisfied members are ignored, and do not contribute any
constraints.

```py
from typing import Any, Callable, Protocol, TypeVar

T = TypeVar("T")

class HasMethod(Protocol):
    def method(self) -> int: ...

def f(callback: Callable[[T], None], value: T, other: Any | HasMethod) -> T:
    return value

def g(callback: Callable[[T], None], value: T, other: HasMethod | Any) -> T:
    return value

def accepts_object(value: object) -> None: ...
def _(other: object):
    reveal_type(f(accepts_object, 1, other))  # revealed: Literal[1]
    reveal_type(g(accepts_object, 1, other))  # revealed: Literal[1]
```

## A single generic member of a union

An optional container supplies its element type even when the argument can also be `None`. The fixed
union member contributes no type variable evidence.

```py
from collections.abc import Mapping, Sequence
from typing import Generic, TypeVar

T = TypeVar("T")

def sequence_element(value: Sequence[T] | None) -> T:
    raise NotImplementedError

def mapping_value(value: Mapping[str, T] | None) -> T:
    raise NotImplementedError

def _(sequence: list[str] | None, mapping: dict[str, int] | None):
    reveal_type(sequence_element(sequence))  # revealed: str
    reveal_type(mapping_value(mapping))  # revealed: int

reveal_type(sequence_element(None))  # revealed: Unknown

def _(invalid: list[str] | int):
    sequence_element(invalid)  # error: [invalid-argument-type]
```

The same inference applies to an optional container nested in a covariant receiver.

```py
T_co = TypeVar("T_co", covariant=True)
U = TypeVar("U")

class Container(Generic[T_co]):
    def element(self: "Container[Sequence[T] | None]") -> T:
        raise NotImplementedError

    def pair(self: "Container[Sequence[T] | None]", other: U) -> tuple[T, U]:
        raise NotImplementedError

def _(container: Container[list[str] | None]):
    reveal_type(container.element())  # revealed: str
    reveal_type(container.pair(42))  # revealed: tuple[str, Literal[42]]
```

## Inference from unions containing generic classes

When a union parameter contains generic classes like `P[T] | Q[T]`, we can infer the typevar from
the actual argument even for non-final classes.

```py
from typing import TypeVar, Generic

T = TypeVar("T")

class P(Generic[T]):
    p: T

class Q(Generic[T]):
    q: T

def extract_t(x: P[T] | Q[T]) -> T:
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
S = TypeVar("S")

def extract_both(x: P[T] | Q[S]) -> tuple[T, S]:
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
class SubP(P[T]):
    pass

class SubQ(Q[T]):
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
def extract_with_hint(value: P[T] | Q[T], hint: list[T]) -> list[T]:
    return hint

def with_hint(value: PandQ, hint: list[str]):
    reveal_type(extract_with_hint(value, hint))  # revealed: list[str]
    reveal_type(extract_with_hint(hint=hint, value=value))  # revealed: list[str]
```

When non-generic types are part of the union, we can still infer typevars for the remaining generic
types:

```py
def extract_optional_t(x: None | P[T]) -> T:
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
class Base(Generic[T]):
    x: T

class Sub(Base[T]): ...

def f(t: Base[T] | Sub[T | None]) -> T:
    raise NotImplementedError

reveal_type(f(Base[int]()))  # revealed: int
reveal_type(f(Sub[str | None]()))  # revealed: str
```

If we have a case like the following, where only one of the union elements matches due to the
typevar bound, we do not emit a specialization error:

```py
from typing import TypeVar

I_int = TypeVar("I_int", bound=int)
S_str = TypeVar("S_str", bound=str)

class P(Generic[T]):
    value: T

def f(t: P[I_int] | P[S_str]) -> tuple[I_int, S_str]:
    raise NotImplementedError

reveal_type(f(P[int]()))  # revealed: tuple[int, Unknown]
reveal_type(f(P[str]()))  # revealed: tuple[Unknown, str]
```

However, if we pass something that does not match _any_ union element, we do emit an error:

```py
# error: [invalid-argument-type] "Argument type `bytes` does not satisfy upper bound `int` of type variable `I_int`"
# error: [invalid-argument-type]
reveal_type(f(P[bytes]()))  # revealed: tuple[Unknown, Unknown]
```

## Bounds apply to the matching union member

A type variable's bound applies only to argument members matched to that variable. `Any` nested
inside another union member does not change which evidence is subject to the bound.

```py
from typing import Any, TypeVar

T = TypeVar("T", bound=int)

def extract(value: T | list[Any]) -> T:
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
from typing import Any, TypeVar

T = TypeVar("T", bound=str)

def accept(value: Iterable[T] | tuple[list[Any], ...]) -> None: ...

accept(([1],))  # ok
```

## Invalid members of a bounded union argument

Every member of an argument union must satisfy the parameter type, including any bounds. The call is
invalid if no member matches, or if only some members match. This covers
<https://github.com/astral-sh/ty/issues/4277>.

```py
from typing import Generic, TypeVar

BytesT = TypeVar("BytesT", bound=bytes)

class Box(Generic[BytesT]): ...

def unbox(value: Box[BytesT] | BytesT) -> BytesT:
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
def select(value: Box[BytesT] | BytesT) -> BytesT: ...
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
from typing import TypeVar

Text = TypeVar("Text", str, bytes)

def collect(value: Text | list[Text]) -> list[Text]:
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

```py
from typing_extensions import TypeVar

T = TypeVar("T", default=str)

def optional(value: T | None) -> T:
    raise NotImplementedError

def with_evidence(value: T | None, other: T) -> T:
    return other

reveal_type(optional(None))  # revealed: str
reveal_type(with_evidence(None, 1))  # revealed: Literal[1]
```

## Recovery from an invalid union argument

Rejecting an argument union does not discard inference from its valid members. The call retains that
information in its return type for error recovery.

```py
from typing import TypeVar

T = TypeVar("T")

def element(value: list[T] | str) -> T:
    raise NotImplementedError

def check(value: list[int] | None):
    # error: [invalid-argument-type]
    reveal_type(element(value))  # revealed: int
```

## Gradual evidence in union arguments

A gradual argument retains its gradual type when matched to the variable member of a union. Concrete
members of the argument still contribute their own evidence.

```py
from typing import Any, TypeVar

T = TypeVar("T")

def optional(value: T | None) -> T:
    raise NotImplementedError

def check(value: Any, mixed: Any | str):
    reveal_type(optional(value))  # revealed: Any
    reveal_type(optional(mixed))  # revealed: Any | str
```

Aliases preserve the same evidence in both the argument and parameter types:

```py
OptionalValue = T | None
Gradual = Any | str

def aliased_optional(value: OptionalValue[T]) -> T:
    raise NotImplementedError

def check_alias(value: Gradual, static: OptionalValue[str]):
    reveal_type(aliased_optional(value))  # revealed: Any | str
    reveal_type(aliased_optional(static))  # revealed: str
```

A gradual intersection or an `Any` base does not discard the known specialization of another member
or base:

```py
from typing import Generic
from ty_extensions import Intersection

class Source(Generic[T]):
    value: T

class DynamicSource(Source[str], Any): ...

def from_source(value: Source[T] | None) -> T:
    raise NotImplementedError

def check_source(narrowed: Intersection[Any, Source[str]], inherited: DynamicSource):
    reveal_type(from_source(narrowed))  # revealed: str
    reveal_type(from_source(inherited))  # revealed: str
```

## Nested gradual evidence in unions

A gradual type argument remains evidence for a type variable inside a nested union. Inference
preserves `Any` instead of using the variable's default.

```py
from typing import Any, Generic
from typing_extensions import TypeVar

T_co = TypeVar("T_co", covariant=True)
T = TypeVar("T", default=str)

class Box(Generic[T_co]):
    def get(self) -> T_co:
        raise NotImplementedError

def unbox(value: Box[T | None] | int) -> T:
    raise NotImplementedError

reveal_type(unbox(Box[Any]()))  # revealed: Any
```

Gradual evidence from a generic base is also preserved, including when that base is nested inside
another generic argument:

```py
class AnyBox(Box[Any]): ...
class WrappedBox(Box[AnyBox]): ...

def nested_unbox(value: Box[Box[T | None]] | int) -> T:
    raise NotImplementedError

reveal_type(unbox(AnyBox()))  # revealed: Any
reveal_type(nested_unbox(Box[AnyBox]()))  # revealed: Any
reveal_type(nested_unbox(WrappedBox()))  # revealed: Any
```

The same holds when the parameter names the generic base through a type alias:

```py
OptionalBox = Box[T | None]

def unbox_alias(value: OptionalBox[T] | int) -> T:
    raise NotImplementedError

reveal_type(unbox_alias(AnyBox()))  # revealed: Any
```

Recursively specialized bases still allow a finite result: extracting the element type does not
require expanding that element's own bases indefinitely.

```py
class Growing(Box["Growing[list[T]]"], Generic[T]): ...

reveal_type(unbox(Growing[int]()))  # revealed: Growing[list[int]]
```

## Variance when matching union arguments

For a covariant parameter, the inferred type must include the element type of every argument union
member. The result is the union of those types, regardless of member order.

```py
from typing import Generic, TypeVar
from typing_extensions import assert_type

T_co = TypeVar("T_co", covariant=True)
T = TypeVar("T")

class Source(Generic[T_co]):
    def get(self) -> T_co:
        raise NotImplementedError

def from_source(value: Source[T] | None) -> T:
    raise NotImplementedError

def check_source(value: Source[int] | Source[str], reverse: Source[str] | Source[int]):
    assert_type(from_source(value), int | str)
    assert_type(from_source(reverse), int | str)
```

For a contravariant parameter, the inferred type must be accepted by every argument union member.
Only `Never` satisfies both `int` and `str` consumers.

```py
T_contra = TypeVar("T_contra", contravariant=True)

class Sink(Generic[T_contra]):
    def put(self, value: T_contra) -> None: ...

def from_sink(value: Sink[T] | None) -> T:
    raise NotImplementedError

def check_sink(value: Sink[int] | Sink[str]):
    reveal_type(from_sink(value))  # revealed: Never
```

## Union inference preserves outer type variables

Matching a union preserves an outer type variable's identity. Evidence from another argument can
select that variable even when the union also permits a less precise specialization.

```py
from typing import Generic, TypeVar

A_co = TypeVar("A_co", covariant=True)
B_co = TypeVar("B_co", covariant=True)
T = TypeVar("T")
U = TypeVar("U")

class Pair(Generic[A_co, B_co]):
    def get(self) -> tuple[A_co, B_co]:
        raise NotImplementedError

def choose(value: Pair[T, object] | Pair[object, T], hint: T) -> T:
    return hint

def forward(value: Pair[U, object], hint: U):
    reveal_type(choose(value, hint))  # revealed: U@forward
    reveal_type(choose(hint=hint, value=value))  # revealed: U@forward
```

An `isinstance` check can narrow an `int` to an intersection with the caller's type variable.
Passing the narrowed argument to a generic optional parameter preserves that intersection.

```py
def unwrap(value: T | None) -> T:
    raise NotImplementedError

def checked_int(value: int, kind: type[U]) -> U:
    assert isinstance(value, kind)
    result = unwrap(value)
    reveal_type(result)  # revealed: int & U@checked_int
    return unwrap(value)
```

Excluding `None` preserves the caller's type variable as the inferred list element type, including
when the parameter uses a type variable bounded by `None`.

```py
from types import NoneType

N = TypeVar("N", bound=NoneType)

def singleton(value: T | None) -> list[T]:
    raise NotImplementedError

def singleton_with_sentinel(value: T | N) -> list[T]:
    raise NotImplementedError

def non_none(value: U) -> list[U]:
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
from typing import Generic, TypeVar

V = TypeVar("V")

class Batch(Generic[V]): ...

def first_value(mapping: V | Batch[V]) -> V:
    raise NotImplementedError

class MultiDict(Generic[V]):
    def add(self, value: V): ...
    def extend_values(self, mapping: V | Batch[V]):
        self.add(first_value(mapping))  # ok
```

## Unions nested in covariant type arguments

Constraints on a nested union are solved together with constraints from other arguments. The call is
valid if an assignment satisfies both, even when a type variable defaults to `Never`.

```py
from typing import Generic
from typing_extensions import Never, TypeVar

T_co = TypeVar("T_co", covariant=True)
T = TypeVar("T")
R = TypeVar("R", default=Never)

class Box(Generic[T_co]):
    def get(self) -> T_co:
        raise NotImplementedError

def provide(box: Box[T | R], value: T) -> Box[R]:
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
from typing import Never, TypeVar

T = TypeVar("T")
U = TypeVar("U")
V = TypeVar("V", default=Never)

def concat(left: list[T], right: list[U]) -> list[T | U]:
    return [*left, *right]

def concat_wider(left: list[T], right: list[U]) -> list[T | U | V]:
    return [*left, *right]

def _(left: list[int], right: list[str]):
    result: list[int | str] = concat(left, right)  # ok
    wider: list[int | str | bytes] = concat_wider(left, right)  # ok
```

## Inferring nested generic function calls

We can infer type assignments in nested calls to multiple generic functions. If they use the same
type variable, we do not confuse the two; `T@f` and `T@g` have separate types in each example below.

```py
from typing import TypeVar

T = TypeVar("T")

def f(x: T) -> tuple[T, int]:
    return (x, 1)

def g(x: T) -> T | None:
    return x

reveal_type(f(g("a")))  # revealed: tuple[Literal["a"] | None, int]
reveal_type(g(f("a")))  # revealed: tuple[Literal["a"], int] | None
```

Inside `find`, `wrap(value)` has type `list[T]` for any `T` the caller chooses. Calling `first` on
that list gives `T | None`, which matches `find`'s return annotation.

```py
def wrap(value: T) -> list[T]:
    return [value]

def first(items: list[T]) -> T | None:
    return next(iter(items), None)

def find(value: T) -> T | None:
    return first(wrap(value))  # ok
```

The two arguments to `next` contribute separately to its return type. `iter(items)` yields the
caller's `T`, and the `None` default covers the empty-list case.

```py
I = TypeVar("I", bound=int)

def first_int(items: list[I]) -> I | None:
    return reveal_type(next(iter(items), None))  # revealed: I@first_int | None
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
from typing import TypeVar

T = TypeVar("T")

def as_list(value: T | list[T]) -> list[T]:
    raise NotImplementedError

result = as_list(reveal_type([1]))  # revealed: list[int]
reveal_type(result)  # revealed: list[int]

nested: list[list[int]] = reveal_type(as_list([1]))  # revealed: list[list[int]]
```

An empty sibling takes its element type from `[1]`. If the element types conflict, the whole second
list can still match `T`. We keep both bindings, even for literals that could be widened together.

```py
def items(xs: list[T], x: T | list[T]) -> list[T]:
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
U = TypeVar("U")

def pair(x: T | U | list[T] | list[U], a: list[T], b: list[U]) -> tuple[T, U]:
    return a[0], b[0]

reveal_type(pair([1], [], []))  # revealed: tuple[int | Unknown, Unknown | int]
```

Preferring `list[T]` over `T` still lets the same list bind `U`, even if `U` has no bare arm.

```py
def both(x: T | list[T] | list[U]) -> tuple[T, U]:
    raise NotImplementedError

reveal_type(both([1]))  # revealed: tuple[int, int]
```

Conflicting element types for `T` don't affect the hint for `list[U]`.

```py
def collect(xs: list[U], ys: list[U], *values: T | list[T]) -> None: ...
def _(xs: list[int | str], ints: list[int], strs: list[str]):
    collect(xs, [1], ints, strs, [])  # ok
```

Narrowing `T` would make a returned callback accept fewer inputs, so we keep both bindings.

```py
from collections.abc import Callable

def sink(x: T | list[T]) -> Callable[[T], None]:
    raise NotImplementedError

reveal_type(sink([1]))  # revealed: (list[int] | int, /) -> None
```

A callback passed to the function can use the element type. If it returns a different type, the
whole list can match `T`.

```py
def transform(x: T | list[T], fn: Callable[[T], T]) -> T:
    raise NotImplementedError

reveal_type(transform([1], lambda x: x.bit_length()))  # revealed: int
reveal_type(transform([1], lambda _: "x"))  # revealed: list[int] | Literal["x"]
```

When the ambiguous union is inside a tuple, both bindings contribute to the result. A callback in
the tuple can also take either type as input.

```py
def unpack(arg: tuple[T | list[T]]) -> T:
    raise NotImplementedError

reveal_type(unpack(([1],)))  # revealed: list[int] | int

def apply(args: tuple[T | list[T], Callable[[T], object]]) -> T:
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

def pick(items: T | Sequence[T]) -> T:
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
from typing import TypeVar

T = TypeVar("T")

class A: ...
class B: ...

Callback = Callable[[int | str], None]

def pick(x: T | Callable[[T], None], sink: Callable[[T], None]) -> T:
    raise NotImplementedError

def _(x: Callback, sink: Callable[[A | B | Callback], None]):
    result = pick(x, sink)
    reveal_type(result)  # revealed: (int | str, /) -> None
    result(None)  # error: [invalid-argument-type]
```

## List literals with intersection parameters

For `[1]`, invariance fixes `T` to `int`, but the list itself must also satisfy `T`.

```py
from typing import TypeVar
from ty_extensions import Intersection

T = TypeVar("T")

def f(x: Intersection[T, list[T]]) -> T:
    return x

reveal_type(f([]))  # revealed: list[Unknown] | Unknown
f([1])  # error: [invalid-argument-type]
```

## Nested calls with ambiguous union parameters

Each outer call to `choose` can use `T = None`. Its nested call returns `list[None]`, which matches
`list[T]`, while its other argument, `None`, matches the bare `T` arm.

```py
from typing import TypeVar

T = TypeVar("T")

def choose(left: T | list[T], right: T | list[T]) -> list[T]:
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
U = TypeVar("U")

def collect(value: U) -> list[U]:
    return reveal_type(choose(choose(value, value), value))  # revealed: list[U@collect]
```

The empty list in `first(xs, [])` initially contributes `Unknown`, but `xs` supplies the return type
`list[int]` for `first`. Both arguments to `choose` can then match the bare `T` arm with
`T = list[list[str]] | list[int]`.

```py
def first(value: T, alternatives: list[T]) -> T:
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

def store(values: T | Iterable[T | None], output: list[T]) -> T:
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
from typing import Any, Generic, Literal, TypeVar

T = TypeVar("T", covariant=True)

class Tree(Generic[T]):
    def __init__(self, *children: "T | Tree[T]"): ...

class Branch(Tree[T]): ...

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
U = TypeVar("U")
Unused = TypeVar("Unused")

class Node(Tree[T], Generic[Unused, T]): ...

def select(values: list[U], tree: Tree[U]) -> list[U]:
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

Tag = TypeVar("Tag", bound=Literal["red"])

class Tagged(Tree[T], Generic[T, Tag]):
    def __init__(self, tags: list[Tag]): ...

def tagged() -> Tree[Tagged[Unknown, Literal["red"]] | Unknown]:
    return Tree(Branch(Tagged(reveal_type(["red"]))))  # revealed: list[Literal["red"]]

def with_sibling(values: list[U], child: U | Tree[U]) -> None: ...
def _(values: list[Tagged[Unknown, Literal["red"]] | Unknown]):
    with_sibling(values, Tagged(reveal_type(["red"])))  # revealed: list[Literal["red"]]
```

## Inferring a union parameter from other arguments

Matching `items` against `source: list[T]` fixes `T` to `int | list[str]`. The empty list can
therefore match the bare `T` arm as a `list[str]` or the `list[T]` arm as a `list[int | list[str]]`.

```py
from typing import TypeVar

T = TypeVar("T")

def pick(source: list[T], *others: T | list[T]) -> T:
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

def first(value: T, fallback: T | Iterable[T | None]) -> T:
    return value

def _(value: int):
    reveal_type(first(value, list()))  # revealed: int
```

## Contextual typing of callbacks with ambiguous union parameters

The two ways to match `shape` give different return types for the callback. In either case, `value`
determines that the callback receives a `str`.

```py
from collections.abc import Callable
from typing import TypeVar

T = TypeVar("T")
U = TypeVar("U")
V = TypeVar("V")

def visit(shape: T | tuple[T], value: U, seed: V, callback: Callable[[U], list[T | V]]) -> None:
    callback(value)

# error: [invalid-argument-type] "Argument to bound method `str.index`"
visit((1,), "x", "", lambda x: [x.index(3)])
```

A callable supplied by the bare `T` arm can also provide the parameter type of a lambda.

```py
def register(handlers: list[T] | T, handler: T | Callable[[object], str]) -> None: ...
def _(handlers: list[Callable[[str], str]]):
    register(handlers, lambda s: reveal_type(s))  # revealed: str
```

## Nested calls with fixed and generic parameter types

The `chunks` parameter gives the empty list its `bytes` element type. The annotation on `pair`
determines the first tuple element type for `cls`, taking precedence over the `str` default in
`pair_type`.

```py
from typing_extensions import TypeVar

T = TypeVar("T")
U = TypeVar("U", default=str)

def pair_type() -> type[tuple[U, object]]:
    raise NotImplementedError

def decode(chunks: list[bytes], cls: type[tuple[T, object]]) -> tuple[T, object]:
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
from typing import TypeVar

T = TypeVar("T")

def first(items: list[T]) -> T | None:
    return items[0] if items else None

def wrap(value: T) -> list[T]:
    return [value]

def find(value: T) -> T | None:
    result: T | None = reveal_type(first(wrap(value)))  # revealed: T@find | None
    return result
```

The same applies to the iterator passed to `next` when the caller's type variable has a bound.

```py
Bounded = TypeVar("Bounded", bound=int)

def first_int(values: list[Bounded]) -> Bounded | None:
    return reveal_type(next(iter(values), None))  # revealed: Bounded@first_int | None
```

## Nested `TypedDict` constructors with optional return context

A failed specialization of a generic `TypedDict` constructor cannot justify narrowing the outer
call's return type to `None`.

```py
from typing import Generic, TypedDict, TypeVar

T = TypeVar("T")

class Box(TypedDict, Generic[T]):
    value: T

def get(box: Box[T]) -> T | None:
    return box["value"]

def read(value: T) -> T | None:
    return reveal_type(get(Box(value=value)))  # revealed: T@read | None
```

## Nested calls through a callable union

Both callbacks accept the list with the caller's element type and return either an element or
`None`.

```py
from typing import TypeVar

T = TypeVar("T")

def wrap(value: T) -> list[T]:
    return [value]

def first(items: list[T]) -> T | None:
    return items[0] if items else None

def last(items: list[T]) -> T | None:
    return items[-1] if items else None

def choose(value: T, reverse: bool) -> None:
    pick = last if reverse else first
    result: T | None = reveal_type(pick(wrap(value)))  # revealed: T@choose | None
```

## Failed calls in arguments unrelated to specialization

A failed call in a non-generic parameter does not prevent narrowing an otherwise valid
specialization. A failure in an argument that constrains the type variable still prevents narrowing.

```py
from typing import TypeVar

T = TypeVar("T")

def head(items: list[T], note: object) -> T:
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
[rules]
invalid-argument-type = "ignore"
```

```py
from typing import TypeVar

T = TypeVar("T")

def first(items: list[T]) -> T | None:
    return items[0] if items else None

def wrap(value: T) -> list[T]:
    return [value]

def find(value: T) -> T | None:
    result: T | None = reveal_type(first(wrap(value)))  # revealed: T@find | None
    return result
```

## Passing generic functions to generic functions

```py
from typing import Callable, TypeVar

A = TypeVar("A")
B = TypeVar("B")
T = TypeVar("T")

def invoke(fn: Callable[[A], B], value: A) -> B:
    return fn(value)

def identity(x: T) -> T:
    return x

def head(xs: list[T]) -> T:
    return xs[0]

reveal_type(invoke(identity, 1))  # revealed: Literal[1]

# TODO: this should be `Unknown | int`
reveal_type(invoke(head, [1, 2, 3]))  # revealed: Unknown
```

## Generic decorators on methods returning `Self`

A method returning `Self` can pass through a generic decorator. Calling the decorated method accepts
the bound instance.

```py
from collections.abc import Callable
from typing_extensions import Self, TypeVar

T = TypeVar("T")
R = TypeVar("R")

def identity(callback: Callable[[T], R]) -> Callable[[T], R]:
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
from typing import cast, Any, Callable, TypeVar

F = TypeVar("F", bound=Callable[..., Any])
T = TypeVar("T")

def opaque_decorator(f: Any) -> Any:
    return f

def transparent_decorator(f: F) -> F:
    return f

# error: [dynamic-function-decorator-return]
@opaque_decorator
def decorated(t: T) -> None:
    # error: [redundant-cast]
    reveal_type(cast(T, t))  # revealed: T@decorated

@transparent_decorator
def decorated(t: T) -> None:
    # error: [redundant-cast]
    reveal_type(cast(T, t))  # revealed: T@decorated
```

## Attribute access on `Callable`-bounded TypeVars

```py
from typing import Any, Callable, Generic, TypeVar

F = TypeVar("F", bound=Callable[..., Any])

def my_decorator(f: F) -> None:
    # error: [missing-attribute]
    f.whatever
    # error: [missing-attribute]
    f.whatever = 1

class Box(Generic[F]):
    cls: type[F]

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
from typing import NewType, TypeVar

class Writable: ...

T = TypeVar("T")
O = TypeVar("O", bound=object)
C = TypeVar("C", object, Writable)

def implicit(obj: T):
    obj.__module__ = "custom"  # error: [invalid-assignment]
    if obj:
        obj.__module__ = "custom"  # error: [invalid-assignment]
    else:
        obj.__module__ = "custom"  # error: [invalid-assignment]

def explicit(obj: O):
    obj.__module__ = "custom"  # error: [invalid-assignment]

def constrained(obj: C):
    obj.__module__ = "custom"  # error: [invalid-assignment]

WrappedObject = NewType("WrappedObject", object)
U = TypeVar("U", bound=WrappedObject | Writable)

def union_bound(obj: U):
    obj.__module__ = "custom"  # error: [invalid-assignment]

W = TypeVar("W", bound=Writable)

def writable(obj: W):
    obj.__module__ = "custom"  # no diagnostic
```

## Class-object writes after narrowing

Narrowing a type variable to a class object permits replacing its initializer, including when the
type variable is bounded by `Callable`. The initializer still requires a callable value.

```py
from collections.abc import Callable
from typing import TypeVar

T = TypeVar("T")
F = TypeVar("F", bound=Callable[..., object])

def narrowed(obj: T) -> None:
    if isinstance(obj, type):
        reveal_type(obj.__init__)  # revealed: def __init__(self) -> None
        obj.__init__ = obj.__init__  # ok
        obj.__init__ = None  # error: [invalid-assignment]

def narrowed_callable(obj: F) -> None:
    if isinstance(obj, type):
        reveal_type(obj.__init__)  # revealed: def __init__(self) -> None
        obj.__init__ = obj.__init__  # ok
        obj.__init__ = None  # error: [invalid-assignment]

def class_object(cls: type[T]) -> None:
    cls.__init__ = cls.__init__  # ok
    cls.__init__ = None  # error: [invalid-assignment]
```

A metaclass bound already establishes that the receiver is a class object:

```py
class Meta(type): ...

M = TypeVar("M", bound=Meta)

def metaclass_bound(cls: M) -> None:
    reveal_type(cls.__init__)  # revealed: def __init__(self) -> None
    cls.__init__ = cls.__init__  # ok
    cls.__init__ = None  # error: [invalid-assignment]
```

An `Any` bound does not erase the known class metadata after narrowing:

```py
from typing import Any, Generic

DynamicT = TypeVar("DynamicT", bound=Any)

def dynamic_bound(cls: DynamicT) -> str:
    if isinstance(cls, type):
        reveal_type(cls.__name__)  # revealed: Any & str
        return cls.__name__
    return str(cls)

class Known: ...

UnionT = TypeVar("UnionT", bound=Any | type[Known])
ConstrainedT = TypeVar("ConstrainedT", Any, type[Known])

def union_bound_name(cls: UnionT) -> str:
    if isinstance(cls, type):
        reveal_type(cls.__name__)  # revealed: str
        return cls.__name__
    return str(cls)

def constrained_name(cls: ConstrainedT) -> str:
    if isinstance(cls, type):
        reveal_type(cls.__name__)  # revealed: str
        return cls.__name__
    return str(cls)
```

Dynamic type arguments inside a known generic class remain dynamic:

```py
class Box(Generic[T]):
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
from typing import TypeVar

class Command: ...

T = TypeVar("T", bound=int | Command)

def check(value: T) -> None:
    if isinstance(value, Command):
        pass
    elif hasattr(value, "checks"):
        reveal_type(value.checks)  # revealed: object
        value.checks.append(None)  # error: [missing-attribute]
```

## Attribute access on TypeVars bounded by `type[...]`

Regression test for <https://github.com/astral-sh/ty/issues/3782>.

```py
from typing import ClassVar, TypeVar
from typing_extensions import Self

class A:
    attr: ClassVar[str]
    current: ClassVar[Self]

    @classmethod
    def create(cls) -> Self:
        return cls()

class B:
    attr: ClassVar[int]

T = TypeVar("T", bound=type[A])

def single_bound(cls: T) -> None:
    reveal_type(cls.attr)  # revealed: str
    reveal_type(cls.current)  # revealed: T'instance@single_bound
    reveal_type(cls.create())  # revealed: T'instance@single_bound

U = TypeVar("U", bound=type[A] | type[B])

def union_bound(cls: U) -> None:
    reveal_type(cls.attr)  # revealed: str | int
```

## Attribute access on TypeVars constrained to instances and class objects

A constrained type variable can contain both ordinary instances and class objects. Accessing a
shared attribute must inspect each constraint without treating the entire type variable as a class.

```py
from typing import TypeVar

class Instance:
    @staticmethod
    def keys() -> list[str]:
        return []

class ClassObject:
    @staticmethod
    def keys() -> list[str]:
        return []

T = TypeVar("T", Instance, type[ClassObject])

def read(value: T) -> list[str]:
    return value.keys()
```

## Class patterns after narrowing a class object

Inside the identity check, `A` is known to be both the exact class object and a `type[T]`. A
successful class pattern lets us return the subject as `T`. The pattern covers every `A` instance.

```py
from typing import TypeVar

T = TypeVar("T")

class A: ...

def match_exact_class(value: A, cls: type[T]) -> T:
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
from typing import TypeVar

class Dynamic:
    def __getattr__(self, name: str) -> int | str:
        return 0

    def __setattr__(self, name: str, value: object) -> None: ...

Bound = TypeVar("Bound", bound=Dynamic)

def update_bound(obj: Bound) -> None:
    obj.value = 1
    reveal_type(obj.value)  # revealed: int | str
```

A constrained type variable may also refer to a class that uses `__getattr__`. Assignment cannot
narrow the attribute even if another permitted class declares it:

```py
class Declared:
    value: int | str

Constrained = TypeVar("Constrained", Dynamic, Declared)

def update_constrained(obj: Constrained) -> None:
    obj.value = 1
    reveal_type(obj.value)  # revealed: int | str
```

## Solving TypeVars with upper bounds in unions

```py
from typing import Generic, TypeVar

class A: ...

T = TypeVar("T", bound=A)

class B(Generic[T]):
    x: T

def f(c: T | None):
    return None

def g(b: B[T]):
    return f(b.x)  # Fine
```

## Constrained TypeVar in a union

This is a regression test for an issue that surfaced in the primer report of an early version of
<https://github.com/astral-sh/ruff/pull/19811>, where we failed to solve the `TypeVar` here due to
the fact that it only appears in the function's type annotations as part of a union:

```py
from typing import TypeVar

T = TypeVar("T", str, bytes)

def NamedTemporaryFile(suffix: T | None, prefix: T | None) -> None:
    return None

def f(x: str):
    NamedTemporaryFile(prefix=x, suffix=".tar.gz")  # Fine
```

## Gradual bounds in generic union members

A gradual bound does not prevent inference from an invariant union member: `str` satisfies `Any`,
and `list[str]` satisfies `list[Any]`.

```py
from typing import Any, TypeVar

class Other: ...

T = TypeVar("T", bound=Any)

def infer_any_bound(value: list[T] | Other) -> T:
    raise NotImplementedError

ListBoundT = TypeVar("ListBoundT", bound=list[Any])

def infer_list_bound(value: list[ListBoundT] | Other) -> ListBoundT:
    raise NotImplementedError

reveal_type(infer_any_bound(list[str]()))  # revealed: str
reveal_type(infer_list_bound(list[list[str]]()))  # revealed: list[str]
```

## Gradual specializations in callable union returns

A callable's return type only needs to match one member of an expected union, even when the match
relies on a gradual type argument. If several declared constraints remain possible, inference
preserves the gradual type argument.

```py
from typing import Any, Callable, Generic, TypeVar

T = TypeVar("T", str, bytes)

class Box(Generic[T]):
    value: T

def infer(callback: Callable[[], T | Box[T]]) -> T:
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
def consume(callback: Callable[[], Box[T]], other: T) -> None: ...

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
from typing import TypeVar

class Other: ...

T = TypeVar("T", bound=str)

def accept(value: list[T] | Other) -> None:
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
from typing import TypeVar

T = TypeVar("T", str, bytes)

def accept(value: T | list[T]) -> None:
    pass

def _(value: str | None):
    accept(value)  # error: [invalid-argument-type] "does not satisfy constraints"
```

## Nested functions see typevars bound in outer function

```py
from typing import TypeVar, overload

T = TypeVar("T")
S = TypeVar("S")

def outer(t: T) -> None:
    def inner(t: T) -> None: ...

    inner(t)

@overload
def overloaded_outer() -> None: ...
@overload
def overloaded_outer(t: T) -> None: ...
def overloaded_outer(t: T | None = None) -> None:
    def inner(t: T) -> None: ...

    if t is not None:
        inner(t)

def outer(t: T) -> None:
    def inner(inner_t: T, s: S) -> tuple[T, S]:
        return inner_t, s
    reveal_type(inner(t, 1))  # revealed: tuple[T@outer, Literal[1]]

    inner("wrong", 1)  # error: [invalid-argument-type]
```

## Unpacking a TypeVar

We can infer precise heterogeneous types from the result of an unpacking operation applied to a type
variable if the type variable's upper bound is a type with a precise tuple spec:

```py
from dataclasses import dataclass
from typing import NamedTuple, Final, TypeVar, Generic

T = TypeVar("T", bound=tuple[int, str])

def f(x: T) -> T:
    a, b = x
    reveal_type(a)  # revealed: int
    reveal_type(b)  # revealed: str
    return x

@dataclass
class Team(Generic[T]):
    employees: list[T]

def x(team: Team[T]) -> Team[T]:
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

## Nested overloads capture enclosing type variables

Overload signatures and their implementation refer to the same type variables captured from an
enclosing function.

```py
from typing import TypeVar, overload

T = TypeVar("T")

def outer(value: T) -> None:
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
from typing import TypeVar
from ty_extensions import Not

T = TypeVar("T")

def f(x: T, y: Not[T]) -> T:
    x = y  # error: [invalid-assignment]
    y = x  # error: [invalid-assignment]
    return x
```

## Invalid assignments preserve type variable bindings

After an invalid assignment, a local variable retains its declared type, including references to the
enclosing function's type variables.

```py
from typing import TypeVar

T = TypeVar("T")

def recover(value: list[T]) -> list[T]:
    result: list[T] = value
    result = None  # error: [invalid-assignment]
    return result  # ok
```

## Prefer exact matches for constrained typevars

```py
from typing import TypeVar

class Base: ...
class Sub(Base): ...

# We solve to `Sub`, regardless of the order of constraints.
T = TypeVar("T", Base, Sub)
T2 = TypeVar("T2", Sub, Base)

def f(x: T) -> list[T]:
    return [x]

def f2(x: T2) -> list[T2]:
    return [x]

x: list[Sub] = f(Sub())
reveal_type(x)  # revealed: list[Sub]

y: list[Sub] = f2(Sub())
reveal_type(y)  # revealed: list[Sub]
```

## Receiver evidence does not determine constrained TypeVar solutions

Binding the method adds the lower bound `ConstrainedReceiver ≤ ReceiverT`. Selecting `str` while
binding the receiver only validates that bound; it does not turn the evidence into an equality. The
argument can therefore make `object` the final solution.

```py
from typing import TypeVar

ReceiverT = TypeVar("ReceiverT", str, object)

class ConstrainedReceiver(str):
    def method(self: ReceiverT, value: ReceiverT) -> ReceiverT:
        return value

# revealed: str
reveal_type(ConstrainedReceiver().method("foo"))
# revealed: object
reveal_type(ConstrainedReceiver().method(1))
```

## Nested generic calls preserve constrained TypeVar solutions

Solving a constrained TypeVar as part of a nested generic call should produce the same
specialization as solving the inner call first. The outer call must not make an incompatible
declared constraint viable.

```py
from typing import TypeVar

T = TypeVar("T", str, bytes)

def choose(value: T) -> list[T]:
    return [value]

values = choose("x")
# revealed: list[str]
reveal_type(values)
# revealed: set[str]
reveal_type(set(values))
# revealed: set[str]
reveal_type(set(choose("x")))
```

## Prefer specific compatible constraints over union constraints

When multiple declared constraints are compatible with a lower bound, we prefer the most specific
one. This does not depend on the order in which the constraints were declared.

```py
from typing import TypeVar

BroadFirst = TypeVar("BroadFirst", str | bytes, str, bytes)
NarrowFirst = TypeVar("NarrowFirst", str, bytes, str | bytes)

def broad_first(value: BroadFirst) -> BroadFirst:
    return value

def narrow_first(value: NarrowFirst) -> NarrowFirst:
    return value

def check(value: str) -> None:
    reveal_type(broad_first(value))  # revealed: str
    reveal_type(narrow_first(value))  # revealed: str
```

## Prefer a constraint that is more specific than incomparable alternatives

Encountering two incomparable constraints does not make the result ambiguous when a later constraint
is more specific than both. The preferred result should not depend on which incomparable constraint
was declared first.

```py
from typing import TypeVar

StrFirst = TypeVar("StrFirst", int | str, int | bytes, int)
BytesFirst = TypeVar("BytesFirst", int | bytes, int | str, int)

def choose_str_first(value: StrFirst) -> StrFirst:
    return value

def choose_bytes_first(value: BytesFirst) -> BytesFirst:
    return value

# revealed: int
reveal_type(choose_str_first(1))
# revealed: int
reveal_type(choose_bytes_first(1))
```

## Prune preferred constraints before combining independent TypeVars

When each constrained TypeVar has one preferred solution, inference should select those solutions
without exhausting the path budget on combinations that will eventually be discarded.

```py
from typing import TypeVar

T1 = TypeVar("T1", int, object)
T2 = TypeVar("T2", int, object)
T3 = TypeVar("T3", int, object)
T4 = TypeVar("T4", int, object)
T5 = TypeVar("T5", int, object)
T6 = TypeVar("T6", int, object)
T7 = TypeVar("T7", int, object)
T8 = TypeVar("T8", int, object)
T9 = TypeVar("T9", int, object)
T10 = TypeVar("T10", int, object)
T11 = TypeVar("T11", int, object)
T12 = TypeVar("T12", int, object)
T13 = TypeVar("T13", int, object)

def choose_independent(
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

## Prefer general constraints for upper-bound-only inference

When inference provides only an upper bound, we prefer the most general compatible declared
constraint. This also does not depend on declaration order.

```py
from typing import Callable, TypeVar

NarrowFirst = TypeVar("NarrowFirst", int, object)
BroadFirst = TypeVar("BroadFirst", object, int)

def narrow_first(callback: Callable[[NarrowFirst], None]) -> NarrowFirst:
    raise NotImplementedError

def broad_first(callback: Callable[[BroadFirst], None]) -> BroadFirst:
    raise NotImplementedError

def accepts_object(value: object) -> None: ...

reveal_type(narrow_first(accepts_object))  # revealed: object
reveal_type(broad_first(accepts_object))  # revealed: object
```

## Ambiguous constrained TypeVar inference from `Any`

A gradual argument alone provides no evidence for choosing between multiple compatible constraints.
We currently fall back to `Unknown` rather than choosing an arbitrary concrete constraint. Ideally,
we would preserve `Any` instead.

```py
from typing import Any, TypeVar

T = TypeVar("T", int, int | list[int])

def identity(value: T) -> T:
    return value

def choose(left: T, right: T) -> T:
    return left

def caller(value: Any) -> None:
    reveal_type(identity(value))  # revealed: Any
    # TODO: revealed: Any
    reveal_type(choose(value, 1))  # revealed: int

def list_caller(value: list[Any]) -> None:
    reveal_type(identity(value))  # revealed: int | list[int]
    reveal_type(choose(value, 1))  # revealed: int | list[int]
    reveal_type(choose(value, [1]))  # revealed: int | list[int]
```

The `Unknown` returned by a lambda without declared parameter types is also gradual evidence:

```py
lambda_identity = lambda value: value

def lambda_caller(value: Any) -> None:
    reveal_type(identity(lambda_identity(value)))  # revealed: Unknown
```

## Ambiguous constrained TypeVar inference from a gradual callable return

Constraint-set-native inference also preserves gradual evidence nested inside a callable. As above,
we currently fall back to `Unknown` when that evidence matches multiple constraints.

```py
from typing import Any, Callable, TypeVar

T = TypeVar("T", int, int | list[int])

def call(callback: Callable[[], T]) -> T:
    return callback()

def callback() -> Any:
    return 1

reveal_type(call(callback))  # revealed: Any
```

## Ambiguous constrained TypeVar inference from a partial constraint family

Non-concrete evidence can rule out some declared constraints while remaining ambiguous among others.
In that case, we preserve the evidence instead of choosing or unioning the compatible constraints.

```py
from typing import Any, TypeVar

Shape = TypeVar(
    "Shape",
    tuple[()],
    tuple[int],
    tuple[int, int],
    tuple[int, int, int],
    tuple[int, ...],
)

def preserve_shape(value: Shape) -> Shape:
    return value

def check_shape(value: tuple[Any, Any]) -> None:
    # revealed: tuple[Any, Any]
    reveal_type(preserve_shape(value))
```

## Bounded TypeVar with callable parameter

When a bounded TypeVar appears in a `Callable` parameter's return type, the inferred type should be
the actual type from the call, not the TypeVar's upper bound.

See: <https://github.com/astral-sh/ty/issues/2292>

```py
from typing import Callable, TypeVar

class Base:
    pass

class Derived(Base):
    attr: int

T = TypeVar("T", bound=Base)

def takes_factory(factory: Callable[[], T]) -> T:
    return factory()

# Passing a class as a factory: should infer Derived, not Base
result = takes_factory(Derived)
reveal_type(result)  # revealed: Derived

# Accessing an attribute that only exists on Derived should work
print(result.attr)  # No error
```

## Callable instances

Generic parameters can be inferred from the `__call__` method of a class instance.

```py
from typing import Callable, TypeVar

R = TypeVar("R")

def call(callable: Callable[[], R]) -> R:
    return callable()

class MyCallable:
    def __call__(self) -> int:
        return 1

reveal_type(call(MyCallable()))  # revealed: int
```

## Callable return union order does not affect inference

```py
from typing import Callable, Generic, TypeVar

T = TypeVar("T")
T_co = TypeVar("T_co", covariant=True)

class Box(Generic[T_co]): ...

def ensure_tuple(func: Callable[[], tuple[T, ...] | T]) -> tuple[T, ...]:
    raise NotImplementedError

def ensure_tuple_reversed(func: Callable[[], T | tuple[T, ...]]) -> tuple[T, ...]:
    raise NotImplementedError

def ensure_box(func: Callable[[], Box[T] | T]) -> Box[T]:
    raise NotImplementedError

def ensure_box_reversed(func: Callable[[], T | Box[T]]) -> Box[T]:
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

## Fixed outer variables in unions

TODO: After #29236 lands, simplify these tests to use direct union annotations instead of `Callable`
types, which are currently needed to exercise the full constraints.

A caller's type variable contributes to the inferred return type even when the callee's type also
accepts a concrete union member:

```py
from collections.abc import Callable
from typing import TypeVar

T = TypeVar("T")
U = TypeVar("U")

def helper(value: Callable[[], T | int]) -> T:
    raise NotImplementedError

def outer(value: Callable[[], U | str]) -> None:
    reveal_type(helper(value))  # revealed: (U@outer & ~int) | str
```

A disjoint bound also preserves the caller's variable. When the variable's entire bound fits the
concrete `int` member, only the remaining `str` member contributes to inference:

```py
Disjoint = TypeVar("Disjoint", bound=bytes)
Covered = TypeVar("Covered", bound=int)

def disjoint(value: Callable[[], Disjoint | str]) -> None:
    reveal_type(helper(value))  # revealed: Disjoint@disjoint | str

def covered(value: Callable[[], Covered | str]) -> None:
    reveal_type(helper(value))  # revealed: str
```

The caller's variable also supplies inference evidence without a separate union member:

```py
OnlyOuter = TypeVar("OnlyOuter", bound=str)

def only_outer(value: Callable[[], OnlyOuter]) -> None:
    # Since str and int are disjoint, OnlyOuter & ~int simplifies to OnlyOuter.
    reveal_type(helper(value))  # revealed: OnlyOuter@only_outer
```

A literal union member excludes only that literal from the caller's contribution:

```py
from typing import Literal

def helper_literal(value: Callable[[], T | Literal[1]]) -> T:
    raise NotImplementedError

def outer_literal(value: Callable[[], U | str]) -> None:
    reveal_type(helper_literal(value))  # revealed: (U@outer_literal & ~Literal[1]) | str
```

## Fully covered outer variables in unions

When the concrete union member covers the caller's entire variable, it contributes no inference
evidence. We use the callee's default, or `Unknown` if there is none.

```py
from collections.abc import Callable
from typing_extensions import TypeVar

T = TypeVar("T")
Default = TypeVar("Default", default=str)
Covered = TypeVar("Covered", bound=int)

def helper(value: Callable[[], T | int]) -> T:
    raise NotImplementedError

def defaulted(value: Callable[[], Default | int]) -> Default:
    raise NotImplementedError

def covered(value: Callable[[], Covered]):
    reveal_type(helper(value))  # revealed: Unknown
    result = defaulted(value)
    reveal_type(result)  # revealed: str
```

## Invariant arguments with unions

When a union annotation contains two inferred variables (e.g. `T | V`), invariant arguments can
determine which variable accepts each union member:

```py
from collections.abc import Callable
from typing import TypeVar

T = TypeVar("T")
V = TypeVar("V")
U = TypeVar("U")

def helper(value: Callable[[], T | V], first: list[T], second: list[V]) -> tuple[T, V]:
    raise NotImplementedError

def outer(value: Callable[[], U | str], variables: list[U], strings: list[str]) -> None:
    reveal_type(helper(value, variables, strings))  # revealed: tuple[U@outer, str]
    reveal_type(helper(value, strings, variables))  # revealed: tuple[str, U@outer]
```

## Forwarding unions of invariant containers

Passing a union of `list[U]` and `list[U | str]` to the same annotation with an inferred `T`
preserves `U`: choosing `T = U` makes the two annotations identical.

```py
from collections.abc import Callable
from typing import TypeVar

T = TypeVar("T")
U = TypeVar("U")

def inner(value: Callable[[], list[T] | list[T | str]]) -> T:
    raise NotImplementedError

def outer(value: Callable[[], list[U] | list[U | str]]) -> None:
    reveal_type(inner(value))  # revealed: U@outer

def invalid(value: Callable[[], list[U] | list[U | str] | int]) -> None:
    inner(value)  # error: [invalid-argument-type]
```

## Bounds and constraints with fixed outer union members

When the caller's type variable is constrained to `int` or `str`, the `int` arm of `T | int` covers
the first choice. That leaves `str` for `T`.

```py
from typing import TypeVar

T = TypeVar("T")
ConstrainedToIntOrStr = TypeVar("ConstrainedToIntOrStr", int, str)

def remove_int(value: T | int) -> T:
    raise NotImplementedError

def split_value(value: ConstrainedToIntOrStr) -> None:
    reveal_type(remove_int(value))  # revealed: str
```

The return annotation on `collect` fixes `T` to the caller's type variable because `list` is
invariant. With that specialization, `skip_int` accepts either choice as its argument.

```py
def skip_int(value: T | int) -> list[T]:
    return [] if isinstance(value, int) else [value]

def collect(value: ConstrainedToIntOrStr) -> list[ConstrainedToIntOrStr]:
    reveal_type(skip_int(value))  # revealed: list[str]
    return reveal_type(skip_int(value))  # revealed: list[ConstrainedToIntOrStr@collect]
```

The `bool` arm of `T | bool` covers only part of the `int` choice. Both choices still contribute
values, so the return type preserves the caller's type variable with `bool` excluded.

```py
def remove_bool(value: T | bool) -> T:
    assert not isinstance(value, bool)
    return value

def validate(value: ConstrainedToIntOrStr) -> ConstrainedToIntOrStr:
    return reveal_type(remove_bool(value))  # revealed: ConstrainedToIntOrStr@validate & ~bool
```

If the callee's type variable has a bound or constraints of its own, only the part left over by the
`int` arm needs to satisfy them.

```py
from collections.abc import Callable

Bounded = TypeVar("Bounded", bound=str)
Constrained = TypeVar("Constrained", str, bytes)

def bounded(value: Callable[[], Bounded | int]) -> Bounded:
    raise NotImplementedError

def constrained(value: Callable[[], Constrained | int]) -> Constrained:
    raise NotImplementedError

def split_constraints(value: Callable[[], ConstrainedToIntOrStr | str]) -> None:
    reveal_type(bounded(value))  # revealed: str
    reveal_type(constrained(value))  # revealed: str
```

A caller variable with the upper bound `int | str` can also specialize to a subtype of `str`.
Inference preserves the part of that variable outside `int`. A constrained callee selects the
compatible declared constraint.

```py
UnionBound = TypeVar("UnionBound", bound=int | str)

def only_bound(value: Callable[[], UnionBound]) -> None:
    reveal_type(bounded(value))  # revealed: UnionBound@only_bound & ~int
    reveal_type(constrained(value))  # revealed: str
```

The caller's variable remains fixed. An unrestricted variable, or one permitting an incompatible
type, cannot be specialized just to make the call succeed:

```py
Unrestricted = TypeVar("Unrestricted")
Incompatible = TypeVar("Incompatible", int, complex)

def invalid_bound(value: Callable[[], Unrestricted | str]) -> None:
    bounded(value)  # error: [invalid-argument-type]

def invalid_constraints(value: Callable[[], Incompatible | str]) -> None:
    constrained(value)  # error: [invalid-argument-type]
```

## Passing the same constrained argument to `T | None` and `T`

The second argument in `collect(x, x)` supplies `U` as a lower bound on `T`. Choosing `T = U`
satisfies both parameters for either choice of `U`.

```py
from typing import TypeVar

T = TypeVar("T")
U = TypeVar("U", None, str)

def collect(first: T | None, second: T) -> list[T]:
    return [second] if first is None else [first, second]

def repeat(x: U) -> list[U]:
    # TODO: Infer list[U] from the arguments alone.
    result = collect(x, x)
    reveal_type(result)  # revealed: list[str | U@repeat]
    return result  # error: [invalid-explicit-return]
```

## Gradual types in union arms

When matching the caller's `U` against `T | A`, we infer `T` from the part of `U` outside the top
materialization of `A`: `U & ~Top[A]`.

```py
from collections.abc import Callable
from typing import Any
from typing_extensions import TypeAliasType, TypeVar

T = TypeVar("T", default=bytes)
Unrestricted = TypeVar("Unrestricted")
Disjoint = TypeVar("Disjoint", bound=int)
Gradual = TypeAliasType("Gradual", list[Any])

def aliased(value: Callable[[], T | tuple[Gradual]]) -> T:
    raise NotImplementedError

def inline(value: Callable[[], T | tuple[list[Any]]]) -> T:
    raise NotImplementedError

def unrestricted(value: Callable[[], Unrestricted | str]) -> None:
    # revealed: (Unrestricted@unrestricted & ~tuple[Top[list[Any]]]) | str
    reveal_type(inline(value))

def disjoint(value: Callable[[], Disjoint | str]) -> None:
    reveal_type(inline(value))  # revealed: Disjoint@disjoint | str
```

Here, `U` is assignable to `tuple[list[Any]]`, so only `str` contributes to the inferred `T`. This
holds whether `list[Any]` is written inline or wrapped in a lazy alias.

```py
U = TypeVar("U", bound=tuple[list[int]])

def outer(value: Callable[[], U | str]) -> None:
    reveal_type(aliased(value))  # revealed: str
    reveal_type(inline(value))  # revealed: str
```

Without the separate `str` member, the gradual arm covers the entire caller variable, so we use
`T`'s default.

```py
def covered_default(value: Callable[[], U]) -> None:
    reveal_type(inline(value))  # revealed: bytes
```

The uncovered portion of the caller's variable must still satisfy the callee's bound.

```py
Bounded = TypeVar("Bounded", bound=str)

def bounded(value: Callable[[], Bounded | tuple[list[Any]]]) -> Bounded:
    raise NotImplementedError

def invalid(value: Callable[[], Disjoint | str]) -> None:
    bounded(value)  # error: [invalid-argument-type]
```

## Gradual overload alternatives remain compatible with other arguments

An overload returning `Any` can satisfy a concrete callback return type independently of other
overloads.

```py
from collections.abc import Callable
from typing import Any, TypeVar, overload

T = TypeVar("T")

@overload
def source(key: int) -> Any: ...
@overload
def source(key: object) -> object: ...
def source(key: object) -> object:
    raise NotImplementedError

def consume(value: int) -> None:
    pass

def relay(source: Callable[[int], T], consume: Callable[[T], None]) -> None:
    consume(source(0))

relay(source, consume)
```

## Gradual container constraints preserve inference evidence

`Collection` inherits from `Container[Any]`, so inferring a type variable from a collection passed
to a contravariant `Container` must preserve the gradual constraint.

```py
from collections.abc import Container
from typing import Any, TypeVar

T = TypeVar("T")

def value(items: Container[T]) -> T:
    raise NotImplementedError

items: list[str] = []
reveal_type(value(items))  # revealed: Any
```

## Passing a constrained TypeVar to a function expecting a compatible constrained TypeVar

A constrained TypeVar should be assignable to a different constrained TypeVar if each constraint of
the actual TypeVar is equivalent to at least one constraint of the formal TypeVar. This commonly
arises when wrapping functions from external packages that define private TypeVars with the same
constraints.

See: <https://github.com/astral-sh/ty/issues/2728>

```py
from typing import TypeVar

T = TypeVar("T", int, str)
S = TypeVar("S", int, str)

def callee(x: T) -> T:
    return x

def caller(x: S) -> S:
    return callee(x)

reveal_type(caller(1))  # revealed: int
reveal_type(caller("hello"))  # revealed: str
```

A constrained TypeVar with a subset of constraints is also compatible:

```py
from typing import TypeVar

Wide = TypeVar("Wide", int, str, bytes)
Narrow = TypeVar("Narrow", int, str)

def wide(x: Wide) -> Wide:
    return x

def narrow(x: Narrow) -> Narrow:
    return wide(x)

reveal_type(narrow(1))  # revealed: int
reveal_type(narrow("hello"))  # revealed: str
```

Equivalent constraints also match when their union members appear in a different order. The caller's
type variable is preserved through the call:

```py
UnionT = TypeVar("UnionT", int | str, bytes)
UnionS = TypeVar("UnionS", str | int, bytes)

def union_callee(value: UnionT) -> UnionT:
    return value

def union_caller(value: UnionS) -> UnionS:
    result = union_callee(value)
    reveal_type(result)  # revealed: UnionS@union_caller
    return result  # ok
```

Two caller variables can also contribute bounds. Every choice for `Lower` is assignable to every
choice for `Upper`, so the two values together fit `Upper`. When the callback supplies only an upper
bound, the value alone determines the result.

```py
from typing import Callable, TypeVar

Result = TypeVar("Result", bool, int, object)
Lower = TypeVar("Lower", bool, int)
Upper = TypeVar("Upper", int, object)

def combine(x: Result, y: Result) -> Result:
    return x

def apply(x: Result, accept: Callable[[Result], None]) -> Result:
    accept(x)
    return x

def check_bounds(low: Lower, high: Upper, accept: Callable[[Upper], None]) -> None:
    reveal_type(combine(low, high))  # revealed: Upper@check_bounds
    reveal_type(combine(high, low))  # revealed: Upper@check_bounds
    reveal_type(apply(low, accept))  # revealed: Lower@check_bounds
```

Both choices of `Upper` let the callback accept a `bool`, so we infer `bool` for `Result`.

```py
def check_bool(flag: bool, accept: Callable[[Upper], None]) -> bool:
    result = apply(flag, accept)
    reveal_type(result)  # revealed: bool
    reveal_type(apply(True, accept))  # revealed: bool
    return result
```

When `V` is bounded by `int`, the narrowest declared choice that covers every `V` is `int`.

```py
V = TypeVar("V", bound=int)

def check_bounded(value: V, accept: Callable[[Upper], None]) -> None:
    reveal_type(apply(value, accept))  # revealed: int
```

A fixed constrained typevar and a gradual argument can provide separate bounds for another
constrained typevar. Both bounds are non-concrete, so we preserve their combined family solution
rather than adding the individual constraints `A` and `B` to it.

```py
from typing import Any

# It is important that this function takes in multiple parameters of type `Result`, so that we
# exercise a constraint set with multiple constraints in it.
def merge(left: T, right: T) -> T:
    return left

def check(marker: S, value: Any) -> None:
    result = merge(marker, value)
    # revealed: S@check | Any
    reveal_type(result)
```

## Promoting constrained arguments to a declared choice

`int` is the narrowest choice for `T` that accepts both `bool` and `int`. When `U` and `V` are both
`bool`, even `U | V` excludes the plain `int` returned by `zero`.

```py
from typing import TypeVar

T = TypeVar("T", int, object)
U = TypeVar("U", bool, int)
V = TypeVar("V", bool, int)

def zero(x: T, *rest: T) -> T:
    return 0

def one(x: U) -> U:
    result = zero(x)
    reveal_type(result)  # revealed: int
    return result  # error: [invalid-explicit-return]

def two(x: U, y: V) -> U | V:
    result = zero(x, y)
    reveal_type(result)  # revealed: int
    return result  # error: [invalid-explicit-return]
```

## Inferring a constrained type variable from a callback's union parameter

Neither `str` nor `bytes` works for every specialization of `U`. Taking `T = U` lets us forward a
callback that also accepts `None`.

```py
from typing import Callable, Literal, TypeVar

T = TypeVar("T", str, bytes)
U = TypeVar("U", str, bytes)

def send(f: Callable[[T | None], None]) -> T:
    raise NotImplementedError

def forward(f: Callable[[U | None], None]):
    reveal_type(send(f))  # revealed: U@forward
```

Accepting `""` in addition to `U` still doesn't guarantee the callback accepts every `str`. If it
accepts every `int`, we prefer that declared choice over `U`.

```py
S = TypeVar("S", str, bytes, int)

def choose(f: Callable[[S], None]) -> S:
    raise NotImplementedError

def check(f: Callable[[U | Literal[""]], None], g: Callable[[U | int], None]):
    reveal_type(choose(f))  # revealed: U@check
    reveal_type(choose(g))  # revealed: int
```

## Inferring a constrained type variable from a common subclass and a callback

`Both` fits all three constraints on `T`. The callback may accept only `A` or only `B`, so no single
declared choice works for every specialization of `U`. Taking `T = U` satisfies both arguments.

```py
from typing import Callable, TypeVar

class A: ...
class B: ...
class Both(A, B): ...

T = TypeVar("T", A, B, object)
U = TypeVar("U", A, B)

def apply(x: T, accept: Callable[[T], None]) -> T:
    accept(x)
    return x

def check(x: Both, accept: Callable[[U], None]) -> U:
    result = apply(x, accept)
    reveal_type(result)  # revealed: U@check
    return result
```

When `Wide` is either `A` or `object`, the callback always accepts an `A`. Choosing `B` or `object`
for `T` would fail when `Wide` is `A`.

```py
Wide = TypeVar("Wide", A, object)

def check_wide(x: Both, accept: Callable[[Wide], None]) -> A:
    result = apply(x, accept)
    reveal_type(result)  # revealed: A
    return result
```

## Inferring a constrained typevar from a bounded typevar

If the constraints of the caller's type variable are a subset of the callee's, we preserve it
through the generic call:

```py
from typing import TypeVar

T = TypeVar("T", int, str, bytes)
S = TypeVar("S", int, str)

def double(value: T) -> T:
    return value + value

def matching_constraints(value: S) -> S:
    result = double(value)
    reveal_type(result)  # revealed: S@matching_constraints
    return result
```

If the caller's type variable is bounded, however, we solve to a compatible callee constraint, and
so the caller's type variable is not preserved. Note that even if the caller's upper bound matches a
callee's constraint exactly, the caller may be specialized to a subtype of its upper bound, and so
preserving the type variable through the constrained call would be unsound.

```py
U = TypeVar("U", bound=bool)
V = TypeVar("V", bound=int)

def bounded(value: U) -> U:
    reveal_type(double(value))  # revealed: int
    return double(value)  # error: [invalid-explicit-return]

def same_bound(value: V) -> None:
    reveal_type(double(value))  # revealed: int
```

This also applies when the caller's type variable is nested in a wrapper type:

```py
def first(values: tuple[T]) -> T:
    return values[0]

def nested(values: tuple[U]) -> None:
    reveal_type(first(values))  # revealed: int
```

A bounded type variable may represent any subtype of its bound. In an invariant or contravariant
position, matching it to a constrained type variable could require accepting a value outside that
subtype, even if the bound matches one of the declared constraints:

```py
from collections.abc import Callable

def invariant(values: list[T]) -> T:
    return values[0]

def contravariant(consume: Callable[[T], None]) -> T:
    raise NotImplementedError

def caller(values: list[V], consume: Callable[[V], None]) -> None:
    # error: [invalid-argument-type] "No allowed specialization of `T` satisfies the inferred upper bound `V@caller`"
    # error: [invalid-argument-type] "Expected `list[int]`, found `list[V@caller]`"
    invariant(values)
    # error: [invalid-argument-type] "No allowed specialization of `T` satisfies the inferred upper bound `V@caller`"
    reveal_type(contravariant(consume))  # revealed: Unknown
```

If a type variable with a gradual upper bound matches multiple constraints, we solve to the gradual
type. The caller's type variable is similarly not preserved.

```py
from typing import Any

Gradual = TypeVar("Gradual", bound=Any)

def gradual_bound(value: Gradual) -> None:
    # TODO: This should reveal Any.
    reveal_type(double(value))  # revealed: Gradual@gradual_bound
    # TODO: This should reveal Any.
    reveal_type(first((value,)))  # revealed: Gradual@gradual_bound
```

This also applies with a nested gradual type:

```py
ConstrainedList = TypeVar("ConstrainedList", list[int], list[str])
GradualList = TypeVar("GradualList", bound=list[Any])

def constrained_list(value: ConstrainedList) -> ConstrainedList:
    return value

def gradual_list_bound(value: GradualList) -> None:
    # TODO: This should reveal list[Any].
    reveal_type(constrained_list(value))  # revealed: GradualList@gradual_list_bound
```

If a type variable with a gradual upper bound matches a single constraint, however, we solve to that
constraint instead of the gradual type:

```py
SingleConstraint = TypeVar("SingleConstraint", list[int], str)

def single_constraint(value: SingleConstraint) -> SingleConstraint:
    return value

def single_matching_constraint(value: GradualList) -> None:
    reveal_type(single_constraint(value))  # revealed: list[int]
```

## Selecting constraints for narrowed caller type variables

Caller type variables are not inferable when selecting a constraint for a callee's type variable:

```py
from typing import TypeVar

T = TypeVar("T", int, str)
ReversedT = TypeVar("ReversedT", str, int)
S = TypeVar("S")

def constrained(value: T) -> T:
    return value

def reversed_constraints(value: ReversedT) -> ReversedT:
    return value

def narrowed(value: S) -> None:
    if isinstance(value, str):
        reveal_type(constrained(value))  # revealed: str
        reveal_type(reversed_constraints(value))  # revealed: str
```

The caller's variable also remains fixed when the narrowed value is nested in a tuple:

```py
def constrained_tuple(value: tuple[T]) -> T:
    return value[0]

def narrowed_tuple(value: S) -> None:
    if isinstance(value, str):
        reveal_type(constrained_tuple((value,)))  # revealed: str
```

## Redundant callback bounds preserve constrained type-variable relationships

A contravariant callback can contribute both another constrained type variable and a redundant
`object` upper bound. The inferred result must retain the other type variable in either callback
order.

```py
from collections.abc import Callable
from typing import TypeVar

T = TypeVar("T", int, str)
S = TypeVar("S", int, str)

def select(first: Callable[[T], None], second: Callable[[T], None]) -> T:
    raise NotImplementedError

def forward_object(specific: Callable[[S], None], redundant: Callable[[object], None]) -> S:
    result = select(specific, redundant)
    reveal_type(result)  # revealed: S@forward_object
    return result

def forward_object_reversed(specific: Callable[[S], None], redundant: Callable[[object], None]) -> S:
    result = select(redundant, specific)
    reveal_type(result)  # revealed: S@forward_object_reversed
    return result
```

A union of the type variable's constraints is also a redundant upper bound, even though it is not
`object`.

```py
def forward_union(specific: Callable[[S], None], redundant: Callable[[int | str], None]) -> S:
    result = select(specific, redundant)
    reveal_type(result)  # revealed: S@forward_union
    return result

def forward_union_reversed(specific: Callable[[S], None], redundant: Callable[[int | str], None]) -> S:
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

TNominal = TypeVar("TNominal", Left, Right)
SNominal = TypeVar("SNominal", Left, Right)

def select_nominal(first: Callable[[TNominal], None], second: Callable[[TNominal], None]) -> TNominal:
    raise NotImplementedError

def forward_nominal(specific: Callable[[SNominal], None], redundant: Callable[[Base], None]) -> SNominal:
    result = select_nominal(specific, redundant)
    reveal_type(result)  # revealed: SNominal@forward_nominal
    return result

def forward_nominal_reversed(specific: Callable[[SNominal], None], redundant: Callable[[Base], None]) -> SNominal:
    result = select_nominal(redundant, specific)
    reveal_type(result)  # revealed: SNominal@forward_nominal_reversed
    return result
```

## Incompatible constraint sets

But a constrained TypeVar with constraints not satisfied by the formal TypeVar should still error:

```py
from typing import TypeVar

T = TypeVar("T", int, str)
U = TypeVar("U", int, bytes)

def target(x: T) -> T:
    return x

def source(x: U) -> U:
    return target(x)  # error: [invalid-argument-type]
```

## Constraint equivalence

We require equivalence rather than mere assignability when matching constraints. Constrained
TypeVars allow narrowing via `isinstance` checks in the function body, so a constraint that is a
strict subtype would be unsound. For example, a function constrained to `(int, str)` may narrow `T`
to `int` and return `int(x)`, which would violate a caller's `bool` constraint:

```py
from typing import TypeVar

T = TypeVar("T", int, str)
S = TypeVar("S", bool, str)

def f(x: T) -> T:
    return x

def g(x: S) -> S:
    return f(x)  # error: [invalid-argument-type]
```

## Inferring typevars in iterable parameters from literal string and bytes arguments

```py
from typing import Iterable, TypeVar
from typing_extensions import LiteralString

FlatT = TypeVar("FlatT")

def flatten(*iterables: Iterable[FlatT]) -> list[FlatT]:
    return [x for iterable in iterables for x in iterable]

def flatten_covariant(*iterables: Iterable[FlatT]) -> tuple[FlatT, ...]:
    return tuple(x for iterable in iterables for x in iterable)

# TODO: revealed: list[LiteralString | int]
reveal_type(flatten("abc", (1, 2, 3)))  # revealed: list[str | int]
# TODO: revealed: tuple[LiteralString | Literal[1, 2, 3], ...]
reveal_type(flatten_covariant("abc", (1, 2, 3)))  # revealed: tuple[str | Literal[1, 2, 3], ...]

def literal_string_case(literal_string: LiteralString):
    # TODO: revealed: list[LiteralString | int]
    reveal_type(flatten(literal_string, (1, 2, 3)))  # revealed: list[str | int]

def literal_string_case(string: str):
    reveal_type(flatten(string, (1, 2, 3)))  # revealed: list[str | int]

reveal_type(flatten(b"abc"))  # revealed: list[int]
reveal_type(flatten(b"abc", ("x",)))  # revealed: list[int | str]
# TODO: we could have `Literal[97, 98, 99]` instead of `int` in the next two lines
reveal_type(flatten_covariant(b"abc"))  # revealed: tuple[int, ...]
reveal_type(flatten_covariant(b"abc", ("x",)))  # revealed: tuple[int | Literal["x"], ...]
```

## Inferring typevars in intersections (formal type position)

```py
from typing import TypeVar, Iterable
from ty_extensions import Intersection

T = TypeVar("T")

class Foo: ...

def foo(x: Intersection[Iterable[T], Foo]) -> T:
    return next(iter(x))

class Bar(list[int], Foo): ...

reveal_type(foo(Bar()))  # revealed: int
```

## Inferring typevars in intersections (actual type position)

```py
from typing import TypeVar, Sequence, Iterable

T = TypeVar("T")

def first(iterable: Iterable[T]) -> T:
    return next(iter(iterable))

def narrowed_via_isinstance(x: Sequence[str] | int):
    if isinstance(x, int):
        reveal_type(x)  # revealed: int
    else:
        reveal_type(x)  # revealed: Sequence[str] & ~int
        reveal_type(first(x))  # revealed: str

def narrowed_via_truthiness(y: list[str]):
    if y:
        reveal_type(y)  # revealed: list[str] & ~AlwaysFalsy
        reveal_type(first(y))  # revealed: str
```

## Inferring typevars in intersections (actual type position, multiple positive types)

An intersection in actual-argument positions can result in multiple valid specializations of a
generic call. In this case, we intersect the specialized return types.

```py
from typing import Sequence, TypeVar
from ty_extensions import Intersection

class Base: ...
class Sub1(Base): ...
class Sub2(Base): ...
class Unrelated1: ...
class Unrelated2: ...

T = TypeVar("T", bound=Base)

def first(x: Sequence[T]) -> T:
    return x[0]
```

Both positive elements satisfy the bound, so both specializations contribute to the return type:

```py
def _(x: Intersection[Sequence[Sub1], Sequence[Sub2]]) -> None:
    reveal_type(first(x))  # revealed: Sub1 & Sub2
```

Elements that do not satisfy the bound are ignored. Every valid specialization still contributes to
the return type:

```py
def _(x: Intersection[Sequence[Sub1], Sequence[Unrelated1]]) -> None:
    reveal_type(first(x))  # revealed: Sub1

def _(x: Intersection[Sequence[Sub1], Sequence[Sub2], Sequence[Unrelated1]]) -> None:
    reveal_type(first(x))  # revealed: Sub1 & Sub2
```

If neither positive element produces a valid specialization, both rejected alternatives contribute
to the bound violation:

```py
def _(x: Intersection[Sequence[Unrelated1], Sequence[Unrelated2]]) -> None:
    # error: [invalid-argument-type] "Argument to function `first` is incorrect: Argument type `Unrelated1 & Unrelated2` does not satisfy upper bound `Base` of type variable `T`"
    reveal_type(first(x))  # revealed: Unknown
```

## Intersection alternatives with contravariant constraints

Because `Sink` is contravariant, passing a `Sink[A]` to a `Sink[T]` parameter requires `T` to be
assignable to `A`. The intersection offers two alternative constraints: `T` is assignable to `A` or
to `B`. The value argument selects the compatible alternative, regardless of argument order:

```py
from typing import Generic, TypeVar
from ty_extensions import Intersection

T = TypeVar("T")
T_contra = TypeVar("T_contra", contravariant=True)

class Sink(Generic[T_contra]):
    def put(self, value: T_contra) -> None: ...

class A: ...
class B: ...
class C: ...

def choose(sink: Sink[T], value: T) -> T:
    return value

def choose_reversed(value: T, sink: Sink[T]) -> T:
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

With no second argument, both alternatives are valid. Each specialization accepts the sink, and
their return types are intersected:

```py
def element(sink: Sink[T]) -> T:
    raise NotImplementedError

def _(sink: Intersection[Sink[A], Sink[B]]) -> None:
    reveal_type(element(sink))  # revealed: A & B
```

If multiple distinct alternatives are valid but their intersection is not, the compatible return
types are unioned:

```py
from collections.abc import Sequence

def make_list(sink: Sink[list[T]]) -> list[T]:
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
U = TypeVar("U")
T_co = TypeVar("T_co", covariant=True)
U_co = TypeVar("U_co", covariant=True)

class Pair(Generic[T_co, U_co]):
    def get(self) -> tuple[T_co, U_co]:
        raise NotImplementedError

def select(source: Pair[T, U], sink: Sink[T]) -> U:
    return source.get()[1]

def _(source: Intersection[Pair[A, B], Pair[B, C]], sink: Sink[A]) -> None:
    reveal_type(select(source, sink))  # revealed: B
```

## Nested variance in intersection inference

A covariant source nested inside a contravariant sink reverses the direction of the constraint. The
value must satisfy both source element types:

```py
from typing import Generic, TypeVar
from ty_extensions import Intersection

T = TypeVar("T")
T_co = TypeVar("T_co", covariant=True)
T_contra = TypeVar("T_contra", contravariant=True)

class Source(Generic[T_co]):
    def get(self) -> T_co:
        raise NotImplementedError

class Sink(Generic[T_contra]):
    def put(self, value: T_contra) -> None: ...

class A: ...
class B: ...
class C(A, B): ...

def choose(value: T, sink: Sink[Source[T]]) -> T:
    return value

def _(both: C, only_a: A, sink: Sink[Intersection[Source[A], Source[B]]]) -> None:
    reveal_type(choose(both, sink))  # revealed: C
    # error: [invalid-argument-type]
    choose(only_a, sink)
```

## Bounds and constraints on intersection alternatives

Only alternatives satisfying a declared bound or constraint contribute to inference. Each accepted
specialization contributes its return type to the intersection. A constrained type variable is
solved to one declared constraint in each specialization, not to the intersection itself:

```py
from typing import Generic, TypeVar
from ty_extensions import Intersection

T_co = TypeVar("T_co", covariant=True)
T_contra = TypeVar("T_contra", contravariant=True)

class Source(Generic[T_co]):
    def get(self) -> T_co:
        raise NotImplementedError

class Base: ...
class A(Base): ...
class B(Base): ...
class C: ...
class D: ...

BoundedT = TypeVar("BoundedT", bound=Base)

def bounded(source: Source[BoundedT]) -> BoundedT:
    return source.get()

ConstrainedT = TypeVar("ConstrainedT", A, B)

def constrained(source: Source[ConstrainedT]) -> ConstrainedT:
    return source.get()

def _(both: Intersection[Source[A], Source[B]], mixed: Intersection[Source[A], Source[C]]) -> None:
    reveal_type(bounded(both))  # revealed: A & B
    reveal_type(constrained(both))  # revealed: A & B
    reveal_type(bounded(mixed))  # revealed: A
    reveal_type(constrained(mixed))  # revealed: A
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

For a contravariant sink, the declared constraint must be a subtype of the sink's element type. A
sink accepting only a strict subclass of `A` cannot select `A`; neither unrelated sink can select
any declared constraint:

```py
class Sink(Generic[T_contra]):
    def put(self, value: T_contra) -> None: ...

class SubA(A): ...
class Marker: ...

def constrained_sink(sink: Sink[ConstrainedT]) -> ConstrainedT:
    raise NotImplementedError

def _(narrow: Intersection[Sink[SubA], Marker], unrelated: Intersection[Sink[C], Sink[D]]) -> None:
    # error: [invalid-argument-type] "No allowed specialization of `ConstrainedT` satisfies the inferred upper bound `SubA`"
    reveal_type(constrained_sink(narrow))  # revealed: Unknown
    # error: [invalid-argument-type] "No allowed specialization of `ConstrainedT` satisfies the inferred upper bounds"
    reveal_type(constrained_sink(unrelated))  # revealed: Unknown
```

Each valid sink specialization contributes its return type:

```py
def _(sink: Intersection[Sink[A], Sink[B]]) -> None:
    reveal_type(constrained_sink(sink))  # revealed: A & B
```

## Fixed outer variables in intersection inference

A caller's type variable must satisfy the callee's declaration for every type the caller permits. An
unrelated intersection member cannot make an unrestricted type variable satisfy a bound or make
incompatible declared constraints compatible:

```py
from typing import Generic, TypeVar
from ty_extensions import Intersection

T_co = TypeVar("T_co", covariant=True)

class Source(Generic[T_co]):
    def get(self) -> T_co:
        raise NotImplementedError

class Marker: ...

BoundedT = TypeVar("BoundedT", bound=str)

def bounded(source: Source[BoundedT]) -> BoundedT:
    return source.get()

ConstrainedT = TypeVar("ConstrainedT", int, str)

def constrained(source: Source[ConstrainedT]) -> ConstrainedT:
    return source.get()

S = TypeVar("S")

def unrestricted(source: Intersection[Source[S], Marker]) -> None:
    # error: [invalid-argument-type]
    reveal_type(bounded(source))  # revealed: Unknown

S_constrained = TypeVar("S_constrained", int, bytes)

def incompatible(source: Intersection[Source[S_constrained], Marker]) -> None:
    # error: [invalid-argument-type]
    reveal_type(constrained(source))  # revealed: Unknown
```

A compatible outer variable keeps its identity. A separate valid intersection member can satisfy the
parameter independently of the outer variable:

```py
S_bounded = TypeVar("S_bounded", bound=str)

def compatible(source: Intersection[Source[S_bounded], Marker]) -> None:
    reveal_type(bounded(source))  # revealed: S_bounded@compatible

S_matching = TypeVar("S_matching", int, str)

def compatible_constraints(source: Intersection[Source[S_matching], Marker]) -> None:
    reveal_type(constrained(source))  # revealed: S_matching@compatible_constraints

def independent(source: Intersection[Source[S], Source[str]]) -> None:
    reveal_type(bounded(source))  # revealed: str
```

An unrestricted parameter accepts both the caller's type variable and a separate string element.
Both specializations contribute to the intersection of return types:

```py
def unbounded(value: Source[S]) -> S:
    return value.get()

def intersected_outer(value: Intersection[Source[S], Source[str]]) -> None:
    reveal_type(unbounded(value))  # revealed: S@intersected_outer & str
```

## Gradual evidence in intersection inference

Narrowing a gradual argument to a source retains the source's known element type during inference.
The result currently loses its gradual component, but cannot discard the string contribution and
claim that the returned value supports integer-only methods:

```py
from typing import Any, Generic, TypeVar

T = TypeVar("T")
T_co = TypeVar("T_co", covariant=True)

class Source(Generic[T_co]):
    def get(self) -> T_co:
        raise NotImplementedError

class StrSource(Source[str]): ...

def choose(value: T, source: Source[T]) -> T:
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

BoundedT = TypeVar("BoundedT", bound=int)

def bounded(source: Source[BoundedT]) -> BoundedT:
    return source.get()

ConstrainedT = TypeVar("ConstrainedT", int, bytes)

def constrained(source: Source[ConstrainedT]) -> ConstrainedT:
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
from typing import Generic, TypeVar

SourceT = TypeVar("SourceT", covariant=True)
ElementT = TypeVar("ElementT")

class Source(Generic[SourceT]):
    def get(self) -> SourceT:
        raise NotImplementedError

class A: ...
class B: ...
class ASource(Source[A]): ...
class BSource(Source[B]): ...

def element(x: Source[ElementT]) -> ElementT:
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
from typing import Generic, TypeVar
from typing_extensions import TypeAliasType
from ty_extensions import Intersection

SourceT = TypeVar("SourceT", covariant=True)
T = TypeVar("T")
U = TypeVar("U")

class Source(Generic[SourceT]):
    def get(self) -> SourceT:
        raise NotImplementedError

class A: ...
class B: ...

Pair = TypeAliasType("Pair", tuple[T, U], type_params=(T, U))

def aliased_pair(value: Source[T]) -> Pair[T, U]:
    raise NotImplementedError

def _(value: Intersection[Source[A], Source[B]]) -> None:
    # `U` becomes `Unknown` in both specializations; `T` is inferred separately as `A` and `B`
    reveal_type(aliased_pair(value))  # revealed: tuple[A, Unknown] & tuple[B, Unknown]
```

## Constructor inference from intersection arguments

```py
from typing import Generic, TypeVar
from ty_extensions import Intersection

SourceT = TypeVar("SourceT", covariant=True)
ElementT = TypeVar("ElementT")

class Source(Generic[SourceT]):
    def get(self) -> SourceT:
        raise NotImplementedError

class A: ...
class ConcreteElement: ...

class FixedReceiverConstructor(Generic[ElementT]):
    item: ElementT

    def __new__(
        cls: "type[FixedReceiverConstructor[ConcreteElement]]",
        value: Source[ElementT],
    ) -> "FixedReceiverConstructor[ElementT]":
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
from typing import Callable, Generic, TypeVar
from ty_extensions import Intersection

class A: ...
class B: ...

FSourceT = TypeVar("FSourceT", covariant=True)
FElementT = TypeVar("FElementT")

class F(Generic[FSourceT]):
    def use(self, callback: Callable[[FSourceT], int]) -> int:
        raise NotImplementedError

def return_f(x: F[FElementT]) -> F[FElementT]:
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
values compatible with the same `ElementT`:

```py
from typing import Generic, TypeVar
from ty_extensions import Intersection

SourceT = TypeVar("SourceT", covariant=True)
ElementT = TypeVar("ElementT")

class Source(Generic[SourceT]):
    def get(self) -> SourceT:
        raise NotImplementedError

class A: ...
class B: ...
class D: ...

def correlated(x: Source[ElementT], y: Source[ElementT]) -> ElementT:
    raise NotImplementedError
```

Since `Source` is covariant, `ElementT` can be a union containing the element types selected from
both arguments. Selecting `A` or `B` from `x` and `B` or `D` from `y` gives four valid
specializations: `A | B`, `A | D`, `B`, and `B | D`. Intersecting these return types gives
`(B & A) | (B & D)`.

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
contain `Box[A]`, inference selects `ElementT = A`:

```py
InvariantT = TypeVar("InvariantT")

class Box(Generic[InvariantT]):
    value: InvariantT

class Marker: ...

def invariant_correlated(x: Box[ElementT], y: Box[ElementT]) -> ElementT:
    raise NotImplementedError

def _(
    x: Intersection[Box[A], Marker],
    y: Intersection[Box[A], D],
) -> None:
    reveal_type(invariant_correlated(x, y))  # revealed: A
```

The first argument below requires `ElementT = A`, while the second requires `ElementT = B`. The
unrelated `Marker` and `D` intersection elements do not resolve that conflict, so no specialization
accepts both arguments. For error recovery, inference merges `A` and `B`; neither argument matches
the resulting `Box[A | B]` parameter type:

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
from typing import Any, Callable, TypeVar, overload

T = TypeVar("T")
R = TypeVar("R")

def keep(f: Callable[[T], R]) -> Callable[[T], R]:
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
from typing import Concatenate, ParamSpec

P = ParamSpec("P")

def keep_with_tail(f: Callable[Concatenate[T, P], R]) -> Callable[Concatenate[T, P], R]:
    return f

reveal_type(keep_with_tail(f)(1))  # revealed: bytes
```

## Overlapping overloads in generic callbacks

Overlapping overloads do not promise all of their return types simultaneously. A generic wrapper
should infer the return type of the first applicable overload, just like a direct call:

```py
from typing import Callable, TypeVar, overload
from ty_extensions import Intersection

T = TypeVar("T")
R = TypeVar("R")

class A: ...
class B: ...
class Both(A, B): ...

def invoke(callback: Callable[[T], R], value: T) -> R:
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

Overloaded protocol methods have the same limitation. This also affects `operator.mul` with a
`Fraction` argument ([ty#4593](https://github.com/astral-sh/ty/issues/4593)):

```py
from fractions import Fraction
from operator import mul

def left(value: Fraction) -> None:
    # TODO: Infer `Fraction` from the first applicable overload of `Fraction.__mul__`.
    reveal_type(mul(value, 2))  # revealed: Never

def right(value: Fraction) -> None:
    # TODO: Infer `Fraction` from the first applicable overload of `Fraction.__rmul__`.
    reveal_type(mul(2, value))  # revealed: Never
```

## Intersection arguments with variadic parameters

Homogeneous unpacked tuple annotations on starred parameters can be validated for each
specialization, just like `*args: ElementT`. Both direct and unpacked arguments contribute to the
inferred return type:

```py
from typing import Generic, TypeVar
from typing_extensions import Unpack
from ty_extensions import Intersection

SourceT = TypeVar("SourceT", covariant=True)
ElementT = TypeVar("ElementT")

class Source(Generic[SourceT]):
    def get(self) -> SourceT:
        raise NotImplementedError

class A: ...
class B: ...
class D: ...

def with_starred(x: Source[ElementT], *args: Unpack[tuple[ElementT, ...]]) -> ElementT:
    raise NotImplementedError

def _(x: Intersection[Source[A], Source[B]], value: D, values: tuple[D, ...]) -> None:
    reveal_type(with_starred(x, value))  # revealed: (A & B) | D
    reveal_type(with_starred(x, *values))  # revealed: (A & B) | D
```

## Gradual intersection arguments

A gradually narrowed source contributes its known element types to inference:

```py
from typing import Any, Generic, TypeVar
from ty_extensions import Intersection

SourceT = TypeVar("SourceT", covariant=True)
ElementT = TypeVar("ElementT")

class Source(Generic[SourceT]):
    def get(self) -> SourceT:
        raise NotImplementedError

class A: ...
class B: ...
class ASource(Source[A]): ...
class BSource(Source[B]): ...

def element(x: Source[ElementT]) -> ElementT:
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

def correlated(x: Source[ElementT], y: Source[ElementT]) -> ElementT:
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
def element_with_other(x: Source[ElementT], other: object) -> tuple[ElementT, Any]:
    return x.get(), other

def _(x: Intersection[Source[A], Source[B]], other) -> None:
    reveal_type(element_with_other(x, other))  # revealed: tuple[A, Any] & tuple[B, Any]
```

## Intersection arguments do not hide argument errors

Every specialization of a generic call must accept all of its arguments, including parameters
without type variables. The intersection below provides two choices for `T`, but neither choice
makes a string a valid `int` argument.

```py
from typing import Generic, TypeVar
from ty_extensions import Intersection

SourceT = TypeVar("SourceT", covariant=True)
T = TypeVar("T")
U = TypeVar("U")

class Source(Generic[SourceT]):
    def get(self) -> SourceT:
        raise NotImplementedError

class A: ...
class B: ...

def with_fixed(source: Source[T], other: int) -> T:
    return source.get()

def _(source: Intersection[Source[A], Source[B]]) -> None:
    # The revealed return type comes from error recovery, not from a valid call specialization.
    # error: [invalid-argument-type]
    reveal_type(with_fixed(source, "bad"))  # revealed: A | B
```

An invalid union member still makes an argument incompatible, even when its other member provides a
type-variable assignment. Neither choice for `T` makes `None` a valid `list[U]` argument:

```py
def with_list(source: Source[T], values: list[U]) -> tuple[T, U]:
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
from typing import Generic, TypeVar
from ty_extensions import Intersection

SourceT = TypeVar("SourceT", covariant=True)
T = TypeVar("T")

class Source(Generic[SourceT]):
    def get(self) -> SourceT:
        raise NotImplementedError

class A: ...
class B: ...

def make_list(source: Source[T]) -> list[T]:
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
from typing_extensions import TypeAliasType

Mutable = TypeAliasType("Mutable", list[T], type_params=(T,))

def aliased_list(source: Source[T]) -> Mutable[T]:
    return []

def _(source: Intersection[Source[A], Source[B]]) -> None:
    reveal_type(aliased_list(source))  # revealed: list[A | B]
```

An invariant parameter that has the same inferred type in every specialization does not prevent the
independent, covariant part of the return type from being intersected:

```py
U = TypeVar("U")

def with_fixed_list(source: Source[T], value: U) -> tuple[T, list[U]]:
    return source.get(), [value]

def _(source: Intersection[Source[A], Source[B]], value: str) -> None:
    reveal_type(with_fixed_list(source, value))  # revealed: tuple[A, list[str]] & tuple[B, list[str]]
```

### Defaulted return type variables

A fixed default gives the same type in every specialization. Even an invariant `list[int]` default
therefore allows the independently inferred `T` to be refined:

```py
from typing import Generic
from typing_extensions import TypeVar
from ty_extensions import Intersection

SourceT = TypeVar("SourceT", covariant=True)
T = TypeVar("T")

class Source(Generic[SourceT]):
    def get(self) -> SourceT:
        raise NotImplementedError

class A: ...
class B: ...

FixedU = TypeVar("FixedU", default=list[int])

def fixed_default(value: Source[T]) -> tuple[T, FixedU]:
    raise NotImplementedError

def _(value: Intersection[Source[A], Source[B]]) -> None:
    reveal_type(fixed_default(value))  # revealed: tuple[A, list[int]] & tuple[B, list[int]]
```

A default that depends on an inferred variable can produce varying invariant types. Applying
`DefaultU = list[T]` separately produces incompatible `list[A]` and `list[B]` specializations, so
inference retains the merged `list[A | B]` result instead of intersecting them to `Never`:

```py
DefaultU = TypeVar("DefaultU", default=list[T])

def defaulted(value: Source[T]) -> DefaultU:
    raise NotImplementedError

def _(value: Intersection[Source[A], Source[B]]) -> None:
    reveal_type(defaulted(value))  # revealed: list[A | B]
```

### Mutable returns from alternative specializations

Each sink accepts one of the two possible element types. Both complete specializations can return a
mutable list, but merging their element types does not produce a specialization accepted by either
sink. The call retains the union of the separately specialized list types:

```py
from typing import Generic
from typing_extensions import TypeVar
from ty_extensions import Intersection

SinkT = TypeVar("SinkT", contravariant=True)
T = TypeVar("T")

class Sink(Generic[SinkT]):
    def put(self, value: SinkT) -> None: ...

class A: ...
class B: ...
class ASink(Sink[A]): ...
class BSink(Sink[B]): ...

def make_list(sink: Sink[T]) -> list[T]:
    return []

def _(sink: Intersection[ASink, BSink]) -> None:
    reveal_type(make_list(sink))  # revealed: list[A] | list[B]

    result: list[A] | list[B] = make_list(sink)
    reveal_type(result)  # revealed: list[A] | list[B]
```

A call with an unbound type variable retains the separately specialized list types:

```py
U = TypeVar("U", default=bytes)

def collect_pairs(items: tuple[list[T], list[U]] | tuple[list[int], list[T]]) -> list[tuple[T, U]]:
    return []

def _(items: tuple[list[int], list[str]]) -> None:
    reveal_type(collect_pairs(items))  # revealed: list[tuple[int, str]] | list[tuple[str, bytes]]
```

Evidence from another argument can leave only one valid specialization. A supplied value of type `A`
selects the `A` specialization:

```py
def with_value(sink: Sink[T], value: T) -> list[T]:
    return [value]

def _(sink: Intersection[ASink, BSink], value: A) -> None:
    reveal_type(with_value(sink, value))  # revealed: list[A]
```

If a nested callback accepts each distinct specialization of the list but not the merged
`list[A | B]`, we retain the union of the separately specialized list types:

```py
from collections.abc import Callable, Sequence
from typing import overload
from typing_extensions import Unpack

SourceT = TypeVar("SourceT", covariant=True)

class Source(Generic[SourceT]):
    def get(self) -> SourceT:
        raise NotImplementedError

def consume_lists(items: list[A] | list[B]) -> None: ...
@overload
def collect(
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
from typing import TypeVar

T = TypeVar("T")

def row(value: T) -> tuple[list[T]]:
    return ([value],)

Row = tuple[list[int | None] | list[str | None]]

def _(rows: list[Row], flag: bool):
    compatible = [row(None)] if flag else rows
    reveal_type(compatible)  # revealed: list[tuple[list[int | None] | list[str | None]]]

    widened = [row(b"x")] if flag else rows
    # revealed: list[tuple[list[int | None] | list[str | None]] | tuple[list[bytes]]] | list[tuple[list[int | None] | list[str | None]]]
    reveal_type(widened)
```

### Mutable components in inferred return types

Invariant components also matter when the return annotation is just a type variable. Inferring
`R = list[A]` and `R = list[B]` from callback signatures does not make those returns safe to
intersect. Inference retains `list[A] | list[B]`:

```py
from collections.abc import Callable
from typing import TypeVar
from ty_extensions import Intersection

R = TypeVar("R")

class A: ...
class B: ...

def invoke(callback: Callable[[object], R], value: object) -> R:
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

InputT = TypeVar("InputT")

def invoke_all(callback: Callable[[InputT], R], value: InputT) -> R:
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
from typing import Generic

T = TypeVar("T", covariant=True)
U = TypeVar("U")

class Wrapper(Generic[T, U]):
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
from typing import Callable, Generic, TypeVar

V = TypeVar("V")
V_co = TypeVar("V_co", covariant=True)

class Covariant(Generic[V_co]):
    def get(self) -> V_co:
        raise NotImplementedError

class Invariant(Generic[V]):
    value: V

def first_value(mapping: Callable[[], V | Invariant[V] | Covariant[V]]) -> V:
    raise NotImplementedError

def forward(mapping: V | Invariant[V] | Covariant[V]) -> V:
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
def make_list(mapping: Callable[[], V | Invariant[V] | Covariant[V]]) -> list[V]:
    return []

def make_sink(mapping: Callable[[], V | Invariant[V] | Covariant[V]]) -> Callable[[V], None]:
    return lambda value: None

def wrapped_returns(mapping: V | Invariant[V] | Covariant[V]) -> None:
    # revealed: list[V@wrapped_returns | Invariant[V@wrapped_returns]]
    reveal_type(make_list(lambda: mapping))
    reveal_type(make_sink(lambda: mapping))  # revealed: (V@wrapped_returns | Invariant[V@wrapped_returns], /) -> None
```

### Inferred TypedDict return alternatives

Writable `TypedDict` fields are invariant even when the dictionaries have no type parameters. A
fresh `{}` can be typed as either dictionary below because their fields are optional. Inference
retains the union of these return types rather than their disjoint intersection, `Never`:

```py
from typing import Callable, TypedDict, TypeVar
from ty_extensions import Intersection

R = TypeVar("R")

class IntDict(TypedDict, total=False):
    value: int

class StrDict(TypedDict, total=False):
    value: str

def invoke(callback: Callable[[], R]) -> R:
    return callback()

def _(callback: Intersection[Callable[[], IntDict], Callable[[], StrDict]]) -> None:
    reveal_type(invoke(callback))  # revealed: IntDict | StrDict
```

### Inferred protocol return alternatives

Even without type parameters, protocol returns can contain incompatible invariant members. Inference
retains the union when the callback signatures expose different mutable list types:

```py
from typing import Callable, Protocol, TypeVar
from ty_extensions import Intersection

class A: ...
class B: ...
class Both(A, B): ...

class IntList(Protocol):
    value: list[int]

class StrList(Protocol):
    value: list[str]

T = TypeVar("T")
R = TypeVar("R")

def invoke(callback: Callable[[T], R], value: T) -> R:
    return callback(value)

def _(callback: Intersection[Callable[[A], IntList], Callable[[B], StrList]]) -> None:
    reveal_type(invoke(callback, Both()))  # revealed: IntList | StrList
```

### Inferred stateful callable return alternatives

A returned callable can capture mutable state. Giving the same callable both signatures could allow
an `A` to be stored and later returned as a `B`. Inference retains separate callable return
alternatives instead of exposing both signatures through the same potentially stateful result:

```py
from typing import Callable, TypeVar
from ty_extensions import Intersection

class A: ...
class B: ...
class Both(A, B): ...

T = TypeVar("T")
R = TypeVar("R")

def invoke(callback: Callable[[object], R], value: object) -> R:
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

I = TypeVar("I", contravariant=True)
O = TypeVar("O", covariant=True)

class Stateful(Protocol[I, O]):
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
U = TypeVar("U")

def remember_first(convert: Callable[[T], U]) -> Callable[[T], U]:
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
def defer(convert: Callable[[T], U], value: T) -> Callable[[], U]:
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
from typing import Callable, Concatenate, ParamSpec, TypeVar, overload

P = ParamSpec("P")
R = TypeVar("R")

def remember_first(convert: Callable[Concatenate[int, P], R]) -> Callable[P, R]:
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

## Inferring type arguments through recursive aliases

Generic calls infer leaf types from already-annotated recursive values. The argument can use a
structurally equivalent alias or spell out the outer tuple. A tuple parameter can also receive a
recursive alias, and separate occurrences of an alias contribute their own leaf types.

```py
from typing import TypeVar

T = TypeVar("T")
U = TypeVar("U")
Tree = tuple[T, "Tree[T] | None"]
OtherTree = tuple[T, "OtherTree[T] | None"]

def leaf(value: Tree[U]) -> U:
    return value[0]

def first(value: tuple[U, object]) -> U:
    return value[0]

def either_leaf(value: tuple[Tree[U], Tree[U]]) -> U:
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
from typing import TypeVar

T = TypeVar("T")
U = TypeVar("U")
V = TypeVar("V")
Levels = tuple[T, Sequence["Levels[U, V, int]"]]

def grandchild_value(value: Levels[object, object, U]) -> U:
    return value[1][0][1][0][0]

def probe(value: Levels[int, str, bytes]):
    reveal_type(grandchild_value(value))  # revealed: bytes
```

## Recursive alias in a generic call's return type

We infer `Tree[V]` for `subtree(entry)` even when the caller expects `V`. This call used to
[overflow the stack](https://github.com/astral-sh/ty/issues/4972).

```py
from typing import TypeVar, cast
from typing_extensions import TypeAliasType

K = TypeVar("K")
T = TypeVar("T")
V = TypeVar("V")
Tree = TypeAliasType("Tree", T | tuple["Tree[T]", ...], type_params=(T,))

def subtree(entry: tuple[K, Tree[T]]) -> Tree[T]:
    return entry[1]

def cast_leaf(entry: tuple[V, V]) -> V:
    return cast(V, subtree(entry))  # ok

def leaf(entry: tuple[V, V]) -> V:
    # error: [invalid-explicit-return] "expected `V@leaf`, found `Tree[V@leaf]`"
    return subtree(entry)
```

## Recursive alias in a generic return union

Checking `g(x)` against the caller's return annotation used to
[overflow the stack](https://github.com/astral-sh/ty/issues/5114). Passing a string to `g` is valid,
but its result need not match the caller's `T | Tree[T]`.

```py
from typing import TypeVar, Union

T = TypeVar("T")
Tree = list[Union[list[list[T]], "Tree[T]"]]

def g(x: T) -> T | Tree[T]:
    return x

def good(x: T) -> T | Tree[T]:
    return g(x)  # ok

def bad(x: T) -> T | Tree[T]:
    # error: [invalid-explicit-return]
    return g("s")
```

## Recursive protocol bound with a generic method

`Node.label` accepts a `str` and returns another `Node` with its label. Matching `Tree.label`
specializes its method variable `V` to `str` and checks `Tree` against `Node` again. `Twig.label`
returns the wrong label type even though the recursive part matches.

```py
from typing import Protocol, TypeVar

class Node(Protocol):
    def label(self, value: str) -> tuple["Node", str]: ...

V = TypeVar("V")
T = TypeVar("T", bound=Node)

class Tree:
    def label(self, value: V) -> tuple["Tree", V]:
        return self, value

class Twig:
    def label(self, value: V) -> tuple["Twig", bytes]:
        return self, b""

def keep(node: T) -> T:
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
from typing import Protocol, TypeVar

T = TypeVar("T")
I = TypeVar("I", bound=int)

class GenericSetter:
    @property
    def value(self) -> object:
        return None

    @value.setter
    def value(self, value: T) -> None: ...

class BoundedSetter:
    @property
    def value(self) -> object:
        return None

    @value.setter
    def value(self, value: I) -> None: ...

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
from typing import Protocol, TypeVar

T = TypeVar("T")

class ListSetter:
    @property
    def value(self) -> object:
        return None

    @value.setter
    def value(self, value: list[T]) -> None: ...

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
from typing import Protocol, TypeVar

T = TypeVar("T", int, str)

class ConstrainedSetter:
    @property
    def value(self) -> object:
        return None

    @value.setter
    def value(self, value: T) -> None: ...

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
from typing import TypeVar

I = TypeVar("I")
O = TypeVar("O")

def inner(value: I) -> list[I] | I | None:
    raise NotImplementedError

def outer(value: O) -> list[O] | O | None:
    # revealed: list[O@outer] | O@outer | None
    return reveal_type(inner(value))

def sequence_inner(value: I) -> Sequence[I] | I | None:
    raise NotImplementedError

def sequence_outer(value: O) -> Sequence[O] | O | None:
    # revealed: Sequence[O@sequence_outer] | O@sequence_outer | None
    return reveal_type(sequence_inner(value))
```

An invariant context can still widen the element type when needed to match the enclosing return
annotation.

```py
def singleton(value: I) -> list[I]:
    return [value]

def optional_singleton(value: O) -> list[O | None]:
    # revealed: list[O@optional_singleton | None]
    return reveal_type(singleton(value))
```

A callable context contributes both parameter and return constraints on the same path. Their
combined evidence must still determine an invariant preference.

```py
from collections.abc import Callable

def identity_callback(value: I) -> Callable[[I], I]:
    return lambda item: item

def optional_callback(value: O) -> Callable[[O | None], O | None]:
    # revealed: (O@optional_callback | None, /) -> O@optional_callback | None
    return reveal_type(identity_callback(value))
```

When the second item is a string, the pair fits `tuple[object, str]`, so the callback's parameter
can widen to `str`. An integer second item rules out that alternative, so the first item must retain
its literal type.

```py
from typing import Literal

T = TypeVar("T")
U = TypeVar("U")

def pair(first: T, second: U, visit: Callable[[T, U], object]) -> tuple[tuple[T, U]]:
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
def pair_reversed(second: U, first: T, visit: Callable[[T, U], object]) -> tuple[tuple[T, U]]:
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
V = TypeVar("V")

def triple(a: T, b: U, c: V, visit: Callable[[T, U, V], object]) -> tuple[tuple[T, U, V]]:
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
from typing import Literal, Protocol, TypeVar

X = TypeVar("X")
Y = TypeVar("Y")
V = TypeVar("V")

class Wrap(Protocol):
    def __call__(self, value: V, /) -> list[V]: ...

Runner = Callable[[Callable[[X], list[Y]]], None]

def make_runner(value: X, output: list[Y], visit: Callable[[X], None]) -> Runner[X, Y]:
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
from typing import Callable, TypeVar

T = TypeVar("T")
R = TypeVar("R")

def identity(x: T) -> T:
    return x

def consume(x: int) -> None: ...
def decorate(sink: Callable[[T], None], fn: Callable[[T], R], default: R) -> Callable[[T], R]:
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
from typing_extensions import TypeAliasType

Number = TypeAliasType("Number", int)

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
IntT = TypeVar("IntT", bound=int)

def log(x: object) -> None: ...
def nonnegative(x: IntT) -> IntT:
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
V = TypeVar("V", int, str)

def twice(x: V) -> V:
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
N = TypeVar("N", int, float)

def consume_text(x: str) -> None: ...
def ratio(sink: Callable[[T], None], fn: Callable[[T], N]) -> Callable[[T], tuple[int, int]]:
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
X = TypeVar("X")
Y = TypeVar("Y")

def first(x: T, y: T) -> T:
    return x

def consume_pair(x: str, y: str) -> None: ...
def pair_ratio(sink: Callable[[X, Y], None], fn: Callable[[X, Y], N]) -> Callable[[X, Y], tuple[int, int]]:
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
def duplicate(value: T) -> tuple[T, T]:
    return value, value

def nonnegative_pair(fn: Callable[[N], tuple[X, Y]], fallback: tuple[X, Y]) -> Callable[[N], tuple[X, Y]]:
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
from typing import Callable, TypeVar

A = TypeVar("A", str, object)
B = TypeVar("B", bound=str | bytes)
C = TypeVar("C")
T = TypeVar("T")

def identity(x: T) -> T:
    return x

def pipe(x: A, f: Callable[[A], B], g: Callable[[B], C], h: Callable[[C], bytes]) -> bytes:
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
from typing import Callable, TypeVar

W = TypeVar("W")
A = TypeVar("A", int, str, bytes, tuple[()])
B = TypeVar("B", int, str, bytes, tuple[()])
C = TypeVar("C", int, str, bytes, tuple[()])
D = TypeVar("D", int, str, bytes, tuple[()])
E = TypeVar("E", int, str, bytes, tuple[()])
R = TypeVar("R")
S = TypeVar("S")
T = TypeVar("T")
U = TypeVar("U")
V = TypeVar("V")
X = TypeVar("X")

def identity(x: X) -> X:
    return x

def wrap(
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
from typing import Callable, TypeVar

V = TypeVar("V")
T = TypeVar("T", int, str)
R = TypeVar("R")

def identity(value: V) -> V:
    return value

def combine(fn: Callable[[T], R], default: R) -> Callable[[T, T], R]:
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
def combine_with_first(fn: Callable[[T], R], default: R) -> Callable[[T], R]:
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

The output keeps its integer bound when the input tuple is empty.

```py
from typing import Callable, TypeVar

A = TypeVar("A")
B = TypeVar("B")
IntT = TypeVar("IntT", bound=int)
Transform = Callable[[tuple[A, ...]], tuple[B, ...]]

def decorate(f: Transform[A, IntT]) -> Transform[A, IntT]:
    return f

def identity(items: tuple[A, ...]) -> tuple[A, ...]:
    return items

integers: tuple[int, ...] = decorate(identity)(())
```

The identity function uses the same element type for its input and output. When both type parameters
are constrained, the only choice they share is `int`.

```py
from typing_extensions import assert_type

IntOrStr = TypeVar("IntOrStr", int, str)
IntOrBytes = TypeVar("IntOrBytes", int, bytes)

def common(f: Transform[IntOrBytes, IntOrStr]) -> Transform[IntOrBytes, IntOrStr]:
    return f

out = common(identity)(())
assert_type(out, tuple[int, ...])
```

A decorator accepts a callback with an integer input and a result constrained to `int` or `str`.

```py
def decorate_value(f: Callable[[IntT], IntOrStr]) -> Callable[[IntT], IntOrStr]:
    return f

def identity_value(value: A) -> A:
    return value

# TODO: Since identity_value returns its argument, the decorated call should infer int.
reveal_type(decorate_value(identity_value)(1))  # revealed: int | str
```

Composing two identity functions relates three type parameters without fixing a concrete element
type.

```py
C = TypeVar("C")

def compose(f: Transform[A, B], g: Transform[B, C]) -> Transform[A, C]:
    return lambda items: g(f(items))

# TODO: The shared element type should be bound by the returned callable.
# revealed: (tuple[B@compose, ...], /) -> tuple[B@compose, ...]
reveal_type(compose(identity, identity))
```

## Dictionary value context containing a bounded type variable

The return annotation lets `dict.fromkeys` initialize a dictionary of `T | str` with a string. An
arbitrary `int` is an invalid initial value because the caller can specialize `T` to a narrower
type.

```py
from typing_extensions import TypeVar, assert_type

T = TypeVar("T", bound=int)

def defaults(keys: list[str]) -> dict[str, T | str]:
    return assert_type(dict.fromkeys(keys, ""), dict[str, T | str])

def int_defaults(keys: list[str], value: int) -> dict[str, T | str]:
    return dict.fromkeys(keys, value)  # error: [invalid-explicit-return]
```

## Contextual key type for a dictionary copy

The return annotation supplies `str | int` as the key type for the dictionary constructed inside
`MappingProxyType`. Every key copied from `rows` fits that type, even when `K` is narrower.

```py
from collections.abc import Mapping
from types import MappingProxyType
from typing import TypeVar

K = TypeVar("K", bound=str | int)

def copy_proxy(rows: Mapping[K, int]) -> Mapping[str | int, int]:
    return MappingProxyType(dict(rows.items()))
```

## Inferring a recursive protocol from a factory's return context

The annotated assignment supplies `Stream[int]` as the type argument to `make_result`. Comparing the
return types of `first_or` reaches `Stream`, whose `window` method adds the layer of nesting that
`flatten` removes.

```py
from typing import Protocol, TypeVar

T_co = TypeVar("T_co", covariant=True)
T = TypeVar("T")
U = TypeVar("U")

class Result(Protocol[T_co]):
    def first_or(self, default: U) -> T_co | U: ...

class Stream(Protocol[T_co]):
    def flatten(self: "Stream[Stream[U]]") -> "Stream[U]": ...
    def window(self) -> "Stream[Stream[T_co]]": ...

def make_result() -> Result[T]:
    raise NotImplementedError

result: Result[Stream[int]] = make_result()
reveal_type(result)  # revealed: Result[Stream[int]]
```

## Generic property setter overrides

A method-scoped type variable is inferred for each write, so an unconstrained setter preserves an
inherited `object` write contract. A setter bounded by `int` rejects some inherited writes.

```py
from typing import TypeVar

T = TypeVar("T")
I = TypeVar("I", bound=int)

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
    def value(self, value: T) -> None: ...

class BoundedSetter(Base):
    @property
    def value(self) -> object:
        return None

    @value.setter
    def value(self, value: I) -> None: ...  # error: [incompatible-property-override]
```

## Type variables in instance attributes

Even though `Record` matches `Base`, matching its inferred `value` attribute against `HasValue` also
constrains `T`.

```py
from typing import Protocol, TypeVar
from typing_extensions import TypeAliasType

T = TypeVar("T")

class HasValue(Protocol):
    @property
    def value(self) -> int: ...

class Base: ...

Source = TypeAliasType("Source", Base | HasValue | list["Source"])

class Record(Base):
    def update(self, source: Source, value: T | None = None) -> T | None:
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
from typing import Literal, Protocol, TypeVar

T = TypeVar("T")

class Color(Enum):
    RED = 1
    BLUE = 2

class Red(Protocol):
    @property
    def name(self) -> Literal["RED"]: ...

def collect(item: T, color: Red) -> list[T]:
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
from typing import TypeVar

T = TypeVar("T")
U = TypeVar("U")

def recursive(value: T) -> T:
    def captured(other: T) -> T:
        return other

    def generic(other: U) -> U:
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

```py
from typing_extensions import TypeVar

T = TypeVar("T")
U = TypeVar("U", default=list[T])
V = TypeVar("V", default=tuple[U, T])

def defaults(value: T) -> tuple[U, V]:
    raise NotImplementedError

def check(value: T) -> tuple[list[T], tuple[list[T], T]]:
    result = defaults(value)
    return result  # ok

def concrete(value: int):
    # revealed: tuple[list[int], tuple[list[int], int]]
    reveal_type(defaults(value))
```

The default also uses the recursive call's type argument inside a recursive alias.

```py
A = TypeVar("A")
Node = tuple[A, "Node[A] | None"]
R = TypeVar("R", default=Node[T])

def make(value: T) -> R:
    result: Node[int] = make(1)  # ok
    raise NotImplementedError
```

## Type arguments in annotation metadata

Expressions in `Annotated` metadata can call constructors specialized with the enclosing function's
type parameters.

```py
from typing import Annotated, TypeVar

T = TypeVar("T")

def metadata(value: T) -> None:
    annotated: Annotated[int, list[T]([value])]  # ok
```
