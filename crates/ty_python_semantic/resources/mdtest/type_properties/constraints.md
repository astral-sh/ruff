# Constraints

```toml
[environment]
python-version = "3.13"
```

For "concrete" types (which contain no type variables), type properties like assignability have
simple answers: one type is either assignable to another type, or it isn't. (The _rules_ for
comparing two particular concrete types can be rather complex, but the _answer_ is a simple "yes" or
"no".)

These properties are more complex when type variables are involved, because there are (usually) many
different concrete types that a typevar can be specialized to, and the type property might hold for
some specializations, but not for others. That means that for types that include typevars, "Is this
type assignable to another?" no longer makes sense as a question. The better question is: "Under
what constraints is this type assignable to another?".

An individual constraint restricts the specialization of a single typevar. You can then build up
more complex constraint sets using union, intersection, and negation operations. We use a
disjunctive normal form (DNF) representation, just like we do for types: a _constraint set_ is the
union of zero or more _clauses_, each of which is the intersection of zero or more _individual
constraints_. Note that the constraint set that contains no clauses is never satisfiable
(`⋃ {} = 0`); and the constraint set that contains a single clause, where that clause contains no
constraints, is always satisfiable (`⋃ {⋂ {}} = 1`).

## Kinds of constraints

### Range

A _range_ constraint requires the typevar to be within a particular lower and upper bound: the
typevar can only specialize to a type that is a supertype of the lower bound, and a subtype of the
upper bound.

```py
from typing import Any, Callable, final, Never, Sequence
from ty_extensions import Intersection, static_assert
from ty_extensions._internal import ConstraintSet

class Super: ...
class Base(Super): ...
class Sub(Base): ...

@final
class Unrelated: ...

def _[T]() -> None:
    # (Sub ≤ T@_ ≤ Super)
    ConstraintSet.range(Sub, T, Super)
```

Every type is a supertype of `Never`, so `upper_bound` can omit the lower bound.

```py
def _[T]() -> None:
    # (T@_ ≤ Base)
    ConstraintSet.upper_bound(T, Base)
```

Similarly, every type is a subtype of `object`, so `lower_bound` can omit the upper bound.

```py
def _[T]() -> None:
    # (Base ≤ T@_)
    ConstraintSet.lower_bound(Base, T)
```

And a range constraint with a lower bound of `Never` and an upper bound of `object` allows the
typevar to take on any type. We treat this differently than the `always` constraint set. During
specialization inference, that allows us to distinguish between not constraining a typevar (and
therefore falling back on its default specialization) and explicitly constraining it to any subtype
of `object`.

```py
def _[T]() -> None:
    # (T@_ = *)
    ConstraintSet.range(Never, T, object)
```

If the lower bound and upper bounds are "inverted" (the upper bound is a subtype of the lower bound)
or incomparable, then there is no type that can satisfy the constraint.

```py
def _[T]() -> None:
    static_assert(not ConstraintSet.range(Super, T, Sub))
    static_assert(not ConstraintSet.range(Base, T, Unrelated))
```

Ordinary TypeVar bounds compare whole callables, so incompatible returns make a range unsatisfiable.

```py
def callable_returns[T]() -> None:
    static_assert(ConstraintSet.range(Callable[[int], int], T, Callable[[int], str]) == ConstraintSet.never())
```

When the lower and upper bounds are the same type, `equality` requires the typevar to specialize to
that specific type.

```py
def _[T]() -> None:
    # (T@_ = Base)
    ConstraintSet.equality(T, Base)
```

When the bound includes the constrained type variable in a top-level union or intersection, one half
of the equality is tautological but the other half must still hold. For example, `T = T | Base`
requires `T` to be a supertype of `Base`, while `T = T & Base` requires `T` to be a subtype of
`Base`.

```py
def self_containing_bound[T]() -> None:
    static_assert(ConstraintSet.equality(T, T | Base) == ConstraintSet.lower_bound(Base, T))
    static_assert(ConstraintSet.equality(T, Intersection[T, Base]) == ConstraintSet.upper_bound(T, Base))
```

### Lower bound

A lower-bound constraint requires the type variable to be a supertype of its bound without providing
upper-bound evidence.

```py
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet, is_constraint_set_assignable_to, is_constraint_set_subtype_of

def _[T]() -> None:
    expected = is_constraint_set_assignable_to(int, T)
    static_assert(ConstraintSet.lower_bound(int, T) == expected)
    static_assert(is_constraint_set_subtype_of(int, T) == expected)
```

Ordinary TypeVar bounds retain callable returns.

```py
from typing import Callable

def callable_bound[T]() -> None:
    constraints = ConstraintSet.lower_bound(Callable[[int], int], T)
    static_assert(constraints != ConstraintSet.lower_bound(Callable[[int], str], T))
```

### Upper bound

An upper-bound constraint requires the type variable to be a subtype of its bound without providing
lower-bound evidence.

```py
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet, is_constraint_set_assignable_to, is_constraint_set_subtype_of

def _[T]() -> None:
    expected = is_constraint_set_assignable_to(T, int)
    static_assert(ConstraintSet.upper_bound(T, int) == expected)
    static_assert(is_constraint_set_subtype_of(T, int) == expected)
```

Upper bounds likewise retain ordinary callable returns.

```py
from typing import Callable

def callable_bound[T]() -> None:
    constraints = ConstraintSet.upper_bound(T, Callable[[int], int])
    static_assert(constraints != ConstraintSet.upper_bound(T, Callable[[int], str]))
```

Unlike an explicit two-sided range, an upper-bound constraint does not supply `Never` as lower-bound
inference evidence.

```py
from typing import Never

def inferred_solution[T]() -> None:
    # revealed: tuple[Solution[T=int]]
    reveal_type(ConstraintSet.upper_bound(T, int).solutions_for(T, inferable=tuple[T]))

    # revealed: tuple[Solution[T=Never]]
    reveal_type(ConstraintSet.range(Never, T, int).solutions_for(T, inferable=tuple[T]))
```

### Equality

An equality constraint requires the type variable to specialize exactly to the specified type. It is
equivalent to an explicit range with that type as both bounds.

```py
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

def _[T]() -> None:
    equality = ConstraintSet.equality(T, int)
    static_assert(equality == ConstraintSet.range(int, T, int))

    # revealed: tuple[Solution[T=int]]
    reveal_type(equality.solutions_for(T, inferable=tuple[T]))
```

Equality of ordinary types also includes callable returns.

```py
from typing import Callable

def callable_bound[T]() -> None:
    constraints = ConstraintSet.equality(T, Callable[[int], int])
    static_assert(constraints != ConstraintSet.equality(T, Callable[[int], str]))
```

### Negated range

A _negated range_ constraint is the opposite of a range constraint: it requires the typevar to _not_
be within a particular lower and upper bound. The typevar can only specialize to a type that is a
strict subtype of the lower bound, a strict supertype of the upper bound, or incomparable to either.

```pyi
from typing import Any, final, Never, Sequence
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

class Super: ...
class Base(Super): ...
class Sub(Base): ...

@final
class Unrelated: ...

def _[T]() -> None:
    # ¬(Sub ≤ T@_ ≤ Super)
    ~ConstraintSet.range(Sub, T, Super)
```

Every type is a supertype of `Never`, so `upper_bound` can omit the lower bound.

```pyi
def _[T]() -> None:
    # ¬(T@_ ≤ Base)
    ~ConstraintSet.upper_bound(T, Base)
```

Similarly, every type is a subtype of `object`, so `lower_bound` can omit the upper bound.

```pyi
def _[T]() -> None:
    # ¬(Base ≤ T@_)
    ~ConstraintSet.lower_bound(Base, T)
```

And a negated range constraint with _both_ a lower bound of `Never` and an upper bound of `object`
cannot be satisfied at all.

```pyi
def _[T]() -> None:
    # (T@_ ≠ *)
    ~ConstraintSet.range(Never, T, object)
```

If the lower bound and upper bounds are "inverted" (the upper bound is a subtype of the lower bound)
or incomparable, then the negated range constraint can always be satisfied.

```pyi
def _[T]() -> None:
    static_assert(~ConstraintSet.range(Super, T, Sub))
    static_assert(~ConstraintSet.range(Base, T, Unrelated))
```

The lower and upper bound can be the same type, in which case the typevar can be specialized to any
type other than that specific type.

```pyi
def _[T]() -> None:
    # (T@_ ≠ Base)
    ~ConstraintSet.equality(T, Base)
```

A negated _type_ is not the same thing as a negated _range_.

```pyi
def _[T]() -> None:
    negated_type = ConstraintSet.upper_bound(T, ~int)
    negated_constraint = ~ConstraintSet.upper_bound(T, int)
    static_assert(negated_type != negated_constraint)
```

## Constraints from bound methods

A bound method's captured receiver and specialized signature both constrain generic target types.
Their combined evidence retains the receiver's concrete specialization:

```py
from ty_extensions._internal import TypeOf, is_constraint_set_assignable_to

class Box[T]:
    def get(self) -> T:
        raise NotImplementedError

def inspect[T](integer: Box[int], generic: Box[T]):
    constraints = is_constraint_set_assignable_to(TypeOf[integer.get], TypeOf[generic.get])
    reveal_type(constraints.solutions_for(T, inferable=tuple[T]))  # revealed: tuple[Solution[T=int]]
```

## Constraints from materialized types

### Invariant classes

Assignability between fully static specializations of an invariant class determines the type
variable exactly.

```py
from typing import Any
from ty_extensions import Bottom, Top
from ty_extensions._internal import is_constraint_set_assignable_to

class Invariant[T]:
    value: T

def inspect_exact[T]() -> None:
    exact = is_constraint_set_assignable_to(Top[Invariant[str]], Top[Invariant[T]])
    reveal_type(exact.solutions_for(T, inferable=tuple[T]))  # revealed: tuple[Solution[T=str]]
```

The top materialization of `Invariant[Any]` covers every static specialization represented by `Any`.
No single fully static specialization of `T` can cover that range. The reverse
bottom-materialization comparison is impossible for the same reason. Constraint inference preserves
both ends of those ranges, so neither comparison has a solution.

```py
def inspect_gradual[T]() -> None:
    top = is_constraint_set_assignable_to(Top[Invariant[Any]], Top[Invariant[T]])
    reveal_type(top.solutions_for(T, inferable=tuple[T]))  # revealed: None

    bottom = is_constraint_set_assignable_to(Bottom[Invariant[T]], Bottom[Invariant[Any]])
    reveal_type(bottom.solutions_for(T, inferable=tuple[T]))  # revealed: None
```

### Recursive consuming methods

A recursive consuming method imposes the opposite constraint from a covariant property. Seeing the
type variable in the property's constraints is not enough to omit that method: both bounds are
needed to establish the invariant specialization. The `Any` marker keeps the protocol gradual even
when its type argument is fully static.

```py
from __future__ import annotations

from typing import Any, Protocol
from ty_extensions import Top, static_assert
from ty_extensions._internal import ConstraintSet, is_constraint_set_assignable_to

class RecursiveInvariant[T](Protocol):
    marker: Any

    @property
    def value(self) -> T: ...
    def consume(self, other: RecursiveInvariant[T]) -> None: ...

def inspect[T]() -> None:
    constraints = is_constraint_set_assignable_to(Top[RecursiveInvariant[str]], Top[RecursiveInvariant[T]])
    static_assert(constraints == ConstraintSet.equality(T, str))
```

A top-materialized `Any` also contributes both bounds. Its recursive consuming requirement makes the
relation impossible for every fully static specialization of `T`.

```py
def inspect_gradual[T]() -> None:
    constraints = is_constraint_set_assignable_to(Top[RecursiveInvariant[Any]], Top[RecursiveInvariant[T]])
    reveal_type(constraints.solutions_for(T, inferable=tuple[T]))  # revealed: None
```

### Constraints introduced by recursive properties

A recursive property can introduce constraints that the outer properties do not impose. Here, the
outer `value` properties both return `str | int`, but the children return `bytes | int` and
`T | int`. The child therefore contributes the lower bound `bytes <: T`. Its specialization stays
unchanged on subsequent recursive steps.

```py
from __future__ import annotations

from typing import Protocol
from ty_extensions import Bottom, Top, static_assert
from ty_extensions._internal import ConstraintSet, is_constraint_set_assignable_to

class Recursive[A, B](Protocol):
    @property
    def value(self) -> A | int: ...
    @property
    def child(self) -> Recursive[B, B]: ...

def materialized_source[T]() -> None:
    top = is_constraint_set_assignable_to(Top[Recursive[str | int, bytes]], Recursive[str, T])
    static_assert(top == ConstraintSet.lower_bound(bytes, T))
    reveal_type(top.solutions_for(T, inferable=tuple[T]))  # revealed: tuple[Solution[T=bytes]]

    bottom = is_constraint_set_assignable_to(Bottom[Recursive[str | int, bytes]], Recursive[str, T])
    static_assert(bottom == ConstraintSet.lower_bound(bytes, T))
```

Materializing the target instead preserves the same bound. These specializations contain no gradual
types, so neither materialization changes their requirements.

```py
def materialized_target[T]() -> None:
    top = is_constraint_set_assignable_to(Recursive[str | int, bytes], Top[Recursive[str, T]])
    static_assert(top == ConstraintSet.lower_bound(bytes, T))

    bottom = is_constraint_set_assignable_to(Recursive[str | int, bytes], Bottom[Recursive[str, T]])
    static_assert(bottom == ConstraintSet.lower_bound(bytes, T))
```

