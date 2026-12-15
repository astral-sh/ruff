# Comparison: Tuples

## Heterogeneous

For tuples like `tuple[int, str, Literal[1]]`

### Value Comparisons

"Value Comparisons" refers to the operators: `==`, `!=`, `<`, `<=`, `>`, `>=`

#### Results without Ambiguity

Cases where the result can be definitively inferred as a `BooleanLiteral`.

```py
a = (1, "test", (3, 13), True)
b = (1, "test", (3, 14), False)

reveal_type(a == a)  # revealed: Literal[True]
reveal_type(a != a)  # revealed: Literal[False]
reveal_type(a < a)  # revealed: Literal[False]
reveal_type(a <= a)  # revealed: Literal[True]
reveal_type(a > a)  # revealed: Literal[False]
reveal_type(a >= a)  # revealed: Literal[True]

reveal_type(a == b)  # revealed: Literal[False]
reveal_type(a != b)  # revealed: Literal[True]
reveal_type(a < b)  # revealed: Literal[True]
reveal_type(a <= b)  # revealed: Literal[True]
reveal_type(a > b)  # revealed: Literal[False]
reveal_type(a >= b)  # revealed: Literal[False]
```

Even when tuples have different lengths, comparisons should be handled appropriately.

```py
a = (1, 2, 3)
b = (1, 2, 3, 4)

reveal_type(a == b)  # revealed: Literal[False]
reveal_type(a != b)  # revealed: Literal[True]
reveal_type(a < b)  # revealed: Literal[True]
reveal_type(a <= b)  # revealed: Literal[True]
reveal_type(a > b)  # revealed: Literal[False]
reveal_type(a >= b)  # revealed: Literal[False]

c = ("a", "b", "c", "d")
d = ("a", "b", "c")

reveal_type(c == d)  # revealed: Literal[False]
reveal_type(c != d)  # revealed: Literal[True]
reveal_type(c < d)  # revealed: Literal[False]
reveal_type(c <= d)  # revealed: Literal[False]
reveal_type(c > d)  # revealed: Literal[True]
reveal_type(c >= d)  # revealed: Literal[True]
```

#### Results with Ambiguity

```py
def _(x: bool, y: int):
    a = (x,)
    b = (y,)

    reveal_type(a == a)  # revealed: bool
    reveal_type(a != a)  # revealed: bool
    reveal_type(a < a)  # revealed: bool
    reveal_type(a <= a)  # revealed: bool
    reveal_type(a > a)  # revealed: bool
    reveal_type(a >= a)  # revealed: bool

    reveal_type(a == b)  # revealed: bool
    reveal_type(a != b)  # revealed: bool
    reveal_type(a < b)  # revealed: bool
    reveal_type(a <= b)  # revealed: bool
    reveal_type(a > b)  # revealed: bool
    reveal_type(a >= b)  # revealed: bool
```

#### Comparison Unsupported

If two tuples contain types that do not support comparison, the result may be `Unknown`. However,
`==` and `!=` are exceptions and can still provide definite results.

```py
a = (1, 2)
b = (1, "hello")

reveal_type(a == b)  # revealed: Literal[False]

reveal_type(a != b)  # revealed: Literal[True]

# snapshot: unsupported-operator
reveal_type(a < b)  # revealed: Unknown
# snapshot: unsupported-operator
reveal_type(a <= b)  # revealed: Unknown
# snapshot: unsupported-operator
reveal_type(a > b)  # revealed: Unknown
# snapshot: unsupported-operator
reveal_type(a >= b)  # revealed: Unknown
```

