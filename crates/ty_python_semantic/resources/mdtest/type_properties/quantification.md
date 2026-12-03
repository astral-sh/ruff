# Quantification

Quantification removes typevars from a constraint set, returning a new equivalent constraint set
that only references the remaining typevars. With existential quantification (`exists`), the result
holds when there is _at least one_ valid assignment of the removed variables that satisfies the
quantified expression. With universal quantification (`for_all`), the result holds when _every_
valid assignment satisfies the quantified expression.

This file contains several baseline test cases that validate our implementation of quantification.

| Case | Formula                          | Expected result                             |
| ---- | -------------------------------- | ------------------------------------------- |
| C0   | `∃X. X = int ∧ A ≤ Invariant[X]` | Equivalent to `A ≤ Invariant[int]`          |
| E1   | `∃X. U ≤ X ∧ X = V`              | Equivalent to `U ≤ V`                       |
| E2   | `∃X. A ≤ Invariant[X] ∧ X ≤ B`   | `A` and `B` must admit a common `X`         |
| E3   | `∃X. A ≤ X ∧ Invariant[X] ≤ B`   | `A` and `B` must admit a common `X`         |
| E4   | `∃X. C₁(X, Y) ∧ C₂(X, Z)`        | Solutions for `Y` and `Z` remain correlated |
| E5   | `∃X ∈ {int, str}. C(X, Y, Z)`    | Solutions remain paired with each choice    |
| E6   | `∀Y ∈ Dᵧ. ∃X ∈ Dₓ. R(X, Y)`      | `X` may depend on the choice of `Y`         |

```toml
[environment]
python-version = "3.13"
```

## C0: grounded invariant

In `∃X. X = int ∧ A ≤ Invariant[X]`, every assignment of `X` is _valid_ (i.e., satisfies the
implicit upper bound of `object`), but the only _satisfying_ assignment is `X = int`. That means the
result should be equivalent to `A ≤ Invariant[int]`.

```py
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

class Invariant[T]:
    def get(self) -> T:
        raise NotImplementedError

    def set(self, value: T) -> None: ...

def grounded[X, A]() -> None:
    # ∃X. X = int ∧ A ≤ Invariant[X]
    body = ConstraintSet.equality(X, int) & ConstraintSet.upper_bound(A, Invariant[X])
    quantified = body.exists(tuple[X])

    # revealed: tuple[Solution[X=int, A=Invariant[int]]]
    reveal_type(body.solutions(inferable=tuple[X, A]))
    # TODO: revealed: tuple[Solution[A=list[int]]]
    # revealed: tuple[Solution[A=Invariant[int]]]
    reveal_type(quantified.solutions(inferable=tuple[A]))

    # A ≤ Invariant[int]
    expected = ConstraintSet.upper_bound(A, Invariant[int])
    static_assert(quantified == expected)
    static_assert(~quantified == ~expected)
```

## E1: relational bridge

There is an `X` satisfying `U ≤ X ∧ X = V` exactly when `U ≤ V`.

```py
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

def relational_bridge[X, U, V]() -> None:
    # ∃X. U ≤ X ∧ X = V
    body = ConstraintSet.upper_bound(U, X) & ConstraintSet.equality(X, V)
    quantified = body.exists(tuple[X])

    # TODO: revealed: tuple[Solution[V=object, U=object]]
    # revealed: tuple[Solution[U=V@relational_bridge, V=U@relational_bridge]]
    reveal_type(quantified.solutions(inferable=tuple[U, V]))

    # U ≤ V
    expected = ConstraintSet.upper_bound(U, V)
    static_assert(quantified == expected)
    static_assert(~quantified == ~expected)
```

## E2: open invariant inverse image

A specialization satisfies `∃X. A ≤ Invariant[X] ∧ X ≤ B` only if there is some `X` compatible with
both `A` and `B`. `A = Invariant[str]` and `B ≤ int` cannot satisfy the expression, so they must
satisfy its negation.