The bound also survives opposite materializations. Combining it with an incompatible upper bound has
no solution; the recursive comparison does not merely succeed without constraining `T`.

```py
def incompatible_bound[T]() -> None:
    constraints = is_constraint_set_assignable_to(Top[Recursive[str | int, bytes]], Bottom[Recursive[str, T]])
    static_assert(constraints == ConstraintSet.lower_bound(bytes, T))

    incompatible = constraints & ConstraintSet.upper_bound(T, str)
    reveal_type(incompatible.solutions_for(T, inferable=tuple[T]))  # revealed: None
```

### Opposite materializations of recursive protocols

A fixed `Any` in a recursive method changes independently of the protocol's type parameter. The
top-materialized return type `object` cannot satisfy the bottom-materialized return requirement
`Never`. The matching nonrecursive property can constrain `T`, but no specialization satisfies the
complete protocol.

```py
from __future__ import annotations

from typing import Any, Protocol
from ty_extensions import Bottom, Top
from ty_extensions._internal import is_constraint_set_assignable_to

class RecursiveValue[T](Protocol):
    @property
    def value(self) -> T: ...
    def consume(self, child: RecursiveValue[Any]) -> Any: ...

def inspect[T]() -> None:
    constraints = is_constraint_set_assignable_to(Top[RecursiveValue[str]], Bottom[RecursiveValue[T]])
    reveal_type(constraints.solutions_for(T, inferable=tuple[T]))  # revealed: None
```

Subtyping also rejects a top-materialized source against an unmaterialized target, and an
unmaterialized source against a bottom-materialized target.

```py
from ty_extensions._internal import is_constraint_set_subtype_of

def subtype[T]() -> None:
    constraints = is_constraint_set_subtype_of(Top[RecursiveValue[str]], Bottom[RecursiveValue[T]])
    reveal_type(constraints.solutions_for(T, inferable=tuple[T]))  # revealed: None

    constraints = is_constraint_set_subtype_of(Top[RecursiveValue[str]], RecursiveValue[T])
    reveal_type(constraints.solutions_for(T, inferable=tuple[T]))  # revealed: None

    constraints = is_constraint_set_subtype_of(RecursiveValue[str], Bottom[RecursiveValue[T]])
    reveal_type(constraints.solutions_for(T, inferable=tuple[T]))  # revealed: None
```

## Intersection

The intersection of two constraint sets requires that the constraints in both sets hold. In many
cases, we can simplify the result of an intersection.

### Different typevars

```py
from ty_extensions._internal import ConstraintSet

class Super: ...
class Base(Super): ...
class Sub(Base): ...
```

We cannot simplify the intersection of constraints that refer to different typevars.

```py
def _[T, U]() -> None:
    # (Sub ≤ T@_ ≤ Base) ∧ (Sub ≤ U@_ ≤ Base)
    ConstraintSet.range(Sub, T, Base) & ConstraintSet.range(Sub, U, Base)
    # ¬(Sub ≤ T@_ ≤ Base) ∧ ¬(Sub ≤ U@_ ≤ Base)
    ~ConstraintSet.range(Sub, T, Base) & ~ConstraintSet.range(Sub, U, Base)
```

### Intersection of two ranges

The intersection of two ranges is where the ranges "overlap".

```pyi
from typing import final
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

class Super: ...
class Base(Super): ...
class Sub(Base): ...
class SubSub(Sub): ...

@final
class Unrelated: ...

def _[T]() -> None:
    constraints = ConstraintSet.range(SubSub, T, Base) & ConstraintSet.range(Sub, T, Super)
    expected = ConstraintSet.range(Sub, T, Base)
    static_assert(constraints == expected)

    constraints = ConstraintSet.range(SubSub, T, Super) & ConstraintSet.range(Sub, T, Base)
    expected = ConstraintSet.range(Sub, T, Base)
    static_assert(constraints == expected)

    constraints = ConstraintSet.range(Sub, T, Base) & ConstraintSet.range(Base, T, Super)
    expected = ConstraintSet.equality(T, Base)
    static_assert(constraints == expected)

    constraints = ConstraintSet.range(Sub, T, Super) & ConstraintSet.range(Sub, T, Super)
    expected = ConstraintSet.range(Sub, T, Super)
    static_assert(constraints == expected)
```

If they don't overlap, the intersection is empty.

```pyi
def _[T]() -> None:
    static_assert(not ConstraintSet.range(SubSub, T, Sub) & ConstraintSet.range(Base, T, Super))
    static_assert(not ConstraintSet.range(SubSub, T, Sub) & ConstraintSet.lower_bound(Unrelated, T))
```

Expanding on this, when intersecting two upper bounds constraints (`(T ≤ Base) ∧ (T ≤ Other)`), we
intersect the upper bounds. Any type that satisfies both `T ≤ Base` and `T ≤ Other` must necessarily
satisfy their intersection `T ≤ Base & Other`, and vice versa.

```pyi
# This is not final, so it's possible for a subclass to inherit from both Base and Other.
class Other: ...

def upper_bounds[T]():
    # (T@upper_bounds ≤ Base & Other)
    intersection_type = ConstraintSet.upper_bound(T, Base & Other)
    # (T@upper_bounds ≤ Base) ∧ (T@upper_bounds ≤ Other)
    intersection_constraint = ConstraintSet.upper_bound(T, Base) & ConstraintSet.upper_bound(T, Other)
    static_assert(intersection_type == intersection_constraint)
```

Upper bounds that are unions remain as separate, factored constraints. Eagerly intersecting the
unions would distribute them into disjunctive normal form. Repeatedly deriving further intersections
from those expanded bounds can produce a combinatorial number of equivalent constraints. Relating
`T` to `U` below ensures that solving `T` also considers consequences involving another typevar.

```pyi
class A: ...
class B: ...
class C: ...
class D: ...
class E: ...
class F: ...
class G: ...
class H: ...
class I: ...
class J: ...

def union_upper_bounds[T, U]() -> None:
    constraints = (
        ConstraintSet.upper_bound(T, A | B)
        & ConstraintSet.upper_bound(T, C | D)
        & ConstraintSet.upper_bound(T, E | F)
        & ConstraintSet.upper_bound(T, G | H)
        & ConstraintSet.upper_bound(T, I | J)
        & ConstraintSet.equality(T, U)
    )
    _ = constraints.solutions_for(T, inferable=tuple[T, U])
```

For an intersection of two lower bounds constraints (`(Base ≤ T) ∧ (Other ≤ T)`), we union the lower
bounds. Any type that satisfies both `Base ≤ T` and `Other ≤ T` must necessarily satisfy their union
`Base | Other ≤ T`, and vice versa.

```pyi
def lower_bounds[T]():
    # (Base | Other ≤ T@lower_bounds)
    union_type = ConstraintSet.lower_bound(Base | Other, T)
    # (Base ≤ T@upper_bounds) ∧ (Other ≤ T@upper_bounds)
    intersection_constraint = ConstraintSet.lower_bound(Base, T) & ConstraintSet.lower_bound(Other, T)
    static_assert(union_type == intersection_constraint)
```

### Intersection of two equality constraints

A type variable cannot be exactly equal to two non-equivalent fully static types. This is stronger
than checking whether the types are disjoint: two classes can have a common subclass, which makes
their upper-bound constraints compatible, but that subclass is not exactly equal to either class.

Gradual bounds cannot prove this incompatibility. Sequent maps derive facts via transitivity, but
gradual assignability is not transitive. That means equality constraints containing dynamic types
remain conservatively satisfiable. Type variables nested inside a bound are treated as opaque
symbolic atoms; their declared bounds do not make an otherwise static proof gradual.

```py
from typing import Any
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

class Left: ...
class Right: ...
class Both(Left, Right): ...

def _[T, U: Any, V]() -> None:
    left = ConstraintSet.equality(T, Left)
    right = ConstraintSet.equality(T, Right)
    static_assert(~(left & right))

    equivalent = left & left
    static_assert(equivalent == left)

    upper_bounds = ConstraintSet.upper_bound(T, Left) & ConstraintSet.upper_bound(T, Right)
    static_assert(not ~upper_bounds)

    both = ConstraintSet.equality(T, Both)
    static_assert(both & upper_bounds == both)

    symbolic_static_mismatch = ConstraintSet.equality(T, tuple[U, int]) & ConstraintSet.equality(T, tuple[U, str])
    static_assert(~symbolic_static_mismatch)

    gradual_mismatch = ConstraintSet.equality(T, list[Any]) & ConstraintSet.equality(T, list[int])
    static_assert(not ~gradual_mismatch)

    any_mismatch = ConstraintSet.equality(T, Any) & ConstraintSet.equality(T, int)
    static_assert(not ~any_mismatch)

    symbolic_gradual_mismatch = ConstraintSet.equality(T, tuple[U, Any]) & ConstraintSet.equality(T, tuple[U, int])
    static_assert(not ~symbolic_gradual_mismatch)

    symbolic_match = ConstraintSet.equality(T, list[U]) & ConstraintSet.equality(T, list[V])
    static_assert(not ~symbolic_match)
```

### Intersection of a range and a negated range

The bounds of the range constraint provide a range of types that should be included; the bounds of
the negated range constraint provide a "hole" of types that should not be included. We can think of
the intersection as removing the hole from the range constraint.

```py
from typing import final
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

class Super: ...
class Base(Super): ...
class Sub(Base): ...
class SubSub(Sub): ...

@final
class Unrelated: ...
```

If the negative range completely contains the positive range, then the intersection is empty.

```py
def _[T]() -> None:
    static_assert(not ConstraintSet.range(Sub, T, Base) & ~ConstraintSet.range(SubSub, T, Super))
    static_assert(not ConstraintSet.range(Sub, T, Base) & ~ConstraintSet.range(Sub, T, Base))
```

If the negative range is disjoint from the positive range, the negative range doesn't remove
anything; the intersection is the positive range.

```py
def _[T]() -> None:
    constraints = ConstraintSet.range(Sub, T, Base) & ~ConstraintSet.upper_bound(T, Unrelated)
    expected = ConstraintSet.range(Sub, T, Base)
    static_assert(constraints == expected)

    constraints = ConstraintSet.range(SubSub, T, Sub) & ~ConstraintSet.range(Base, T, Super)
    expected = ConstraintSet.range(SubSub, T, Sub)
    static_assert(constraints == expected)

    constraints = ConstraintSet.range(Base, T, Super) & ~ConstraintSet.range(SubSub, T, Sub)
    expected = ConstraintSet.range(Base, T, Super)
    static_assert(constraints == expected)
```

Otherwise we clip the negative constraint to the minimum range that overlaps with the positive
range.

```py
def _[T]() -> None:
    constraints = ConstraintSet.range(SubSub, T, Base) & ~ConstraintSet.range(Sub, T, Super)
    expected = ConstraintSet.range(SubSub, T, Base) & ~ConstraintSet.range(Sub, T, Base)
    static_assert(constraints == expected)
```

### Intersection of two negated ranges

When one of the bounds is entirely contained within the other, the intersection simplifies to the
smaller constraint. For negated ranges, the smaller constraint is the one with the larger "hole".

```py
from typing import final
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

class Super: ...
class Base(Super): ...
class Sub(Base): ...
class SubSub(Sub): ...

@final
class Unrelated: ...

def _[T]() -> None:
    constraints = ~ConstraintSet.range(SubSub, T, Super) & ~ConstraintSet.range(Sub, T, Base)
    expected = ~ConstraintSet.range(SubSub, T, Super)
    static_assert(constraints == expected)

    constraints = ~ConstraintSet.range(Sub, T, Super) & ~ConstraintSet.range(Sub, T, Super)
    expected = ~ConstraintSet.range(Sub, T, Super)
    static_assert(constraints == expected)
```

Otherwise, the intersection cannot be simplified.

```py
def _[T]() -> None:
    # ¬(Base ≤ T@_ ≤ Super) ∧ ¬(Sub ≤ T@_ ≤ Base))
    ~ConstraintSet.range(Sub, T, Base) & ~ConstraintSet.range(Base, T, Super)
    # ¬(Base ≤ T@_ ≤ Super) ∧ ¬(SubSub ≤ T@_ ≤ Sub))
    ~ConstraintSet.range(SubSub, T, Sub) & ~ConstraintSet.range(Base, T, Super)
    # ¬(SubSub ≤ T@_ ≤ Sub) ∧ ¬(Unrelated ≤ T@_)
    ~ConstraintSet.range(SubSub, T, Sub) & ~ConstraintSet.lower_bound(Unrelated, T)
```

In particular, the following does not simplify, even though it seems like it could simplify to
`¬(SubSub ≤ T@_ ≤ Super)`. The issue is that there are types that are within the bounds of
`SubSub ≤ T@_ ≤ Super`, but which are not comparable to `Base` or `Sub`, and which therefore should
be included in the intersection. An example would be the type that contains all instances of
`Super`, `Base`, and `SubSub` (but _not_ including instances of `Sub`). (We don't have a way to
spell that type at the moment, but it is a valid type.) That type is not in `SubSub ≤ T ≤ Base`,
since it includes `Super`, which is outside the range. It's also not in `Sub ≤ T ≤ Super`, because
it does not include `Sub`. That means it should be in the intersection. (Remember that for negated
range constraints, the lower and upper bounds define the "hole" of types that are _not_ allowed.)
Since that type _is_ in `SubSub ≤ T ≤ Super`, it is not correct to simplify the intersection in this
way.

