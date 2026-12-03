# `double-negation` (`SIM208`)

```toml
target-version = "py315"
lint.select = ["SIM208"]
```

## Boolean context and operand types

Two `not` operators can be removed in a boolean test. A single negation or a negated comparison is
not a double negation.

```py
if not (not a):  # snapshot: double-negation
    pass

if not (not (a == b)):  # snapshot: double-negation
    pass

if not a:  # OK
    pass

if not a == b:  # OK
    pass

if not a != b:  # OK
    pass
```

```snapshot
error[SIM208]: Use `a` instead of `not (not a)`
 --> src/mdtest_snippet.py:1:4
  |
1 | if not (not a):  # snapshot: double-negation
  |    ^^^^^^^^^^^
help: Replace with `a`
  |
  - if not (not a):  # snapshot: double-negation
1 + if a:  # snapshot: double-negation
2 |     pass
  |


error[SIM208]: Use `a == b` instead of `not (not a == b)`
 --> src/mdtest_snippet.py:4:4
  |
4 | if not (not (a == b)):  # snapshot: double-negation
  |    ^^^^^^^^^^^^^^^^^^
help: Replace with `a == b`
  |
3 |
  - if not (not (a == b)):  # snapshot: double-negation
4 + if a == b:  # snapshot: double-negation
5 |     pass
  |
```

Outside a boolean test, the safe fix wraps a value in `bool(...)` when needed. A double negation
nested inside arithmetic is also converted to a boolean.

```py
a = not not b  # snapshot: double-negation

f(not not a)  # snapshot: double-negation

if 1 + (not (not a)):  # snapshot: double-negation
    pass
```

```snapshot
error[SIM208]: Use `b` instead of `not (not b)`
  --> src/mdtest_snippet.py:15:5
   |
15 | a = not not b  # snapshot: double-negation
   |     ^^^^^^^^^
help: Replace with `b`
   |
14 |     pass
   - a = not not b  # snapshot: double-negation
15 + a = bool(b)  # snapshot: double-negation
16 |
   |


error[SIM208]: Use `a` instead of `not (not a)`
  --> src/mdtest_snippet.py:17:3
   |
17 | f(not not a)  # snapshot: double-negation
   |   ^^^^^^^^^
help: Replace with `a`
   |
16 |
   - f(not not a)  # snapshot: double-negation
17 + f(bool(a))  # snapshot: double-negation
18 |
   |


error[SIM208]: Use `a` instead of `not (not a)`
  --> src/mdtest_snippet.py:19:9
   |
19 | if 1 + (not (not a)):  # snapshot: double-negation
   |         ^^^^^^^^^^^
help: Replace with `a`
   |
18 |
   - if 1 + (not (not a)):  # snapshot: double-negation
19 + if 1 + (bool(a)):  # snapshot: double-negation
20 |     pass
   |
```

