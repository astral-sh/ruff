# `unnecessary-else-after-raise` (`RET506`)

```toml
target-version = "py315"
lint.select = ["RET506"]
```

## Redundant branches

An `if` branch ending in `raise` makes the following `elif` redundant; the fix changes it to `if`.

```py
def foo2(x, y, w, z):
    if x:
        a = 1
        raise Exception(y)
    # snapshot: unnecessary-else-after-raise
    elif z:
        b = 2
        raise Exception(w)
    else:
        c = 3
        raise Exception(z)
```

```snapshot
error[RET506]: Unnecessary `elif` after `raise` statement
 --> src/mdtest_snippet.py:6:5
  |
6 |     elif z:
  |     ^^^^
help: Remove unnecessary `elif`
  |
5 |     # snapshot: unnecessary-else-after-raise
  -     elif z:
6 +     if z:
7 |         b = 2
  |
```

A nested conditional before the `raise` does not change that fix.

```py
def foo5(x, y, z):
    if x:
        if y:
            a = 4
        else:
            b = 2
        raise Exception(x)
    # snapshot: unnecessary-else-after-raise
    elif z:
        raise Exception(y)
    else:
        c = 3
    raise Exception(z)
```

```snapshot
error[RET506]: Unnecessary `elif` after `raise` statement
  --> src/mdtest_snippet.py:20:5
   |
20 |     elif z:
   |     ^^^^
help: Remove unnecessary `elif`
   |
19 |     # snapshot: unnecessary-else-after-raise
   -     elif z:
20 +     if z:
21 |         raise Exception(y)
   |
```

An `else` after a `raise` can instead be removed and its body dedented.

```py
def foo1(x, y, z):
    if x:
        a = 1
        raise Exception(y)
    # snapshot: unnecessary-else-after-raise
    else:
        b = 2
        raise Exception(z)
```

```snapshot
error[RET506]: Unnecessary `else` after `raise` statement
  --> src/mdtest_snippet.py:30:5
   |
30 |     else:
   |     ^^^^
help: Remove unnecessary `else`
   |
29 |     # snapshot: unnecessary-else-after-raise
   -     else:
   -         b = 2
   -         raise Exception(z)
30 +     b = 2
31 +     raise Exception(z)
32 | def foo3(x, y, z):
   |
```

The same removal works within a nested branch.

```py
def foo3(x, y, z):
    if x:
        a = 1
        if y:
            b = 2
            raise Exception(y)
        # snapshot: unnecessary-else-after-raise
        else:
            c = 3
            raise Exception(x)
    else:
        d = 4
        raise Exception(z)
```

```snapshot
error[RET506]: Unnecessary `else` after `raise` statement
  --> src/mdtest_snippet.py:40:9
   |
40 |         else:
   |         ^^^^
help: Remove unnecessary `else`
   |
39 |         # snapshot: unnecessary-else-after-raise
   -         else:
   -             c = 3
   -             raise Exception(x)
40 +         c = 3
41 +         raise Exception(x)
42 |     else:
   |
```

An `else` can be removed when control continues after the conditional.

```py
def foo4(x, y):
    if x:
        if y:
            a = 4
        else:
            b = 2
        raise Exception(x)
    # snapshot: unnecessary-else-after-raise
    else:
        c = 3
    raise Exception(y)
```

```snapshot
error[RET506]: Unnecessary `else` after `raise` statement
  --> src/mdtest_snippet.py:54:5
   |
54 |     else:
   |     ^^^^
help: Remove unnecessary `else`
   |
53 |     # snapshot: unnecessary-else-after-raise
   -     else:
   -         c = 3
54 +     c = 3
55 |     raise Exception(y)
   |
```

A nested `else` is removed without changing its enclosing `else`.

```py
def foo6(x, y):
    if x:
        if y:
            a = 4
            raise Exception(x)
        # snapshot: unnecessary-else-after-raise
        else:
            b = 2
    else:
        c = 3
    raise Exception(y)
```

```snapshot
error[RET506]: Unnecessary `else` after `raise` statement
  --> src/mdtest_snippet.py:63:9
   |
63 |         else:
   |         ^^^^
help: Remove unnecessary `else`
   |
62 |         # snapshot: unnecessary-else-after-raise
   -         else:
   -             b = 2
63 +         b = 2
64 |     else:
   |
```

The body can contain a `try` statement.

```py
def bar4(x):
    if x:
        raise Exception(True)
    # snapshot: unnecessary-else-after-raise
    else:
        try:
            raise Exception(False)
        except ValueError:
            raise Exception(None)
```

```snapshot
error[RET506]: Unnecessary `else` after `raise` statement
  --> src/mdtest_snippet.py:72:5
   |
72 |     else:
   |     ^^^^
help: Remove unnecessary `else`
   |
71 |     # snapshot: unnecessary-else-after-raise
   -     else:
   -         try:
   -             raise Exception(False)
   -         except ValueError:
   -             raise Exception(None)
72 +     try:
73 +         raise Exception(False)
74 +     except ValueError:
75 +         raise Exception(None)
76 | def bar1(x, y, z):
   |
```

No diagnostic is emitted without a redundant following branch or when the raise is conditional.

```py
def bar1(x, y, z):
    if x:
        raise Exception(y)
    raise Exception(z)

def bar2(w, x, y, z):
    if x:
        raise Exception(y)
    if z:
        a = 1
    else:
        raise Exception(w)
    raise Exception(None)

def bar3(x, y, z):
    if x:
        if z:
            raise Exception(y)
    else:
        raise Exception(z)
    raise Exception(None)

```