```py
def _[T]() -> None:
    # (¬(Sub ≤ T@_ ≤ Super) ∧ ¬(SubSub ≤ T@_ ≤ Base))
    ~ConstraintSet.range(SubSub, T, Base) & ~ConstraintSet.range(Sub, T, Super)
```

## Union

The union of two constraint sets requires that the constraints in either set hold. In many cases, we
can simplify the result of an union.

### Different typevars

```py
from ty_extensions._internal import ConstraintSet

class Super: ...
class Base(Super): ...
class Sub(Base): ...
```

We cannot simplify the union of constraints that refer to different typevars.

```py
def _[T, U]() -> None:
    # (Sub ≤ T@_ ≤ Base) ∨ (Sub ≤ U@_ ≤ Base)
    ConstraintSet.range(Sub, T, Base) | ConstraintSet.range(Sub, U, Base)
    # ¬(Sub ≤ T@_ ≤ Base) ∨ ¬(Sub ≤ U@_ ≤ Base)
    ~ConstraintSet.range(Sub, T, Base) | ~ConstraintSet.range(Sub, U, Base)
```

### Union of two ranges

When one of the bounds is entirely contained within the other, the union simplifies to the larger
bounds.

```py
from typing import final
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

class Super: ...
class Base(Super): ...
class Sub(Base): ...
class SubSub(Sub): ...

@final
class Unrelated: ...

def _[T]() -> None:
    constraints = ConstraintSet.range(SubSub, T, Super) | ConstraintSet.range(Sub, T, Base)
    expected = ConstraintSet.range(SubSub, T, Super)
    static_assert(constraints == expected)

    constraints = ConstraintSet.range(Sub, T, Super) | ConstraintSet.range(Sub, T, Super)
    expected = ConstraintSet.range(Sub, T, Super)
    static_assert(constraints == expected)
```

Otherwise, the union cannot be simplified.

```py
def _[T]() -> None:
    # (Base ≤ T@_ ≤ Super) ∨ (Sub ≤ T@_ ≤ Base)
    ConstraintSet.range(Sub, T, Base) | ConstraintSet.range(Base, T, Super)
    # (Base ≤ T@_ ≤ Super) ∨ (SubSub ≤ T@_ ≤ Sub)
    ConstraintSet.range(SubSub, T, Sub) | ConstraintSet.range(Base, T, Super)
    # (SubSub ≤ T@_ ≤ Sub) ∨ (Unrelated ≤ T@_)
    ConstraintSet.range(SubSub, T, Sub) | ConstraintSet.lower_bound(Unrelated, T)
```

In particular, the following does not simplify, even though it seems like it could simplify to
`SubSub ≤ T@_ ≤ Super`. The issue is that there are types that are within the bounds of
`SubSub ≤ T@_ ≤ Super`, but which are not comparable to `Base` or `Sub`, and which therefore should
not be included in the union. An example would be the type that contains all instances of `Super`,
`Base`, and `SubSub` (but _not_ including instances of `Sub`). (We don't have a way to spell that
type at the moment, but it is a valid type.) That type is not in `SubSub ≤ T ≤ Base`, since it
includes `Super`, which is outside the range. It's also not in `Sub ≤ T ≤ Super`, because it does
not include `Sub`. That means it should not be in the union. Since that type _is_ in
`SubSub ≤ T ≤ Super`, it is not correct to simplify the union in this way.

```py
def _[T]() -> None:
    # (Sub ≤ T@_ ≤ Super) ∨ (SubSub ≤ T@_ ≤ Base)
    ConstraintSet.range(SubSub, T, Base) | ConstraintSet.range(Sub, T, Super)
```

The union of two upper bound constraints (`(T ≤ Base) ∨ (T ≤ Other)`) is different than the single
range constraint involving the corresponding union type (`T ≤ Base | Other`). There are types (such
as `T = Base | Other`) that satisfy the union type, but not the union constraint. But every type
that satisfies the union constraint satisfies the union type.

```py
# This is not final, so it's possible for a subclass to inherit from both Base and Other.
class Other: ...

def union[T]():
    # (T@union ≤ Base | Other)
    union_type = ConstraintSet.upper_bound(T, Base | Other)
    # (T@union ≤ Base) ∨ (T@union ≤ Other)
    union_constraint = ConstraintSet.upper_bound(T, Base) | ConstraintSet.upper_bound(T, Other)

    # (T = Base | Other) satisfies (T ≤ Base | Other) but not (T ≤ Base ∨ T ≤ Other)
    specialization = ConstraintSet.equality(T, Base | Other)
    static_assert(specialization.satisfies(union_type))
    static_assert(not specialization.satisfies(union_constraint))

    # Every specialization that satisfies (T ≤ Base ∨ T ≤ Other) also satisfies
    # (T ≤ Base | Other)
    static_assert(union_constraint.satisfies(union_type))
```

These relationships are reversed for unions involving lower bounds. `T = Base` is an example that
satisfies the union constraint (`(Base ≤ T) ∨ (Other ≤ T)`) but not the union type
(`Base | Other ≤ T`). And every type that satisfies the union type satisfies the union constraint.

```py
def union[T]():
    # (Base | Other ≤ T@union)
    union_type = ConstraintSet.lower_bound(Base | Other, T)
    # (Base ≤ T@union) ∨ (Other ≤ T@union)
    union_constraint = ConstraintSet.lower_bound(Base, T) | ConstraintSet.lower_bound(Other, T)

    # (T = Base) satisfies (Base ≤ T ∨ Other ≤ T) but not (Base | Other ≤ T)
    specialization = ConstraintSet.equality(T, Base)
    static_assert(not specialization.satisfies(union_type))
    static_assert(specialization.satisfies(union_constraint))

    # Every specialization that satisfies (Base | Other ≤ T) also satisfies
    # (Base ≤ T ∨ Other ≤ T)
    static_assert(union_type.satisfies(union_constraint))
```

### Union of a range and a negated range

The bounds of the range constraint provide a range of types that should be included; the bounds of
the negated range constraint provide a "hole" of types that should not be included. We can think of
the union as filling part of the hole with the types from the range constraint.

```py
from typing import final
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

class Super: ...
class Base(Super): ...
class Sub(Base): ...
class SubSub(Sub): ...

@final
class Unrelated: ...
```

If the positive range completely contains the negative range, then the union is always satisfied.

```py
def _[T]() -> None:
    static_assert(~ConstraintSet.range(Sub, T, Base) | ConstraintSet.range(SubSub, T, Super))
    static_assert(~ConstraintSet.range(Sub, T, Base) | ConstraintSet.range(Sub, T, Base))
```

If the negative range is disjoint from the positive range, the positive range doesn't add anything;
the union is the negative range.

```py
def _[T]() -> None:
    constraints = ~ConstraintSet.range(Sub, T, Base) | ConstraintSet.upper_bound(T, Unrelated)
    expected = ~ConstraintSet.range(Sub, T, Base)
    static_assert(constraints == expected)

    constraints = ~ConstraintSet.range(SubSub, T, Sub) | ConstraintSet.range(Base, T, Super)
    expected = ~ConstraintSet.range(SubSub, T, Sub)
    static_assert(constraints == expected)

    constraints = ~ConstraintSet.range(Base, T, Super) | ConstraintSet.range(SubSub, T, Sub)
    expected = ~ConstraintSet.range(Base, T, Super)
    static_assert(constraints == expected)
```

Otherwise we clip the positive constraint to the minimum range that overlaps with the negative
range.

```py
def _[T]() -> None:
    constraints = ~ConstraintSet.range(SubSub, T, Base) | ConstraintSet.range(Sub, T, Super)
    expected = ~ConstraintSet.range(SubSub, T, Base) | ConstraintSet.range(Sub, T, Base)
    static_assert(constraints == expected)
```

### Union of two negated ranges

The union of two negated ranges has a hole where the ranges "overlap".

```py
from typing import final
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

class Super: ...
class Base(Super): ...
class Sub(Base): ...
class SubSub(Sub): ...

@final
class Unrelated: ...

def _[T]() -> None:
    constraints = ~ConstraintSet.range(SubSub, T, Base) | ~ConstraintSet.range(Sub, T, Super)
    expected = ~ConstraintSet.range(Sub, T, Base)
    static_assert(constraints == expected)

    constraints = ~ConstraintSet.range(SubSub, T, Super) | ~ConstraintSet.range(Sub, T, Base)
    expected = ~ConstraintSet.range(Sub, T, Base)
    static_assert(constraints == expected)

    constraints = ~ConstraintSet.range(Sub, T, Base) | ~ConstraintSet.range(Base, T, Super)
    expected = ~ConstraintSet.equality(T, Base)
    static_assert(constraints == expected)

    constraints = ~ConstraintSet.range(Sub, T, Super) | ~ConstraintSet.range(Sub, T, Super)
    expected = ~ConstraintSet.range(Sub, T, Super)
    static_assert(constraints == expected)
```

If the holes don't overlap, the union is always satisfied.

```py
def _[T]() -> None:
    static_assert(~ConstraintSet.range(SubSub, T, Sub) | ~ConstraintSet.range(Base, T, Super))
    static_assert(~ConstraintSet.range(SubSub, T, Sub) | ~ConstraintSet.lower_bound(Unrelated, T))
```

## Negation

### Negation of a range constraint

```py
from typing import Never
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

class Super: ...
class Base(Super): ...
class Sub(Base): ...

def _[T]() -> None:
    # ¬(Sub ≤ T@_ ≤ Base)
    ~ConstraintSet.range(Sub, T, Base)
    # ¬(T@_ ≤ Base)
    ~ConstraintSet.upper_bound(T, Base)
    # ¬(Sub ≤ T@_)
    ~ConstraintSet.lower_bound(Sub, T)
    # (T@_ ≠ *)
    ~ConstraintSet.range(Never, T, object)
```

The union of a range constraint and its negation should always be satisfiable.

```py
def _[T]() -> None:
    constraint = ConstraintSet.range(Sub, T, Base)
    static_assert(constraint | ~constraint)
```

### Negation of constraints involving two variables

```py
from typing import final
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

class Base: ...

@final
class Unrelated: ...

def _[T, U]() -> None:
    # ¬(T@_ ≤ Base) ∨ ¬(U@_ ≤ Base)
    ~(ConstraintSet.upper_bound(T, Base) & ConstraintSet.upper_bound(U, Base))
```

The union of a constraint and its negation should always be satisfiable.

```py
def _[T, U]() -> None:
    c1 = ConstraintSet.upper_bound(T, Base) & ConstraintSet.upper_bound(U, Base)
    static_assert(c1 | ~c1)
    static_assert(~c1 | c1)

    c2 = ConstraintSet.lower_bound(Unrelated, T) & ConstraintSet.lower_bound(Unrelated, U)
    static_assert(c2 | ~c2)
    static_assert(~c2 | c2)

    union = c1 | c2
    static_assert(union | ~union)
    static_assert(~union | union)
```

## Typevar ordering

Constraints can relate two typevars — i.e., `S ≤ T`. We could encode that in one of two ways:
`Never ≤ S ≤ T` or `S ≤ T ≤ object`. In other words, we can decide whether `S` or `T` is the typevar
being constrained. The other is then the lower or upper bound of the constraint. To handle this, we
enforce an arbitrary ordering on typevars, and always place the constraint on the "earlier" typevar.

```py
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

def f[S, T]():
    # (S@f ≤ T@f)
    c1 = ConstraintSet.upper_bound(S, T)
    c2 = ConstraintSet.lower_bound(S, T)
    static_assert(c1 == c2)

def f[T, S]():
    # (S@f ≤ T@f)
    c1 = ConstraintSet.upper_bound(S, T)
    c2 = ConstraintSet.lower_bound(S, T)
    static_assert(c1 == c2)
```

Equivalence constraints are similar; internally we arbitrarily choose the "earlier" typevar to be
the constraint, and the other the bound.

```py
def f[S, T]():
    # (S@f = T@f)
    c1 = ConstraintSet.equality(S, T)
    c2 = ConstraintSet.equality(T, S)
    static_assert(c1 == c2)

def f[T, S]():
    # (S@f = T@f)
    c1 = ConstraintSet.equality(S, T)
    c2 = ConstraintSet.equality(T, S)
    static_assert(c1 == c2)
```

But in the case of `S ≤ T ≤ U`, we end up with an ambiguity. Depending on the typevar ordering, that
might represented internally as `S ≤ T ≤ U`, or as `(S ≤ T) ∧ (T ≤ U)`. However, this should not
affect any uses of the constraint set.

```py
def f[S, T, U]():
    # Could be either of:
    #   (S@f ≤ T@f ≤ U@f)
    #   (S@f ≤ T@f) ∧ (T@f ≤ U@f)
    ConstraintSet.range(S, T, U)
    ...
```

## Repeated combinations preserve the first occurrence

Combining previously constructed constraint sets can repeat the same constraints many times. The
first occurrence still determines binding order, even when later combinations reverse that order.

