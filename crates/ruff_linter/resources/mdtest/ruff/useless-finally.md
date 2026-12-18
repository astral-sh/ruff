# `useless-finally` (`RUF072`)

```toml
target-version = "py315"
lint.select = ["RUF072"]
lint.preview = true
```

## Removing empty final clauses

A `finally` clause containing only `pass` or ellipsis can be removed when an exception handler or
`else` remains.

```py
try:
    foo()
except Exception:
    bar()
    # snapshot: useless-finally
finally:
    pass
```

```snapshot
error[RUF072]: Empty `finally` clause
 --> src/mdtest_snippet.py:6:1
  |
6 | / finally:
7 | |     pass
  | |________^
help: Remove the `finally` clause
  |
5 |     # snapshot: useless-finally
  - finally:
  -     pass
6 | try:
  |
```

```py
try:
    foo()
except Exception:
    bar()
    # snapshot: useless-finally
finally:
    ...
```

```snapshot
error[RUF072]: Empty `finally` clause
  --> src/mdtest_snippet.py:13:1
   |
13 | / finally:
14 | |     ...
   | |_______^
help: Remove the `finally` clause
   |
12 |     # snapshot: useless-finally
   - finally:
   -     ...
13 | try:
   |
```

```py
try:
    foo()
except Exception:
    bar()
else:
    baz()
    # snapshot: useless-finally
finally:
    pass
```

```snapshot
error[RUF072]: Empty `finally` clause
  --> src/mdtest_snippet.py:22:1
   |
22 | / finally:
23 | |     pass
   | |________^
help: Remove the `finally` clause
   |
21 |     # snapshot: useless-finally
   - finally:
   -     pass
   |
```

## Unwrapping a bare try statement

Without another clause, removing `finally` also unwraps the `try` body. Nested statements and
multiple placeholder statements follow the same rule.

```py
try:
    foo()
    # snapshot: useless-finally
finally:
    pass
```

```snapshot
error[RUF072]: Empty `finally` clause
 --> src/mdtest_snippet.py:4:1
  |
4 | / finally:
5 | |     pass
  | |________^
help: Remove the `finally` clause
  |
  - try:
  -     foo()
  -     # snapshot: useless-finally
  - finally:
  -     pass
1 + foo()
2 | try:
  |
```

```py
try:
    foo()
    # snapshot: useless-finally
finally:
    ...
```

```snapshot
error[RUF072]: Empty `finally` clause
  --> src/mdtest_snippet.py:9:1
   |
 9 | / finally:
10 | |     ...
   | |_______^
help: Remove the `finally` clause
  |
5 |     pass
  - try:
  -     foo()
  -     # snapshot: useless-finally
  - finally:
  -     ...
6 + foo()
7 | try:
  |
```

```py
try:
    foo()
    bar()
    baz()
    # snapshot: useless-finally
finally:
    pass
```

```snapshot
error[RUF072]: Empty `finally` clause
  --> src/mdtest_snippet.py:16:1
   |
16 | / finally:
17 | |     pass
   | |________^
help: Remove the `finally` clause
   |
10 |     ...
   - try:
   -     foo()
   -     bar()
   -     baz()
   -     # snapshot: useless-finally
   - finally:
   -     pass
11 + foo()
12 + bar()
13 + baz()
14 | try:
   |
```

```py
try:
    try:
        foo()
        # snapshot: useless-finally
    finally:
        pass
except Exception:
    bar()
```

```snapshot
error[RUF072]: Empty `finally` clause
  --> src/mdtest_snippet.py:22:5
   |
22 | /     finally:
23 | |         pass
   | |____________^
help: Remove the `finally` clause
   |
18 | try:
   -     try:
   -         foo()
   -         # snapshot: useless-finally
   -     finally:
   -         pass
19 +     foo()
20 | except Exception:
   |
```

```py
try:
    foo()
except Exception:
    bar()
    # snapshot: useless-finally
finally:
    pass
    pass
```

