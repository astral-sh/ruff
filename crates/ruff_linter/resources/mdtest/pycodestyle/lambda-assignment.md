# `lambda-assignment` (`E731`)

```toml
target-version = "py315"
lint.select = ["E731"]
```

## Lambda assignments in functions

Assigning a lambda directly to a name is reported. The unsafe fix rewrites the assignment as a
function definition, which changes the callable’s observable name.

```py
def scope():
    # snapshot: lambda-assignment
    f = lambda x: 2 * x
```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
 --> src/mdtest_snippet.py:3:5
  |
3 |     f = lambda x: 2 * x
  |     ^^^^^^^^^^^^^^^^^^^
help: Rewrite `f` as a `def`
  |
2 |     # snapshot: lambda-assignment
  -     f = lambda x: 2 * x
3 +     def f(x):
4 +         return 2 * x
5 | def scope():
  |
note: This is an unsafe fix and may change runtime behavior
```

Nested assignments retain their indentation and parameters.

```py
def scope():
    while False:
        # snapshot: lambda-assignment
        this = lambda y, z: 2 * x
```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
 --> src/mdtest_snippet.py:7:9
  |
7 |         this = lambda y, z: 2 * x
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite `this` as a `def`
  |
6 |         # snapshot: lambda-assignment
  -         this = lambda y, z: 2 * x
7 +         def this(y, z):
8 +             return 2 * x
9 | def scope():
  |
note: This is an unsafe fix and may change runtime behavior
```

`yield` and `yield from` expressions in the lambda body remain parenthesized in the generated return.

```py
def scope():
    # snapshot: lambda-assignment
    f = lambda: (yield 1)
```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
  --> src/mdtest_snippet.py:10:5
   |
10 |     f = lambda: (yield 1)
   |     ^^^^^^^^^^^^^^^^^^^^^
help: Rewrite `f` as a `def`
   |
9  |     # snapshot: lambda-assignment
   -     f = lambda: (yield 1)
10 +     def f():
11 +         return (yield 1)
12 | def scope():
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def scope():
    # snapshot: lambda-assignment
    f = lambda: (yield from g())
```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
  --> src/mdtest_snippet.py:13:5
   |
13 |     f = lambda: (yield from g())
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite `f` as a `def`
   |
12 |     # snapshot: lambda-assignment
   -     f = lambda: (yield from g())
13 +     def f():
14 +         return (yield from g())
   |
note: This is an unsafe fix and may change runtime behavior
```

## Other uses of lambdas

Attribute and subscript assignment, passing a lambda to a call, assigning it to several targets, and
a standalone lambda expression are not reported.

```py
def scope():
    # OK
    f = object()
    f.method = lambda: "Method"


def scope():
    # OK
    f = {}
    f["a"] = lambda x: x**2


def scope():
    # OK
    f = []
    f.append(lambda x: x**2)


def scope():
    # OK
    f = g = lambda x: x**2


def scope():
    # OK
    lambda: "no-op"
```

## Class attributes and annotated fields

An unannotated class attribute is reported. An annotated class field can intentionally use a lambda
as a default value and is accepted, including a dataclass field.

```py
class Scope:
    # snapshot: lambda-assignment
    f = lambda x: 2 * x
```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
 --> src/mdtest_snippet.py:3:5
  |
3 |     f = lambda x: 2 * x
  |     ^^^^^^^^^^^^^^^^^^^
help: Rewrite `f` as a `def`
  |
2 |     # snapshot: lambda-assignment
  -     f = lambda x: 2 * x
3 +     def f(x):
4 +         return 2 * x
5 | class Scope:
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
class Scope:
    from typing import Callable

    # OK
    f: Callable[[int], int] = lambda x: 2 * x
```

```py
from dataclasses import dataclass
from typing import Callable


@dataclass
class FilterDataclass:
    # OK
    filter: Callable[[str], bool] = lambda _: True
```

## Previously annotated local variables

When a local variable already has an annotation, rewriting its later assignment as a function may
break type checking. Ruff shows the suggested rewrite for manual review instead of offering an
automatically applicable fix.

```py
def scope():
    from typing import Callable

    x: Callable[[int], int]
    if True:
        # snapshot: lambda-assignment
        x = lambda: 1
    else:
        # snapshot: lambda-assignment
        x = lambda: 2
    return x