```py
from ty_extensions._internal import ConstraintSet

def repeated[T, U]() -> None:
    c0 = ConstraintSet.equality(T, int)
    c1 = ConstraintSet.equality(U, str)
    c2 = c0 & c1
    c3 = c1 & c2
    c4 = c2 & c3
    c5 = c3 & c4
    c6 = c4 & c5
    c7 = c5 & c6
    c8 = c6 & c7
    c9 = c7 & c8

    # revealed: tuple[Solution[T=int, U=str]]
    reveal_type(c8.solutions(inferable=tuple[T, U]))
    # revealed: tuple[Solution[U=str, T=int]]
    reveal_type(c9.solutions(inferable=tuple[T, U]))
```

## Other simplifications

### Ordering of intersection and union elements

The ordering of elements in a union or intersection do not affect what types satisfy a constraint
set.

```pyi
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

def f[T]():
    c1 = ConstraintSet.upper_bound(T, str | int)
    c2 = ConstraintSet.upper_bound(T, int | str)
    static_assert(c1 == c2)

    c1 = ConstraintSet.upper_bound(T, str & int)
    c2 = ConstraintSet.upper_bound(T, int & str)
    static_assert(c1 == c2)
```

### Union bounds with an alias of `object`

Every specialization of `T` is a subtype of both `Top` and `object`, whichever union member we check
first.

```py
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

type Top = object

def check[T, U]() -> None:
    expected = ConstraintSet.upper_bound(U, tuple[Top, object])
    forward = ConstraintSet.upper_bound(U, tuple[T, int] | tuple[int, T])
    reverse = ConstraintSet.upper_bound(U, tuple[int, T] | tuple[T, int])

    # TODO(#31237): no error
    # error: [static-assert-error]
    static_assert(forward.satisfies(expected))
    # TODO(#31237): no error
    # error: [static-assert-error]
    static_assert(reverse.satisfies(expected))
```

### Disjunctive implications

For `list[int] ≤ X ≤ list[A] | list[B]` to hold, at least one of `A` and `B` must be `int`. Either
alternative can satisfy the implication, including when we check it under negation.

```py
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

def check[X, A, B]() -> None:
    lower = ConstraintSet.lower_bound(list[int], X)
    upper = ConstraintSet.upper_bound(X, list[A] | list[B])
    a = ConstraintSet.equality(A, int)
    b = ConstraintSet.equality(B, int)

    both = lower & upper
    static_assert(not (both & ~a).is_never_satisfied(inferable=tuple[X, A, B]))
    static_assert(not (both & ~b).is_never_satisfied(inferable=tuple[X, A, B]))
    static_assert((both & ~a & ~b).is_never_satisfied(inferable=tuple[X, A, B]))
    static_assert((~both | a | b).is_always_satisfied(inferable=tuple[X, A, B]))

    # Neither bound alone restricts A or B.
    static_assert(not ((lower | upper) & ~a & ~b).is_never_satisfied(inferable=tuple[X, A, B]))
```

An alternative can itself imply another disjunction. Ruling out `list[int] ≤ Z` forces
`list[int] ≤ Y`, so the upper bound on `Y` again requires `A` or `B` to be `int`.

```py
def nested[X, Y, Z, A, B]() -> None:
    bounds = ConstraintSet.range(tuple[list[int]], X, tuple[Y] | tuple[Z])
    left = ConstraintSet.upper_bound(Y, list[A] | list[B])
    right = ConstraintSet.lower_bound(list[int], Z)
    neither = ~ConstraintSet.equality(A, int) & ~ConstraintSet.equality(B, int)

    impossible = bounds & left & ~right & neither
    static_assert(impossible.is_never_satisfied(inferable=tuple[X, Y, Z, A, B]))
```

### Implication with gradual bounds

A constraint implies another when every specialization allowed by the first also satisfies the
second. The gradual range `T <: Any` does not imply a static range `T <: str`, despite `Any` and
`str` being mutually assignable.

```py
from typing import Any
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet, is_constraint_set_assignable_to

def _[T]():
    upper_any = is_constraint_set_assignable_to(T, Any)
    upper_str = ConstraintSet.upper_bound(T, str)
    static_assert(upper_str.satisfies(upper_any))
    static_assert(not upper_any.satisfies(upper_str))

    lower_any = is_constraint_set_assignable_to(Any, T)
    lower_str = ConstraintSet.lower_bound(str, T)
    static_assert(lower_str.satisfies(lower_any))
    static_assert(not lower_any.satisfies(lower_str))

    static_assert(upper_any != upper_str)
    static_assert(lower_any != lower_str)
```

The same applies to bounds containing nested gradual types.

```py
def _[T]():
    upper_any = is_constraint_set_assignable_to(T, tuple[Any])
    upper_str = ConstraintSet.upper_bound(T, tuple[str])
    static_assert(upper_str.satisfies(upper_any))
    static_assert(not upper_any.satisfies(upper_str))

    lower_any = is_constraint_set_assignable_to(tuple[Any], T)
    lower_str = ConstraintSet.lower_bound(tuple[str], T)
    static_assert(lower_str.satisfies(lower_any))
    static_assert(not lower_any.satisfies(lower_str))
```

As well as gradual types in contravariant position.

```py
from collections.abc import Callable

def _[T]():
    upper_any = is_constraint_set_assignable_to(T, Callable[[Any], int])
    upper_str = ConstraintSet.upper_bound(T, Callable[[str], int])
    static_assert(upper_str.satisfies(upper_any))
    static_assert(not upper_any.satisfies(upper_str))

    lower_any = is_constraint_set_assignable_to(Callable[[Any], int], T)
    lower_str = ConstraintSet.lower_bound(Callable[[str], int], T)
    static_assert(lower_str.satisfies(lower_any))
    static_assert(not lower_any.satisfies(lower_str))
```

A gradual range remains valid when an upper bound eliminates incompatible alternatives.

```py
def _[T]():
    alternatives = is_constraint_set_assignable_to(Any, T) | ConstraintSet.lower_bound(object, T)
    constraints = alternatives & ConstraintSet.upper_bound(T, int)
    static_assert(constraints.solutions_for(T, inferable=tuple[T]) is not None)
```

### Gradual upper bounds for unions and overloaded callables

Both members of the union are assignable to `tuple[Any, object]` for every specialization of `T`.
The first member places `T` in the `Any` position and the second places it in the `object` position.

```pyi
from collections.abc import Callable
from typing import Any, overload
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet, RegularCallableTypeOf

def check_union[T, U]() -> None:
    actual = ConstraintSet.equality(U, tuple[T, int] | tuple[int, T])
    expected = ConstraintSet.upper_bound(U, tuple[Any, object])
    static_assert(actual.satisfies(expected))
```

The callable accepts both `int` and `str` arguments. Its return type `T` is assignable to both
overloads' return types, `Any` and `object`.

```pyi
@overload
def callback(x: int, /) -> Any: ...
@overload
def callback(x: str, /) -> object: ...
def check_overloads[T, F]() -> None:
    actual = ConstraintSet.equality(F, Callable[[object], T])
    expected = ConstraintSet.upper_bound(F, RegularCallableTypeOf[callback])
    static_assert(actual.satisfies(expected))
```

### Constraints on the same typevar

Any particular specialization maps each typevar to one type. That means it's not useful to constrain
a typevar with itself as an upper or lower bound. No matter what type the typevar is specialized to,
that type is always a subtype of itself. (Remember that typevars are only specialized to fully
static types.)

```pyi
from typing import Never
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

def same_typevar[T]():
    constraints = ConstraintSet.upper_bound(T, T)
    expected = ConstraintSet.range(Never, T, object)
    static_assert(constraints == expected)

    constraints = ConstraintSet.lower_bound(T, T)
    expected = ConstraintSet.range(Never, T, object)
    static_assert(constraints == expected)

    constraints = ConstraintSet.equality(T, T)
    expected = ConstraintSet.range(Never, T, object)
    static_assert(constraints == expected)
```

This is also true when the typevar appears in a union in the upper bound, or in an intersection in
the lower bound. (Note that this lines up with how we simplify the intersection of two constraints,
as shown above.)

```pyi
def same_typevar[T]():
    constraints = ConstraintSet.upper_bound(T, T | None)
    expected = ConstraintSet.range(Never, T, object)
    static_assert(constraints == expected)

    constraints = ConstraintSet.lower_bound(T & None, T)
    expected = ConstraintSet.range(Never, T, object)
    static_assert(constraints == expected)

    constraints = ConstraintSet.range(T & None, T, T | None)
    expected = ConstraintSet.range(Never, T, object)
    static_assert(constraints == expected)
```

Similarly, if the lower bound is an intersection containing the _negation_ of the typevar, then the
constraint set can never be satisfied, since every type is disjoint with its negation.

```pyi
def same_typevar[T]():
    constraints = ConstraintSet.lower_bound(~T & None, T)
    expected = ~ConstraintSet.range(Never, T, object)
    static_assert(constraints == expected)

    constraints = ConstraintSet.lower_bound(~T, T)
    expected = ~ConstraintSet.range(Never, T, object)
    static_assert(constraints == expected)
```

Constraining a ParamSpec with itself leaves every parameter list possible.

```pyi
from typing import Callable
from ty_extensions import Bottom, Top

def same_paramspec[**P]() -> None:
    constraints = ConstraintSet.upper_bound(P, P)
    expected = ConstraintSet.range(Bottom[Callable[..., Never]], P, Top[Callable[..., object]])
    static_assert(constraints == expected)

    constraints = ConstraintSet.lower_bound(P, P)
    expected = ConstraintSet.range(Bottom[Callable[..., Never]], P, Top[Callable[..., object]])
    static_assert(constraints == expected)

    constraints = ConstraintSet.equality(P, P)
    expected = ConstraintSet.range(Bottom[Callable[..., Never]], P, Top[Callable[..., object]])
    static_assert(constraints == expected)
```

## Truthiness of a constraint set

A constraint set is truthy when every specialization satisfies it. Any `T` fits in `object`, but
`U = str` is a counterexample to the conjunction below.

```py
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

def upper_bounds[T, U]() -> None:
    domain = ConstraintSet.upper_bound(T, object)
    limited = ConstraintSet.upper_bound(U, int)
    static_assert(domain)
    static_assert(not (limited & domain))
```

## Satisfiability with inferable typevars

Satisfiability checks validate the inferred lower and upper bounds of the given inferable type
variables. A constraint set can be neither always nor never satisfied when it permits some
specializations but rejects others.

```py
from typing import Any
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

def basic[T]() -> None:
    static_assert(ConstraintSet.always().is_always_satisfied(inferable=tuple[T]))
    static_assert(not ConstraintSet.always().is_never_satisfied(inferable=tuple[T]))
    static_assert(ConstraintSet.never().is_never_satisfied(inferable=tuple[T]))
    static_assert(not ConstraintSet.never().is_always_satisfied(inferable=tuple[T]))

    bounded = ConstraintSet.range(bool, T, int)
    static_assert(not bounded.is_never_satisfied(inferable=tuple[T]))
    static_assert(not bounded.is_always_satisfied(inferable=tuple[T]))
```

Gradual bounds can still conflict in their static components. There is no specialization between
`tuple[Any, str]` and `tuple[int, int]`, so the range is never satisfied when `T` is inferable, and
its negation is always satisfied.

```py
def conflicting_bounds[T]() -> None:
    impossible = ConstraintSet.range(tuple[Any, str], T, tuple[int, int])
    static_assert(impossible.solutions(inferable=tuple[T]) is None)
    static_assert(impossible.is_never_satisfied(inferable=tuple[T]))
    static_assert((~impossible).is_always_satisfied(inferable=tuple[T]))
    static_assert(not impossible.is_always_satisfied(inferable=tuple[T]))
    static_assert(not (~impossible).is_never_satisfied(inferable=tuple[T]))
```

An alternative with compatible bounds keeps the constraint set satisfiable.

```py
def alternatives[T]() -> None:
    impossible = ConstraintSet.range(tuple[Any, str], T, tuple[int, int])
    possible = ConstraintSet.range(tuple[Any, int], T, tuple[int, int])
    static_assert(not possible.is_never_satisfied(inferable=tuple[T]))
    static_assert(not (impossible | possible).is_never_satisfied(inferable=tuple[T]))
    static_assert(not (~(impossible | possible)).is_always_satisfied(inferable=tuple[T]))
```

All upper bounds must admit the same specialization. Both callable comparisons below leave us a
choice of how to satisfy the return type. We can choose `B = C = int` when only `A ≤ str` is
required. If we also require `B ≤ str`, neither alternative can satisfy `int ≤ B | A`.

```py
from typing import Callable

def shared_specialization[X, A, B, C, D]() -> None:
    lower = ConstraintSet.lower_bound(Callable[[str], int], X)
    returns = ConstraintSet.upper_bound(X, Callable[[str], B | A])

    # possible = ([str] -> int ≤ X) ∧ (X ≤ [str] -> B | A) ∧ (X ≤ [A] -> C | D)
    accepts_a = ConstraintSet.upper_bound(X, Callable[[A], C | D])
    possible = lower & returns & accepts_a
    static_assert(not possible.is_never_satisfied(inferable=tuple[X, A, B, C, D]))

    # impossible = ([str] -> int ≤ X) ∧ (X ≤ [str] -> B | A) ∧ (X ≤ [A | B] -> C | D)
    accepts_both = ConstraintSet.upper_bound(X, Callable[[A | B], C | D])
    impossible = lower & returns & accepts_both
    static_assert(impossible.is_never_satisfied(inferable=tuple[X, A, B, C, D]))
```