```snapshot
error[RUF072]: Empty `finally` clause
  --> src/mdtest_snippet.py:31:1
   |
31 | / finally:
32 | |     pass
33 | |     pass
   | |________^
help: Remove the `finally` clause
   |
30 |     # snapshot: useless-finally
   - finally:
   -     pass
   -     pass
31 | try:
   |
```

```py
try:
    foo()
    # snapshot: useless-finally
finally:
    pass
    ...
```

```snapshot
error[RUF072]: Empty `finally` clause
  --> src/mdtest_snippet.py:37:1
   |
37 | / finally:
38 | |     pass
39 | |     ...
   | |_______^
help: Remove the `finally` clause
   |
33 |     pass
   - try:
   -     foo()
   -     # snapshot: useless-finally
   - finally:
   -     pass
   -     ...
34 + foo()
   |
```

## Accepted clauses

A final clause with real work is retained, and a `try` statement without `finally` is accepted.

```py
try:
    foo()
finally:
    cleanup()

# finally with pass and other statements
try:
    foo()
finally:
    pass
    cleanup()

# No finally at all
try:
    foo()
except Exception:
    bar()
```

## Comments prevent a fix

The diagnostic remains when removing or unwrapping the clause could discard comments. The fix is
withheld for comments on the clause, in its body, or adjacent to it.

```py
try:
    foo()
except Exception:
    bar()
    # snapshot: useless-finally
finally:  # comment
    pass
```

```snapshot
error[RUF072]: Empty `finally` clause
 --> src/mdtest_snippet.py:6:1
  |
6 | / finally:  # comment
7 | |     pass
  | |________^
help: Remove the `finally` clause
```

```py
try:
    foo()
except Exception:
    bar()
    # snapshot: useless-finally
finally:
    pass  # comment
```

```snapshot
error[RUF072]: Empty `finally` clause
  --> src/mdtest_snippet.py:13:1
   |
13 | / finally:
14 | |     pass  # comment
   | |________^
help: Remove the `finally` clause
```

```py
try:
    foo()
except Exception:
    bar()
# snapshot: useless-finally # comment
finally:
    pass
```

```snapshot
error[RUF072]: Empty `finally` clause
  --> src/mdtest_snippet.py:20:1
   |
20 | / finally:
21 | |     pass
   | |________^
help: Remove the `finally` clause
```

```py
try:
    foo()
except Exception:
    bar()
    # snapshot: useless-finally
finally:
    pass
    # comment
```

```snapshot
error[RUF072]: Empty `finally` clause
  --> src/mdtest_snippet.py:27:1
   |
27 | / finally:
28 | |     pass
   | |________^
help: Remove the `finally` clause
```

```py
try:
    foo()
except Exception:
    bar()
    # snapshot: useless-finally
finally:
    # comment
    pass
```

```snapshot
error[RUF072]: Empty `finally` clause
  --> src/mdtest_snippet.py:35:1
   |
35 | / finally:
36 | |     # comment
37 | |     pass
   | |________^
help: Remove the `finally` clause
```

<!-- fmt:off -->

```py
try:
    foo()
except Exception:
    bar()
    # snapshot: useless-finally
finally:
        # comment
    pass
```

<!-- fmt:on -->

```snapshot
error[RUF072]: Empty `finally` clause
  --> src/mdtest_snippet.py:43:1
   |
43 | / finally:
44 | |         # comment
45 | |     pass
   | |________^
help: Remove the `finally` clause
```

<!-- fmt:off -->

```py
try:
    foo()
except Exception:
    bar()
    # snapshot: useless-finally
finally:
    pass
        # indented comment
```

<!-- fmt:on -->

```snapshot
error[RUF072]: Empty `finally` clause
  --> src/mdtest_snippet.py:51:1
   |
51 | / finally:
52 | |     pass
   | |________^
help: Remove the `finally` clause
```

