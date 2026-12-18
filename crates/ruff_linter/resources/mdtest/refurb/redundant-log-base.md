# `redundant-log-base` (`FURB163`)

```toml
target-version = "py315"
lint.select = ["FURB163"]
```

## Redundant logarithm bases

An explicit base of 2 or 10 can be replaced with `math.log2` or `math.log10`; those fixes are
unsafe because rounding can differ. Removing an explicit `math.e` base is safe for an ordinary
argument.

```py
import math

# snapshot: redundant-log-base
math.log(1, 2)
# snapshot: redundant-log-base
math.log(1, 10)
# snapshot: redundant-log-base
math.log(1, math.e)
```

```snapshot
error[FURB163]: Prefer `math.log2(1)` over `math.log` with a redundant base
 --> src/mdtest_snippet.py:4:1
  |
4 | math.log(1, 2)
  | ^^^^^^^^^^^^^^
help: Replace with `math.log2(1)`
  |
3 | # snapshot: redundant-log-base
  - math.log(1, 2)
4 + math.log2(1)
5 | # snapshot: redundant-log-base
  |
note: This is an unsafe fix and may change runtime behavior


error[FURB163]: Prefer `math.log10(1)` over `math.log` with a redundant base
 --> src/mdtest_snippet.py:6:1
  |
6 | math.log(1, 10)
  | ^^^^^^^^^^^^^^^
help: Replace with `math.log10(1)`
  |
5 | # snapshot: redundant-log-base
  - math.log(1, 10)
6 + math.log10(1)
7 | # snapshot: redundant-log-base
  |
note: This is an unsafe fix and may change runtime behavior


error[FURB163]: Prefer `math.log(1)` over `math.log` with a redundant base
 --> src/mdtest_snippet.py:8:1
  |
8 | math.log(1, math.e)
  | ^^^^^^^^^^^^^^^^^^^
help: Replace with `math.log(1)`
  |
7 | # snapshot: redundant-log-base
  - math.log(1, math.e)
8 + math.log(1)
9 | foo = ...
  |
```

The same replacements apply to another argument expression and to floating-point base literals
equal to 2 or 10.

```py
foo = ...
# error: [redundant-log-base] "Prefer `math.log2(foo)` over `math.log` with a redundant base"
math.log(foo, 2)
# error: [redundant-log-base] "Prefer `math.log10(foo)` over `math.log` with a redundant base"
math.log(foo, 10)
# error: [redundant-log-base] "Prefer `math.log(foo)` over `math.log` with a redundant base"
math.log(foo, math.e)
# snapshot: redundant-log-base
math.log(1, 2.0)
# snapshot: redundant-log-base
math.log(1, 10.0)
```

```snapshot
error[FURB163]: Prefer `math.log2(1)` over `math.log` with a redundant base
  --> src/mdtest_snippet.py:17:1
   |
17 | math.log(1, 2.0)
   | ^^^^^^^^^^^^^^^^
help: Replace with `math.log2(1)`
   |
16 | # snapshot: redundant-log-base
   - math.log(1, 2.0)
17 + math.log2(1)
18 | # snapshot: redundant-log-base
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB163]: Prefer `math.log10(1)` over `math.log` with a redundant base
  --> src/mdtest_snippet.py:19:1
   |
19 | math.log(1, 10.0)
   | ^^^^^^^^^^^^^^^^^
help: Replace with `math.log10(1)`
   |
18 | # snapshot: redundant-log-base
   - math.log(1, 10.0)
19 + math.log10(1)
20 | math.log2(1)
   |
note: This is an unsafe fix and may change runtime behavior
```

Existing specialized calls, other or indirect bases, keyword arguments, and an unrelated `log`
function are not matched.

```py
math.log2(1)
math.log10(1)
math.log(1)
math.log(1, 3)
math.log(1, math.pi)

two = 2
math.log(1, two)

ten = 10
math.log(1, ten)

e = math.e
math.log(1, e)

math.log2(1, 10)  # math.log2 takes only one argument.
math.log10(1, 2)  # math.log10 takes only one argument.

math.log(1, base=2)  # math.log does not accept keyword arguments.


def log(*args):
    print(f"Logging: {args}")


log(1, 2)
log(1, 10)
log(1, math.e)

math.log(1, 2.0001)
math.log(1, 10.0001)
```