These checks do not validate declared type-variable bounds. Solution extraction performs that
additional validation.

```py
def declared_bound[T: str]() -> None:
    constraint = ConstraintSet.equality(T, int)
    static_assert(not constraint.is_never_satisfied(inferable=tuple[T]))
    static_assert(constraint.solutions(inferable=tuple[T]) is None)
```

## Trivial satisfiability checks

The trivial satisfiability checks only recognize the true and false terminal BDDs.

```py
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

static_assert(ConstraintSet.always().is_trivially_always_satisfied())
static_assert(not ConstraintSet.always().is_trivially_never_satisfied())
static_assert(ConstraintSet.never().is_trivially_never_satisfied())
static_assert(not ConstraintSet.never().is_trivially_always_satisfied())

def bounded[T]() -> None:
    constraint = ConstraintSet.equality(T, int)
    static_assert(not constraint.is_trivially_always_satisfied())
    static_assert(not constraint.is_trivially_never_satisfied())
```

Semantic contradictions and tautologies need not be represented as terminal BDDs.

```py
def nonterminal[T]() -> None:
    # T = int ∧ T = str
    impossible = ConstraintSet.equality(T, int) & ConstraintSet.equality(T, str)
    static_assert(impossible.is_never_satisfied(inferable=tuple[T]))
    static_assert(not impossible.is_trivially_never_satisfied())

    # ¬(T = int ∧ T = str)
    tautology = ~impossible
    static_assert(tautology.is_always_satisfied(inferable=tuple[T]))
    static_assert(not tautology.is_trivially_always_satisfied())
```

## Satisfiability checks exceeding the traversal budget

Independent alternatives can produce too many paths to check within the computation budget. An
incomplete check returns `bool`, without claiming either literal result. This applies both to
checking that a constraint set never holds and to checking that its negation always holds.

```py
from ty_extensions._internal import ConstraintSet

def bounded[A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, X]() -> None:
    # (A = int ∨ A = str) ∧ … ∧ (R = int ∨ R = str)
    choices = (
        (ConstraintSet.equality(A, int) | ConstraintSet.equality(A, str))
        & (ConstraintSet.equality(B, int) | ConstraintSet.equality(B, str))
        & (ConstraintSet.equality(C, int) | ConstraintSet.equality(C, str))
        & (ConstraintSet.equality(D, int) | ConstraintSet.equality(D, str))
        & (ConstraintSet.equality(E, int) | ConstraintSet.equality(E, str))
        & (ConstraintSet.equality(F, int) | ConstraintSet.equality(F, str))
        & (ConstraintSet.equality(G, int) | ConstraintSet.equality(G, str))
        & (ConstraintSet.equality(H, int) | ConstraintSet.equality(H, str))
        & (ConstraintSet.equality(I, int) | ConstraintSet.equality(I, str))
        & (ConstraintSet.equality(J, int) | ConstraintSet.equality(J, str))
        & (ConstraintSet.equality(K, int) | ConstraintSet.equality(K, str))
        & (ConstraintSet.equality(L, int) | ConstraintSet.equality(L, str))
        & (ConstraintSet.equality(M, int) | ConstraintSet.equality(M, str))
        & (ConstraintSet.equality(N, int) | ConstraintSet.equality(N, str))
        & (ConstraintSet.equality(O, int) | ConstraintSet.equality(O, str))
        & (ConstraintSet.equality(P, int) | ConstraintSet.equality(P, str))
        & (ConstraintSet.equality(Q, int) | ConstraintSet.equality(Q, str))
        & (ConstraintSet.equality(R, int) | ConstraintSet.equality(R, str))
    )
    # Every combination of choices eventually encounters X = int ∧ X = str.
    impossible = ConstraintSet.equality(X, int) & ConstraintSet.equality(X, str) & choices
    # revealed: bool
    reveal_type(impossible.is_never_satisfied(inferable=tuple[A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, X]))

    # revealed: bool
    reveal_type((~impossible).is_always_satisfied(inferable=tuple[A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, X]))

    # Finding one witness for the choices alone does not require exploring every combination.
    # revealed: Literal[False]
    reveal_type(choices.is_never_satisfied(inferable=tuple[A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R]))
```

## Solver scope

Solving a constraint set and checking its satisfiability require every variable that receives a
bound to be inferable.

```py
from ty_extensions._internal import ConstraintSet

def noninferable_only[I, N]() -> None:
    constraints = ConstraintSet.range(int, N, int)
    # error: [not-callable] "`inferable` must include every type variable constrained by this set"
    constraints.solutions(inferable=tuple[I])
    constraints.is_always_satisfied(inferable=tuple[I])  # error: [not-callable]
    constraints.is_never_satisfied(inferable=tuple[I])  # error: [not-callable]
```

`I ≤ N` gives `I` an upper bound and `N` a lower bound. Filtering the results to one variable with
`solutions_for` still requires solving for both.

```py
def related[I, N]() -> None:
    constraints = ConstraintSet.lower_bound(I, N)
    constraints.solutions_for(I, inferable=tuple[I])  # error: [not-callable]
    constraints.solutions_for(N, inferable=tuple[N])  # error: [not-callable]
```

A variable can stay fixed if its constraint drops out of the formula.

```py
def simplified[I, N]() -> None:
    kept = ConstraintSet.equality(I, int)
    discarded = ConstraintSet.equality(N, str)
    constraints = kept | (kept & discarded)
    reveal_type(constraints.solutions(inferable=tuple[I]))  # revealed: tuple[Solution[I=int]]
```

## Bounds containing type variables

### Union bounds containing fixed variables

A caller-fixed type variable can remain in a solution when a union containing it is both a lower and
an upper bound.

```py
from ty_extensions._internal import ConstraintSet

def bounded_caller[T: int, U]() -> None:
    constraints = ConstraintSet.range(T | str, U, T | str)
    # revealed: tuple[Solution[U=T@bounded_caller | str]]
    reveal_type(constraints.solutions_for(U, inferable=tuple[U]))
```

### Upper bounds from intersections with exclusions

If the part of `U` outside `str` fits in `int | bytes`, then `U` can span all three types. This
limits the possible specializations even when `U` has a gradual declared bound.

```py
from typing import Any
from ty_extensions import Intersection, Not, static_assert
from ty_extensions._internal import (
    ConstraintSet,
    is_assignable_to,
    is_constraint_set_assignable_to,
    is_constraint_set_subtype_of,
    is_subtype_of,
)

def upper[U: Any]() -> None:
    expected = ConstraintSet.upper_bound(U, int | bytes | str)
    static_assert(is_constraint_set_assignable_to(Intersection[U, Not[str]], int | bytes) == expected)
    static_assert(is_constraint_set_subtype_of(Intersection[U, Not[str], Not[bytes]], int) == expected)
```

The same reasoning applies through an intermediate bound. If `U & ~str ≤ T` and `T ≤ int`, the
solver derives `U ≤ int | str`.

```py
def implied_upper[T, U]() -> None:
    bounds = ConstraintSet.lower_bound(Intersection[U, Not[str]], T) & ConstraintSet.upper_bound(T, int)
    # revealed: tuple[Solution[U=int | str]]
    reveal_type(bounds.solutions_for(U, inferable=tuple[T, U]))
```

The excluded type can itself be inferable. From `U & ~V ≤ T ≤ int` we derive `U ≤ int | V`.

```py
def inferable_exclusion[T, U, V]() -> None:
    bounds = ConstraintSet.lower_bound(Intersection[U, Not[V]], T) & ConstraintSet.upper_bound(T, int)
    # revealed: tuple[Solution[U=int | V@inferable_exclusion]]
    reveal_type(bounds.solutions_for(U, inferable=tuple[T, U, V]))
```

For a static specialization of `U`, `(U & ~str) ≤ str` holds exactly when `U ≤ str`. With a bound of
`Any`, assignability can materialize the bound to `str`, making the intersection `Never`. Subtyping
also considers a bound of `object`, which permits `U = int`.

```py
def excluded_target[U: Any]() -> None:
    when = is_constraint_set_assignable_to(Intersection[U, Not[str]], str)
    static_assert(when == ConstraintSet.upper_bound(U, str))
    static_assert(is_assignable_to(Intersection[U, Not[str]], str))
    static_assert(not is_subtype_of(Intersection[U, Not[str]], str))

def static_bound[U: object]() -> None:
    static_assert(not is_assignable_to(Intersection[U, Not[str]], str))
```

For `U & ~str` to equal `int`, `U` must contain `int` and may also contain strings. For example,
`U = int | str` should be a valid binding.

```py
def equivalent[T, U]() -> None:
    equal = ConstraintSet.equality(T, Intersection[U, Not[str]]) & ConstraintSet.equality(T, int)
    candidate = equal & ConstraintSet.equality(U, int | str)
    static_assert(candidate.solutions(inferable=tuple[T, U]) is not None)
```

A declared bound can already establish the relation. In that case there is no evidence to override
the type variable's default.

```py
def covered[U: int | str = int]() -> None:
    constraints = is_constraint_set_assignable_to(Intersection[U, Not[int]], str)
    reveal_type(constraints.solutions_for(U, inferable=tuple[U]))  # revealed: tuple[()]
```

```py
from typing import TypedDict

class StringField(TypedDict):
    value: str
```

For `U & ~StringField` to be a subtype of `StringField`, the intersection must be empty. This
happens exactly when `U` is a subtype of `StringField`.

```py
def excluded_typed_dict[U]() -> None:
    when = is_constraint_set_subtype_of(Intersection[U, Not[StringField]], StringField)
    static_assert(when == ConstraintSet.upper_bound(U, StringField))
```

Excluding a `TypedDict` with an `Any` field may still leave values of `StringField`: the field could
materialize to `int`. That exclusion cannot establish that the remainder is a subtype of `int`.

```py
class GradualField(TypedDict):
    value: Any

def gradual_exclusion[U]() -> None:
    when = is_constraint_set_subtype_of(Intersection[U, Not[GradualField]], int)
    candidate = when & ConstraintSet.equality(U, StringField)
    static_assert(candidate.solutions(inferable=tuple[U]) is None)
```

Separate assignments can use different materializations of a gradual upper bound, but simplifying a
set-theoretic type can't assume multiple different incompatible specializations at once.

```py
from collections.abc import Sequence
from typing import Never

type Excluded = Intersection[list[str], Sequence[int]]

def invariant_bound[U: list[Any]](value: U) -> None:
    # The upper bound on `U` can materialize to `list[str]`, so this assignment is valid.
    strings: list[str] = value  # ok

    # The upper bound on `U` can also materialize to `list[int]`, which is a subtype of
    # `Sequence[int]`, so this assignment is valid too.
    integers: Sequence[int] = value  # ok

    # But even though `U` can be separately assignable to both `list[str]` and `Sequence[int]`,
    # `U & ~(list[str] & Sequence[int])` is not assignable to `Never`, since `list` is invariant,
    # meaning that a single materialization of it can't possibly match both `list[str]` and `Sequence[int]`.
    static_assert(not is_assignable_to(Intersection[U, Not[Excluded]], Never))
```

### Substitution exceeding the derivation budget

If substituting an exact type into a deeply nested bound exceeds the derivation budget, the original
symbolic bound still contributes to the solution.

```py
from ty_extensions._internal import ConstraintSet

def limited_substitution[I, U, V]() -> None:
    constraints = ConstraintSet.equality(I, list[list[list[list[list[tuple[U, V]]]]]]) & ConstraintSet.equality(U, int)
    # revealed: tuple[Solution[I=list[list[list[list[list[tuple[U@limited_substitution, V@limited_substitution]]]]]], U=int]]
    reveal_type(constraints.solutions(inferable=tuple[I, U]))
```

### Fixed variables inside invariant bounds

An inferable variable can retain a caller-fixed variable inside its solution. If the two bounds
require `list[N]` to equal `list[int]`, an upper bound of `int` on fixed `N` is insufficient. When
`N` is inferable, the same range determines both specializations.

```py
from ty_extensions._internal import ConstraintSet

def invariant_fixed_declared_upper[I, N: int]() -> None:
    constraints = ConstraintSet.range(list[N], I, list[int])
    reveal_type(constraints.solutions_for(I, inferable=tuple[I]))  # revealed: None

def invariant_inferable[I, N]() -> None:
    constraints = ConstraintSet.range(list[N], I, list[int])
    reveal_type(constraints.solutions_for(I, inferable=tuple[I, N]))  # revealed: tuple[Solution[I=list[int]]]
    reveal_type(constraints.solutions_for(N, inferable=tuple[I, N]))  # revealed: tuple[Solution[N=int]]

def invariant_unfixed_declared_upper[I, N: int]() -> None:
    constraints = ConstraintSet.range(list[N], I, object)
    # revealed: tuple[Solution[I=list[N@invariant_unfixed_declared_upper]]]
    reveal_type(constraints.solutions_for(I, inferable=tuple[I]))
```

### Negative decisions

Negative decisions alone provide no positive inference evidence.

```py
from ty_extensions._internal import ConstraintSet

def negative_inferable[I]() -> None:
    constraints = ~ConstraintSet.range(int, I, int)
    reveal_type(constraints.solutions(inferable=tuple[I]))  # revealed: tuple[()]
```

### Correlated solutions

Each solution preserves the bindings that occur together on one alternative.

