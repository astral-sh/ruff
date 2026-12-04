# Generics and set theoretic types

This test suite explores the interplay between generics and set theoretic gradual types.

```toml
[environment]
python-version = "3.14"
```

## Derivations and general results

This section concentrates on deriving the main results while the next section covers some more edge
cases.

```pyi
from email.message import EmailMessage, Message
from typing import Any, Sequence
from ty_extensions import static_assert
from ty_extensions._internal import is_equivalent_to, is_subtype_of
```

Throughout the document, we use the following classes as canonical examples for covariant,
contravariant, and invariant generic classes:

```pyi
class Co[T]:
    def get(self) -> T:
        raise NotImplementedError

class Contra[T]:
    def push(self, x: T) -> None: ...

class Invariant[T](Co[T], Contra[T]): ...
```

Further, we use `P` and `Q` as placeholders for arbitrary fully-static (non-generic types) that are
not related in any way and not disjoint. Further, we use `Base` and `Sub` as examples for types that
are in a subtyping relationship `Sub <: Base`:

```pyi
# Two unrelated placeholder types:
class P: ...
class Q: ...

# Two types with a subtyping relationship:
class Base: ...
class Sub(Base): ...
```

We start by demonstrating that `Co`, `Contra`, and `Invariant` are indeed what they claim to be:

```pyi
static_assert(is_subtype_of(Co[Sub], Co[Base]))
static_assert(not is_subtype_of(Co[Base], Co[Sub]))

static_assert(not is_subtype_of(Contra[Sub], Contra[Base]))
static_assert(is_subtype_of(Contra[Base], Contra[Sub]))

static_assert(not is_subtype_of(Invariant[Sub], Invariant[Base]))
static_assert(not is_subtype_of(Invariant[Base], Invariant[Sub]))
```

We now want to look at the interplay between unions and intersections on the one hand, and the
different kinds of generic classes on the other hand. The following relations follow immediately
from the subtyping behavior of the respective "lifted" subtyping relations of `Co` and `Contra`:

```ignore
Co[Base] | Co[Sub] = Co[Base]
Co[Base] & Co[Sub] = Co[Sub]

Contra[Base] | Contra[Sub] = Contra[Sub]
Contra[Base] & Contra[Sub] = Contra[Base]
```

We can encode these in ty assertions:

```pyi
static_assert(is_equivalent_to(Co[Base] | Co[Sub], Co[Base]))
static_assert(is_equivalent_to(Co[Base] & Co[Sub], Co[Sub]))

static_assert(is_equivalent_to(Contra[Base] | Contra[Sub], Contra[Sub]))
static_assert(is_equivalent_to(Contra[Base] & Contra[Sub], Contra[Base]))
```

For invariant generics, neither of those relations are true:

```pyi
static_assert(not is_equivalent_to(Invariant[Base] | Invariant[Sub], Invariant[Base]))
static_assert(not is_equivalent_to(Invariant[Base] | Invariant[Sub], Invariant[Sub]))

static_assert(not is_equivalent_to(Invariant[Base] & Invariant[Sub], Invariant[Base]))
static_assert(not is_equivalent_to(Invariant[Base] & Invariant[Sub], Invariant[Sub]))
```

When there is no subtyping relationship between the specializations of these generic classes, we
generally don't have equality relations, but we can still derive the following inequalities by
observing that both `Co[P]` and `Co[Q]` are subtypes of `Co[P | Q]`, and so their union is also
subtype of `Co[P | Q]`. Similarly, since both `Co[P]` and `Co[Q]` are supertypes of `Co[P & Q]`,
then so is their intersection:

```ignore
Co[P] | Co[Q] <: Co[P | Q]    (1a)
Co[P] & Co[Q] :> Co[P & Q]    (1b)
```

Translated into ty assertions, we have:

```pyi
static_assert(is_subtype_of(Co[P] | Co[Q], Co[P | Q]))
static_assert(not is_equivalent_to(Co[P] | Co[Q], Co[P | Q]))

static_assert(is_subtype_of(Co[P & Q], Co[P] & Co[Q]))
static_assert(not is_equivalent_to(Co[P & Q], Co[P] & Co[Q]))
```

In a similar way, we can see that the following relations hold for *contravariant* generic types.
Note that on the right hand side, unions have turned into intersections, and vice versa:

```ignore
Contra[P] | Contra[Q] <: Contra[P & Q]    (2a)
Contra[P] & Contra[Q] :> Contra[P | Q]    (2b)
```

And again, we can verify those in ty:

