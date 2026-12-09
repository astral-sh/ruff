# `non-pep695-generic-class` (`UP046`)

```toml
target-version = "py315"
lint.select = ["UP046"]
```

## Generic classes

A class inheriting from `Generic` can declare its type parameters directly. Ruff preserves type variable bounds, constraints, variadic tuples, and parameter specifications in the unsafe rewrite.

```py
from typing import Any, AnyStr, Generic, ParamSpec, TypeVar, TypeVarTuple

from somewhere import SupportsRichComparisonT

S = TypeVar("S", str, bytes)  # constrained type variable
T = TypeVar("T", bound=float)
Ts = TypeVarTuple("Ts")
P = ParamSpec("P")
```

```py
# snapshot: non-pep695-generic-class
class A(Generic[T]):
    # Comments in a class body are preserved
    var: T
```

```snapshot
error[UP046]: Generic class `A` uses `Generic` subclass instead of type parameters
  --> src/mdtest_snippet.py:10:9
   |
10 | class A(Generic[T]):
   |         ^^^^^^^^^^
help: Use type parameters
   |
9  | # snapshot: non-pep695-generic-class
   - class A(Generic[T]):
10 + class A[T: float]:
11 |     # Comments in a class body are preserved
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: non-pep695-generic-class
class B(Generic[*Ts]):
    var: tuple[*Ts]
```

```snapshot
error[UP046]: Generic class `B` uses `Generic` subclass instead of type parameters
  --> src/mdtest_snippet.py:14:9
   |
14 | class B(Generic[*Ts]):
   |         ^^^^^^^^^^^^
help: Use type parameters
   |
13 | # snapshot: non-pep695-generic-class
   - class B(Generic[*Ts]):
14 + class B[*Ts]:
15 |     var: tuple[*Ts]
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: non-pep695-generic-class
class C(Generic[P]):
    var: P
```

```snapshot
error[UP046]: Generic class `C` uses `Generic` subclass instead of type parameters
  --> src/mdtest_snippet.py:17:9
   |
17 | class C(Generic[P]):
   |         ^^^^^^^^^^
help: Use type parameters
   |
16 | # snapshot: non-pep695-generic-class
   - class C(Generic[P]):
17 + class C[**P]:
18 |     var: P
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: non-pep695-generic-class
class Constrained(Generic[S]):
    var: S
```

```snapshot
error[UP046]: Generic class `Constrained` uses `Generic` subclass instead of type parameters
  --> src/mdtest_snippet.py:20:19
   |
20 | class Constrained(Generic[S]):
   |                   ^^^^^^^^^^
help: Use type parameters
   |
19 | # snapshot: non-pep695-generic-class
   - class Constrained(Generic[S]):
20 + class Constrained[S: (str, bytes)]:
21 |     var: S
   |
note: This is an unsafe fix and may change runtime behavior
```

An imported type variable with unknown bounds or constraints is reported without a fix. `typing.AnyStr` is recognized specially and can be rewritten with its known constraints.

```py
# snapshot: non-pep695-generic-class
class ExternalType(Generic[T, SupportsRichComparisonT]):
    var: T
    compare: SupportsRichComparisonT
```

```snapshot
error[UP046]: Generic class `ExternalType` uses `Generic` subclass instead of type parameters
  --> src/mdtest_snippet.py:23:20
   |
23 | class ExternalType(Generic[T, SupportsRichComparisonT]):
   |                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use type parameters
```

```py
# snapshot: non-pep695-generic-class
class MyStr(Generic[AnyStr]):
    s: AnyStr
```

```snapshot
error[UP046]: Generic class `MyStr` uses `Generic` subclass instead of type parameters
  --> src/mdtest_snippet.py:27:13
   |
27 | class MyStr(Generic[AnyStr]):
   |             ^^^^^^^^^^^^^^^
help: Use type parameters
   |
26 | # snapshot: non-pep695-generic-class
   - class MyStr(Generic[AnyStr]):
27 + class MyStr[AnyStr: (bytes, str)]:
28 |     s: AnyStr
   |
note: This is an unsafe fix and may change runtime behavior
```