```snapshot
error[unsupported-operator]: Unsupported `<` operation
 --> src/mdtest_snippet.py:9:13
  |
9 | reveal_type(a < b)  # revealed: Unknown
  |             -^^^-
  |             |   |
  |             |   Has type `tuple[Literal[1], Literal["hello"]]`
  |             Has type `tuple[Literal[1], Literal[2]]`
info: Operation fails because operator `<` is not supported between the tuple elements at index 2 (of type `Literal[2]` and `Literal["hello"]`)


error[unsupported-operator]: Unsupported `<=` operation
  --> src/mdtest_snippet.py:11:13
   |
11 | reveal_type(a <= b)  # revealed: Unknown
   |             -^^^^-
   |             |    |
   |             |    Has type `tuple[Literal[1], Literal["hello"]]`
   |             Has type `tuple[Literal[1], Literal[2]]`
info: Operation fails because operator `<=` is not supported between the tuple elements at index 2 (of type `Literal[2]` and `Literal["hello"]`)


error[unsupported-operator]: Unsupported `>` operation
  --> src/mdtest_snippet.py:13:13
   |
13 | reveal_type(a > b)  # revealed: Unknown
   |             -^^^-
   |             |   |
   |             |   Has type `tuple[Literal[1], Literal["hello"]]`
   |             Has type `tuple[Literal[1], Literal[2]]`
info: Operation fails because operator `>` is not supported between the tuple elements at index 2 (of type `Literal[2]` and `Literal["hello"]`)


error[unsupported-operator]: Unsupported `>=` operation
  --> src/mdtest_snippet.py:15:13
   |
15 | reveal_type(a >= b)  # revealed: Unknown
   |             -^^^^-
   |             |    |
   |             |    Has type `tuple[Literal[1], Literal["hello"]]`
   |             Has type `tuple[Literal[1], Literal[2]]`
info: Operation fails because operator `>=` is not supported between the tuple elements at index 2 (of type `Literal[2]` and `Literal["hello"]`)
```

```py
# snapshot: unsupported-operator
# snapshot: unsupported-operator
reveal_type((object(),) < (object(),) < (object(),))  # revealed: Unknown
```

```snapshot
error[unsupported-operator]: Unsupported `<` operation
  --> src/mdtest_snippet.py:18:13
   |
18 | reveal_type((object(),) < (object(),) < (object(),))  # revealed: Unknown
   |             -----------^^^-----------
   |             |
   |             Both operands have type `tuple[object]`
info: Operation fails because operator `<` is not supported between the tuple elements at index 1 (both of type `object`)


error[unsupported-operator]: Unsupported `<` operation
  --> src/mdtest_snippet.py:18:27
   |
18 | reveal_type((object(),) < (object(),) < (object(),))  # revealed: Unknown
   |                           -----------^^^-----------
   |                           |
   |                           Both operands have type `tuple[object]`
info: Operation fails because operator `<` is not supported between the tuple elements at index 1 (both of type `object`)
```

However, if the lexicographic comparison completes without reaching a point where str and int are
compared, Python will still produce a result based on the prior elements.

```py
a = (1, 2)
b = (999999, "hello")

reveal_type(a == b)  # revealed: Literal[False]
reveal_type(a != b)  # revealed: Literal[True]
reveal_type(a < b)  # revealed: Literal[True]
reveal_type(a <= b)  # revealed: Literal[True]
reveal_type(a > b)  # revealed: Literal[False]
reveal_type(a >= b)  # revealed: Literal[False]
```

#### Matryoshka Tuples

```py
a = (1, True, "Hello")
b = (a, a, a)
c = (b, b, b)

reveal_type(c == c)  # revealed: Literal[True]
reveal_type(c != c)  # revealed: Literal[False]
reveal_type(c < c)  # revealed: Literal[False]
reveal_type(c <= c)  # revealed: Literal[True]
reveal_type(c > c)  # revealed: Literal[False]
reveal_type(c >= c)  # revealed: Literal[True]
```

#### Non Boolean Rich Comparisons

Rich comparison methods defined in a class affect tuple comparisons as well. Proper type inference
should be possible even in cases where these methods return non-boolean types.

Note: Tuples use lexicographic comparisons. If the `==` result for all paired elements in the tuple
is True, the comparison then considers the tuple’s length. Regardless of the return type of the
dunder methods, the final result can still be a boolean value.

(+cpython: For tuples, `==` and `!=` always produce boolean results, regardless of the return type
of the dunder methods.)