```py
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

class Invariant[T]:
    def get(self) -> T:
        raise NotImplementedError

    def set(self, value: T) -> None: ...

def inverse_image[X, A, B]() -> None:
    # ∃X. A ≤ Invariant[X] ∧ X ≤ B
    body = ConstraintSet.upper_bound(A, Invariant[X]) & ConstraintSet.upper_bound(X, B)
    quantified = body.exists(tuple[X])

    # TODO: revealed: tuple[Solution[A=Invariant[object], B=object, X=object]]
    # revealed: tuple[Solution[A=Invariant[X@inverse_image], X=B@inverse_image, B=X@inverse_image]]
    reveal_type(body.solutions(inferable=tuple[X, A, B]))
    # TODO: revealed: tuple[Solution[A=Invariant[object], B=object]]
    # revealed: tuple[()]
    reveal_type(quantified.solutions(inferable=tuple[A, B]))

    # Invariant[str] ≤ A ∧ B ≤ int
    invalid = ConstraintSet.lower_bound(Invariant[str], A) & ConstraintSet.upper_bound(B, int)
    # revealed: None
    reveal_type((body & invalid).solutions(inferable=tuple[X, A, B]))
    # revealed: None
    reveal_type((quantified & invalid).solutions(inferable=tuple[A, B]))

    static_assert(not (quantified & invalid))
    static_assert((~quantified & invalid) == invalid)
```

## E3: witness-sensitive image

For `∃X. A ≤ X ∧ Invariant[X] ≤ B`, each choice of `X` determines which values of `A` and `B` can
satisfy the expression. `A ≥ int` and `B ≤ Invariant[str]` cannot satisfy it, so they must satisfy
its negation.

```py
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

class Invariant[T]:
    def get(self) -> T:
        raise NotImplementedError

    def set(self, value: T) -> None: ...

def witness_sensitive[X, A, B]() -> None:
    # ∃X. A ≤ X ∧ Invariant[X] ≤ B
    body = ConstraintSet.lower_bound(A, X) & ConstraintSet.lower_bound(Invariant[X], B)
    quantified = body.exists(tuple[X])

    # Each solution for A and B depends on the compatible choice of X.
    # TODO: revealed: tuple[Solution[X=object, A=object, B=Invariant[object]]]
    # revealed: tuple[Solution[A=X@witness_sensitive, X=A@witness_sensitive, B=Invariant[X@witness_sensitive]]]
    reveal_type(body.solutions(inferable=tuple[X, A, B]))
    # TODO: revealed: tuple[Solution[A=object, B=Invariant[object]]]
    # revealed: tuple[()]
    reveal_type(quantified.solutions(inferable=tuple[A, B]))

    # int ≤ A ∧ B ≤ Invariant[str]
    invalid = ConstraintSet.lower_bound(int, A) & ConstraintSet.upper_bound(B, Invariant[str])
    # revealed: None
    reveal_type((body & invalid).solutions(inferable=tuple[X, A, B]))
    # revealed: None
    reveal_type((quantified & invalid).solutions(inferable=tuple[A, B]))

    static_assert(not (quantified & invalid))
    static_assert((~quantified & invalid) == invalid)
```

## E4: correlated visible outputs

`C₁` relates `X` to `Y`, while `C₂` relates `X` to `Z`. Both constraints must hold for the same
choice of `X`. The two valid solution families are `(Y = int, Z = Invariant[int])` and
`(Y = str, Z = Invariant[str])`; the cross-pairing `(Y = int, Z = Invariant[str])` is invalid.