Multiple type parameters and ordinary base classes are retained in their original order.

```py
# snapshot: non-pep695-generic-class
class MultipleGenerics(Generic[S, T, *Ts, P]):
    var: S
    typ: T
    tup: tuple[*Ts]
    pep: P
```

```snapshot
error[UP046]: Generic class `MultipleGenerics` uses `Generic` subclass instead of type parameters
  --> src/mdtest_snippet.py:30:24
   |
30 | class MultipleGenerics(Generic[S, T, *Ts, P]):
   |                        ^^^^^^^^^^^^^^^^^^^^^
help: Use type parameters
   |
29 | # snapshot: non-pep695-generic-class
   - class MultipleGenerics(Generic[S, T, *Ts, P]):
30 + class MultipleGenerics[S: (str, bytes), T: float, *Ts, **P]:
31 |     var: S
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: non-pep695-generic-class
class MultipleBaseClasses(list, Generic[T]):
    var: T
```

```snapshot
error[UP046]: Generic class `MultipleBaseClasses` uses `Generic` subclass instead of type parameters
  --> src/mdtest_snippet.py:36:33
   |
36 | class MultipleBaseClasses(list, Generic[T]):
   |                                 ^^^^^^^^^^
help: Use type parameters
   |
35 | # snapshot: non-pep695-generic-class
   - class MultipleBaseClasses(list, Generic[T]):
36 + class MultipleBaseClasses[T: float](list):
37 |     var: T
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
class Base1: ...


class Base2: ...


class Base3: ...
```

```py
# snapshot: non-pep695-generic-class
class MoreBaseClasses(Base1, Base2, Base3, Generic[T]):
    var: T
```

```snapshot
error[UP046]: Generic class `MoreBaseClasses` uses `Generic` subclass instead of type parameters
  --> src/mdtest_snippet.py:46:44
   |
46 | class MoreBaseClasses(Base1, Base2, Base3, Generic[T]):
   |                                            ^^^^^^^^^^
help: Use type parameters
   |
45 | # snapshot: non-pep695-generic-class
   - class MoreBaseClasses(Base1, Base2, Base3, Generic[T]):
46 + class MoreBaseClasses[T: float](Base1, Base2, Base3):
47 |     var: T
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: non-pep695-generic-class
class MultipleBaseAndGenerics(Base1, Base2, Base3, Generic[S, T, *Ts, P]):
    var: S
    typ: T
    tup: tuple[*Ts]
    pep: P
```

```snapshot
error[UP046]: Generic class `MultipleBaseAndGenerics` uses `Generic` subclass instead of type parameters
  --> src/mdtest_snippet.py:49:52
   |
49 | class MultipleBaseAndGenerics(Base1, Base2, Base3, Generic[S, T, *Ts, P]):
   |                                                    ^^^^^^^^^^^^^^^^^^^^^
help: Use type parameters
   |
48 | # snapshot: non-pep695-generic-class
   - class MultipleBaseAndGenerics(Base1, Base2, Base3, Generic[S, T, *Ts, P]):
49 + class MultipleBaseAndGenerics[S: (str, bytes), T: float, *Ts, **P](Base1, Base2, Base3):
50 |     var: S
   |
note: This is an unsafe fix and may change runtime behavior
```

Using an already generic base does not suppress the diagnostic. Ruff only offers the rewrite when `Generic` is the last base; it withholds the fix when `Generic` appears before or between other bases.

```py
# snapshot: non-pep695-generic-class
class A(Generic[T]): ...
```

```snapshot
error[UP046]: Generic class `A` uses `Generic` subclass instead of type parameters
  --> src/mdtest_snippet.py:55:9
   |
55 | class A(Generic[T]): ...
   |         ^^^^^^^^^^
help: Use type parameters
   |
54 | # snapshot: non-pep695-generic-class
   - class A(Generic[T]): ...
55 + class A[T: float]: ...
56 | # snapshot: non-pep695-generic-class
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: non-pep695-generic-class
class B(A[S], Generic[S]):
    var: S
```