```py
from __future__ import annotations
from typing import Literal

class EqReturnType: ...
class NeReturnType: ...
class LtReturnType: ...
class LeReturnType: ...
class GtReturnType: ...
class GeReturnType: ...

class A:
    def __eq__(self, o: object) -> EqReturnType:  # error: [incompatible-method-override]
        return EqReturnType()

    def __ne__(self, o: object) -> NeReturnType:  # error: [incompatible-method-override]
        return NeReturnType()

    def __lt__(self, o: A) -> LtReturnType:
        return LtReturnType()

    def __le__(self, o: A) -> LeReturnType:
        return LeReturnType()

    def __gt__(self, o: A) -> GtReturnType:
        return GtReturnType()

    def __ge__(self, o: A) -> GeReturnType:
        return GeReturnType()

a = (A(), A())

reveal_type(a == a)  # revealed: bool
reveal_type(a != a)  # revealed: bool
reveal_type(a < a)  # revealed: LtReturnType | Literal[False]
reveal_type(a <= a)  # revealed: LeReturnType | Literal[True]
reveal_type(a > a)  # revealed: GtReturnType | Literal[False]
reveal_type(a >= a)  # revealed: GeReturnType | Literal[True]

# If lexicographic comparison is finished before comparing A()
b = ("1_foo", A())
c = ("2_bar", A())

reveal_type(b == c)  # revealed: Literal[False]
reveal_type(b != c)  # revealed: Literal[True]
reveal_type(b < c)  # revealed: Literal[True]
reveal_type(b <= c)  # revealed: Literal[True]
reveal_type(b > c)  # revealed: Literal[False]
reveal_type(b >= c)  # revealed: Literal[False]

class LtReturnTypeOnB: ...

class B:
    def __lt__(self, o: B) -> LtReturnTypeOnB:
        return LtReturnTypeOnB()

reveal_type((A(), B()) < (A(), B()))  # revealed: LtReturnType | LtReturnTypeOnB | Literal[False]

class LaterLtReturnType: ...

class CustomEq:
    def __eq__(self, other: object) -> Literal[True]:
        return True

class Later:
    def __lt__(self, other: Later) -> LaterLtReturnType:
        return LaterLtReturnType()

reveal_type((CustomEq(), Later()) < (CustomEq(), Later()))  # revealed: LaterLtReturnType | Literal[False]
```

#### Special Handling of Eq and NotEq in Lexicographic Comparisons

> Example: `(<int instance>, "foo") == (<int instance>, "bar")`

`Eq` and `NotEq` have unique behavior compared to other operators in lexicographic comparisons.
Specifically, for `Eq`, if any non-equal pair exists within the tuples being compared, we can
immediately conclude that the tuples are not equal. Conversely, for `NotEq`, if any non-equal pair
exists, we can determine that the tuples are unequal.

In contrast, with operators like `<` and `>`, the comparison must consider each pair of elements
sequentially, and the final outcome might remain ambiguous until all pairs are compared.

```py
def _(x: str, y: int):
    reveal_type("foo" == "bar")  # revealed: Literal[False]
    reveal_type(("foo",) == ("bar",))  # revealed: Literal[False]
    reveal_type((4, "foo") == (4, "bar"))  # revealed: Literal[False]
    reveal_type((y, "foo") == (y, "bar"))  # revealed: Literal[False]

    a = (x, y, "foo")

    reveal_type(a == a)  # revealed: bool
    reveal_type(a != a)  # revealed: bool
    reveal_type(a < a)  # revealed: bool
    reveal_type(a <= a)  # revealed: bool
    reveal_type(a > a)  # revealed: bool
    reveal_type(a >= a)  # revealed: bool

    b = (x, y, "bar")

    reveal_type(a == b)  # revealed: Literal[False]
    reveal_type(a != b)  # revealed: Literal[True]
    reveal_type(a < b)  # revealed: bool
    reveal_type(a <= b)  # revealed: bool
    reveal_type(a > b)  # revealed: bool
    reveal_type(a >= b)  # revealed: bool

    c = (x, y, "foo", "different_length")

    reveal_type(a == c)  # revealed: Literal[False]
    reveal_type(a != c)  # revealed: Literal[True]
    reveal_type(a < c)  # revealed: bool
    reveal_type(a <= c)  # revealed: bool
    reveal_type(a > c)  # revealed: bool
    reveal_type(a >= c)  # revealed: bool
```

