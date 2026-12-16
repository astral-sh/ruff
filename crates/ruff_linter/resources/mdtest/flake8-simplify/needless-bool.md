# `needless-bool` (`SIM103`)

```toml
target-version = "py315"
lint.select = ["SIM103"]
```

## Return the condition

When both branches return opposite Boolean literals, the unsafe fix returns the condition
directly, wrapping it in `bool` when needed.

```py
def f():
    # snapshot: needless-bool
    if a:
        return True
    else:
        return False


def f():
    # snapshot: needless-bool
    if a == b:
        return True
    else:
        return False
```

```snapshot
error[SIM103]: Return the condition `bool(a)` directly
 --> src/mdtest_snippet.py:3:5
  |
3 | /     if a:
4 | |         return True
5 | |     else:
6 | |         return False
  | |____________________^
help: Replace with `return bool(a)`
  |
2 |     # snapshot: needless-bool
  -     if a:
  -         return True
  -     else:
  -         return False
3 +     return bool(a)
4 |
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM103]: Return the condition `a == b` directly
  --> src/mdtest_snippet.py:11:5
   |
11 | /     if a == b:
12 | |         return True
13 | |     else:
14 | |         return False
   | |____________________^
help: Replace with `return a == b`
   |
10 |     # snapshot: needless-bool
   -     if a == b:
   -         return True
   -     else:
   -         return False
11 +     return a == b
12 | def f():
   |
note: This is an unsafe fix and may change runtime behavior
```

The same rewrite applies to an `elif` or an `if` nested in an `else` branch.

```py
def f():
    if a:
        return 1
    # snapshot: needless-bool
    elif b:
        return True
    else:
        return False


def f():
    if a:
        return 1
    else:
        # snapshot: needless-bool
        if b:
            return True
        else:
            return False
```

```snapshot
error[SIM103]: Return the condition `bool(b)` directly
  --> src/mdtest_snippet.py:19:5
   |
19 | /     elif b:
20 | |         return True
21 | |     else:
22 | |         return False
   | |____________________^
help: Replace with `return bool(b)`
   |
18 |     # snapshot: needless-bool
   -     elif b:
   -         return True
   -     else:
   -         return False
19 +     return bool(b)
20 |
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM103]: Return the condition `bool(b)` directly
  --> src/mdtest_snippet.py:30:9
   |
30 | /         if b:
31 | |             return True
32 | |         else:
33 | |             return False
   | |________________________^
help: Replace with `return bool(b)`
   |
29 |         # snapshot: needless-bool
   -         if b:
   -             return True
   -         else:
   -             return False
30 +         return bool(b)
31 | def f():
   |
note: This is an unsafe fix and may change runtime behavior
```

A branch with another statement or a non-Boolean return value is not rewritten.

```py
def f():
    # OK
    if a:
        foo()
        return True
    else:
        return False


def f():
    # OK
    if a:
        return "foo"
    else:
        return False
```

Reversing the returned literals negates the condition. Identical returned values do not match.

```py
def f():
    # snapshot: needless-bool
    if a:
        return False
    else:
        return True


def f():
    # OK
    if a:
        return False
    else:
        return False


def f():
    # OK
    if a:
        return True
    else:
        return True
```

```snapshot
error[SIM103]: Return the condition `not a` directly
  --> src/mdtest_snippet.py:51:5
   |
51 | /     if a:
52 | |         return False
53 | |     else:
54 | |         return True
   | |___________________^
help: Replace with `return not a`
   |
50 |     # snapshot: needless-bool
   -     if a:
   -         return False
   -     else:
   -         return True
51 +     return not a
52 |
   |
note: This is an unsafe fix and may change runtime behavior
```

## Shadowed bool

If the builtin `bool` is shadowed, a condition that would need wrapping is reported without a fix.

```py
def f():
    def bool():
        return False

    # snapshot: needless-bool
    if a:
        return True
    else:
        return False
```

```snapshot
error[SIM103]: Return the condition directly
 --> src/mdtest_snippet.py:6:5
  |
6 | /     if a:
7 | |         return True
8 | |     else:
9 | |         return False
  | |____________________^
help: Inline condition
```

Negating a compound condition retains the necessary parentheses.

```py
def f():
    # snapshot: needless-bool
    if keys is not None and notice.key not in keys:
        return False
    else:
        return True
```

```snapshot
error[SIM103]: Return the condition `not (keys is not None and notice.key not in keys)` directly
  --> src/mdtest_snippet.py:12:5
   |
12 | /     if keys is not None and notice.key not in keys:
13 | |         return False
14 | |     else:
15 | |         return True
   | |___________________^
help: Replace with `return not (keys is not None and notice.key not in keys)`
   |
11 |     # snapshot: needless-bool
   -     if keys is not None and notice.key not in keys:
   -         return False
   -     else:
   -         return True
12 +     return not (keys is not None and notice.key not in keys)
   |
note: This is an unsafe fix and may change runtime behavior
```

## Fall-through returns

An unconditional return after the `if` can serve as the opposite branch.

