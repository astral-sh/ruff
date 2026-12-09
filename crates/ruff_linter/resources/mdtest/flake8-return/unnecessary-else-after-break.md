# `unnecessary-else-after-break` (`RET508`)

```toml
target-version = "py315"
lint.select = ["RET508"]
```

## Redundant branches

An `if` branch ending in `break` makes the following `elif` redundant; the fix changes it to `if`.

```py
def foo2(x, y, w, z):
    for i in x:
        if i > y:
            break
        # snapshot: unnecessary-else-after-break
        elif i > w:
            break
        else:
            a = z
```

```snapshot
error[RET508]: Unnecessary `elif` after `break` statement
 --> src/mdtest_snippet.py:6:9
  |
6 |         elif i > w:
  |         ^^^^
help: Remove unnecessary `elif`
  |
5 |         # snapshot: unnecessary-else-after-break
  -         elif i > w:
6 +         if i > w:
7 |             break
  |
```

A nested conditional before the `break` does not change that fix.

```py
def foo5(x, y, z):
    for i in x:
        if i > y:
            if y:
                a = 4
            else:
                b = 2
            break
        # snapshot: unnecessary-else-after-break
        elif z:
            c = 2
        else:
            c = 3
        break
```

```snapshot
error[RET508]: Unnecessary `elif` after `break` statement
  --> src/mdtest_snippet.py:19:9
   |
19 |         elif z:
   |         ^^^^
help: Remove unnecessary `elif`
   |
18 |         # snapshot: unnecessary-else-after-break
   -         elif z:
19 +         if z:
20 |             c = 2
   |
```

An `else` after `break` can be removed and its body dedented.

```py
def foo1(x, y, z):
    for i in x:
        if i > y:
            break
        # snapshot: unnecessary-else-after-break
        else:
            a = z
```

```snapshot
error[RET508]: Unnecessary `else` after `break` statement
  --> src/mdtest_snippet.py:29:9
   |
29 |         else:
   |         ^^^^
help: Remove unnecessary `else`
   |
28 |         # snapshot: unnecessary-else-after-break
   -         else:
   -             a = z
29 +         a = z
30 | def foo3(x, y, z):
   |
```

The same fix applies inside a nested branch.

```py
def foo3(x, y, z):
    for i in x:
        if i > y:
            a = 1
            if z:
                b = 2
                break
            # snapshot: unnecessary-else-after-break
            else:
                c = 3
                break
        else:
            d = 4
            break
```

```snapshot
error[RET508]: Unnecessary `else` after `break` statement
  --> src/mdtest_snippet.py:39:13
   |
39 |             else:
   |             ^^^^
help: Remove unnecessary `else`
   |
38 |             # snapshot: unnecessary-else-after-break
   -             else:
   -                 c = 3
   -                 break
39 +             c = 3
40 +             break
41 |         else:
   |
```

The loop can continue after the conditional.

```py
def foo4(x, y):
    for i in x:
        if i > x:
            if y:
                a = 4
            else:
                b = 2
            break
        # snapshot: unnecessary-else-after-break
        else:
            c = 3
        break
```

```snapshot
error[RET508]: Unnecessary `else` after `break` statement
  --> src/mdtest_snippet.py:54:9
   |
54 |         else:
   |         ^^^^
help: Remove unnecessary `else`
   |
53 |         # snapshot: unnecessary-else-after-break
   -         else:
   -             c = 3
54 +         c = 3
55 |         break
   |
```

A nested `else` is removed without changing its enclosing `else`.

```py
def foo6(x, y):
    for i in x:
        if i > x:
            if y:
                a = 4
                break
            # snapshot: unnecessary-else-after-break
            else:
                b = 2
        else:
            c = 3
        break
```

```snapshot
error[RET508]: Unnecessary `else` after `break` statement
  --> src/mdtest_snippet.py:64:13
   |
64 |             else:
   |             ^^^^
help: Remove unnecessary `else`
   |
63 |             # snapshot: unnecessary-else-after-break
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
            break
        # snapshot: unnecessary-else-after-break
        else:
            try:
                return
            except ValueError:
                break
```

```snapshot
error[RET508]: Unnecessary `else` after `break` statement
  --> src/mdtest_snippet.py:74:9
   |
74 |         else:
   |         ^^^^
help: Remove unnecessary `else`
   |
73 |         # snapshot: unnecessary-else-after-break
   -         else:
   -             try:
   -                 return
   -             except ValueError:
   -                 break
74 +         try:
75 +             return
76 +         except ValueError:
77 +             break
78 | def bar1(x, y, z):
   |
```

Branches without a redundant `else`, conditional breaks, and breaks belonging to an inner loop are accepted.

```py
def bar1(x, y, z):
    for i in x:
        if i > y:
            break
        return z

def bar2(w, x, y, z):
    for i in w:
        if i > x:
            break
        if z < i:
            a = y
        else:
            break
        return

def bar3(x, y, z):
    for i in x:
        if i > y:
            if z:
                break
        else:
            return z
        return None

def nested1(x, y, z):
    for i in x:
        if i > x:
            for j in y:
                if j < z:
                    break
        else:
            a = z

def nested2(x, y, z):
    for i in x:
        if i > x:
            for j in y:
                if j > z:
                    break
                break
        else:
            a = z
```

An `elif` that breaks does not make its own `else` redundant for this check.

```py
def elif1(x, y, w, z):
    for i in x:
        if i > y:
            a = z
        elif i > w:
            break
        else:
            a = z
```

An explicitly nested `if` with a break does have a removable `else`.

```py
def elif2(x, y, w, z):
    for i in x:
        if i > y:
            a = z
        else:
            if i > w:
                break
            # snapshot: unnecessary-else-after-break
            else:
                a = z

```

```snapshot
error[RET508]: Unnecessary `else` after `break` statement
   --> src/mdtest_snippet.py:138:13
    |
138 |             else:
    |             ^^^^
help: Remove unnecessary `else`
    |
137 |             # snapshot: unnecessary-else-after-break
    -             else:
    -                 a = z
138 +             a = z
    |
```