#### Error Propagation

Errors occurring within a tuple comparison should propagate outward. However, if the tuple
comparison can clearly conclude before encountering an error, the error should not be raised.

```py
def _(n: int, s: str):
    class A: ...
    # error: [unsupported-operator] "Operator `<` is not supported between two objects of type `A`"
    A() < A()
    # error: [unsupported-operator] "Operator `<=` is not supported between two objects of type `A`"
    A() <= A()
    # error: [unsupported-operator] "Operator `>` is not supported between two objects of type `A`"
    A() > A()
    # error: [unsupported-operator] "Operator `>=` is not supported between two objects of type `A`"
    A() >= A()

    a = (0, n, A())

    # error: [unsupported-operator] "Operator `<` is not supported between two objects of type `tuple[Literal[0], int, A]`"
    reveal_type(a < a)  # revealed: Unknown
    # error: [unsupported-operator] "Operator `<=` is not supported between two objects of type `tuple[Literal[0], int, A]`"
    reveal_type(a <= a)  # revealed: Unknown
    # error: [unsupported-operator] "Operator `>` is not supported between two objects of type `tuple[Literal[0], int, A]`"
    reveal_type(a > a)  # revealed: Unknown
    # error: [unsupported-operator] "Operator `>=` is not supported between two objects of type `tuple[Literal[0], int, A]`"
    reveal_type(a >= a)  # revealed: Unknown

    # Comparison between `a` and `b` should only involve the first elements, `Literal[0]` and `Literal[99999]`,
    # and should terminate immediately.
    b = (99999, n, A())

    reveal_type(a < b)  # revealed: Literal[True]
    reveal_type(a <= b)  # revealed: Literal[True]
    reveal_type(a > b)  # revealed: Literal[False]
    reveal_type(a >= b)  # revealed: Literal[False]
```

### Membership Test Comparisons

"Membership Test Comparisons" refers to the operators `in` and `not in`.

```py
def _(n: int):
    a = (1, 2)
    b = ((3, 4), (1, 2))
    c = ((1, 2, 3), (4, 5, 6))
    d = ((n, n), (n, n))

    reveal_type(a in b)  # revealed: Literal[True]
    reveal_type(a not in b)  # revealed: Literal[False]

    reveal_type(a in c)  # revealed: Literal[False]
    reveal_type(a not in c)  # revealed: Literal[True]

    reveal_type(a in d)  # revealed: bool
    reveal_type(a not in d)  # revealed: bool
```

Membership in a fixed-length tuple compares each element with the needle, regardless of whether the
needle is itself a tuple:

```py
from typing import Literal

def scalar_membership(value: int, values: tuple[Literal[1], Literal[2]]):
    reveal_type(1 in values)  # revealed: Literal[True]
    reveal_type(3 in values)  # revealed: Literal[False]
    reveal_type(value in values)  # revealed: bool

    reveal_type(1 not in values)  # revealed: Literal[False]
    reveal_type(3 not in values)  # revealed: Literal[True]
    reveal_type(value not in values)  # revealed: bool

def empty_tuple(value: object, values: tuple[()]):
    reveal_type(value in values)  # revealed: Literal[False]
    reveal_type(value not in values)  # revealed: Literal[True]
```

A variable-length tuple might be empty, even if all its possible elements would compare equal to the
needle:

```py
from typing import Literal

def variable_length(
    nested: tuple[tuple[()], ...],
    values: tuple[Literal[1], ...],
):
    reveal_type(() in nested)  # revealed: bool
    reveal_type(() not in nested)  # revealed: bool

    reveal_type(1 in values)  # revealed: bool
    reveal_type(1 not in values)  # revealed: bool
```

Tuple membership checks whether the needle is the same object as an element before comparing the
objects for equality. A non-reflexive equality method therefore cannot establish that membership is
always false:

