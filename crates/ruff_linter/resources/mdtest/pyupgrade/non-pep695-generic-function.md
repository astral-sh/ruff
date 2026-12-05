# `non-pep695-generic-function` (`UP047`)

```toml
target-version = "py315"
lint.select = ["UP047"]
```

## Generic functions

A function using standalone type variables can declare its type parameters directly. The unsafe fix preserves bounds, constraints, variadic parameters, and comments in the function signature.

```py
from collections.abc import Callable
from typing import Any, AnyStr, ParamSpec, TypeVar, TypeVarTuple

from somewhere import Something

S = TypeVar("S", str, bytes)  # constrained type variable
T = TypeVar("T", bound=float)
Ts = TypeVarTuple("Ts")
P = ParamSpec("P")
```

```py
# snapshot: non-pep695-generic-function
def f(t: T) -> T:
    return t
```

```snapshot
error[UP047]: Generic function `f` should use type parameters
  --> src/mdtest_snippet.py:11:5
   |
11 | def f(t: T) -> T:
   |     ^^^^^^^
help: Use type parameters
   |
10 | # snapshot: non-pep695-generic-function
   - def f(t: T) -> T:
11 + def f[T: float](t: T) -> T:
12 |     return t
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: non-pep695-generic-function
def g(ts: tuple[*Ts]) -> tuple[*Ts]:
    return ts
```

```snapshot
error[UP047]: Generic function `g` should use type parameters
  --> src/mdtest_snippet.py:14:5
   |
14 | def g(ts: tuple[*Ts]) -> tuple[*Ts]:
   |     ^^^^^^^^^^^^^^^^^
help: Use type parameters
   |
13 | # snapshot: non-pep695-generic-function
   - def g(ts: tuple[*Ts]) -> tuple[*Ts]:
14 + def g[*Ts](ts: tuple[*Ts]) -> tuple[*Ts]:
15 |     return ts
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: non-pep695-generic-function
def h(
    p: Callable[P, T],
    # Comment in the middle of a parameter list should be preserved
    another_param,
    and_another,
) -> Callable[P, T]:
    return p
```

```snapshot
error[UP047]: Generic function `h` should use type parameters
  --> src/mdtest_snippet.py:17:5
   |
17 |   def h(
   |  _____^
18 | |     p: Callable[P, T],
19 | |     # Comment in the middle of a parameter list should be preserved
20 | |     another_param,
21 | |     and_another,
22 | | ) -> Callable[P, T]:
   | |_^
help: Use type parameters
   |
16 | # snapshot: non-pep695-generic-function
   - def h(
17 + def h[**P, T: float](
18 |     p: Callable[P, T],
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: non-pep695-generic-function
def i(s: S) -> S:
    return s
```

```snapshot
error[UP047]: Generic function `i` should use type parameters
  --> src/mdtest_snippet.py:25:5
   |
25 | def i(s: S) -> S:
   |     ^^^^^^^
help: Use type parameters
   |
24 | # snapshot: non-pep695-generic-function
   - def i(s: S) -> S:
25 + def i[S: (str, bytes)](s: S) -> S:
26 |     return s
   |
note: This is an unsafe fix and may change runtime behavior
```

An imported annotation may itself be an unresolved type variable. Ruff still offers the unsafe partial rewrite, which can leave a mixture of old and new generic syntax.

```py
# snapshot: non-pep695-generic-function
def broken_fix(okay: T, bad: Something) -> tuple[T, Something]:
    return (okay, bad)
```

```snapshot
error[UP047]: Generic function `broken_fix` should use type parameters
  --> src/mdtest_snippet.py:28:5
   |
28 | def broken_fix(okay: T, bad: Something) -> tuple[T, Something]:
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use type parameters
   |
27 | # snapshot: non-pep695-generic-function
   - def broken_fix(okay: T, bad: Something) -> tuple[T, Something]:
28 + def broken_fix[T: float](okay: T, bad: Something) -> tuple[T, Something]:
29 |     return (okay, bad)
   |
note: This is an unsafe fix and may change runtime behavior
```