```py
from ty_extensions._internal import ConstraintSet

def correlated[I, J]() -> None:
    int_path = ConstraintSet.equality(I, int) & ConstraintSet.equality(J, list[int])
    str_path = ConstraintSet.equality(I, str) & ConstraintSet.equality(J, list[str])
    # revealed: tuple[Solution[I=int, J=list[int]], Solution[I=str, J=list[str]]]
    reveal_type((int_path | str_path).solutions(inferable=tuple[I, J]))
```

## Solving declared bounds and constraints

### Excluding declared choices

A negative constraint can rule out a declared choice. If only one choice remains, it determines the
solution.

```py
from ty_extensions._internal import ConstraintSet

def choices[T: (int, str)]() -> None:
    exclude_int = ~ConstraintSet.equality(T, int)
    exclude_str = ~ConstraintSet.equality(T, str)

    # revealed: tuple[Solution[T=str]]
    reveal_type(exclude_int.solutions(inferable=tuple[T]))

    # revealed: None
    reveal_type((exclude_int & exclude_str).solutions(inferable=tuple[T]))
```

### Excluding a consequence of a declared bound

This example lets us test contradictions involving constraints with different provenances.

We end up with the overall constraint set `list[A] ≤ X ∧ X ≤ list[int] ∧ A ≠ int`. The constraints
have different provenances: `X ≤ list[int]` is a _validity_ constraint, since it comes from a
declared upper bound. The other two are _inferred_ constraints.

When solving, transitivity tells us that `list[A] ≤ list[int]`; that, plus `list` being invariant
lets us derive a fourth constraint, `A = int`. Its provenance records that it was derived from an
inferred constraint and a validity constraint.

This gives us two contradictory constraints, `A = int` and `A ≠ int`, which have different
provenances. We must be able to detect that contradiction, and report that there are no solutions,
even with those differing provenances.

```py
from ty_extensions._internal import ConstraintSet

def bound[X: list[int], A]() -> None:
    lower = ConstraintSet.lower_bound(list[A], X)
    impossible = lower & ~ConstraintSet.equality(A, int)
    # revealed: None
    reveal_type(impossible.solutions(inferable=tuple[X, A]))
```

### A declared bound implies alternative solutions

Validating `X` against its declared upper bound gives two possible specializations of `A`.

```py
from ty_extensions._internal import ConstraintSet

def alternatives[X: list[int] | list[str], A]() -> None:
    lower = ConstraintSet.lower_bound(list[A], X)
    # revealed: tuple[Solution[A=int], Solution[A=str]]
    reveal_type(lower.solutions_for(A, inferable=tuple[X, A]))

    # Both exclusions contradict the derived alternatives despite their different provenances.
    neither = ~ConstraintSet.equality(A, int) & ~ConstraintSet.equality(A, str)
    # revealed: None
    reveal_type((lower & neither).solutions(inferable=tuple[X, A]))
```

### Valid alternatives after a declared-bound violation

With `T` bounded by `list[Any]`, the `list[int]` alternative still yields a solution when the `int`
and `str` alternatives fail.

```py
from typing import Any, TypeVar
from ty_extensions._internal import ConstraintSet

def valid_alternative[T: list[Any]]() -> None:
    valid = ConstraintSet.lower_bound(list[int], T)
    invalid = ConstraintSet.lower_bound(int, T) | ConstraintSet.lower_bound(str, T)
    reveal_type((valid | invalid).solutions(inferable=tuple[T]))  # revealed: tuple[Solution[T=list[int]]]

T = TypeVar("T", bound=list[Any])

def legacy_valid_alternative(target: T) -> None:
    valid = ConstraintSet.lower_bound(list[int], T)
    invalid = ConstraintSet.lower_bound(int, T) | ConstraintSet.lower_bound(str, T)
    reveal_type((valid | invalid).solutions(inferable=tuple[T]))  # revealed: tuple[Solution[T=list[int]]]
```

### A declared bound alone does not determine a solution

In `¬(T ≤ int) ∨ U = str`, the declared bound on `T` rules out the first alternative. The remaining
path leaves `T` open. We infer `T = int` when that path explicitly requires `T ≤ int`.

```py
from ty_extensions._internal import ConstraintSet

def alternatives[T: int, U]() -> None:
    bound = ConstraintSet.upper_bound(T, int)
    other = ConstraintSet.equality(U, str)

    # revealed: tuple[Solution[U=str]]
    reveal_type((~bound | other).solutions(inferable=tuple[T, U]))

    # revealed: tuple[Solution[T=int]]
    reveal_type((bound & other).solutions_for(T, inferable=tuple[T, U]))
```

### Collecting solutions within the traversal budget

Matching `Wrapped[X]` against `T | tuple[T] | Wrapped[T]` can contribute `Wrapped[X]`, `tuple[X]`,
or `X` as a lower bound for `T`. When `X` is an integer literal, the two tuple types satisfy the
bound `T: tuple[Any]`. When `X` is itself a one-element tuple, all three choices satisfy the bound.

```py
from typing import Any, Literal
from ty_extensions._internal import is_constraint_set_assignable_to

type Wrapped[X] = tuple[tuple[X]]
type Common = (
    Wrapped[Literal[0]]
    | Wrapped[Literal[1]]
    | Wrapped[Literal[2]]
    | Wrapped[tuple[Literal[3]]]
    | Wrapped[tuple[Literal[4]]]
    | Wrapped[tuple[Literal[5]]]
)

def check[T: tuple[Any]]() -> None:
    fits = is_constraint_set_assignable_to(Common | Wrapped[tuple[Literal[6]]], T | tuple[T] | Wrapped[T])
    reveal_type(len(fits.solutions(inferable=tuple[T])))  # revealed: Literal[648]

    over = is_constraint_set_assignable_to(Common | Wrapped[Literal[6]], T | tuple[T] | Wrapped[T])
    reveal_type(over.solutions(inferable=tuple[T]))  # revealed: Unknown
```

Both inputs have seven union members. The first yields `2³ × 3⁴ = 648` solutions. Removing one tuple
layer from the last member leaves more rejected paths to check for diagnostic recovery. That extra
work exceeds the budget.

### Joint inference

When both variables are inferable, the solver can specialize them together.

```py
from typing import TypeVar
from ty_extensions._internal import ConstraintSet

def joint[S, T: str]() -> None:
    constraints = ConstraintSet.lower_bound(S, T) & ConstraintSet.equality(S, str)
    reveal_type(constraints.solutions(inferable=tuple[S, T]))  # revealed: tuple[Solution[T=str, S=str]]

S = TypeVar("S")
T = TypeVar("T", bound=str)

def legacy_joint(source: S, target: T) -> None:
    constraints = ConstraintSet.lower_bound(S, T) & ConstraintSet.equality(S, str)
    reveal_type(constraints.solutions(inferable=tuple[S, T]))  # revealed: tuple[Solution[T=str, S=str]]
```

### Joint inference through nested lower bounds

The lower bound `tuple[U]` satisfies `T`'s declared bound `tuple[int | str]` when `U` is `int` or
`str`. Rejecting `U = bytes` preserves both valid pairs of bindings.

```py
from typing import TypeVar
from ty_extensions._internal import ConstraintSet

def symbolic_lower[T: tuple[int | str], U]() -> None:
    choices = ConstraintSet.equality(U, str) | ConstraintSet.equality(U, int) | ConstraintSet.equality(U, bytes)
    constraints = choices & ConstraintSet.lower_bound(tuple[U], T)
    # revealed: tuple[Solution[U=str, T=tuple[str]], Solution[U=int, T=tuple[int]]]
    reveal_type(constraints.solutions(inferable=tuple[T, U]))

T = TypeVar("T", bound=tuple[int | str])
U = TypeVar("U")

def legacy_symbolic_lower(source: U, target: T) -> None:
    choices = ConstraintSet.equality(U, str) | ConstraintSet.equality(U, int) | ConstraintSet.equality(U, bytes)
    constraints = choices & ConstraintSet.lower_bound(tuple[U], T)
    # revealed: tuple[Solution[U=str, T=tuple[str]], Solution[U=int, T=tuple[int]]]
    reveal_type(constraints.solutions(inferable=tuple[T, U]))
```

### Joint inference through `Self` bounds

The bound of `Self` is the enclosing class, including its type arguments. For the covariant
`Box[U]`, the lower bound `Box[int]` satisfies that declaration when `U` is `int` or `object`, but
not when `U` is `bytes`. Checking the bound before specializing `U` would lose valid solutions.

```py
from typing import Generic, Self, TypeVar
from ty_extensions._internal import ConstraintSet

class Box[U]:
    def get(self) -> U:
        raise NotImplementedError

    def check(self) -> None:
        choices = ConstraintSet.equality(U, object) | ConstraintSet.equality(U, int) | ConstraintSet.equality(U, bytes)
        constraints = choices & ConstraintSet.lower_bound(Box[int], Self)
        # revealed: tuple[Solution[U=object, Self=Box[int]], Solution[U=int, Self=Box[int]]]
        reveal_type(constraints.solutions(inferable=tuple[Self, U]))
```

The legacy class declares `U_co` covariant.

```py
U_co = TypeVar("U_co", covariant=True)

class LegacyBox(Generic[U_co]):
    def get(self) -> U_co:
        raise NotImplementedError

    def check(self) -> None:
        choices = ConstraintSet.equality(U_co, object) | ConstraintSet.equality(U_co, int) | ConstraintSet.equality(U_co, bytes)
        constraints = choices & ConstraintSet.lower_bound(LegacyBox[int], Self)
        # revealed: tuple[Solution[U_co=object, Self=LegacyBox[int]], Solution[U_co=int, Self=LegacyBox[int]]]
        reveal_type(constraints.solutions(inferable=tuple[Self, U_co]))
```

## Existential quantification

Existential quantification removes the listed typevars from a constraint set. Any constraints that
do not involve those typevars must remain in the result. The result holds whenever _at least one_
valid assignment to the quantified variables satisfies the expression being quantified over.

```py
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

def preserves_remaining_conjunct[T, U]() -> None:
    t_int = ConstraintSet.equality(T, int)
    u_str = ConstraintSet.equality(U, str)
    quantified = (t_int & u_str).exists(tuple[U])
    static_assert(quantified == t_int)

def satisfies_uncertain_disjunct[T, U]() -> None:
    t_int = ConstraintSet.equality(T, int)
    u_str = ConstraintSet.equality(U, str)
    quantified = (t_int | u_str).exists(tuple[U])
    static_assert(quantified == ConstraintSet.always())

def no_typevars_is_identity[T]() -> None:
    constraints = ConstraintSet.upper_bound(T, int)
    static_assert(constraints.exists(tuple[()]) == constraints)
```

An alias can capture a type variable from the enclosing function. Choosing `U = object` satisfies
the upper bound for any `T`, so quantifying `U` removes the constraint.

```py
def captured_variable[T, U]() -> None:
    type Alias = int | U
    bound = ConstraintSet.upper_bound(T, Alias)
    static_assert(bound.exists(tuple[U]) == ConstraintSet.always())

    type RecursiveAlias[V] = U | list[RecursiveAlias[list[V]]]
    bound = ConstraintSet.upper_bound(T, RecursiveAlias[int])
    static_assert(bound.exists(tuple[U]) == ConstraintSet.always())
```

Specializing an alias can also erase a captured variable. Here the tuple element simplifies to
`object`, so the bound no longer depends on `U`.

```py
def erased_capture[T, U]() -> None:
    type Alias[V = object] = tuple[V | U]
    explicit = ConstraintSet.upper_bound(T, Alias[object])
    implicit = ConstraintSet.upper_bound(T, Alias)
    static_assert(explicit.exists(tuple[U]) == explicit)
    static_assert(implicit.exists(tuple[U]) == implicit)
```

After specialization, `U` occurs only in the default of `W`. Quantifying `U` preserves the same
bound whether we spell it with the alias or its expanded value.

```py
def capture_in_default[T, U, W = U]() -> None:
    type Alias[V] = tuple[V | U, W]
    bound = ConstraintSet.upper_bound(T, Alias[object])
    expanded = ConstraintSet.upper_bound(T, tuple[object, W])
    static_assert(bound.exists(tuple[U]) == bound)
    static_assert(expanded.exists(tuple[U]) == expanded)
```

A recursive argument can grow independently of the argument that erases a capture. In `Fixed`, every
occurrence of `V | U` simplifies to `object`. In `Reset`, the second occurrence is `int | U` and can
still depend on `U`. In `AlwaysObject`, the recursive reference resets `V` to the same `object` that
erased the capture in the first place.

```py
def recursive_capture[T, U]() -> None:
    type Fixed[V, W] = tuple[V | U, list[Fixed[V, list[W]]]]
    fixed = ConstraintSet.upper_bound(T, Fixed[object, int])
    static_assert(fixed.exists(tuple[U]) == fixed)

    type Reset[V, W] = tuple[V | U, list[Reset[int, list[W]]]]
    reset = ConstraintSet.upper_bound(T, Reset[object, int])
    static_assert(reset.exists(tuple[U]) != reset)

    type AlwaysObject[V] = tuple[V | U, list[AlwaysObject[object]]]
    erased = ConstraintSet.upper_bound(T, AlwaysObject[object])
    static_assert(erased.exists(tuple[U]) == erased)
```

The runtime alias object has the same type for every choice of `U`. Its bound survives.

```py
from ty_extensions._internal import TypeOf

def runtime_alias[T, U]() -> None:
    type Alias = int | U
    bound = ConstraintSet.upper_bound(T, TypeOf[Alias])
    static_assert(bound.exists(tuple[U]) == bound)
```