Membership, identity, and builtin `bool` expressions already produce booleans, including chained
membership comparisons ([#30414](https://github.com/astral-sh/ruff/issues/30414)).

```py
print(not not x in y)  # snapshot: double-negation
print(not not x not in y)  # snapshot: double-negation
print(not not x is y)  # snapshot: double-negation
print(not not x is not y)  # snapshot: double-negation
print(not not bool(x))  # snapshot: double-negation
print(not not x in y in z)  # snapshot: double-negation
```

```snapshot
error[SIM208]: Use `x in y` instead of `not (not x in y)`
  --> src/mdtest_snippet.py:21:7
   |
21 | print(not not x in y)  # snapshot: double-negation
   |       ^^^^^^^^^^^^^^
help: Replace with `x in y`
   |
20 |     pass
   - print(not not x in y)  # snapshot: double-negation
21 + print(x in y)  # snapshot: double-negation
22 | print(not not x not in y)  # snapshot: double-negation
   |


error[SIM208]: Use `x not in y` instead of `not (not x not in y)`
  --> src/mdtest_snippet.py:22:7
   |
22 | print(not not x not in y)  # snapshot: double-negation
   |       ^^^^^^^^^^^^^^^^^^
help: Replace with `x not in y`
   |
21 | print(not not x in y)  # snapshot: double-negation
   - print(not not x not in y)  # snapshot: double-negation
22 + print(x not in y)  # snapshot: double-negation
23 | print(not not x is y)  # snapshot: double-negation
   |


error[SIM208]: Use `x is y` instead of `not (not x is y)`
  --> src/mdtest_snippet.py:23:7
   |
23 | print(not not x is y)  # snapshot: double-negation
   |       ^^^^^^^^^^^^^^
help: Replace with `x is y`
   |
22 | print(not not x not in y)  # snapshot: double-negation
   - print(not not x is y)  # snapshot: double-negation
23 + print(x is y)  # snapshot: double-negation
24 | print(not not x is not y)  # snapshot: double-negation
   |


error[SIM208]: Use `x is not y` instead of `not (not x is not y)`
  --> src/mdtest_snippet.py:24:7
   |
24 | print(not not x is not y)  # snapshot: double-negation
   |       ^^^^^^^^^^^^^^^^^^
help: Replace with `x is not y`
   |
23 | print(not not x is y)  # snapshot: double-negation
   - print(not not x is not y)  # snapshot: double-negation
24 + print(x is not y)  # snapshot: double-negation
25 | print(not not bool(x))  # snapshot: double-negation
   |


error[SIM208]: Use `bool(x)` instead of `not (not bool(x))`
  --> src/mdtest_snippet.py:25:7
   |
25 | print(not not bool(x))  # snapshot: double-negation
   |       ^^^^^^^^^^^^^^^
help: Replace with `bool(x)`
   |
24 | print(not not x is not y)  # snapshot: double-negation
   - print(not not bool(x))  # snapshot: double-negation
25 + print(bool(x))  # snapshot: double-negation
26 | print(not not x in y in z)  # snapshot: double-negation
   |


error[SIM208]: Use `x in y in z` instead of `not (not x in y in z)`
  --> src/mdtest_snippet.py:26:7
   |
26 | print(not not x in y in z)  # snapshot: double-negation
   |       ^^^^^^^^^^^^^^^^^^^
help: Replace with `x in y in z`
   |
25 | print(not not bool(x))  # snapshot: double-negation
   - print(not not x in y in z)  # snapshot: double-negation
26 + print(x in y in z)  # snapshot: double-negation
27 | print(not not x == y)  # snapshot: double-negation
   |
```

Equality comparisons can return values other than booleans, so their fixes retain the `bool(...)`
wrapper.

```py
print(not not x == y)  # snapshot: double-negation
print(not not x == y in z)  # snapshot: double-negation
```

```snapshot
error[SIM208]: Use `x == y` instead of `not (not x == y)`
  --> src/mdtest_snippet.py:27:7
   |
27 | print(not not x == y)  # snapshot: double-negation
   |       ^^^^^^^^^^^^^^
help: Replace with `x == y`
   |
26 | print(not not x in y in z)  # snapshot: double-negation
   - print(not not x == y)  # snapshot: double-negation
27 + print(bool(x == y))  # snapshot: double-negation
28 | print(not not x == y in z)  # snapshot: double-negation
   |


error[SIM208]: Use `x == y in z` instead of `not (not x == y in z)`
  --> src/mdtest_snippet.py:28:7
   |
28 | print(not not x == y in z)  # snapshot: double-negation
   |       ^^^^^^^^^^^^^^^^^^^
help: Replace with `x == y in z`
   |
27 | print(not not x == y)  # snapshot: double-negation
   - print(not not x == y in z)  # snapshot: double-negation
28 + print(bool(x == y in z))  # snapshot: double-negation
   |
```

## Shadowed bool

When the builtin `bool` is shadowed, a diagnostic has no fix if a wrapper is needed. A membership
comparison can still be fixed directly.

```py
def shadowed_bool(bool):
    # No fix: the operand needs a `bool(...)` wrapper, but `bool` is shadowed.
    print(not not x)  # snapshot: double-negation
    # No fix: this `bool(...)` call is not the builtin, so it may not return a `bool`.
    print(not not bool(x))  # snapshot: double-negation
    # Fixed: the operand is always a `bool`, so no wrapper is needed.
    print(not not x in y)  # snapshot: double-negation
```

```snapshot
error[SIM208]: Use `x` instead of `not (not x)`
 --> src/mdtest_snippet.py:3:11
  |
3 |     print(not not x)  # snapshot: double-negation
  |           ^^^^^^^^^
help: Replace with `x`


error[SIM208]: Use `bool(x)` instead of `not (not bool(x))`
 --> src/mdtest_snippet.py:5:11
  |
5 |     print(not not bool(x))  # snapshot: double-negation
  |           ^^^^^^^^^^^^^^^
help: Replace with `bool(x)`


error[SIM208]: Use `x in y` instead of `not (not x in y)`
 --> src/mdtest_snippet.py:7:11
  |
7 |     print(not not x in y)  # snapshot: double-negation
  |           ^^^^^^^^^^^^^^
help: Replace with `x in y`
  |
6 |     # Fixed: the operand is always a `bool`, so no wrapper is needed.
  -     print(not not x in y)  # snapshot: double-negation
7 +     print(x in y)  # snapshot: double-negation
  |
```