```py
from typing import Literal

class NeverEqual:
    def __eq__(self, other: object) -> Literal[False]:
        return False

class AlwaysEqual:
    def __eq__(self, other: object) -> Literal[True]:
        return True

def identity_before_equality(value: NeverEqual):
    reveal_type(value == value)  # revealed: Literal[False]
    reveal_type(value in (value,))  # revealed: bool
    reveal_type(value not in (value,))  # revealed: bool

def custom_equality(value: AlwaysEqual):
    reveal_type(value in (1,))  # revealed: bool
    reveal_type(value not in (1,))  # revealed: bool
    reveal_type((value,) == (1,))  # revealed: Literal[True]
    reveal_type((value,) != (1,))  # revealed: Literal[False]

def custom_equality_union(value: AlwaysEqual | None):
    reveal_type(value in (1,))  # revealed: bool
    reveal_type(value not in (1,))  # revealed: bool

def custom_equality_union_member(value: AlwaysEqual | None, member: AlwaysEqual):
    reveal_type(value.__eq__(member))  # revealed: bool
    reveal_type(member.__eq__(value))  # revealed: Literal[True]
    reveal_type(value in (member,))  # revealed: Literal[True]
    reveal_type(value not in (member,))  # revealed: Literal[False]
    reveal_type((value,) == (member,))  # revealed: bool
    reveal_type((value,) != (member,))  # revealed: bool

class Base:
    def __eq__(self, other: object) -> bool:
        return False

class AlwaysEqualChild(Base):
    def __eq__(self, other: object) -> Literal[True]:
        return True

def reflected_custom_equality(value: Base, child: AlwaysEqualChild):
    reveal_type(value == child)  # revealed: bool
    reveal_type(child == value)  # revealed: Literal[True]
    reveal_type(value in (child,))  # revealed: Literal[True]
    reveal_type(value not in (child,))  # revealed: Literal[False]
```

### Identity Comparisons

"Identity Comparisons" refers to `is` and `is not`.

```py
a = (1, 2)
b = ("a", "b")
c = (1, 2, 3)

reveal_type(a is (1, 2))  # revealed: bool
reveal_type(a is not (1, 2))  # revealed: bool

reveal_type(a is b)  # revealed: Literal[False]
reveal_type(a is not b)  # revealed: Literal[True]

reveal_type(a is c)  # revealed: Literal[False]
reveal_type(a is not c)  # revealed: Literal[True]
```

## Homogeneous

For tuples like `tuple[int, ...]`, `tuple[Any, ...]`

### Unsupported Comparisons

Comparisons between homogeneous tuples with incompatible element types should emit diagnostics for
ordering operators (`<`, `<=`, `>`, `>=`), but not for equality operators (`==`, `!=`).

```py
def f(
    a: tuple[int, ...],
    b: tuple[str, ...],
    c: tuple[str],
):
    # Equality comparisons are always valid
    reveal_type(a == b)  # revealed: bool
    reveal_type(a != b)  # revealed: bool

    # Ordering comparisons between incompatible types should emit errors
    # snapshot: unsupported-operator
    a < b
    # snapshot: unsupported-operator
    b < a
    # snapshot: unsupported-operator
    a < c
    # snapshot: unsupported-operator
    c < a
```

```snapshot
error[unsupported-operator]: Unsupported `<` operation
  --> src/mdtest_snippet.py:12:5
   |
12 |     a < b
   |     -^^^-
   |     |   |
   |     |   Has type `tuple[str, ...]`
   |     Has type `tuple[int, ...]`
info: Operation fails because operator `<` is not supported between objects of type `int` and `str`


error[unsupported-operator]: Unsupported `<` operation
  --> src/mdtest_snippet.py:14:5
   |
14 |     b < a
   |     -^^^-
   |     |   |
   |     |   Has type `tuple[int, ...]`
   |     Has type `tuple[str, ...]`
info: Operation fails because operator `<` is not supported between objects of type `str` and `int`


error[unsupported-operator]: Unsupported `<` operation
  --> src/mdtest_snippet.py:16:5
   |
16 |     a < c
   |     -^^^-
   |     |   |
   |     |   Has type `tuple[str]`
   |     Has type `tuple[int, ...]`
info: Operation fails because operator `<` is not supported between objects of type `int` and `str`


error[unsupported-operator]: Unsupported `<` operation
  --> src/mdtest_snippet.py:18:5
   |
18 |     c < a
   |     -^^^-
   |     |   |
   |     |   Has type `tuple[int, ...]`
   |     Has type `tuple[str]`
info: Operation fails because operator `<` is not supported between objects of type `str` and `int`
```