A yielded argument remains parenthesized when the explicit natural-logarithm base is removed
([#18747](https://github.com/astral-sh/ruff/issues/18747)).

```py
def log():
    # snapshot: redundant-log-base
    yield math.log((yield), math.e)


def log():
    # snapshot: redundant-log-base
    yield math.log((yield from x), math.e)
```

```snapshot
error[FURB163]: Prefer `math.log(yield)` over `math.log` with a redundant base
  --> src/mdtest_snippet.py:53:11
   |
53 |     yield math.log((yield), math.e)
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `math.log(yield)`
   |
52 |     # snapshot: redundant-log-base
   -     yield math.log((yield), math.e)
53 +     yield math.log((yield))
54 |
   |


error[FURB163]: Prefer `math.log(yield from x)` over `math.log` with a redundant base
  --> src/mdtest_snippet.py:58:11
   |
58 |     yield math.log((yield from x), math.e)
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `math.log(yield from x)`
   |
57 |     # snapshot: redundant-log-base
   -     yield math.log((yield from x), math.e)
58 +     yield math.log((yield from x))
59 | # snapshot: redundant-log-base
   |
```

Comments inside the call are removed, so each multiline layout has an unsafe fix
([#18639](https://github.com/astral-sh/ruff/issues/18639)).

<!-- fmt:off -->

```py
# snapshot: redundant-log-base
math.log(1, 10 # comment
         )

# snapshot: redundant-log-base
math.log(1,
         10 # comment
         )

# snapshot: redundant-log-base
math.log(1 # comment
         , # comment
         10 # comment
         )

# snapshot: redundant-log-base
math.log(
    1 # comment
    ,
    10 # comment
)

```

<!-- fmt:on -->

```snapshot
error[FURB163]: Prefer `math.log10(1)` over `math.log` with a redundant base
  --> src/mdtest_snippet.py:60:1
   |
60 | / math.log(1, 10 # comment
61 | |          )
   | |__________^
help: Replace with `math.log10(1)`
   |
59 | # snapshot: redundant-log-base
   - math.log(1, 10 # comment
   -          )
60 + math.log10(1)
61 |
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB163]: Prefer `math.log10(1)` over `math.log` with a redundant base
  --> src/mdtest_snippet.py:64:1
   |
64 | / math.log(1,
65 | |          10 # comment
66 | |          )
   | |__________^
help: Replace with `math.log10(1)`
   |
63 | # snapshot: redundant-log-base
   - math.log(1,
   -          10 # comment
   -          )
64 + math.log10(1)
65 |
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB163]: Prefer `math.log10(1)` over `math.log` with a redundant base
  --> src/mdtest_snippet.py:69:1
   |
69 | / math.log(1 # comment
70 | |          , # comment
71 | |          10 # comment
72 | |          )
   | |__________^
help: Replace with `math.log10(1)`
   |
68 | # snapshot: redundant-log-base
   - math.log(1 # comment
   -          , # comment
   -          10 # comment
   -          )
69 + math.log10(1)
70 |
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB163]: Prefer `math.log10(1)` over `math.log` with a redundant base
  --> src/mdtest_snippet.py:75:1
   |
75 | / math.log(
76 | |     1 # comment
77 | |     ,
78 | |     10 # comment
79 | | )
   | |_^
help: Replace with `math.log10(1)`
   |
74 | # snapshot: redundant-log-base
   - math.log(
   -     1 # comment
   -     ,
   -     10 # comment
   - )
75 + math.log10(1)
76 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Scientific-notation arguments keep their source text in the specialized call. The specialized
base-2 and base-10 functions can round differently from `math.log`, so both fixes are unsafe.

```py
# snapshot: redundant-log-base
math.log(4.13e223, 2)
# snapshot: redundant-log-base
math.log(4.14e223, 10)
```

```snapshot
error[FURB163]: Prefer `math.log2(4.13e223)` over `math.log` with a redundant base
  --> src/mdtest_snippet.py:82:1
   |
82 | math.log(4.13e223, 2)
   | ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `math.log2(4.13e223)`
   |
81 | # snapshot: redundant-log-base
   - math.log(4.13e223, 2)
82 + math.log2(4.13e223)
83 | # snapshot: redundant-log-base
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB163]: Prefer `math.log10(4.14e223)` over `math.log` with a redundant base
  --> src/mdtest_snippet.py:84:1
   |
84 | math.log(4.14e223, 10)
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `math.log10(4.14e223)`
   |
83 | # snapshot: redundant-log-base
   - math.log(4.14e223, 10)
84 + math.log10(4.14e223)
85 | def print_log(*args):
   |
note: This is an unsafe fix and may change runtime behavior
```

Removing `math.e` from a call with a starred argument is unsafe because the call semantics can
change.

```py
def print_log(*args):
    try:
        # snapshot: redundant-log-base
        print(math.log(*args, math.e))
    except TypeError as e:
        print(repr(e))
```

```snapshot
error[FURB163]: Prefer `math.log(*args)` over `math.log` with a redundant base
  --> src/mdtest_snippet.py:88:15
   |
88 |         print(math.log(*args, math.e))
   |               ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `math.log(*args)`
   |
87 |         # snapshot: redundant-log-base
   -         print(math.log(*args, math.e))
88 +         print(math.log(*args))
89 |     except TypeError as e:
   |
note: This is an unsafe fix and may change runtime behavior
```
