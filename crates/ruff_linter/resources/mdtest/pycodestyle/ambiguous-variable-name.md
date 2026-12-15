# `ambiguous-variable-name` (`E741`)

```toml
target-version = "py315"
lint.select = ["E741"]
```

## Assignments

Assignments, annotations, destructuring targets, and chained targets reject the names `l`, `I`, and `O`. Lowercase `o` and `i` are accepted.

```py
# snapshot: ambiguous-variable-name
l = 0
```

```snapshot
error[E741]: Ambiguous variable name: `l`
 --> src/mdtest_snippet.py:2:1
  |
2 | l = 0
  | ^
```

```py
# error: 1 [ambiguous-variable-name] "Ambiguous variable name: `I`"
I = 0
# error: 1 [ambiguous-variable-name] "Ambiguous variable name: `O`"
O = 0
# error: 1 [ambiguous-variable-name] "Ambiguous variable name: `l`"
l: int = 0

# error: 4 [ambiguous-variable-name] "Ambiguous variable name: `l`"
a, l = 0, 1
# error: 5 [ambiguous-variable-name] "Ambiguous variable name: `l`"
[a, l] = 0, 1
# error: 5 [ambiguous-variable-name] "Ambiguous variable name: `l`"
a, *l = 0, 1, 2
# error: 5 [ambiguous-variable-name] "Ambiguous variable name: `l`"
a = l = 0

o = 0
i = 0
```

## Loop targets

Loop targets are checked independently of the iterable.

```py
# error: 5 [ambiguous-variable-name] "Ambiguous variable name: `l`"
for l in range(3):
    pass


# error: 8 [ambiguous-variable-name] "Ambiguous variable name: `l`"
for a, l in zip(range(3), range(3)):
    pass
```

## Global and nonlocal bindings

Declarations and assignments are checked within their original scopes.

```py
def f1():
    # error: 12 [ambiguous-variable-name] "Ambiguous variable name: `l`"
    global l
    # error: 5 [ambiguous-variable-name] "Ambiguous variable name: `l`"
    l = 0


def f2():
    # error: 5 [ambiguous-variable-name] "Ambiguous variable name: `l`"
    l = 0

    def f3():
        # error: 18 [ambiguous-variable-name] "Ambiguous variable name: `l`"
        nonlocal l
        # error: 9 [ambiguous-variable-name] "Ambiguous variable name: `l`"
        l = 1

    f3()
    return l
```

## Parameters

Positional-only, keyword-only, variadic positional, and variadic keyword parameters are checked.

```py
# snapshot: ambiguous-variable-name
# error: 14 [ambiguous-variable-name] "Ambiguous variable name: `I`"
def f4(l, /, I):
    return l, I, O
```

```snapshot
error[E741]: Ambiguous variable name: `l`
 --> src/mdtest_snippet.py:3:8
  |
3 | def f4(l, /, I):
  |        ^
```

```py
# error: 8 [ambiguous-variable-name] "Ambiguous variable name: `l`"
# error: 16 [ambiguous-variable-name] "Ambiguous variable name: `I`"
def f5(l=0, *, I=1):
    return l, I


# error: 9 [ambiguous-variable-name] "Ambiguous variable name: `l`"
# error: 14 [ambiguous-variable-name] "Ambiguous variable name: `I`"
def f6(*l, **I):
    return l, I
```

## Context managers

Names bound by a context manager are also checked.

```py
from contextlib import contextmanager


@contextmanager
def ctx1():
    yield 0


# error: 16 [ambiguous-variable-name] "Ambiguous variable name: `l`"
with ctx1() as l:
    pass


@contextmanager
def ctx2():
    yield 0, 1


# error: 20 [ambiguous-variable-name] "Ambiguous variable name: `l`"
with ctx2() as (a, l):
    pass
```

## Exception and assignment-expression targets

The check includes exception targets and assignment expressions.

```py
try:
    pass
# error: 22 [ambiguous-variable-name] "Ambiguous variable name: `l`"
except ValueError as l:
    pass

# error: 5 [ambiguous-variable-name] "Ambiguous variable name: `l`"
if (l := 5) > 0:
    pass
```