```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
 --> src/mdtest_snippet.py:7:9
  |
7 |         x = lambda: 1
  |         ^^^^^^^^^^^^^
help: Rewrite `x` as a `def`
  |
6 |         # snapshot: lambda-assignment
  -         x = lambda: 1
7 +         def x():
8 +             return 1
9 |     else:
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[E731]: Do not assign a `lambda` expression, use a `def`
  --> src/mdtest_snippet.py:10:9
   |
10 |         x = lambda: 2
   |         ^^^^^^^^^^^^^
help: Rewrite `x` as a `def`
   |
9  |         # snapshot: lambda-assignment
   -         x = lambda: 2
10 +         def x():
11 +             return 2
12 |     return x
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

## Callable annotations

The fix carries compatible `Callable` parameter and return annotations into the generated function.
A `ParamSpec` cannot be used as the parameter annotation list of the generated function.

```py
def scope():

    from typing import Callable, ParamSpec

    # ParamSpec cannot be used in this context, so do not preserve the annotation.
    P = ParamSpec("P")
    # snapshot: lambda-assignment
    f: Callable[P, int] = lambda *args: len(args)
```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
 --> src/mdtest_snippet.py:8:5
  |
8 |     f: Callable[P, int] = lambda *args: len(args)
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite `f` as a `def`
   |
7  |     # snapshot: lambda-assignment
   -     f: Callable[P, int] = lambda *args: len(args)
8  +     def f(*args) -> int:
9  +         return len(args)
10 | def scope():
   |
note: This is an unsafe fix and may change runtime behavior
```

An empty argument list and an ellipsis preserve the return annotation without annotating
parameters.

```py
def scope():

    from typing import Callable

    # snapshot: lambda-assignment
    f: Callable[[], None] = lambda: None
```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
  --> src/mdtest_snippet.py:14:5
   |
14 |     f: Callable[[], None] = lambda: None
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite `f` as a `def`
   |
13 |     # snapshot: lambda-assignment
   -     f: Callable[[], None] = lambda: None
14 +     def f() -> None:
15 +         return None
16 | def scope():
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def scope():

    from typing import Callable

    # snapshot: lambda-assignment
    f: Callable[..., None] = lambda a, b: None
```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
  --> src/mdtest_snippet.py:20:5
   |
20 |     f: Callable[..., None] = lambda a, b: None
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite `f` as a `def`
   |
19 |     # snapshot: lambda-assignment
   -     f: Callable[..., None] = lambda a, b: None
20 +     def f(a, b) -> None:
21 +         return None
22 | def scope():
   |
note: This is an unsafe fix and may change runtime behavior
```

Concrete argument types are copied to the corresponding parameters.

```py
def scope():

    from typing import Callable

    # snapshot: lambda-assignment
    f: Callable[[int], int] = lambda x: 2 * x
```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
  --> src/mdtest_snippet.py:26:5
   |
26 |     f: Callable[[int], int] = lambda x: 2 * x
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite `f` as a `def`
   |
25 |     # snapshot: lambda-assignment
   -     f: Callable[[int], int] = lambda x: 2 * x
26 +     def f(x: int) -> int:
27 +         return 2 * x
28 | def scope():
   |
note: This is an unsafe fix and may change runtime behavior
```

`collections.abc.Callable` is recognized as well, including tuple returns and positional-only
parameters.

```py
def scope():

    from collections.abc import Callable

    # snapshot: lambda-assignment
    f: Callable[[str, int], str] = lambda a, b: a * b
```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
  --> src/mdtest_snippet.py:32:5
   |
32 |     f: Callable[[str, int], str] = lambda a, b: a * b
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite `f` as a `def`
   |
31 |     # snapshot: lambda-assignment
   -     f: Callable[[str, int], str] = lambda a, b: a * b
32 +     def f(a: str, b: int) -> str:
33 +         return a * b
34 | def scope():
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def scope():

    from collections.abc import Callable

    # snapshot: lambda-assignment
    f: Callable[[str, int], tuple[str, int]] = lambda a, b: (a, b)
```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
  --> src/mdtest_snippet.py:38:5
   |
38 |     f: Callable[[str, int], tuple[str, int]] = lambda a, b: (a, b)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite `f` as a `def`
   |
37 |     # snapshot: lambda-assignment
   -     f: Callable[[str, int], tuple[str, int]] = lambda a, b: (a, b)