In this recursive alias, `V` only passes through to the same recursive reference. Changing `V`
leaves the type unchanged, so the bound survives quantification even through another alias.

```py
type Recursive[V] = list[Recursive[V]]
type Wrapper[V] = Recursive[V]

def recursive_bound[T, U]() -> None:
    direct = ConstraintSet.upper_bound(T, Recursive[U])
    wrapped = ConstraintSet.upper_bound(T, Wrapper[U])
    static_assert(direct.exists(tuple[U]) == direct)
    static_assert(wrapped.exists(tuple[U]) == wrapped)
```

Swapping arguments exposes the second argument on the next recursive step, even when the recursive
reference comes before the first use of `V`.

```py
type Swap[V, W] = tuple[list[Swap[W, V]], V]

def swapped_bound[T, U, V]() -> None:
    bound = ConstraintSet.upper_bound(T, Swap[int, U])
    static_assert(bound.exists(tuple[U]) != bound)
    both = ConstraintSet.upper_bound(T, Swap[V, U])
    static_assert(both.exists(tuple[U]) != both)
```

Swapping two arguments preserves their union, even if another argument grows. Here the union
simplifies to `object` at every step, so the bound is independent of `T`.

```py
def erased_by_permutation[T, U]() -> None:
    type Swap[A, B, C] = tuple[A | B, list[Swap[B, A, list[C]]]]
    bound = ConstraintSet.upper_bound(U, Swap[object, T, int])
    static_assert(bound.exists(tuple[T]) == bound)
```

Longer rotations and shifts can forward a parameter through many positions before it is used. In
both cases the last parameter, `X`, only flows back into itself and remains unused.

```py
type Rotate[A, B, C, D, E, F, G, H, I, X] = tuple[A, list[Rotate[B, C, D, E, F, G, H, I, A, list[X]]]]
type Shift[A, B, C, D, E, F, G, H, I, X] = tuple[A, list[Shift[B, C, D, E, F, G, H, I, int, list[X]]]]

def forwarded_bound[T, U, V]() -> None:
    rotated = ConstraintSet.upper_bound(T, Rotate[int, int, int, int, int, int, int, int, U, V])
    shifted = ConstraintSet.upper_bound(T, Shift[int, int, int, int, int, int, int, int, U, V])
    static_assert(rotated.exists(tuple[U]) != rotated)
    static_assert(shifted.exists(tuple[U]) != shifted)
    static_assert(rotated.exists(tuple[V]) == rotated)
    static_assert(shifted.exists(tuple[V]) == shifted)
```

The recursive reference below exposes `B` on the next step. Its other argument wraps `B` in 256
lists. Looking for free variables in that argument must handle the nesting without overflowing the
stack.

```py
from typing import TypeVar

X = TypeVar("X")
Four = list[list[list[list[X]]]]
Sixteen = Four[Four[Four[Four[X]]]]
SixtyFour = Sixteen[Sixteen[Sixteen[Sixteen[X]]]]
Deep = SixtyFour[SixtyFour[SixtyFour[SixtyFour[X]]]]

type Later[A, B] = tuple[A, list[Later[B, Deep[B]]]]

def nested_bound[T, U]() -> None:
    bound = ConstraintSet.upper_bound(T, Later[int, U])
    static_assert(bound.exists(tuple[U]) != bound)
```

## Universal quantification

Universal quantification removes the listed typevars from a constraint set. Any constraints that do
not involve those typevars must remain in the result. The result holds whenever _every_ valid
assignment to the quantified variables satisfies the expression being quantified over.

```py
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

def preserves_uncertain_disjunct[T, U]() -> None:
    t_int = ConstraintSet.equality(T, int)
    u_str = ConstraintSet.equality(U, str)
    quantified = (t_int | u_str).for_all(tuple[U])
    static_assert(quantified == t_int)

def removes_multiple_typevars[T, U]() -> None:
    t_int = ConstraintSet.equality(T, int)
    u_str = ConstraintSet.equality(U, str)
    quantified = (t_int | u_str).for_all(tuple[T, U])
    static_assert(quantified == ConstraintSet.never())

def no_typevars_is_identity[T]() -> None:
    constraints = ConstraintSet.upper_bound(T, int)
    static_assert(constraints.for_all(tuple[()]) == constraints)
```

The order of existential and universal quantifiers matters. For each target truth assignment there
is some matching source truth assignment, but no single source truth assignment matches every target
truth assignment.

```py
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

def quantifier_order[S, T]() -> None:
    source_is_int = ConstraintSet.equality(S, int)
    target_is_int = ConstraintSet.equality(T, int)
    equal = source_is_int.satisfies(target_is_int) & target_is_int.satisfies(source_is_int)

    # ∀T.∃S.equal(S, T)
    forall_target_exists_source = equal.exists(tuple[S]).for_all(tuple[T])
    static_assert(forall_target_exists_source == ConstraintSet.always())

    # ∃S.∀T.equal(S, T)
    exists_source_forall_target = equal.for_all(tuple[T]).exists(tuple[S])
    static_assert(exists_source_forall_target == ConstraintSet.never())
```

## ParamSpec

A ParamSpec constraint describes parameter lists; callable returns are ignored.

### Construction

Legacy ParamSpecs work with every constructor.

```py
from typing import Callable, ParamSpec
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet, is_constraint_set_assignable_to

P = ParamSpec("P")

def legacy_range(callback: Callable[P, None]) -> None:
    constraints = ConstraintSet.range(Callable[[int, str], None], P, Callable[[int, str], None])
    different_returns = ConstraintSet.range(Callable[[int, str], int], P, Callable[[int, str], str])
    static_assert(constraints == different_returns)

def legacy_lower_bound(callback: Callable[P, None]) -> None:
    expected = is_constraint_set_assignable_to(Callable[[int, str], None], Callable[P, None])
    static_assert(ConstraintSet.lower_bound(Callable[[int, str], int], P) == expected)

def legacy_upper_bound(callback: Callable[P, None]) -> None:
    expected = is_constraint_set_assignable_to(Callable[P, None], Callable[[int, str], None])
    static_assert(ConstraintSet.upper_bound(P, Callable[[int, str], str]) == expected)

def legacy_equality(callback: Callable[P, None]) -> None:
    equality = ConstraintSet.equality(P, Callable[[int, str], bytes])
    static_assert(equality == ConstraintSet.range(Callable[[int, str], None], P, Callable[[int, str], None]))
```

An empty parameter list is an exact bound, distinct from a one-parameter list.

```py
def empty[**P]() -> None:
    constraints = ConstraintSet.range(Callable[[], None], P, Callable[[], None])
    static_assert(constraints != ConstraintSet.range(Callable[[int], None], P, Callable[[int], None]))
```

An alias of a known constructor retains its ParamSpec argument rules.

```py
def aliased_constructor[**P]() -> None:
    equals = ConstraintSet.equality
    constraints = equals(P, Callable[[int], None])
    static_assert(constraints == ConstraintSet.range(Callable[[int], None], P, Callable[[int], None]))
```

### Callable aliases

Specialized callable aliases have the same bounds as their expanded parameter lists.

```py
from typing import Callable, Concatenate
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

type Callback[**Q, R] = Callable[Q, R]

def aliases[**P]() -> None:
    constraints = ConstraintSet.range(Callback[[int, str, bool], int], P, Callback[[int, str, bool], str])
    expected = ConstraintSet.range(Callable[[int, str, bool], None], P, Callable[[int, str, bool], None])
    static_assert(constraints == expected)
```

Fully specializing a `Concatenate` alias preserves every prefix parameter and the concrete tail.

```py
type Prefixed[**Q, R] = Callable[Concatenate[int, str, Q], R]

def concatenate[**P]() -> None:
    constraints = ConstraintSet.range(Prefixed[[bool], int], P, Prefixed[[bool], str])
    expected = ConstraintSet.range(Callable[[int, str, bool], None], P, Callable[[int, str, bool], None])
    static_assert(constraints == expected)
```

### Two-sided bounds

A callable accepting `Super` and a consumer passing a `Sub` give `(Super, /) ≤ P ≤ (Sub, /)`.

```py
from typing import Callable, final
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

class Super: ...
class Base(Super): ...
class Sub(Base): ...

@final
class Unrelated: ...

def two_sided[**P]() -> None:
    constraints = ConstraintSet.range(Callable[[Super], None], P, Callable[[Sub], None])
    lower = ConstraintSet.lower_bound(Callable[[Super], int], P)
    upper = ConstraintSet.upper_bound(P, Callable[[Sub], str])
    static_assert(constraints == (lower & upper))
    static_assert(constraints != lower)
    static_assert(constraints != upper)
```

Inverted or incomparable bounds are unsatisfiable.

```py
def incompatible[**P]() -> None:
    inverted = ConstraintSet.range(Callable[[Sub], None], P, Callable[[Super], None])
    static_assert(inverted == ConstraintSet.never())
    incomparable = ConstraintSet.range(Callable[[Base], None], P, Callable[[Unrelated], None])
    static_assert(incomparable == ConstraintSet.never())
```

Individually satisfiable lower and upper bounds can have an empty intersection.

```py
def incompatible_intersection[**P]() -> None:
    lower = ConstraintSet.lower_bound(Callable[[Sub], None], P)
    upper = ConstraintSet.upper_bound(P, Callable[[Super], None])
    static_assert((lower & upper) == ConstraintSet.never())
```

### Symbolic bounds

Two ParamSpecs can be constrained to the same parameter list, in either order.

```py
from typing import Any, Callable
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet, is_constraint_set_assignable_to

def equality[**P, **Q]() -> None:
    constraints = ConstraintSet.equality(P, Q)
    expected = is_constraint_set_assignable_to(Callable[P, Any], Callable[Q, Any])
    static_assert(constraints == expected)
    static_assert(ConstraintSet.equality(Q, P) == constraints)
```

Each endpoint is retained when a symbolic lower bound is combined with a concrete upper bound.

```py
def symbolic_lower[**P, **Q]() -> None:
    constraints = ConstraintSet.range(Q, P, Callable[[int], None])
    lower = ConstraintSet.lower_bound(Q, P)
    upper = ConstraintSet.upper_bound(P, Callable[[int], None])
    static_assert(constraints == (lower & upper))
    static_assert(constraints != lower)
    static_assert(constraints != upper)
```

Symbolic upper bounds likewise retain their concrete lower bound.

```py
def symbolic_upper[**P, **Q]() -> None:
    constraints = ConstraintSet.range(Callable[[int], None], P, Q)
    lower = ConstraintSet.lower_bound(Callable[[int], None], P)
    upper = ConstraintSet.upper_bound(P, Q)
    static_assert(constraints == (lower & upper))
    static_assert(constraints != lower)
    static_assert(constraints != upper)
```

Three ParamSpecs form a two-sided range.

```py
def symbolic_range[**P, **Q, **R]() -> None:
    constraints = ConstraintSet.range(Q, P, R)
    lower = ConstraintSet.lower_bound(Q, P)
    upper = ConstraintSet.upper_bound(P, R)
    static_assert(constraints == (lower & upper))
    static_assert(constraints != lower)
    static_assert(constraints != upper)
```

### Symbolic callable bounds

An unprefixed callable bound describes the same parameter list as its bare ParamSpec.

```py
from typing import Any, Callable, Concatenate
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet, is_constraint_set_assignable_to

def unprefixed[**P, **Q]() -> None:
    constraints = ConstraintSet.range(Callable[Q, int], P, Callable[Q, str])
    static_assert(constraints == ConstraintSet.range(Q, P, Q))
```

A `Concatenate` bound preserves its prefix and symbolic tail while erasing the return.

```py
def prefixed[**P, **Q]() -> None:
    constraints = ConstraintSet.range(Callable[Concatenate[int, Q], int], P, Callable[Concatenate[int, Q], str])
    expected = is_constraint_set_assignable_to(Callable[Concatenate[int, Q], int], Callable[P, Any])
    expected &= is_constraint_set_assignable_to(Callable[P, Any], Callable[Concatenate[int, Q], str])
    static_assert(constraints == expected)
    static_assert(constraints != ConstraintSet.range(Q, P, Q))
    different_prefix = ConstraintSet.range(Callable[Concatenate[str, Q], None], P, Callable[Concatenate[str, Q], None])
    static_assert(constraints != different_prefix)
```

### Signature preservation

Named parameters accept positional-only calls; the reverse range is invalid.

```pyi
from typing import Callable
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet, RegularCallableTypeOf

def named(value: int) -> None: ...
def positional_only[**P]() -> None:
    constraints = ConstraintSet.range(RegularCallableTypeOf[named], P, Callable[[int], None])
    static_assert(constraints != ConstraintSet.never())
    reverse = ConstraintSet.range(Callable[[int], None], P, RegularCallableTypeOf[named])
    static_assert(reverse == ConstraintSet.never())
```

Named parameters also accept keyword-only calls; the reverse range is invalid.

```pyi
def keyword(*, value: int) -> None: ...
def keyword_only[**P]() -> None:
    constraints = ConstraintSet.range(RegularCallableTypeOf[named], P, RegularCallableTypeOf[keyword])
    static_assert(constraints != ConstraintSet.never())
    reverse = ConstraintSet.range(RegularCallableTypeOf[keyword], P, RegularCallableTypeOf[named])
    static_assert(reverse == ConstraintSet.never())
```