```pyi
static_assert(is_subtype_of(Contra[P] | Contra[Q], Contra[P & Q]))
static_assert(not is_equivalent_to(Contra[P] | Contra[Q], Contra[P & Q]))

static_assert(is_subtype_of(Contra[P | Q], Contra[P] & Contra[Q]))
static_assert(not is_equivalent_to(Contra[P | Q], Contra[P] & Contra[Q]))
```

Next, we want to explore specializations with dynamic types. In general, we can express a gradual
type in its canonical interval representation `G = Bottom[G] | Top[G] & Any`. In
top-materializations, we replace covariant/contravariant uses of dynamic types with
`object`/`Never`. In bottom-materializations, we do the opposite. Therefore, we get:

```ignore
    Co[Any] = Co[Never]      | Co[object]    & Any    (3a)
Contra[Any] = Contra[object] | Contra[Never] & Any    (3b)
```

These representations lead to interesting simplifications in unions and intersections. For example,
we can transform `Co[P] | Co[Any]` in the following way:

```ignore
Co[P] | Co[Any] = Co[P] | Co[Never] | Co[object] & Any
                = Co[P] | Co[object] & Any
                = Bottom[Co[P | Any]] | Top[Co[P | Any]] & Any
                = Co[P | Any]
```

This result highlights a tension between a naive "replace `Any` with a more precise type"
understanding of materialization, and the "interval" representation of gradual types. The type
`Co[P] | Co[Any]` clearly has something like `Co[P] | Co[Q]` as a possible materialization. However,
this is much less clear for `Co[P | Any]`. Following a strict "gradual types are intervals"
approach, `Co[P | Any]` also needs to be able to materialize to `Co[P] | Co[Q]`, though. It is a
supertype of the bottom materialization `Co[P | Never] = Co[P]`, and a subtype of the top
materialization `Co[P | object] = Co[object]`. See
[this discussion](https://github.com/astral-sh/ruff/pull/26054/changes#r3429787797) for more
details.

For intersections, we need to do slightly more work to arrive at a structurally similar result:

```ignore
Co[P] & Co[Any] = Co[P] & (Co[Never] | Co[object] & Any)
                = Co[P] & Co[Never] | Co[P] & Co[object] & Any
                = Co[Never] | Co[P] & Any
                = Bottom[Co[P & Any]] | Top[Co[P & Any]] & Any
                = Co[P & Any]
```

For contravariant types, we get similar relations, where unions and intersections swap places again:

```ignore
Contra[P] | Contra[Any] = Contra[P] | Contra[object] | Contra[Never] & Any
                        = Contra[P] | Contra[Never] & Any
                        = Bottom[Contra[P & Any]] | Top[Contra[P & Any]] & Any
                        = Contra[P & Any]

Contra[P] & Contra[Any] = Contra[P] & (Contra[object] | Contra[Never] & Any)
                        = Contra[P] & Contra[object] | Contra[P] & Contra[Never] & Any
                        = Contra[object] | Contra[P] & Any
                        = Bottom[Contra[P | Any]] | Top[Contra[P | Any]] & Any
                        = Contra[P | Any]
```

In summary, we have:

```ignore
Co[P] | Co[Any] = Co[P | Any]                (4a)
Co[P] & Co[Any] = Co[P & Any]                (4b)

Contra[P] | Contra[Any] = Contra[P & Any]    (5a)
Contra[P] & Contra[Any] = Contra[P | Any]    (5b)
```

We can encode all of these in ty assertions:

```pyi
# TODO: both should pass
static_assert(is_equivalent_to(Co[P] | Co[Any], Co[P | Any]))  # error: [static-assert-error]
static_assert(is_equivalent_to(Co[Any] | Co[P], Co[P | Any]))  # error: [static-assert-error]

static_assert(is_equivalent_to(Co[P] & Co[Any], Co[P & Any]))
static_assert(is_equivalent_to(Co[Any] & Co[P], Co[P & Any]))

# TODO: both should pass
static_assert(is_equivalent_to(Contra[P] | Contra[Any], Contra[P & Any]))  # error: [static-assert-error]
static_assert(is_equivalent_to(Contra[Any] | Contra[P], Contra[P & Any]))  # error: [static-assert-error]

static_assert(is_equivalent_to(Contra[P] & Contra[Any], Contra[P | Any]))
static_assert(is_equivalent_to(Contra[Any] & Contra[P], Contra[P | Any]))
```

What about invariance? We can naively write `Invariant[Any]` in its interval representation:

```ignore
Invariant[Any] = Bottom[Invariant[Any]] | Top[Invariant[Any]] & Any
```

It's currently an open question if that representation is correct, though. `Bottom[Invariant[Any]]`
*should* represent the infinite intersection of all possible `Invariant`-specializations, and that
*should* simplify to `Never` because `Invariant[P]` and `Invariant[Q]` have no common inhabitant. On
the other hand, that would mean that `Invariant[Any]` is equivalent to `Top[Invariant[Any]] & Any`,
which is a gradual type that extends all the way down to `Never`, allowing arbitrary attributes to
be accessed on that type, which seems undesirable. Most users probably interpret `Invariant[Any]` as
"an instance of `Invariant` with an unknown specialization", but it's possible that this is not
compatible with the view that gradual types are intervals in the lattice of fully-static types. One
possible way out could be to interpret `Bottom[Invariant[Any]]` as a special new bottom type that
still represents the essence of what it means to be an instance of `Invariant`, even if that type
itself wouldn't have any inhabitants. That, however, poses the question if
`Invariant[P] & Invariant[Q]` should also resolve to that special bottom type. In any case, we
certainly have `Bottom[Invariant[Any]] <: Invariant[P]` and `Invariant[P] <: Top[Invariant[Any]]`,
and so we can simplify the following union:

```ignore
Invariant[P] | Invariant[Any]
    = Invariant[P] | Bottom[Invariant[Any]] | Top[Invariant[Any]] & Any
    = Invariant[P] | Top[Invariant[Any]] & Any
```

And for intersections, we get:

```ignore
Invariant[P] & Invariant[Any]
    = Invariant[P] & (Bottom[Invariant[Any]] | Top[Invariant[Any]] & Any)
    = Bottom[Invariant[Any]] | Invariant[P] & Any
```

If we use the interpretation where `Bottom[Invariant[Any]]` is a special bottom type that captures
"being an instance of `Invariant`", then we can see that this last line simplifies to
`Invariant[P]`, because there is no (true) subtype of `Invariant[P]` that is also an instance of
`Invariant`. And so we get:

```ignore
Invariant[P] & Invariant[Any] = Invariant[P]    (6)
```

One seemingly problematic observation here is the following. If we compute the bottom
materialization of the left hand side of this relation by "distributing" `Bottom` over the
intersection, we get:

```ignore
Bottom[Invariant[P] & Invariant[Any]]  
  = Bottom[Invariant[P]] & Bottom[Invariant[Any]]  
  = Invariant[P] & Bottom[Invariant[Any]]  
  = Bottom[Invariant[Any]]  
```

On the other hand, if we simplify the intersection according to this relation first, we get:

```ignore
Bottom[Invariant[P] & Invariant[Any]]  
  = Bottom[Invariant[P]]  
  = Invariant[P]
```

These two results are not necessarily in disagreement. `Bottom[Invariant[Any]]` is a strict subtype
of `Invariant[P]`, and therefore appears to be a lower upper bound, but this does not add any new
materializations to the gradual interval from `Bottom[Invariant[P]]` to `Invariant[P]`, since the
`Bottom[Invariant[P]]` is not inhabited.

If we compare this to the covariant and contravariant versions (4b) and (5b), we see that
"combining" `P & Any` (the interval from `Never` to `P`) and `P | Any` (the interval from `P` to
`object`) only leaves `P` in the invariant version:

```ignore
    Co[P] & Co[Any]     =     Co[P & Any]
Contra[P] & Contra[Any] = Contra[P | Any]
```

Interestingly, the same is not true for unions. The difference is that there *are* non-trivial
supertypes of `Invariant[P]`, like `Invariant[P] | Invariant[Q]`, which are possible
materializations of the gradual type `Invariant[P] | Invariant[Any]`. So we encode two findings:

```pyi
static_assert(is_equivalent_to(Invariant[P] & Invariant[Any], Invariant[P]))

static_assert(not is_equivalent_to(Invariant[P] | Invariant[Any], Invariant[P]))
```

In strict-mode `isinstance` narrowing, we intersect with the top-materialization of generic classes.
Suppose `Sub[T]` is a subtype of `Base[T]`. There are two directions to consider, depending on which
class is top-materialized. The first simplifies immediately:

```ignore
Sub[P] & Top[Base[Any]] = Sub[P]
```

This relation holds regardless of the variance of `Base` and `Sub`:

```pyi
from ty_extensions import Top

class CoBase[T]:
    def get(self) -> T: ...

class CoSub[T](CoBase[T]): ...

class ContraBase[T]:
    def push(self, x: T) -> None: ...

class ContraSub[T](ContraBase[T]): ...
class InvariantBase[T](CoBase[T], ContraBase[T]): ...
class InvariantSub[T](InvariantBase[T]): ...

static_assert(is_equivalent_to(CoSub[P] & Top[CoBase[Any]], CoSub[P]))
static_assert(is_equivalent_to(ContraSub[P] & Top[ContraBase[Any]], ContraSub[P]))
static_assert(is_equivalent_to(InvariantSub[P] & Top[InvariantBase[Any]], InvariantSub[P]))
```

The other direction, `Base[P] & Top[Sub[Any]]`, is more interesting. It can only be simplified under
the additional assumption that `Base` (and `Sub`) are nominal types. There are five cases to
consider, depending on the variance of `Base` and `Sub` (variance can only be restricted further in
subtypes):

- `Base` is covariant and `Sub` is covariant
- `Base` is covariant and `Sub` is invariant
- `Base` is contravariant and `Sub` is contravariant
- `Base` is contravariant and `Sub` is invariant
- `Base` is invariant and `Sub` is invariant

We look at the covariant `Base` case first (first two items):

```ignore
class CoBase[T]: ...  # covariant
class Sub[T](CoBase[T]): ...  # covariant or invariant
```

Since `CoBase` is a nominal type, inhabitants of the intersection `CoBase[P] & Top[Sub[Any]]` need
to have a consistent specialization of `CoBase` in their MRO. Inhabitants of that intersection are
therefore instances of `Sub[P']` which cannot further (multiply) inherit from a `CoBase`
specialization that is not `CoBase[P']`. Since these inhabitants further need to be a subtype of
`CoBase[P]`, covariance requires `P' <: P`. Therefore the intersection consists of the possible
`Sub` specializations whose type argument is upper-bounded by `P`. This type can be succinctly
expressed as `Top[Sub[P & Any]]`:

```ignore
CoBase[P] & Top[Sub[Any]] = Top[Sub[P & Any]]    (7a)
```

If `Sub` is covariant, this relation further simplifies:

```ignore
CoBase[P] & Top[CoSub[Any]] = CoSub[P & object] = CoSub[P]    (7b)
```

Two practical examples of these relations are:

```ignore
Sequence[int] & Top[tuple[Any, ...]] = tuple[int, ...]    (covariant base, covariant subtype)
Sequence[int] & Top[list[Any]] = Top[list[int & Any]]     (covariant base, invariant subtype)
```

The latter example is illustrative: When you have a `Sequence[int]` and narrow using
`isinstance(.., list)`, you end up with the type `Top[list[int & Any]]`. When iterating over that
type, we get elements of `Top[int & Any] = int`, which is what we expect by starting from
`Sequence[int]`. However, if we try to `append` an element to that list, since the element type
appears in contravariant position, we get `Bottom[int & Any] = Never`. This means that we cannot
append any elements to that list. This is expected, since we could be dealing with a `list[int]` or
a `list[bool]`, or a `list[Literal[False]]`, and so on. So whatever we want to append needs to be
compatible with all of those types, which is impossible.

We can encode these relations in ty assertions:

```pyi
class InvariantSubOfCoBase[T](CoBase[T]):
    def push(self, x: T) -> None: ...

static_assert(is_equivalent_to(CoBase[P] & Top[CoSub[Any]], CoSub[P]))
static_assert(is_equivalent_to(Top[CoSub[Any]] & CoBase[P], CoSub[P]))

static_assert(is_equivalent_to(CoBase[P] & Top[InvariantSubOfCoBase[Any]], Top[InvariantSubOfCoBase[P & Any]]))
static_assert(is_equivalent_to(Top[InvariantSubOfCoBase[Any]] & CoBase[P], Top[InvariantSubOfCoBase[P & Any]]))

static_assert(is_equivalent_to(Sequence[int] & Top[tuple[Any, ...]], tuple[int, ...]))
static_assert(is_equivalent_to(Sequence[int] & Top[list[Any]], Top[list[int & Any]]))
```

Next, we look at the contravariant `Base` case (items 3 and 4). The reasoning is similar: subtypes
of `ContraBase[P] & Top[Sub[Any]]` must be of the form `Sub[P']`, but now, `P'` needs to be a
*supertype* of `P`. The intersection therefore consists of all `Sub` specializations whose type
argument is lower-bounded by `P`:

```ignore
ContraBase[P] & Top[Sub[Any]] = Top[Sub[P | Any]]    (8a)
```

Again, this makes intuitive sense: If we have a `ContraBase[P]` and narrow using
`isinstance(.., Sub)`, we can still `push` any elements of type `Bottom[P | Any] = P`, but we can
only `get` out elements of type `Top[P | Any] = object`, which is what we would have expected from
the `Top[Sub[Any]]` type that contributes the `get` method.

If `Sub` is contravariant, (8a) further simplifies to:

```ignore
ContraBase[P] & Top[ContraSub[Any]] = ContraSub[P | Never] = ContraSub[P]    (8b)
```

An example of this relation would be:

```ignore
Message[str, str] & Top[EmailMessage[str, Any]] = EmailMessage[str, str]
```

where both `Message` and `EmailMessage` are contravariant in their second type parameter.

Again, we can encode the results in ty assertions:

```pyi
class InvariantSubOfContraBase[T](ContraBase[T]):
    def get(self) -> T: ...

static_assert(is_equivalent_to(ContraBase[P] & Top[ContraSub[Any]], ContraSub[P]))
static_assert(is_equivalent_to(Top[ContraSub[Any]] & ContraBase[P], ContraSub[P]))

static_assert(is_equivalent_to(ContraBase[P] & Top[InvariantSubOfContraBase[Any]], Top[InvariantSubOfContraBase[P | Any]]))
static_assert(is_equivalent_to(Top[InvariantSubOfContraBase[Any]] & ContraBase[P], Top[InvariantSubOfContraBase[P | Any]]))

static_assert(is_equivalent_to(Message[str, str] & Top[EmailMessage[str, Any]], EmailMessage[str, str]))
```

Finally, we look at the invariant `Base` case (item 5). Here, we need `P'` to be equal to `P`, and
so we immediately get:

```ignore
InvariantBase[P] & Top[Sub[Any]] = Sub[P]    (9)
```

In ty assertions:

```pyi
class InvariantSubOfInvariantBase[T](InvariantBase[T]): ...

static_assert(is_equivalent_to(InvariantBase[P] & Top[InvariantSubOfInvariantBase[Any]], InvariantSubOfInvariantBase[P]))
static_assert(is_equivalent_to(Top[InvariantSubOfInvariantBase[Any]] & InvariantBase[P], InvariantSubOfInvariantBase[P]))
```

In summary, we have:

```ignore
Base[P] & Top[Sub[Any]] = Sub[P]               (Base and Sub have the same variance)
Base[P] & Top[Sub[Any]] = Top[Sub[P & Any]]    (Base: covariant, Sub: invariant)
Base[P] & Top[Sub[Any]] = Top[Sub[P | Any]]    (Base: contravariant, Sub: invariant)
```

Above, we made the assumption that `Base` and `Sub` are nominal types. In general, these results do
not hold for structural types. Consider for example:

```pyi
from typing import Protocol

class BaseProtocol[T](Protocol):
    def get1(self) -> T: ...

class SubProtocol[T](BaseProtocol[T], Protocol):
    def get2(self) -> T: ...
```

The intersection `BaseProtocol[P] & SubProtocol[object]` is not equivalent to `SubProtocol[P]`.
Consider the following `CounterExample` class which is a subtype of the intersection, but not a
subtype of `SubProtocol[P]`.

```pyi
class CounterExample:
    def get1(self) -> P: ...
    def get2(self) -> object: ...

static_assert(is_subtype_of(CounterExample, BaseProtocol[P] & SubProtocol[object]))
static_assert(not is_subtype_of(CounterExample, SubProtocol[P]))
```

This proves that `BaseProtocol[P] & SubProtocol[object]` is not equivalent to `SubProtocol[P]`:

```pyi
static_assert(not is_equivalent_to(BaseProtocol[P] & SubProtocol[object], SubProtocol[P]))
```

However, there are cases where this simplification would be helpful. Consider narrowing something of
type `Iterable[P]` via `isinstance(.., frozenset)`. It would be useful to get a narrowed type with a
(read) element type `P`.

```pyi
from typing import Iterable

def f(xs: Iterable[P]) -> None:
    if isinstance(xs, frozenset):
        for x in xs:
            x  # we would like this to be of type `P`
```

Let's look at the (simplified) definitions of `Iterable` and `frozenset`:

```ignore
class Iterable[T_co](Protocol):
    def __iter__(self) -> Iterator[T_co]: ...

class frozenset[T_co](AbstractSet[T_co]):
    def __iter__(self) -> Iterator[T_co]: ...
```

Just like in the counterexample above, we could construct a class that is a (nominal) subtype of
`frozenset[object]` and a (structural) subtype of `Iterable[P]` (and therefore a subtype of the
intersection `Iterable[P] & frozenset[object]`), but not a subtype of `frozenset[P]`:

```pyi
from typing import Iterable, Iterator

class Weird(frozenset[object]):
    def __iter__(self) -> Iterator[P]: ...
```

The return type of `Iterator[P]` is compatible with that of `frozenset[object]` due to covariance.
However, the returned iterator would only yield values of type `P` while the underlying `frozenset`
may contain other values. Here, we assume that subclasses of built-in containers preserve their
usual iteration behavior instead: iteration over a `frozenset` exposes its stored elements. Under
this assumption, knowing the iteration element type also constrains the stored element type. This
behavioral assumption is not enforced by the type system, so the simplification is unsound:

```pyi
static_assert(is_equivalent_to(Iterable[P] & tuple[object, ...], tuple[P, ...]))
static_assert(is_equivalent_to(Iterable[P] & frozenset[object], frozenset[P]))
static_assert(is_equivalent_to(Iterable[P] & Top[list[Any]], Top[list[P & Any]]))
static_assert(is_equivalent_to(Iterable[P] & Top[set[Any]], Top[set[P & Any]]))
```

A similar justification applies to the following case. `Iterator`s are supposed to follow a
[behavioral contract](https://docs.python.org/3/library/stdtypes.html#iterator-types): an iterator's
`__iter__()` returns the iterator itself. Iteration and direct calls to `next()` therefore yield the
same values. This supports simplifying `Iterable[P] & Iterator[object]` to `Iterator[P]`:

```pyi
static_assert(is_equivalent_to(Iterable[P] & Iterator[object], Iterator[P]))
```

## Edge cases

### Multi-parameter and mixed-variance generics

The same-class intersection relations (4b), (5b), and (6) can apply simultaneously to the covariant,
contravariant, and invariant type parameters of a multi-parameter generic class:

```pyi
from typing import Any, Generic, TypeVar
from ty_extensions import static_assert
from ty_extensions._internal import is_equivalent_to

class P: ...
class Q: ...
class R: ...

T_co = TypeVar("T_co", covariant=True)
T_contra = TypeVar("T_contra", contravariant=True)
T_invariant = TypeVar("T_invariant")

class Mixed(Generic[T_co, T_contra, T_invariant]): ...

static_assert(is_equivalent_to(Mixed[P, Q, R] & Mixed[Any, Any, Any], Mixed[P & Any, Q | Any, R]))
```

### Unrelated subclass type parameters

Intersecting with a specialized base preserves gradual subclass arguments that do not specialize
that base. Here, `U` is covariant, `V` is contravariant, and `W` is invariant:

```pyi
from typing import Any
from ty_extensions import Top, static_assert
from ty_extensions._internal import is_equivalent_to

class Base[T]:
    def get(self) -> T: ...

class Child[T, U, V, W](Base[T]):
    def extra(self) -> U: ...
    def consume(self, value: V) -> None: ...
    item: W

static_assert(is_equivalent_to(Base[int] & Child[object, Any, Any, Any], Child[int, Any, Any, Any]))
```

If the subclass is already top-materialized, the result retains that materialization:

```pyi
static_assert(is_equivalent_to(Base[int] & Top[Child[Any, Any, Any, Any]], Top[Child[int, Any, Any, Any]]))
```

### Tuples

Tuple types are covariant in every type parameter, so the results derived for `Co[T]` above apply to
`tuple` at every position:

```pyi
from typing import Any, Sequence, reveal_type
from ty_extensions import static_assert
from ty_extensions._internal import is_equivalent_to, is_subtype_of

class P: ...
class Q: ...

static_assert(is_equivalent_to(tuple[P] & tuple[Any], tuple[P & Any]))
static_assert(is_equivalent_to(tuple[Any] & tuple[P], tuple[P & Any]))

static_assert(is_equivalent_to(tuple[P, ...] & tuple[Any, ...], tuple[P & Any, ...]))

static_assert(is_equivalent_to(tuple[P, Q] & tuple[Any, Q], tuple[P & Any, Q]))
static_assert(is_equivalent_to(tuple[Any, Q] & tuple[P, Q], tuple[P & Any, Q]))

static_assert(is_equivalent_to(tuple[P, Q] & tuple[P, Any], tuple[P, Q & Any]))
static_assert(is_equivalent_to(tuple[P, Any] & tuple[P, Q], tuple[P, Q & Any]))

static_assert(is_equivalent_to(tuple[P, Q] & tuple[Any, Any], tuple[P & Any, Q & Any]))
static_assert(is_equivalent_to(tuple[Any, Any] & tuple[P, Q], tuple[P & Any, Q & Any]))
```

Intersecting a `Sequence` with a variable-length tuple retains its required prefix or suffix. These
intersections currently remain unsimplified. The variable-length elements could be narrowed to
`int`, but the required `bool` element must be preserved:

```pyi
type Prefix = tuple[bool, *tuple[object, ...]]
type Suffix = tuple[*tuple[object, ...], bool]

def _(prefix: Sequence[int] & Prefix, suffix: Sequence[int] & Suffix):
    # TODO: Simplify to `tuple[bool, *tuple[int, ...]]`.
    reveal_type(prefix)  # revealed: Sequence[int] & tuple[bool, *tuple[object, ...]]
    # TODO: Simplify to `tuple[*tuple[int, ...], bool]`.
    reveal_type(suffix)  # revealed: Sequence[int] & tuple[*tuple[object, ...], bool]
```

Required positions also preserve the minimum length, even when every element type is `object`:

```pyi
static_assert(not is_subtype_of(tuple[()], Sequence[int] & tuple[object, *tuple[object, ...]]))
static_assert(not is_subtype_of(tuple[int], Sequence[int] & tuple[object, *tuple[object, ...], object]))
```

### `type[...]`

`type[...]` is also a covariant type constructor, so the same intersection relation should apply.

```pyi
from typing import Any
from ty_extensions import static_assert
from ty_extensions._internal import is_equivalent_to

class P: ...

static_assert(is_equivalent_to(type[P] & type[Any], type[P & Any]))
static_assert(is_equivalent_to(type[Any] & type[P], type[P & Any]))
```

### Type var bounds and `NewTypes`

The simplification preserves the identities of type variables and `NewType` instances:

```pyi
from typing import Any, NewType
from ty_extensions import static_assert
from ty_extensions._internal import is_equivalent_to

class P: ...
class Q: ...

class Co[T]:
    def get(self) -> T:
        raise NotImplementedError

CoId = NewType("CoId", Co[P])

def preserve_typevar[T: Co[P]](value: T & Co[Any]) -> T:
    return value

def preserve_newtype(value: CoId & Co[Any]) -> CoId:
    return value
```

### Specializations with type variables

Relations like (7b) also hold if they involve specializations using (non inferable) type variables:

```pyi
from ty_extensions import static_assert
from ty_extensions._internal import is_equivalent_to

class Co[T]:
    def get(self) -> T:
        raise NotImplementedError

class Child[T](Co[T]): ...

def generic[T]() -> None:
    static_assert(is_equivalent_to(Co[T] & Child[object], Child[T]))
```

### Specializations with indirect gradual types

A type alias can introduce a gradual argument indirectly. Intersecting with a top-materialized
subclass must not discard the base's gradual member types:

```pyi
from typing import Any, reveal_type
from ty_extensions import Top

class Co[T]:
    def get(self) -> T: ...

class Child[T](Co[T]):
    def put(self, value: T) -> None: ...

type Dynamic = Any

def alias(value: Co[Dynamic] & Top[Child[Any]]) -> str:
    reveal_type(value)  # revealed: Co[Dynamic] & Top[Child[Any]]
    reveal_type(value.get())  # revealed: Any
    return value.get()
```

### Nested specializations of nonrecursive protocols

A protocol can appear inside its own type argument without a recursive declaration. These finite
nested specializations still allow intersection simplification:

```pyi
from typing import Protocol, reveal_type

class Value[T](Protocol):
    @property
    def value(self) -> T: ...

class Co[T]:
    def get(self) -> T: ...

class Child[T](Co[T]): ...

def _(value: Co[Value[Value[int]]] & Child[object]):
    reveal_type(value)  # revealed: Child[Value[Value[int]]]
```

### Specializations with recursive types

Fully static recursive types still allow simplification. Evaluating protocol attributes and
`TypedDict` fields can itself require simplifying intersections that refer back to those types:

```pyi
from typing import Protocol, TypedDict, reveal_type

class Co[T]:
    def get(self) -> T: ...

class Child[T](Co[T]): ...

type RecursiveAlias = int | list[RecursiveAlias]

class RecursiveProtocol(Protocol):
    child: Co[RecursiveProtocol] & Child[object]

class RecursiveRecord(TypedDict):
    child: Co[RecursiveRecord] & Child[object]

def _(
    alias: Co[RecursiveAlias] & Child[object],
    protocol: Co[RecursiveProtocol] & Child[object],
    record: Co[RecursiveRecord] & Child[object],
):
    reveal_type(alias)  # revealed: Child[int | list[RecursiveAlias]]
    reveal_type(protocol)  # revealed: Child[RecursiveProtocol]
    reveal_type(record)  # revealed: Child[RecursiveRecord]
```

A generic protocol method that returns the same specialization also permits simplification. Its
recursive return type does not introduce new type arguments:

```pyi
class RecursiveMethods[T](Protocol):
    def value(self) -> T: ...
    def next(self) -> RecursiveMethods[T]: ...

def _(value: Co[RecursiveMethods[int]] & Child[object]):
    reveal_type(value)  # revealed: Child[RecursiveMethods[int]]
```

Recursive generic specializations can grow on each step, so we conservatively leave these
intersections unsimplified. Checking only for repeated specializations does not prevent infinite
expansion:

```pyi
type GrowingAlias[T] = T | list[Co[GrowingAlias[list[T]]] & Child[object]]

class GrowingRecord[T](TypedDict):
    child: Co[GrowingRecord[list[T]]] & Child[object]

class GrowingProtocol[T](Protocol):
    child: GrowingProtocol[list[T]]

def _(
    alias: Co[GrowingAlias[int]] & Child[object],
    record: Co[GrowingRecord[int]] & Child[object],
    protocol: Co[GrowingProtocol[int]] & Child[object],
):
    reveal_type(alias)  # revealed: Co[GrowingAlias[int]] & Child[object]
    reveal_type(record)  # revealed: Co[GrowingRecord[int]] & Child[object]
    reveal_type(protocol)  # revealed: Co[GrowingProtocol[int]] & Child[object]
```

A runtime alias object can have a fully static value even when the alias definition is recursive.
Here `A[object]` simplifies to `object`, so inspecting its value does not require further expansion.

```pyi
from ty_extensions._internal import TypeOf

type A[T] = T | list[A[list[T]]]

def _(value: Co[TypeOf[A[object]]] & Child[object]):
    reveal_type(value)  # revealed: Child[<type alias 'A[object]'>]
```

A non-generic protocol can also refer to an alias whose type arguments keep growing. We leave the
intersection unsimplified in that case too:

```pyi
class Wrapper(Protocol):
    value: GrowingAlias[int]

def _(protocol: Co[Wrapper] & Child[object]):
    reveal_type(protocol)  # revealed: Co[Wrapper] & Child[object]
```

The same applies when a type variable's bound refers to the alias:

```pyi
def _[T: GrowingAlias[int]](bound: Co[T] & Child[object]):
    reveal_type(bound)  # revealed: Co[T@_] & Child[object]
```

We also leave the intersection unsimplified when a protocol argument contains a growing
specialization, even if the protocol's members do not use that argument:

```pyi
class Unused[T](Protocol):
    value: int

def _(value: Co[Unused[GrowingAlias[int]]] & Child[object]):
    reveal_type(value)  # revealed: Co[Unused[GrowingAlias[int]]] & Child[object]
```

### Inherited properties with recursive protocol bounds

Reading an inherited generic property preserves its type parameter, even when the parameter's bound
contains a method with an expanding recursive return type:

```toml
[environment]
python-version = "3.12"
```

```py
from __future__ import annotations

from typing import Protocol, reveal_type

class Recursive[T](Protocol):
    def grow(self) -> Recursive[tuple[int, T]]: ...

class Base[T]:
    @property
    def value(self) -> T:
        raise NotImplementedError

class Child[T: Recursive[int]](Base[T]):
    def read(self) -> T:
        reveal_type(self.value)  # revealed: T@Child
        return self.value
```

### Recursive protocols with gradual members

An `Any` member does not remove an expanding recursive method from a protocol. Intersections with
these protocols remain unsimplified regardless of member order:

```pyi
from typing import Any, Protocol, reveal_type

class AnyFirst[T](Protocol):
    a_marker: Any

    def grow(self) -> AnyFirst[tuple[int, T]]: ...

class AnyLast[T](Protocol):
    def grow(self) -> AnyLast[tuple[int, T]]: ...

    z_marker: Any

class Co[T]:
    def get(self) -> T: ...

class Child[T](Co[T]): ...

def _(
    first: Co[AnyFirst[int]] & Child[object],
    last: Co[AnyLast[int]] & Child[object],
):
    reveal_type(first)  # revealed: Co[AnyFirst[int]] & Child[object]
    reveal_type(last)  # revealed: Co[AnyLast[int]] & Child[object]
```