```py
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

class Invariant[T]:
    def get(self) -> T:
        raise NotImplementedError

    def set(self, value: T) -> None: ...

def correlated_outputs[X, Y, Z]() -> None:
    # C₁(X, Y) = (X = int ∧ Y = int) ∨ (X = str ∧ Y = str)
    c1_int = ConstraintSet.equality(X, int) & ConstraintSet.equality(Y, int)
    c1_str = ConstraintSet.equality(X, str) & ConstraintSet.equality(Y, str)
    c1 = c1_int | c1_str

    # C₂(X, Z) = (Z = Invariant[X])
    c2 = ConstraintSet.equality(Z, Invariant[X])

    # ∃X. C₁(X, Y) ∧ C₂(X, Z)
    body = c1 & c2
    quantified = body.exists(tuple[X])

    # revealed: tuple[Solution[X=int, Z=Invariant[int], Y=int], Solution[X=str, Z=Invariant[str], Y=str]]
    reveal_type(body.solutions(inferable=tuple[X, Y, Z]))
    # revealed: tuple[Solution[Z=Invariant[int], Y=int], Solution[Z=Invariant[str], Y=str]]
    reveal_type(quantified.solutions(inferable=tuple[Y, Z]))

    # (Y = int ∧ Z = Invariant[int]) ∨ (Y = str ∧ Z = Invariant[str])
    expected_int = ConstraintSet.equality(Y, int) & ConstraintSet.equality(Z, Invariant[int])
    expected_str = ConstraintSet.equality(Y, str) & ConstraintSet.equality(Z, Invariant[str])
    expected = expected_int | expected_str
    static_assert(quantified == expected)
    static_assert(~quantified == ~expected)

    # (Y = int ∧ Z = Invariant[str])
    invalid_cross = ConstraintSet.equality(Y, int) & ConstraintSet.equality(Z, Invariant[str])
    static_assert(not (quantified & invalid_cross))
    # revealed: None
    reveal_type((quantified & invalid_cross).solutions(inferable=tuple[Y, Z]))
```

## E5: finite domain

The declaration of `X` constrains it to be either `int` or `str`. Each valid choice gives a separate
solution family. After `X` is quantified, `Y` and `Z` must remain correlated in each solution, and
specializations outside the declared domain must be rejected.

```py
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

class Invariant[T]:
    def get(self) -> T:
        raise NotImplementedError

    def set(self, value: T) -> None: ...

def finite_domain[X: (int, str), Y, Z]() -> None:
    # ∃X ∈ {int, str}. C(X, Y, Z)
    # C(X, Y, Z) = (Y = X) ∧ (Z = Invariant[X])
    body = ConstraintSet.equality(Y, X) & ConstraintSet.equality(Z, Invariant[X])
    quantified = body.exists(tuple[X])

    # TODO: revealed: tuple[Solution[X=int, Y=int, Z=Invariant[int]], Solution[X=str, Y=str, Z=Invariant[str]]]
    # revealed: tuple[Solution[X=Y@finite_domain, Y=X@finite_domain, Z=Invariant[Y@finite_domain]]]
    reveal_type(body.solutions(inferable=tuple[X, Y, Z]))
    # TODO: revealed: tuple[Solution[Y=int, Z=Invariant[int]], Solution[Y=str, Z=Invariant[str]]]
    # revealed: tuple[Solution[Z=Invariant[Y@finite_domain]]]
    reveal_type(quantified.solutions(inferable=tuple[Y, Z]))

    # (Y = int ∧ Z = Invariant[int]) ∨ (Y = str ∧ Z = Invariant[str])
    expected_int = ConstraintSet.equality(Y, int) & ConstraintSet.equality(Z, Invariant[int])
    expected_str = ConstraintSet.equality(Y, str) & ConstraintSet.equality(Z, Invariant[str])
    expected = expected_int | expected_str
    # TODO: no error
    # error: [static-assert-error]
    static_assert(quantified == expected)
    # TODO: no error
    # error: [static-assert-error]
    static_assert(~quantified == ~expected)

    # (Y = int ∧ Z = Invariant[str])
    invalid_cross = ConstraintSet.equality(Y, int) & ConstraintSet.equality(Z, Invariant[str])
    static_assert(not (quantified & invalid_cross))
    # revealed: None
    reveal_type((quantified & invalid_cross).solutions(inferable=tuple[Y, Z]))

    # (Y = bytes ∧ Z = Invariant[bytes])
    invalid_domain = ConstraintSet.equality(Y, bytes) & ConstraintSet.equality(Z, Invariant[bytes])
    static_assert(not (quantified & invalid_domain))
    # revealed: None
    reveal_type((quantified & invalid_domain).solutions(inferable=tuple[Y, Z]))
```

