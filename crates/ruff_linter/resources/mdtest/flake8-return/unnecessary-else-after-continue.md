# `unnecessary-else-after-continue` (`RET507`)

```toml
target-version = "py315"
lint.select = ["RET507"]
```

## Redundant branches

An `if` branch ending in `continue` makes the following `elif` redundant; the fix changes it to `if`.

```py
def foo2(x, y, w, z):
    for i in x:
        if i < y:
            continue
        # snapshot: unnecessary-else-after-continue
        elif i < w:
            continue
        else:
            a = z
```

```snapshot
error[RET507]: Unnecessary `elif` after `continue` statement
 --> src/mdtest_snippet.py:6:9
  |
6 |         elif i < w:
  |         ^^^^
help: Remove unnecessary `elif`
  |
5 |         # snapshot: unnecessary-else-after-continue
  -         elif i < w:
6 +         if i < w:
7 |             continue
  |
```

A conditional before the `continue` does not change the fix.

```py
def foo5(x, y, z):
    for i in x:
        if i < y:
            if y:
                a = 4
            else:
                b = 2
            continue
        # snapshot: unnecessary-else-after-continue
        elif z:
            c = 2
        else:
            c = 3
        continue
```

```snapshot
error[RET507]: Unnecessary `elif` after `continue` statement
  --> src/mdtest_snippet.py:19:9
   |
19 |         elif z:
   |         ^^^^
help: Remove unnecessary `elif`
   |
18 |         # snapshot: unnecessary-else-after-continue
   -         elif z:
19 +         if z:
20 |             c = 2
   |
```

An `else` after `continue` can be removed and its body dedented.

```py
def foo1(x, y, z):
    for i in x:
        if i < y:
            continue
        # snapshot: unnecessary-else-after-continue
        else:
            a = z
```

```snapshot
error[RET507]: Unnecessary `else` after `continue` statement
  --> src/mdtest_snippet.py:29:9
   |
29 |         else:
   |         ^^^^
help: Remove unnecessary `else`
   |
28 |         # snapshot: unnecessary-else-after-continue
   -         else:
   -             a = z
29 +         a = z
30 | def foo3(x, y, z):
   |
```

The same fix applies to a nested branch.

```py
def foo3(x, y, z):
    for i in x:
        if i < y:
            a = 1
            if z:
                b = 2
                continue
            # snapshot: unnecessary-else-after-continue
            else:
                c = 3
                continue
        else:
            d = 4
            continue
```

```snapshot
error[RET507]: Unnecessary `else` after `continue` statement
  --> src/mdtest_snippet.py:39:13
   |
39 |             else:
   |             ^^^^
help: Remove unnecessary `else`
   |
38 |             # snapshot: unnecessary-else-after-continue
   -             else:
   -                 c = 3
   -                 continue
39 +             c = 3
40 +             continue
41 |         else:
   |
```

The loop can continue after the conditional.

```py
def foo4(x, y):
    for i in x:
        if i < x:
            if y:
                a = 4
            else:
                b = 2
            continue
        # snapshot: unnecessary-else-after-continue
        else:
            c = 3
        continue
```

```snapshot
error[RET507]: Unnecessary `else` after `continue` statement
  --> src/mdtest_snippet.py:54:9
   |
54 |         else:
   |         ^^^^
help: Remove unnecessary `else`
   |
53 |         # snapshot: unnecessary-else-after-continue
   -         else:
   -             c = 3
54 +         c = 3
55 |         continue
   |
```

A nested `else` is removed without changing its enclosing `else`.

```py
def foo6(x, y):
    for i in x:
        if i < x:
            if y:
                a = 4
                continue
            # snapshot: unnecessary-else-after-continue
            else:
                b = 2
        else:
            c = 3
        continue
```

```snapshot
error[RET507]: Unnecessary `else` after `continue` statement
  --> src/mdtest_snippet.py:64:13
   |
64 |             else:
   |             ^^^^
help: Remove unnecessary `else`
   |
63 |             # snapshot: unnecessary-else-after-continue
   -             else:
   -                 b = 2
64 +             b = 2
65 |         else:
   |
```

The redundant body can contain a `try` statement.

```py
def bar4(x):
    for i in range(10):
        if x:
            continue
        # snapshot: unnecessary-else-after-continue
        else:
            try:
                return
            except ValueError:
                continue
```

```snapshot
error[RET507]: Unnecessary `else` after `continue` statement
  --> src/mdtest_snippet.py:74:9
   |
74 |         else:
   |         ^^^^
help: Remove unnecessary `else`
   |
73 |         # snapshot: unnecessary-else-after-continue
   -         else:
   -             try:
   -                 return
   -             except ValueError:
   -                 continue
74 +         try:
75 +             return
76 +         except ValueError:
77 +             continue
78 | def bar1(x, y, z):
   |
```

Branches with no following `else`, or with only a conditional `continue`, are accepted.

```py
def bar1(x, y, z):
    for i in x:
        if i < y:
            continue
        return z

def bar3(x, y, z):
    for i in x:
        if i < y:
            if z:
                continue
        else:
            return z
        return None

```