`AnyStr` has known `bytes` and `str` constraints.

```py
# snapshot: non-pep695-generic-function
def any_str_param(s: AnyStr) -> AnyStr:
    return s
```

```snapshot
error[UP047]: Generic function `any_str_param` should use type parameters
  --> src/mdtest_snippet.py:31:5
   |
31 | def any_str_param(s: AnyStr) -> AnyStr:
   |     ^^^^^^^^^^^^^^^^^^^^^^^^
help: Use type parameters
   |
30 | # snapshot: non-pep695-generic-function
   - def any_str_param(s: AnyStr) -> AnyStr:
31 + def any_str_param[AnyStr: (bytes, str)](s: AnyStr) -> AnyStr:
32 |     return s
   |
note: This is an unsafe fix and may change runtime behavior
```

A type variable used in multiple parameter annotations is declared only once.

```py
# snapshot: non-pep695-generic-function
def multi_param(t: list[T], c: Callable[[T], None]) -> T:
    c(t[0])
    return t[1]
```

```snapshot
error[UP047]: Generic function `multi_param` should use type parameters
  --> src/mdtest_snippet.py:34:5
   |
34 | def multi_param(t: list[T], c: Callable[[T], None]) -> T:
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use type parameters
   |
33 | # snapshot: non-pep695-generic-function
   - def multi_param(t: list[T], c: Callable[[T], None]) -> T:
34 + def multi_param[T: float](t: list[T], c: Callable[[T], None]) -> T:
35 |     c(t[0])
   |
note: This is an unsafe fix and may change runtime behavior
```

Nested functions are left unchanged.

```py
def outer():
    def inner(t: T) -> T:
        return t
```

A sole unpacked constraint retains a trailing comma in the new constraint tuple.

```py
constraints = (int, str)
U = TypeVar("U", *constraints)


# snapshot: non-pep695-generic-function
def starred_constraints(var: U) -> U:
    return var
```

```snapshot
error[UP047]: Generic function `starred_constraints` should use type parameters
  --> src/mdtest_snippet.py:45:5
   |
45 | def starred_constraints(var: U) -> U:
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use type parameters
   |
44 | # snapshot: non-pep695-generic-function
   - def starred_constraints(var: U) -> U:
45 + def starred_constraints[U: (*constraints,)](var: U) -> U:
46 |     return var
   |
note: This is an unsafe fix and may change runtime behavior
```

## Type variables with defaults

```toml
target-version = "py315"
lint.select = ["UP047"]
```

```py
from typing import Any, TypeVar
```

Stable accepts a type variable with a default; preview offers the rewrite.

```py
V = TypeVar("V", default=Any, bound=str)


# snapshot(preview): non-pep695-generic-function
def default_var(v: V) -> V:
    return v
```

```snapshot
error[UP047]: Generic function `default_var` should use type parameters
 --> src/mdtest_snippet.py:6:5
  |
6 | def default_var(v: V) -> V:
  |     ^^^^^^^^^^^^^^^^^
help: Use type parameters
  |
5 | # snapshot(preview): non-pep695-generic-function
  - def default_var(v: V) -> V:
6 + def default_var[V: str = Any](v: V) -> V:
7 |     return v
  |
note: This is an unsafe fix and may change runtime behavior
```

## Backported type variable defaults on Python 3.12

A default provided by `typing_extensions.TypeVar` cannot be expressed in Python 3.12 type
parameter syntax, so Ruff leaves this generic function unchanged even in preview.

```toml
target-version = "py312"
lint.select = ["UP047"]
lint.preview = true
```

```py
from typing_extensions import TypeVar

T = TypeVar("T", default=int)


def default_var(var: T) -> T:
    return var
```