## E6: alternation and negative polarity

The declarations of `X` and `Y` constrain both variables to `int` or `str`. For every valid choice
of `Y`, there is a matching choice of `X`. Reversing the quantifiers would require one choice of `X`
to work for every `Y` and is therefore false. Negating the relation asks whether there is a `Y` with
no matching `X`; an `int`-only relation shows that a missing `str` case is rejected.

```py
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

def alternation[X: (int, str), Y: (int, str)]() -> None:
    # R(X, Y) = (X = int ∧ Y = int) ∨ (X = str ∧ Y = str)
    x_int = ConstraintSet.equality(X, int)
    x_str = ConstraintSet.equality(X, str)
    y_int = ConstraintSet.equality(Y, int)
    y_str = ConstraintSet.equality(Y, str)
    relation = (x_int & y_int) | (x_str & y_str)

    # ∀Y. ∃X. R(X, Y)
    forall_y_exists_x = relation.exists(tuple[X]).for_all(tuple[Y])
    static_assert(forall_y_exists_x)
    static_assert(not ~forall_y_exists_x)

    # ∃X. ∀Y. R(X, Y)
    exists_x_forall_y = relation.for_all(tuple[Y]).exists(tuple[X])
    static_assert(not exists_x_forall_y)

    # ∃Y. ∀X. ¬R(X, Y)
    counterexample = (~relation).for_all(tuple[X]).exists(tuple[Y])
    static_assert(not counterexample)
    static_assert(counterexample == ~forall_y_exists_x)

    int_only = x_int & y_int
    missing_str = int_only.exists(tuple[X]).for_all(tuple[Y])
    # TODO: Negative existential handling misses the Y = str counterexample.
    # TODO: no error
    # error: [static-assert-error]
    static_assert(not missing_str)
```

## Unsatisfiable bodies with free variables

No type `X` can be both a supertype of `int` and a subtype of `tuple[A, B]`, regardless of what
types `A` and `B` are specialized to. As an optimization, when quantifying over `X` we detect that
"eagerly", and reduce the constraint set to the "always false" terminal BDD, instead of evaluating
the satisfiability of the body each time we solve.

```py
from ty_extensions import static_assert
from ty_extensions._internal import ConstraintSet

def impossible[X, A, B]() -> None:
    body = ConstraintSet.lower_bound(int, X) & ConstraintSet.upper_bound(X, tuple[A, B])
    # ∃X. int ≤ X ≤ tuple[A, B]
    impossible = body.exists(tuple[X])
    # Note that this constraint set is not just never satisfied; it reduces specifically
    # to the `false` terminal.
    static_assert(impossible.is_trivially_never_satisfied())
```

The same impossible bounds arise when ty checks whether `Iterable[tuple[T, str]]` already covers
`type[Enum]` in the union below. `EnumMeta.__iter__` takes `self: type[M]` and returns
`Iterator[M]`, so this would require `Enum ≤ M ≤ tuple[T, str]`. No such `M` exists for any `T`.
Iterating over `Choice` yields enum members, so the call relies on ty keeping the `type[Enum]` arm.
This is a regression test for <https://github.com/astral-sh/ty/issues/4551>.

```py
from collections.abc import Iterable
from enum import Enum

class Choice(Enum):
    A = "a"

def accepts_choices[T](choices: Iterable[tuple[T, str]] | type[Enum]) -> None:
    pass

accepts_choices(Choice)  # ok
```