When comparing fixed-length tuples with variable-length tuples, all element types that could
potentially be compared must be compatible.

```py
def _(
    var_int: tuple[int, ...],
    var_str: tuple[str, ...],
    fixed_int_str: tuple[int, str],
):
    # Fixed `tuple[int, str]` vs. variable `tuple[int, ...]`:
    # Position 0: `int` vs. `int` are comparable.
    # Position 1 (if `var_int` has 2+ elements): `str` vs. `int` are not comparable.
    # snapshot: unsupported-operator
    fixed_int_str < var_int

    # Variable `tuple[int, ...]` vs. fixed `tuple[int, str]`:
    # Position 0: `int` vs. `int` are comparable.
    # Position 1 (if `var_int` has 2+ elements): `int` vs. `str` are not comparable.
    # snapshot: unsupported-operator
    var_int < fixed_int_str

    # Variable `tuple[str, ...]` vs. fixed `tuple[int, str]`:
    # Position 0: `str` vs. `int` are not comparable.
    # snapshot: unsupported-operator
    var_str < fixed_int_str
```

```snapshot
error[unsupported-operator]: Unsupported `<` operation
  --> src/mdtest_snippet.py:28:5
   |
28 |     fixed_int_str < var_int
   |     -------------^^^-------
   |     |               |
   |     |               Has type `tuple[int, ...]`
   |     Has type `tuple[int, str]`
info: Operation fails because operator `<` is not supported between objects of type `str` and `int`


error[unsupported-operator]: Unsupported `<` operation
  --> src/mdtest_snippet.py:34:5
   |
34 |     var_int < fixed_int_str
   |     -------^^^-------------
   |     |         |
   |     |         Has type `tuple[int, str]`
   |     Has type `tuple[int, ...]`
info: Operation fails because operator `<` is not supported between objects of type `int` and `str`


error[unsupported-operator]: Unsupported `<` operation
  --> src/mdtest_snippet.py:39:5
   |
39 |     var_str < fixed_int_str
   |     -------^^^-------------
   |     |         |
   |     |         Has type `tuple[int, str]`
   |     Has type `tuple[str, ...]`
info: Operation fails because operator `<` is not supported between objects of type `str` and `int`
```

### Supported Comparisons

Comparisons between homogeneous tuples with compatible element types should work.

```py
def _(a: tuple[int, ...], b: tuple[int, ...], c: tuple[bool, ...]):
    # Same element types - always valid
    reveal_type(a == b)  # revealed: bool
    reveal_type(a != b)  # revealed: bool
    reveal_type(a < b)  # revealed: bool
    reveal_type(a <= b)  # revealed: bool
    reveal_type(a > b)  # revealed: bool
    reveal_type(a >= b)  # revealed: bool

    # int and bool are compatible for comparison
    reveal_type(a < c)  # revealed: bool
    reveal_type(c < a)  # revealed: bool
```

### Tuples with Prefixes and Suffixes

Variable-length tuples with prefixes and suffixes are also checked.

```toml
[environment]
python-version = "3.11"
```

```py
def _(
    prefix_int_var_str: tuple[int, *tuple[str, ...]],
    prefix_str_var_int: tuple[str, *tuple[int, ...]],
):
    # Prefix `int` vs. prefix `str` are not comparable.
    # snapshot: unsupported-operator
    prefix_int_var_str < prefix_str_var_int
```

```snapshot
error[unsupported-operator]: Unsupported `<` operation
 --> src/mdtest_snippet.py:7:5
  |
7 |     prefix_int_var_str < prefix_str_var_int
  |     ------------------^^^------------------
  |     |                    |
  |     |                    Has type `tuple[str, *tuple[int, ...]]`
  |     Has type `tuple[int, *tuple[str, ...]]`
info: Operation fails because operator `<` is not supported between objects of type `int` and `str`
```

Tuples with compatible prefixes/suffixes are allowed.