```py
def f():
    # snapshot: needless-bool
    if a:
        return True
    return False


def f():
    # snapshot: needless-bool
    if a:
        return False
    return True
```

```snapshot
error[SIM103]: Return the condition `bool(a)` directly
 --> src/mdtest_snippet.py:3:5
  |
3 | /     if a:
4 | |         return True
5 | |     return False
  | |________________^
help: Replace with `return bool(a)`
  |
2 |     # snapshot: needless-bool
  -     if a:
  -         return True
  -     return False
3 +     return bool(a)
4 |
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM103]: Return the condition `not a` directly
  --> src/mdtest_snippet.py:10:5
   |
10 | /     if a:
11 | |         return False
12 | |     return True
   | |_______________^
help: Replace with `return not a`
   |
9  |     # snapshot: needless-bool
   -     if a:
   -         return False
   -     return True
10 +     return not a
11 | def f():
   |
note: This is an unsafe fix and may change runtime behavior
```

Comparison and membership operators are inverted when possible; negating an already negated
comparison removes the `not`.

```py
def f():
    # snapshot: needless-bool
    if not 10 < a:
        return False
    return True


def f():
    # snapshot: needless-bool
    if 10 < a:
        return False
    return True


def f():
    # snapshot: needless-bool
    if 10 in a:
        return False
    return True


def f():
    # snapshot: needless-bool
    if 10 not in a:
        return False
    return True
```

```snapshot
error[SIM103]: Return the condition `10 < a` directly
  --> src/mdtest_snippet.py:15:5
   |
15 | /     if not 10 < a:
16 | |         return False
17 | |     return True
   | |_______________^
help: Replace with `return 10 < a`
   |
14 |     # snapshot: needless-bool
   -     if not 10 < a:
   -         return False
   -     return True
15 +     return 10 < a
16 |
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM103]: Return the condition `not 10 < a` directly
  --> src/mdtest_snippet.py:22:5
   |
22 | /     if 10 < a:
23 | |         return False
24 | |     return True
   | |_______________^
help: Replace with `return not 10 < a`
   |
21 |     # snapshot: needless-bool
   -     if 10 < a:
   -         return False
   -     return True
22 +     return not 10 < a
23 |
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM103]: Return the condition `10 not in a` directly
  --> src/mdtest_snippet.py:29:5
   |
29 | /     if 10 in a:
30 | |         return False
31 | |     return True
   | |_______________^
help: Replace with `return 10 not in a`
   |
28 |     # snapshot: needless-bool
   -     if 10 in a:
   -         return False
   -     return True
29 +     return 10 not in a
30 |
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM103]: Return the condition `10 in a` directly
  --> src/mdtest_snippet.py:36:5
   |
36 | /     if 10 not in a:
37 | |         return False
38 | |     return True
   | |_______________^
help: Replace with `return 10 in a`
   |
35 |     # snapshot: needless-bool
   -     if 10 not in a:
   -         return False
   -     return True
36 +     return 10 in a
37 | def f():
   |
note: This is an unsafe fix and may change runtime behavior
```

Identity and equality operators are inverted in the same way.

```py
def f():
    # snapshot: needless-bool
    if a is 10:
        return False
    return True


def f():
    # snapshot: needless-bool
    if a is not 10:
        return False
    return True


def f():
    # snapshot: needless-bool
    if a == 10:
        return False
    return True


def f():
    # snapshot: needless-bool
    if a != 10:
        return False
    return True
```

```snapshot
error[SIM103]: Return the condition `a is not 10` directly
  --> src/mdtest_snippet.py:41:5
   |
41 | /     if a is 10:
42 | |         return False
43 | |     return True
   | |_______________^
help: Replace with `return a is not 10`
   |
40 |     # snapshot: needless-bool
   -     if a is 10:
   -         return False
   -     return True
41 +     return a is not 10
42 |
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM103]: Return the condition `a is 10` directly
  --> src/mdtest_snippet.py:48:5
   |
48 | /     if a is not 10:
49 | |         return False
50 | |     return True
   | |_______________^
help: Replace with `return a is 10`
   |
47 |     # snapshot: needless-bool
   -     if a is not 10:
   -         return False
   -     return True
48 +     return a is 10
49 |
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM103]: Return the condition `a != 10` directly
  --> src/mdtest_snippet.py:55:5
   |
55 | /     if a == 10:
56 | |         return False
57 | |     return True
   | |_______________^
help: Replace with `return a != 10`
   |
54 |     # snapshot: needless-bool
   -     if a == 10:
   -         return False
   -     return True
55 +     return a != 10
56 |
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM103]: Return the condition `a == 10` directly
  --> src/mdtest_snippet.py:62:5
   |
62 | /     if a != 10:
63 | |         return False
64 | |     return True
   | |_______________^
help: Replace with `return a == 10`
   |
61 |     # snapshot: needless-bool
   -     if a != 10:
   -         return False
   -     return True
62 +     return a == 10
   |
note: This is an unsafe fix and may change runtime behavior
```