```py
try:
    foo()
except Exception:
    bar()
    # snapshot: useless-finally
finally:
    pass
# dedented comment
```

```snapshot
error[RUF072]: Empty `finally` clause
  --> src/mdtest_snippet.py:59:1
   |
59 | / finally:
60 | |     pass
   | |________^
help: Remove the `finally` clause
```

```py
try:
    foo()
    # snapshot: useless-finally
finally:  # comment
    pass
```

```snapshot
error[RUF072]: Empty `finally` clause
  --> src/mdtest_snippet.py:65:1
   |
65 | / finally:  # comment
66 | |     pass
   | |________^
help: Remove the `finally` clause
```

## Single-line suites

The fix preserves the original body, including semicolons and trailing comments, when the `try`
suite starts on the same line. See [#30344](https://github.com/astral-sh/ruff/issues/30344).

<!-- fmt:off -->

```py
try: foo()
    # snapshot: useless-finally
finally: pass
```

<!-- fmt:on -->

```snapshot
error[RUF072]: Empty `finally` clause
 --> src/mdtest_snippet.py:3:1
  |
3 | finally: pass
  | ^^^^^^^^^^^^^
help: Remove the `finally` clause
  |
  - try: foo()
  -     # snapshot: useless-finally
  - finally: pass
1 + foo()
2 | try: pass
  |
```

<!-- fmt:off -->

```py
try: pass
    # snapshot: useless-finally
finally: ...
```

<!-- fmt:on -->

```snapshot
error[RUF072]: Empty `finally` clause
 --> src/mdtest_snippet.py:6:1
  |
6 | finally: ...
  | ^^^^^^^^^^^^
help: Remove the `finally` clause
  |
3 | finally: pass
  - try: pass
  -     # snapshot: useless-finally
  - finally: ...
4 + pass
5 | try: a(); b()
  |
```

<!-- fmt:off -->

```py
try: a(); b()
    # snapshot: useless-finally
finally: pass
```

<!-- fmt:on -->

```snapshot
error[RUF072]: Empty `finally` clause
 --> src/mdtest_snippet.py:9:1
  |
9 | finally: pass
  | ^^^^^^^^^^^^^
help: Remove the `finally` clause
  |
6 | finally: ...
  - try: a(); b()
  -     # snapshot: useless-finally
  - finally: pass
7 + a(); b()
8 | try: foo()  # comment
  |
```

<!-- fmt:off -->

```py
try: foo()  # comment
    # snapshot: useless-finally
finally:
    pass
```

<!-- fmt:on -->

```snapshot
error[RUF072]: Empty `finally` clause
  --> src/mdtest_snippet.py:12:1
   |
12 | / finally:
13 | |     pass
   | |________^
help: Remove the `finally` clause
   |
9  | finally: pass
   - try: foo()  # comment
   -     # snapshot: useless-finally
   - finally:
   -     pass
10 + foo()  # comment
11 | try: foo();  # comment
   |
```

<!-- fmt:off -->

```py
try: foo();  # comment
    # snapshot: useless-finally
finally: pass
```

<!-- fmt:on -->

```snapshot
error[RUF072]: Empty `finally` clause
  --> src/mdtest_snippet.py:16:1
   |
16 | finally: pass
   | ^^^^^^^^^^^^^
help: Remove the `finally` clause
   |
13 |     pass
   - try: foo();  # comment
   -     # snapshot: useless-finally
   - finally: pass
14 + foo();  # comment
15 | def f():
   |
```

<!-- fmt:off -->

```py
def f():
    try: return 1
        # snapshot: useless-finally
    finally: pass

```

<!-- fmt:on -->

```snapshot
error[RUF072]: Empty `finally` clause
  --> src/mdtest_snippet.py:20:5
   |
20 |     finally: pass
   |     ^^^^^^^^^^^^^
help: Remove the `finally` clause
   |
17 | def f():
   -     try: return 1
   -         # snapshot: useless-finally
   -     finally: pass
18 +     return 1
   |
```