```snapshot
error[UP046]: Generic class `B` uses `Generic` subclass instead of type parameters
  --> src/mdtest_snippet.py:57:15
   |
57 | class B(A[S], Generic[S]):
   |               ^^^^^^^^^^
help: Use type parameters
   |
56 | # snapshot: non-pep695-generic-class
   - class B(A[S], Generic[S]):
57 + class B[S: (str, bytes)](A[S]):
58 |     var: S
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: non-pep695-generic-class
class C(A[S], Generic[S, T]):
    var: tuple[S, T]
```

```snapshot
error[UP046]: Generic class `C` uses `Generic` subclass instead of type parameters
  --> src/mdtest_snippet.py:60:15
   |
60 | class C(A[S], Generic[S, T]):
   |               ^^^^^^^^^^^^^
help: Use type parameters
   |
59 | # snapshot: non-pep695-generic-class
   - class C(A[S], Generic[S, T]):
60 + class C[S: (str, bytes), T: float](A[S]):
61 |     var: tuple[S, T]
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: non-pep695-generic-class
class D(A[int], Generic[T]):
    var: T
```

```snapshot
error[UP046]: Generic class `D` uses `Generic` subclass instead of type parameters
  --> src/mdtest_snippet.py:63:17
   |
63 | class D(A[int], Generic[T]):
   |                 ^^^^^^^^^^
help: Use type parameters
   |
62 | # snapshot: non-pep695-generic-class
   - class D(A[int], Generic[T]):
63 + class D[T: float](A[int]):
64 |     var: T
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: non-pep695-generic-class
class NotLast(Generic[T], Base1):
    var: T
```

```snapshot
error[UP046]: Generic class `NotLast` uses `Generic` subclass instead of type parameters
  --> src/mdtest_snippet.py:66:15
   |
66 | class NotLast(Generic[T], Base1):
   |               ^^^^^^^^^^
help: Use type parameters
```

```py
# snapshot: non-pep695-generic-class
class Sandwich(Base1, Generic[T], Base2):
    var: T
```

```snapshot
error[UP046]: Generic class `Sandwich` uses `Generic` subclass instead of type parameters
  --> src/mdtest_snippet.py:69:23
   |
69 | class Sandwich(Base1, Generic[T], Base2):
   |                       ^^^^^^^^^^
help: Use type parameters
```

Although inheriting from `Generic` twice raises `TypeError` at runtime, Ruff still reports it.

```py
# snapshot: non-pep695-generic-class
class TooManyGenerics(Generic[T], Generic[S]):
    var: T
    var: S
```

```snapshot
error[UP046]: Generic class `TooManyGenerics` uses `Generic` subclass instead of type parameters
  --> src/mdtest_snippet.py:72:23
   |
72 | class TooManyGenerics(Generic[T], Generic[S]):
   |                       ^^^^^^^^^^
help: Use type parameters
```

Duplicate type variables, methods without a `Generic` base, and methods using a mixture of class-scoped and module-scoped type variables are left unchanged.

```py
class D(Generic[T, T]):  # duplicate generic variable, runtime error
    pass
```

```py
class NotGeneric:
    # -> generic_method[T: float](t: T)
    def generic_method(t: T) -> T:
        return t
```

```py
class MixedGenerics[U]:
    def more_generic(u: U, t: T) -> tuple[U, T]:
        return (u, t)
```

Nested classes are not rewritten.

```py
class Outer:
    class Inner(Generic[T]):
        var: T
```

A sole unpacked constraint needs a trailing comma in the new constraint tuple; mixed constraints retain both forms.

```py
constraints = (int, str)
U = TypeVar("U", *constraints)


# snapshot: non-pep695-generic-class
class StarredConstraints(Generic[U]):
    var: U
```

```snapshot
error[UP046]: Generic class `StarredConstraints` uses `Generic` subclass instead of type parameters
  --> src/mdtest_snippet.py:92:26
   |
92 | class StarredConstraints(Generic[U]):
   |                          ^^^^^^^^^^
help: Use type parameters
   |
91 | # snapshot: non-pep695-generic-class
   - class StarredConstraints(Generic[U]):
92 + class StarredConstraints[U: (*constraints,)]:
93 |     var: U
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
V = TypeVar("V", bool, *constraints)


# snapshot: non-pep695-generic-class
class MixedConstraints(Generic[V]):
    var: V
```