```py
def _(
    prefix_int_var_int: tuple[int, *tuple[int, ...]],
    prefix_int_var_bool: tuple[int, *tuple[bool, ...]],
):
    # Prefix `int` vs. prefix `int`, variable `int` vs. variable `bool` are all comparable.
    reveal_type(prefix_int_var_int < prefix_int_var_bool)  # revealed: bool
```

## Equality with sequences

A `Sequence[object]` can be an empty or nonempty tuple. Both equality and inequality comparisons
therefore have unknown results:

```py
from collections.abc import Sequence

def _(value: Sequence[object]):
    reveal_type(value == ())  # revealed: bool
    reveal_type(() == value)  # revealed: bool
    reveal_type(value != ())  # revealed: bool
    reveal_type(() != value)  # revealed: bool

    reveal_type(value == (1,))  # revealed: bool
```

The operand types can overlap without either being a subtype of the other. For example, `(1,)`
inhabits both `Sequence[int]` and `tuple[int | str]`, so these comparisons also have unknown
results:

```py
def _(value: Sequence[int], other: tuple[int | str]):
    reveal_type(value == other)  # revealed: bool
    reveal_type(other == value)  # revealed: bool
```

## Equality with tuple subclasses

A `Base` value can be a `Child` instance, so comparing them has an unknown result despite their
different inherited equality methods:

```py
class Base: ...
class Child(tuple[int, ...], Base): ...

def _(value: Base, child: Child):
    reveal_type(value == child)  # revealed: bool
    reveal_type(child == value)  # revealed: bool
```

For unrelated operand classes, the default equality semantics still ignore possible subclasses with
different equality methods:

```py
def _(value: Base, other: tuple[int, ...]):
    reveal_type(value == other)  # revealed: Literal[False]
```

## Comparisons with truthy strings

A nonempty string cannot compare equal to an integer. Truthiness narrowing preserves this result
when equality is used for tuple comparisons or membership tests:

```py
def _(text: str):
    if text:
        reveal_type((1,) == (text,))  # revealed: Literal[False]
        reveal_type((text,) == (1,))  # revealed: Literal[False]
        reveal_type(text in (1,))  # revealed: Literal[False]
        reveal_type(1 in (text,))  # revealed: Literal[False]
```

## Chained comparisons with elements that incorrectly implement `__bool__`

For an operation `A() < A()` to succeed at runtime, the `A.__lt__` method does not necessarily need
to return an object that is convertible to a `bool`. However, the return type _does_ need to be
convertible to a `bool` for the operation `A() < A() < A()` (a _chained_ comparison) to succeed.
This is because `A() < A() < A()` desugars to something like this, which involves several implicit
conversions to `bool`:

```ignore
def compute_chained_comparison():
  a1 = A()
  a2 = A()
  first_comparison = a1 < a2
  return first_comparison and (a2 < A())
```

```py
class NotBoolable:
    __bool__: int = 5

class Comparable:
    def __lt__(self, other) -> NotBoolable:
        return NotBoolable()

    def __gt__(self, other) -> NotBoolable:
        return NotBoolable()

a = (1, Comparable())
b = (1, Comparable())

# snapshot: unsupported-bool-conversion
a < b < b

a < b  # fine
```

```snapshot
error[unsupported-bool-conversion]: Boolean conversion is not supported for type `NotBoolable | Literal[False]`
  --> src/mdtest_snippet.py:15:1
   |
15 | a < b < b
   | ^^^^^
info: `__bool__` on `NotBoolable | Literal[False]` must be callable
```

## Equality with elements that incorrectly implement `__bool__`

Python does not generally attempt to coerce the result of `==` and `!=` operations between two
arbitrary objects to a `bool`, but a comparison of tuples will fail if the result of comparing any
pair of elements at equivalent positions cannot be converted to a `bool`:

```py
class NotBoolable:
    __bool__: None = None

class A:
    # snapshot: incompatible-method-override
    def __eq__(self, other) -> NotBoolable:
        return NotBoolable()

# snapshot: unsupported-bool-conversion
reveal_type((A(),) == (A(),))  # revealed: bool
# snapshot: unsupported-bool-conversion
reveal_type((A(), "x") == (A(), "y"))  # revealed: Literal[False]
# snapshot: unsupported-bool-conversion
reveal_type((A(),) != (A(), 0))  # revealed: Literal[True]
```