## Satisfiability depends on free variables

There is an `X` satisfying `A ≤ X ≤ int` when `A` is `int`, but not when `A` is `str`. When we
quantify over `X`, the resulting constraint set must preserve that distinction.

```py
from ty_extensions._internal import ConstraintSet

def possible[X, A]() -> None:
    body = ConstraintSet.lower_bound(A, X) & ConstraintSet.upper_bound(X, int)
    # ∃X. A ≤ X ≤ int
    quantified = body.exists(tuple[X])

    # (∃X. A ≤ X ≤ int) ∧ A = int
    valid = quantified & ConstraintSet.equality(A, int)
    # revealed: tuple[Solution[A=int]]
    reveal_type(valid.solutions(inferable=tuple[A]))

    # (∃X. A ≤ X ≤ int) ∧ A = str
    invalid = quantified & ConstraintSet.equality(A, str)
    # revealed: None
    reveal_type(invalid.solutions(inferable=tuple[A]))
```

## Free and bound occurrences of the same type variable

In `(∃X. int ≤ X ≤ A) ∧ X = str`, the witness for the existential can be `int` even though the free
occurrence of `X` must be `str`.

```py
from ty_extensions._internal import ConstraintSet

def independent[X, A]() -> None:
    body = ConstraintSet.lower_bound(int, X) & ConstraintSet.upper_bound(X, A)
    quantified = body.exists(tuple[X])
    free = ConstraintSet.equality(X, str)
    # revealed: tuple[Solution[A=int, X=str]]
    reveal_type((quantified & free).solutions(inferable=tuple[X, A]))
    # revealed: tuple[Solution[X=str, A=int]]
    reveal_type((free & quantified).solutions(inferable=tuple[X, A]))
```

## Negated inner quantification with free variables

An inner existential can hold for some choices of a free variable and fail for others. Its negation
must preserve the choices for which it fails when an enclosing existential is evaluated.

```py
from ty_extensions._internal import ConstraintSet

def nested[X, Y, A]() -> None:
    # ∃X. X = int ∧ X = A
    inner = (ConstraintSet.equality(X, int) & ConstraintSet.equality(X, A)).exists(tuple[X])
    # ∃Y. ¬(∃X. X = int ∧ X = A) ∧ Y = str
    outer = (~inner & ConstraintSet.equality(Y, str)).exists(tuple[Y])

    # (∃Y. ¬(∃X. X = int ∧ X = A) ∧ Y = str) ∧ A = str
    valid = outer & ConstraintSet.equality(A, str)
    # XXX: The never-sat check treats the negative existential's conservative rejection as
    # proof that `outer` is unsatisfiable before `A` is fixed.
    # XXX: revealed: tuple[Solution[A=str]]
    # revealed: None
    reveal_type(valid.solutions(inferable=tuple[A]))

    # (∃Y. ¬(∃X. X = int ∧ X = A) ∧ Y = str) ∧ A = int
    invalid = outer & ConstraintSet.equality(A, int)
    # revealed: None
    reveal_type(invalid.solutions(inferable=tuple[A]))
```

## Declared bounds on existential witnesses

A witness for `X` must satisfy its declared bound, even when we negate the existential. If `A` is
`str`, there is no such witness. The disjunction admits both the solution from the existential and
the independent solution `A = str`.

```py
from ty_extensions._internal import ConstraintSet

def bounded[X: int, A]() -> None:
    # ∃X ≤ int. X = A
    quantified = ConstraintSet.equality(X, A).exists(tuple[X])
    text = ConstraintSet.equality(A, str)

    # revealed: None
    reveal_type((quantified & text).solutions(inferable=tuple[A]))
    # revealed: tuple[Solution[A=str]]
    reveal_type((~quantified & text).solutions(inferable=tuple[A]))
    # revealed: tuple[Solution[A=str], Solution[A=int]]
    reveal_type((quantified | text).solutions(inferable=tuple[A]))
```