An optional parameter accepts every call to a required parameter, but not the reverse.

```pyi
def optional(value: int = ...) -> None: ...
def defaults[**P]() -> None:
    constraints = ConstraintSet.range(RegularCallableTypeOf[optional], P, RegularCallableTypeOf[named])
    static_assert(constraints != ConstraintSet.never())
    reverse = ConstraintSet.range(RegularCallableTypeOf[named], P, RegularCallableTypeOf[optional])
    static_assert(reverse == ConstraintSet.never())
```

A variadic positional parameter can match a fixed positional parameter list, but not the reverse.

```pyi
def args(*args: int) -> None: ...
def positional_variadics[**P]() -> None:
    constraints = ConstraintSet.range(RegularCallableTypeOf[args], P, Callable[[int, int], None])
    static_assert(constraints != ConstraintSet.never())
    reverse = ConstraintSet.range(Callable[[int, int], None], P, RegularCallableTypeOf[args])
    static_assert(reverse == ConstraintSet.never())
```

Variadic keyword parameters likewise accept a fixed keyword-only parameter, but not the reverse.

```pyi
def kwargs(**kwargs: int) -> None: ...
def keyword_variadics[**P]() -> None:
    constraints = ConstraintSet.range(RegularCallableTypeOf[kwargs], P, RegularCallableTypeOf[keyword])
    static_assert(constraints != ConstraintSet.never())
    reverse = ConstraintSet.range(RegularCallableTypeOf[keyword], P, RegularCallableTypeOf[kwargs])
    static_assert(reverse == ConstraintSet.never())
```

### Overloaded bounds

Return types are erased in every overload, without keeping only the first or last parameter list.

```pyi
from typing import Callable, overload
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet, RegularCallableTypeOf

@overload
def overloaded(value: int, /) -> int: ...
@overload
def overloaded(*, value: str) -> str: ...
@overload
def swapped_returns(value: int, /) -> str: ...
@overload
def swapped_returns(*, value: str) -> int: ...
def keyword(*, value: str) -> None: ...
def overloads[**P]() -> None:
    constraints = ConstraintSet.range(RegularCallableTypeOf[overloaded], P, RegularCallableTypeOf[swapped_returns])
    static_assert(constraints == ConstraintSet.range(RegularCallableTypeOf[overloaded], P, RegularCallableTypeOf[overloaded]))
    static_assert(constraints != ConstraintSet.range(Callable[[int], None], P, Callable[[int], None]))
    static_assert(constraints != ConstraintSet.range(RegularCallableTypeOf[keyword], P, RegularCallableTypeOf[keyword]))
```

An overloaded lower bound can satisfy a single signature; an overloaded upper bound requires both.

```pyi
def asymmetric[**P]() -> None:
    constraints = ConstraintSet.range(RegularCallableTypeOf[overloaded], P, Callable[[int], None])
    static_assert(constraints != ConstraintSet.never())
    reverse = ConstraintSet.range(Callable[[int], None], P, RegularCallableTypeOf[overloaded])
    static_assert(reverse == ConstraintSet.never())
```

The string overload accepts only a keyword argument, not a positional argument.

```pyi
def parameter_kinds[**P]() -> None:
    constraints = ConstraintSet.range(RegularCallableTypeOf[overloaded], P, RegularCallableTypeOf[keyword])
    static_assert(constraints != ConstraintSet.never())
    positional = ConstraintSet.range(RegularCallableTypeOf[overloaded], P, Callable[[str], None])
    static_assert(positional == ConstraintSet.never())
```

### Equality between captured generic parameter lists

These captures impose different constraints, but both can hold when `T = U`.

```py
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet, RegularCallableTypeOf

def left[T](value: T, /) -> T:
    return value

def right[U](value: U, /) -> U:
    return value

def check[**P]() -> None:
    left_constraints = ConstraintSet.equality(P, RegularCallableTypeOf[left])
    right_constraints = ConstraintSet.equality(P, RegularCallableTypeOf[right])
    static_assert(left_constraints != right_constraints)
    static_assert(left_constraints & right_constraints != ConstraintSet.never())
```

### Gradual parameter lists

An empty parameter list is compatible with ellipsis, but not with one required `Any` parameter.

```py
from typing import Any, Callable
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

def empty[**P]() -> None:
    static_assert(ConstraintSet.range(Callable[..., None], P, Callable[[], None]) != ConstraintSet.never())
    static_assert(ConstraintSet.range(Callable[[], None], P, Callable[..., None]) != ConstraintSet.never())
    static_assert(ConstraintSet.range(Callable[[Any], None], P, Callable[[], None]) == ConstraintSet.never())
    static_assert(ConstraintSet.range(Callable[[], None], P, Callable[[Any], None]) == ConstraintSet.never())
```

### Missing bounds

A missing lower bound is equivalent to the bottom signature, which accepts all arguments.

```py
from typing import Callable, Never
from ty_extensions import Bottom, Top, static_assert
from ty_extensions._internal import ConstraintSet

def missing_lower_bound[**P]() -> None:
    constraints = ConstraintSet.upper_bound(P, Callable[[int], int])
    expected = ConstraintSet.range(Bottom[Callable[..., Never]], P, Callable[[int], int])
    static_assert(constraints == expected)
```

A missing upper bound is equivalent to the top signature, which accepts no calls.

```py
def missing_upper_bound[**P]() -> None:
    constraints = ConstraintSet.lower_bound(Callable[[int], int], P)
    expected = ConstraintSet.range(Callable[[int], int], P, Top[Callable[..., object]])
    static_assert(constraints == expected)
```

### Invalid forms and preservation controls

An ordinary type is not a parameter list, so it makes a ParamSpec constraint unsatisfiable.

```py
from typing import Callable, Never, TypeVarTuple
from typing_extensions import TypeForm
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

def invalid_bounds[**P]() -> None:
    static_assert(ConstraintSet.range(int, P, Callable[[int], None]) == ConstraintSet.never())
    static_assert(ConstraintSet.range(Callable[[int], None], P, int) == ConstraintSet.never())
    static_assert(ConstraintSet.lower_bound(int, P) == ConstraintSet.never())
    static_assert(ConstraintSet.upper_bound(P, object) == ConstraintSet.never())
    static_assert(ConstraintSet.equality(P, Never) == ConstraintSet.never())
```

An ordinary TypeVar or ParamSpec component is not a complete parameter list.

```py
def invalid_typevar_bounds[**P, **Q, T]() -> None:
    static_assert(ConstraintSet.range(T, P, Callable[[int], None]) == ConstraintSet.never())
    static_assert(ConstraintSet.range(Callable[[int], None], P, Q.args) == ConstraintSet.never())
    static_assert(ConstraintSet.range(Q.kwargs, P, Callable[[int], None]) == ConstraintSet.never())
```

Bare TypeVarTuples remain invalid bounds.

```py
def typevartuple_bounds[**P, *Us]() -> None:
    ConstraintSet.range(Us, P, Callable[[int], None])  # error: [invalid-type-form] "TypeVarTuple `Us`"
    ConstraintSet.range(Callable[[int], None], P, Us)  # error: [invalid-type-form] "TypeVarTuple `Us`"
```

Nested callable annotations and unrelated TypeForm calls retain normal ParamSpec validation.

```py
def accepts_type_form(form: TypeForm[object]) -> TypeForm[object]:
    return form

def invalid_forms[**P]() -> None:
    ConstraintSet.equality(P, Callable[[P], None])  # error: [invalid-type-form]
    ConstraintSet.equality(P, Callable[..., P])  # error: [invalid-type-form]
    ConstraintSet.equality(P, accepts_type_form(P))  # error: [invalid-type-form]
    ConstraintSet.equality(P, Callable[[int], None])
    accepts_type_form(P)  # error: [invalid-type-form]
```

ParamSpec components keep their ordinary bounds.

```py
def components[**P]() -> None:
    args = ConstraintSet.range(tuple[int], P.args, tuple[object, ...])
    kwargs = ConstraintSet.range(dict[str, object], P.kwargs, dict[str, object])
    static_assert(args != ConstraintSet.never())
    static_assert(kwargs != ConstraintSet.never())
```

Bare TypeVarTuples remain invalid subjects.

```py
Ts = TypeVarTuple("Ts")

def legacy_typevartuple_subject(value: tuple[*Ts]) -> None:
    ConstraintSet.range(Callable[[int], None], Ts, Callable[[int], None])  # error: [invalid-type-form]

def typevartuple_subject[*Us]() -> None:
    ConstraintSet.range(Callable[[int], None], Us, Callable[[int], None])  # error: [invalid-type-form]
```

## Displaying constraints

The `with_detailed_display` method can be used to print out the boolean formula that a constraint
set represents. However, this method is only intended for debugging purposes, and we reserve the
right to change the rendering at any time! We therefore do _not_ have a battery of mdtests printing
out all of the different kinds of constraints described above. Here we just test that the method
exists, and provides more detail than otherwise.

```py
from ty_extensions._internal import ConstraintSet, RegularCallableTypeOf

class Super: ...
class Base(Super): ...
class Sub(Base): ...

def _[T]() -> None:
    # revealed: ConstraintSet[bool]
    reveal_type(ConstraintSet.range(Sub, T, Super))
    # We are not asserting anything specific about what's displayed here, just that it's different
    # from above. If our constraint set rendering changes, update this accordingly.
    # revealed: ConstraintSet[((Sub ≤ T@_) ∧ (T@_ ≤ Super))]
    reveal_type(ConstraintSet.range(Sub, T, Super).with_detailed_display())
```

Explicit bottom and top parameter-list bounds are shown in the constraint.

```py
from typing import Any, Callable, Never
from ty_extensions import Bottom, Top

def explicit_bounds[**P]() -> None:
    lower = ConstraintSet.range(Bottom[Callable[..., Never]], P, Callable[[int], int])
    # revealed: ConstraintSet[(((*args: object, **kwargs: object) ≤ P@explicit_bounds) ∧ (P@explicit_bounds ≤ (int, /)))]
    reveal_type(lower.with_detailed_display())
    upper = ConstraintSet.range(Callable[[int], int], P, Top[Callable[..., object]])
    # revealed: ConstraintSet[(((int, /) ≤ P@explicit_bounds) ∧ (P@explicit_bounds ≤ Top[(...)]))]
    reveal_type(upper.with_detailed_display())
```

ParamSpec bounds display the full parameter list without the callable return type.

```py
def complete(value: int, /, text: str = "", *args: float, flag: bool = False, **kwargs: bytes) -> int:
    return 0

def signature[**P]() -> None:
    constraints = ConstraintSet.equality(P, RegularCallableTypeOf[complete])
    # revealed: ConstraintSet[(P@signature = (value: int, /, text: str = "", *args: float, flag: bool = False, **kwargs: bytes))]
    reveal_type(constraints.with_detailed_display())
```

Generic callable bounds keep their own ParamSpec binder.

```py
def callback[**Q](*args: Q.args, **kwargs: Q.kwargs) -> None: ...
def generic_signature[**P]() -> None:
    constraints = ConstraintSet.equality(P, RegularCallableTypeOf[callback])
    # revealed: ConstraintSet[(P@generic_signature = (**Q@callback))]
    reveal_type(constraints.with_detailed_display())
```

The display distinguishes gradual parameter lists from one required `Any` parameter.

```py
def gradual[**P]() -> None:
    ellipsis = ConstraintSet.range(Callable[..., int], P, Callable[..., str])
    # revealed: ConstraintSet[(P@gradual = (...))]
    reveal_type(ellipsis.with_detailed_display())
    any_parameter = ConstraintSet.range(Callable[[Any], int], P, Callable[[Any], str])
    # revealed: ConstraintSet[(P@gradual = (Any, /))]
    reveal_type(any_parameter.with_detailed_display())
```

Omitted bounds stay absent; explicit `...` bounds remain visible.

```py
def missing_bounds[**P]() -> None:
    # revealed: ConstraintSet[((int, /) ≤ P@missing_bounds)]
    reveal_type(ConstraintSet.lower_bound(Callable[[int], None], P).with_detailed_display())
    # revealed: ConstraintSet[(((int, /) ≤ P@missing_bounds) ∧ (P@missing_bounds ≤ (...)))]
    reveal_type(ConstraintSet.range(Callable[[int], None], P, Callable[..., None]).with_detailed_display())
    # revealed: ConstraintSet[(P@missing_bounds ≤ (int, /))]
    reveal_type(ConstraintSet.upper_bound(P, Callable[[int], None]).with_detailed_display())
    # revealed: ConstraintSet[(((...) ≤ P@missing_bounds) ∧ (P@missing_bounds ≤ (int, /)))]
    reveal_type(ConstraintSet.range(Callable[..., None], P, Callable[[int], None]).with_detailed_display())
```

## Implication between generic callable bounds

`with_int` can return `int`, so it doesn't match the first callable. We still need to check the
second callable, which matches when we choose `T = int`.

```pyi
from collections.abc import Callable
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet, RegularCallableTypeOf

def with_int[T](arg: T, /) -> T | int: ...
def check[F]() -> None:
    expected = ConstraintSet.upper_bound(F, Callable[[bytes], bytes] | Callable[[int], int])
    actual = ConstraintSet.upper_bound(F, RegularCallableTypeOf[with_int])
    static_assert(actual.satisfies(expected))
```