```snapshot
error[incompatible-method-override]: Invalid override of method `__eq__`
   --> src/mdtest_snippet.py:6:9
    |
  6 |     def __eq__(self, other) -> NotBoolable:
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `object.__eq__`
    |
   ::: stdlib/builtins.pyi:150:9
    |
150 |     def __eq__(self, value: object, /) -> bool: ...
    |         -------------------------------------- `object.__eq__` defined here
info: incompatible return types: `NotBoolable` is not assignable to `bool`
info: This violates the Liskov Substitution Principle
help: It is recommended for `__eq__` to work with arbitrary objects, for example:
help: 
help:     def __eq__(self, other: object) -> bool:
help:         if not isinstance(other, A):
help:             return False
help:         return <logic to compare two `A` instances>
help: 


error[unsupported-bool-conversion]: Boolean conversion is not supported for type `NotBoolable`
  --> src/mdtest_snippet.py:10:13
   |
10 | reveal_type((A(),) == (A(),))  # revealed: bool
   |             ^^^^^^^^^^^^^^^^
info: `__bool__` on `NotBoolable` must be callable


error[unsupported-bool-conversion]: Boolean conversion is not supported for type `NotBoolable`
  --> src/mdtest_snippet.py:12:13
   |
12 | reveal_type((A(), "x") == (A(), "y"))  # revealed: Literal[False]
   |             ^^^^^^^^^^^^^^^^^^^^^^^^
info: `__bool__` on `NotBoolable` must be callable


error[unsupported-bool-conversion]: Boolean conversion is not supported for type `NotBoolable`
  --> src/mdtest_snippet.py:14:13
   |
14 | reveal_type((A(),) != (A(), 0))  # revealed: Literal[True]
   |             ^^^^^^^^^^^^^^^^^^
info: `__bool__` on `NotBoolable` must be callable
```

Tuple identity comparisons do not compare elements and therefore do not coerce their equality
results to `bool`:

```py
def tuple_identity(left: tuple[A], right: tuple[A]) -> None:
    reveal_type(left is right)  # revealed: bool
    reveal_type(left is not right)  # revealed: bool
```

## Recursive tuple aliases

Ordering can be determined by the first unequal element, even when a later element is recursive.
Membership can likewise be established by a known element of the tuple.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Literal

Implicit = tuple[Literal[1], "Implicit | None"]
type Explicit = tuple[Literal[1], Explicit | None]

def implicit(value: Implicit):
    reveal_type(value < (2, None))  # revealed: Literal[True]
    reveal_type(value > (2, None))  # revealed: Literal[False]
    reveal_type((2, None) > value)  # revealed: Literal[True]
    reveal_type(1 in value)  # revealed: Literal[True]

def explicit(value: Explicit):
    reveal_type(value < (2, None))  # revealed: Literal[True]
    reveal_type(value > (2, None))  # revealed: Literal[False]
    reveal_type((2, None) > value)  # revealed: Literal[True]
    reveal_type(1 in value)  # revealed: Literal[True]
```

## Recursive NamedTuple

```py
from __future__ import annotations
from typing import NamedTuple

class Node(NamedTuple):
    parent: Node | None

def _(n: Node):
    reveal_type(n.parent is n)  # revealed: bool
```

While membership compares a `Needle` with `First`, it encounters a recursive comparison with
`Second`. Comparing `Second` directly establishes that the children differ because `First` and
`Needle` have different tags.

```py
from typing import Literal

class Needle(NamedTuple):
    child: Needle | Literal["needle"]
    tag: Literal[1]

class First(NamedTuple):
    child: Second | Literal["candidate"]
    tag: Literal[0]

class Second(NamedTuple):
    child: First | Literal["candidate"]
    tag: Literal[1]

def membership(needle: Needle, first: First, second: Second) -> None:
    reveal_type(needle in (first, second))  # revealed: Literal[False]
    reveal_type(needle in (second, first))  # revealed: Literal[False]
```