```snapshot
error[UP046]: Generic class `MixedConstraints` uses `Generic` subclass instead of type parameters
  --> src/mdtest_snippet.py:98:24
   |
98 | class MixedConstraints(Generic[V]):
   |                        ^^^^^^^^^^
help: Use type parameters
   |
97 | # snapshot: non-pep695-generic-class
   - class MixedConstraints(Generic[V]):
98 + class MixedConstraints[V: (bool, *constraints)]:
99 |     var: V
   |
note: This is an unsafe fix and may change runtime behavior
```

## Stable and preview behavior

Stable mode accepts legacy generic syntax for a type variable with a default; preview reports it.

```py
from typing import Generic, TypeVar

T = TypeVar("T", default=int)


class Example(Generic[T]): ...  # error(preview): [non-pep695-generic-class]
```

## Type variables with defaults in preview

```toml
target-version = "py315"
lint.select = ["UP046"]
lint.preview = true
```

```py
from typing import Any, Generic, TypeVar
```

Preview additionally rewrites type variables with defaults, with or without a bound.

```py
V = TypeVar("V", default=Any, bound=str)


# snapshot: non-pep695-generic-class
class DefaultTypeVar(Generic[V]):  # -> [V: str = Any]
    var: V
```

```snapshot
error[UP046]: Generic class `DefaultTypeVar` uses `Generic` subclass instead of type parameters
 --> src/mdtest_snippet.py:6:22
  |
6 | class DefaultTypeVar(Generic[V]):  # -> [V: str = Any]
  |                      ^^^^^^^^^^
help: Use type parameters
  |
5 | # snapshot: non-pep695-generic-class
  - class DefaultTypeVar(Generic[V]):  # -> [V: str = Any]
6 + class DefaultTypeVar[V: str = Any]:  # -> [V: str = Any]
7 |     var: V
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
W = TypeVar("W", default=int)


# snapshot: non-pep695-generic-class
class DefaultOnlyTypeVar(Generic[W]):  # -> [W = int]
    var: W
```

```snapshot
error[UP046]: Generic class `DefaultOnlyTypeVar` uses `Generic` subclass instead of type parameters
  --> src/mdtest_snippet.py:12:26
   |
12 | class DefaultOnlyTypeVar(Generic[W]):  # -> [W = int]
   |                          ^^^^^^^^^^
help: Use type parameters
   |
11 | # snapshot: non-pep695-generic-class
   - class DefaultOnlyTypeVar(Generic[W]):  # -> [W = int]
12 + class DefaultOnlyTypeVar[W = int]:  # -> [W = int]
13 |     var: W
   |
note: This is an unsafe fix and may change runtime behavior
```

## Backported type variable defaults on Python 3.12

Python 3.12 can use a default through `typing_extensions.TypeVar`, but its type parameter syntax
cannot express that default. Ruff leaves these generic classes unchanged, including a class with
an explicit metaclass.

```toml
target-version = "py312"
lint.select = ["UP046"]
lint.preview = true
```

```py
from typing import Generic
from typing_extensions import TypeVar

T = TypeVar("T", default=str)


class DefaultTypeVar(Generic[T]):
    var: T


class KeywordArguments(Generic[T], metaclass=type):
    var: T
```

## Shadowed builtin

Replacing `AnyStr` requires the builtin `str` and `bytes` constraints. If `str` is shadowed, Ruff reports the class without offering a fix.

```py
from typing import AnyStr, Generic

str = "string"


# snapshot: non-pep695-generic-class
class BadStr(Generic[AnyStr]):
    var: AnyStr
```

```snapshot
error[UP046]: Generic class `BadStr` uses `Generic` subclass instead of type parameters
 --> src/mdtest_snippet.py:7:14
  |
7 | class BadStr(Generic[AnyStr]):
  |              ^^^^^^^^^^^^^^^
help: Use type parameters
```