38 +     def f(a: str, b: int) -> tuple[str, int]:
39 +         return (a, b)
40 | def scope():
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def scope():

    from collections.abc import Callable

    # snapshot: lambda-assignment
    f: Callable[[str, int, list[str]], list[str]] = lambda a, b, /, c: [*c, a * b]
```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
  --> src/mdtest_snippet.py:44:5
   |
44 |     f: Callable[[str, int, list[str]], list[str]] = lambda a, b, /, c: [*c, a * b]
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite `f` as a `def`
   |
43 |     # snapshot: lambda-assignment
   -     f: Callable[[str, int, list[str]], list[str]] = lambda a, b, /, c: [*c, a * b]
44 +     def f(a: str, b: int, /, c: list[str]) -> list[str]:
45 +         return [*c, a * b]
46 | def scope():
   |
note: This is an unsafe fix and may change runtime behavior
```

The same return annotation is preserved for both a `ParamSpec` and an ellipsis
([#20097](https://github.com/astral-sh/ruff/issues/20097)).

```py
def scope():
    from collections.abc import Callable
    from typing import ParamSpec

    P = ParamSpec("P")
    # snapshot: lambda-assignment
    f1: Callable[P, str] = lambda x: str(x)
    # snapshot: lambda-assignment
    f2: Callable[..., str] = lambda x: str(x)
```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
  --> src/mdtest_snippet.py:51:5
   |
51 |     f1: Callable[P, str] = lambda x: str(x)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite `f1` as a `def`
   |
50 |     # snapshot: lambda-assignment
   -     f1: Callable[P, str] = lambda x: str(x)
51 +     def f1(x) -> str:
52 +         return str(x)
53 |     # snapshot: lambda-assignment
   |
note: This is an unsafe fix and may change runtime behavior


error[E731]: Do not assign a `lambda` expression, use a `def`
  --> src/mdtest_snippet.py:53:5
   |
53 |     f2: Callable[..., str] = lambda x: str(x)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite `f2` as a `def`
   |
52 |     # snapshot: lambda-assignment
   -     f2: Callable[..., str] = lambda x: str(x)
53 +     def f2(x) -> str:
54 +         return str(x)
   |
note: This is an unsafe fix and may change runtime behavior
```

## Parenthesized class attributes

Parentheses around a class attribute’s lambda are reflected in the generated return expression,
including when the body contains arithmetic.

<!-- fmt:off -->

```py
class TemperatureScales(Enum):
    # snapshot: lambda-assignment
    CELSIUS = (lambda deg_c: deg_c)
    # snapshot: lambda-assignment
    FAHRENHEIT = (lambda deg_c: deg_c * 9 / 5 + 32)

```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
 --> src/mdtest_snippet.py:3:5
  |
3 |     CELSIUS = (lambda deg_c: deg_c)
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite `CELSIUS` as a `def`
  |
2 |     # snapshot: lambda-assignment
  -     CELSIUS = (lambda deg_c: deg_c)
3 +     def CELSIUS(deg_c):
4 +         return (deg_c)
5 |     # snapshot: lambda-assignment
  |
note: This is an unsafe fix and may change runtime behavior


error[E731]: Do not assign a `lambda` expression, use a `def`
 --> src/mdtest_snippet.py:5:5
  |
5 |     FAHRENHEIT = (lambda deg_c: deg_c * 9 / 5 + 32)
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite `FAHRENHEIT` as a `def`
  |
4 |     # snapshot: lambda-assignment
  -     FAHRENHEIT = (lambda deg_c: deg_c * 9 / 5 + 32)
5 +     def FAHRENHEIT(deg_c):
6 +         return (deg_c * 9 / 5 + 32)
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Multiline and formatted lambda bodies

The fix preserves a tuple containing an assignment expression
([#7141](https://github.com/astral-sh/ruff/issues/7141)).

<!-- fmt:off -->

```py
def scope():

    # snapshot: lambda-assignment
    f = lambda: (
        i := 1,
    )

```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
 --> src/mdtest_snippet.py:4:5
  |
4 | /     f = lambda: (
5 | |         i := 1,
6 | |     )
  | |_____^
help: Rewrite `f` as a `def`
  |
3 |     # snapshot: lambda-assignment
  -     f = lambda: (
  -         i := 1,
  -     )
4 +     def f():
5 +         return (
6 +             i := 1,
7 +         )
8 |
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A multiline string retains its original indentation
([#7720](https://github.com/astral-sh/ruff/issues/7720)), and numeric separator spelling is retained
([#10277](https://github.com/astral-sh/ruff/issues/10277)).

<!-- fmt:off -->

```py
# snapshot: lambda-assignment
x = lambda: """
        a
    b
"""

```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
  --> src/mdtest_snippet.py:9:1
   |
 9 | / x = lambda: """
10 | |         a
11 | |     b
12 | | """
   | |___^
help: Rewrite `x` as a `def`
   |
8  | # snapshot: lambda-assignment
   - x = lambda: """
9  + def x():
10 +     return """
11 |         a
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: lambda-assignment
at_least_one_million = lambda _: _ >= 1_000_000
```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
  --> src/mdtest_snippet.py:15:1
   |
15 | at_least_one_million = lambda _: _ >= 1_000_000
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite `at_least_one_million` as a `def`
   |
14 | # snapshot: lambda-assignment
   - at_least_one_million = lambda _: _ >= 1_000_000
15 + def at_least_one_million(_):
16 +     return _ >= 1_000_000
17 | # snapshot: lambda-assignment
   |
note: This is an unsafe fix and may change runtime behavior
```

Comments inside parentheses remain in the generated return expression, including when that
expression is an assignment expression.

```py
# snapshot: lambda-assignment
x = lambda: (
    # comment
    5 + 10
)
```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
  --> src/mdtest_snippet.py:17:1
   |
17 | / x = lambda: (
18 | |     # comment
19 | |     5 + 10
20 | | )
   | |_^
help: Rewrite `x` as a `def`
   |
16 | # snapshot: lambda-assignment
   - x = lambda: (
17 + def x():
18 +     return (
19 |     # comment
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: lambda-assignment
x = lambda: (
    # comment
    y := 10
)
```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
  --> src/mdtest_snippet.py:22:1
   |
22 | / x = lambda: (
23 | |     # comment
24 | |     y := 10
25 | | )
   | |_^
help: Rewrite `x` as a `def`
   |
21 | # snapshot: lambda-assignment
   - x = lambda: (
22 + def x():
23 +     return (
24 |     # comment
   |
note: This is an unsafe fix and may change runtime behavior
```

## Escaped f-strings in multiline lambdas

The suggested function preserves the f-string escape and the original multiline expression layout ([#18475](https://github.com/astral-sh/ruff/issues/18475)).

<!-- fmt:off -->

```py
# snapshot: lambda-assignment
foo_tooltip = (
    lambda x, data: f"\nfoo: {data['foo'][int(x)]}"
    if data["foo"] is not None
    else ""
)
```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
 --> src/mdtest_snippet.py:2:1
  |
2 | / foo_tooltip = (
3 | |     lambda x, data: f"\nfoo: {data['foo'][int(x)]}"
4 | |     if data["foo"] is not None
5 | |     else ""
6 | | )
  | |_^
help: Rewrite `foo_tooltip` as a `def`
  |
1 | # snapshot: lambda-assignment
  - foo_tooltip = (
  -     lambda x, data: f"\nfoo: {data['foo'][int(x)]}"
2 + def foo_tooltip(x, data):
3 +     return (f"\nfoo: {data['foo'][int(x)]}"
4 |     if data["foo"] is not None
  -     else ""
  - )
5 +     else "")
6 | # snapshot: lambda-assignment
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: lambda-assignment
foo_tooltip = (
    lambda x, data: f"\nfoo: {data['foo'][int(x)]}" +
    more

)
```

```snapshot
error[E731]: Do not assign a `lambda` expression, use a `def`
  --> src/mdtest_snippet.py:8:1
   |
 8 | / foo_tooltip = (
 9 | |     lambda x, data: f"\nfoo: {data['foo'][int(x)]}" +
10 | |     more
11 | |
12 | | )
   | |_^
help: Rewrite `foo_tooltip` as a `def`
   |
7  | # snapshot: lambda-assignment
   - foo_tooltip = (
   -     lambda x, data: f"\nfoo: {data['foo'][int(x)]}" +
   -     more
   -
   - )
8  + def foo_tooltip(x, data):
9  +     return (f"\nfoo: {data['foo'][int(x)]}" +
10 +     more)
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
