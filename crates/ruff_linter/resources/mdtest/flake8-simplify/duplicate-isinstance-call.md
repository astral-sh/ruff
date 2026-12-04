# `duplicate-isinstance-call` (`SIM101`)

```toml
target-version = "py315"
lint.select = ["SIM101"]
```

## Merge checks of the same target

Repeated `isinstance` checks joined by `or` can be merged into one call with a tuple of types. The
fix is unsafe.

```py
if isinstance(a, int) or isinstance(a, float):  # snapshot: duplicate-isinstance-call
    pass

# snapshot: duplicate-isinstance-call
if isinstance(a, (int, float)) or isinstance(a, bool):
    pass

# snapshot: duplicate-isinstance-call
if isinstance(a, int) or isinstance(a, float) or isinstance(b, bool):
    pass
```

```snapshot
error[SIM101]: Multiple `isinstance` calls for `a`, merge into a single call
 --> src/mdtest_snippet.py:1:4
  |
1 | if isinstance(a, int) or isinstance(a, float):  # snapshot: duplicate-isinstance-call
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge `isinstance` calls for `a`
  |
  - if isinstance(a, int) or isinstance(a, float):  # snapshot: duplicate-isinstance-call
1 + if isinstance(a, (int, float)):  # snapshot: duplicate-isinstance-call
2 |     pass
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM101]: Multiple `isinstance` calls for `a`, merge into a single call
 --> src/mdtest_snippet.py:5:4
  |
5 | if isinstance(a, (int, float)) or isinstance(a, bool):
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge `isinstance` calls for `a`
  |
4 | # snapshot: duplicate-isinstance-call
  - if isinstance(a, (int, float)) or isinstance(a, bool):
5 + if isinstance(a, (int, float, bool)):
6 |     pass
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM101]: Multiple `isinstance` calls for `a`, merge into a single call
 --> src/mdtest_snippet.py:9:4
  |
9 | if isinstance(a, int) or isinstance(a, float) or isinstance(b, bool):
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge `isinstance` calls for `a`
   |
8  | # snapshot: duplicate-isinstance-call
   - if isinstance(a, int) or isinstance(a, float) or isinstance(b, bool):
9  + if isinstance(a, (int, float)) or isinstance(b, bool):
10 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

An unrelated check may precede the repeated checks, but an intervening check on another target
prevents merging. Parentheses and attribute targets are also handled; a call used as the target is
reported without a fix.

```py
# snapshot: duplicate-isinstance-call
if isinstance(b, bool) or isinstance(a, int) or isinstance(a, float):
    pass

if isinstance(a, int) or isinstance(b, bool) or isinstance(a, float):
    pass

# snapshot: duplicate-isinstance-call
if (isinstance(a, int) or isinstance(a, float)) and isinstance(b, bool):
    pass

# snapshot: duplicate-isinstance-call
if isinstance(a.b, int) or isinstance(a.b, float):
    pass

# snapshot: duplicate-isinstance-call
if isinstance(a(), int) or isinstance(a(), float):
    pass
```

```snapshot
error[SIM101]: Multiple `isinstance` calls for `a`, merge into a single call
  --> src/mdtest_snippet.py:12:4
   |
12 | if isinstance(b, bool) or isinstance(a, int) or isinstance(a, float):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge `isinstance` calls for `a`
   |
11 | # snapshot: duplicate-isinstance-call
   - if isinstance(b, bool) or isinstance(a, int) or isinstance(a, float):
12 + if isinstance(b, bool) or isinstance(a, (int, float)):
13 |     pass
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM101]: Multiple `isinstance` calls for `a`, merge into a single call
  --> src/mdtest_snippet.py:19:5
   |
19 | if (isinstance(a, int) or isinstance(a, float)) and isinstance(b, bool):
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge `isinstance` calls for `a`
   |
18 | # snapshot: duplicate-isinstance-call
   - if (isinstance(a, int) or isinstance(a, float)) and isinstance(b, bool):
19 + if (isinstance(a, (int, float))) and isinstance(b, bool):
20 |     pass
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM101]: Multiple `isinstance` calls for expression, merge into a single call
  --> src/mdtest_snippet.py:23:4
   |
23 | if isinstance(a.b, int) or isinstance(a.b, float):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge `isinstance` calls
   |
22 | # snapshot: duplicate-isinstance-call
   - if isinstance(a.b, int) or isinstance(a.b, float):
23 + if isinstance(a.b, (int, float)):
24 |     pass
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM101]: Multiple `isinstance` calls for expression, merge into a single call
  --> src/mdtest_snippet.py:27:4
   |
27 | if isinstance(a(), int) or isinstance(a(), float):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge `isinstance` calls
```

Other Boolean structures, different targets, and an unrelated condition between the repeated
checks are accepted.

```py
if isinstance(a, int) and isinstance(b, bool) or isinstance(a, float):
    pass

if isinstance(a, bool) or isinstance(b, str):
    pass

if isinstance(a, int) or isinstance(a.b, float):
    pass

# OK
if isinstance(a, int) or unrelated_condition or isinstance(a, float):
    pass
```

## Leading conditions and shadowed isinstance

Leading Boolean operands can remain before the merged check. A locally defined `isinstance`
prevents the diagnostic.

```py
# snapshot: duplicate-isinstance-call
if x or isinstance(a, int) or isinstance(a, float):
    pass

# snapshot: duplicate-isinstance-call
if x or y or isinstance(a, int) or isinstance(a, float) or z:
    pass


def f():
    # OK
    def isinstance(a, b):
        return False

    if isinstance(a, int) or isinstance(a, float):
        pass
```

```snapshot
error[SIM101]: Multiple `isinstance` calls for `a`, merge into a single call
 --> src/mdtest_snippet.py:2:4
  |
2 | if x or isinstance(a, int) or isinstance(a, float):
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge `isinstance` calls for `a`
  |
1 | # snapshot: duplicate-isinstance-call
  - if x or isinstance(a, int) or isinstance(a, float):
2 + if x or isinstance(a, (int, float)):
3 |     pass
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM101]: Multiple `isinstance` calls for `a`, merge into a single call
 --> src/mdtest_snippet.py:6:4
  |
6 | if x or y or isinstance(a, int) or isinstance(a, float) or z:
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge `isinstance` calls for `a`
  |
5 | # snapshot: duplicate-isinstance-call
  - if x or y or isinstance(a, int) or isinstance(a, float) or z:
6 + if x or y or isinstance(a, (int, float)) or z:
7 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

## Parenthesized checks

Parentheses around each call are preserved in the input
([#7455](https://github.com/astral-sh/ruff/issues/7455#issuecomment-1722460483)).

<!-- fmt:off -->

```py
# snapshot: duplicate-isinstance-call
if(isinstance(a, int)) or (isinstance(a, float)):
    pass

```

<!-- fmt:on -->

```snapshot
error[SIM101]: Multiple `isinstance` calls for `a`, merge into a single call
 --> src/mdtest_snippet.py:2:3
  |
2 | if(isinstance(a, int)) or (isinstance(a, float)):
  |   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge `isinstance` calls for `a`
  |
1 | # snapshot: duplicate-isinstance-call
  - if(isinstance(a, int)) or (isinstance(a, float)):
2 + if isinstance(a, (int, float)):
3 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

## Empty and unpacked type tuples

Type tuples can be empty or contain unpacked elements, and the calls themselves may be
parenthesized ([#25061](https://github.com/astral-sh/ruff/pull/25061)).

```py
types = (int,)
# snapshot: duplicate-isinstance-call
isinstance(x, (*types,)) or isinstance(x, ())
# snapshot: duplicate-isinstance-call
isinstance(x, (*types,)) or isinstance(x, (*types,))
# snapshot: duplicate-isinstance-call
isinstance(x, ()) or isinstance(x, int)
# snapshot: duplicate-isinstance-call
isinstance(x, ()) or isinstance(x, ())
# snapshot: duplicate-isinstance-call
((isinstance(x, int)) or isinstance(x, str))
# snapshot: duplicate-isinstance-call
isinstance(x, int) or (isinstance(x, str))
```

```snapshot
error[SIM101]: Multiple `isinstance` calls for `x`, merge into a single call
 --> src/mdtest_snippet.py:3:1
  |
3 | isinstance(x, (*types,)) or isinstance(x, ())
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge `isinstance` calls for `x`
  |
2 | # snapshot: duplicate-isinstance-call
  - isinstance(x, (*types,)) or isinstance(x, ())
3 + isinstance(x, (*types,))
4 | # snapshot: duplicate-isinstance-call
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM101]: Multiple `isinstance` calls for `x`, merge into a single call
 --> src/mdtest_snippet.py:5:1
  |
5 | isinstance(x, (*types,)) or isinstance(x, (*types,))
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge `isinstance` calls for `x`
  |
4 | # snapshot: duplicate-isinstance-call
  - isinstance(x, (*types,)) or isinstance(x, (*types,))
5 + isinstance(x, (*types, *types))
6 | # snapshot: duplicate-isinstance-call
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM101]: Multiple `isinstance` calls for `x`, merge into a single call
 --> src/mdtest_snippet.py:7:1
  |
7 | isinstance(x, ()) or isinstance(x, int)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge `isinstance` calls for `x`
  |
6 | # snapshot: duplicate-isinstance-call
  - isinstance(x, ()) or isinstance(x, int)
7 + isinstance(x, (int))
8 | # snapshot: duplicate-isinstance-call
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM101]: Multiple `isinstance` calls for `x`, merge into a single call
 --> src/mdtest_snippet.py:9:1
  |
9 | isinstance(x, ()) or isinstance(x, ())
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge `isinstance` calls for `x`
   |
8  | # snapshot: duplicate-isinstance-call
   - isinstance(x, ()) or isinstance(x, ())
9  + isinstance(x, ())
10 | # snapshot: duplicate-isinstance-call
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM101]: Multiple `isinstance` calls for `x`, merge into a single call
  --> src/mdtest_snippet.py:11:2
   |
11 | ((isinstance(x, int)) or isinstance(x, str))
   |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge `isinstance` calls for `x`
   |
10 | # snapshot: duplicate-isinstance-call
   - ((isinstance(x, int)) or isinstance(x, str))
11 + (isinstance(x, (int, str)))
12 | # snapshot: duplicate-isinstance-call
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM101]: Multiple `isinstance` calls for `x`, merge into a single call
  --> src/mdtest_snippet.py:13:1
   |
13 | isinstance(x, int) or (isinstance(x, str))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge `isinstance` calls for `x`
   |
12 | # snapshot: duplicate-isinstance-call
   - isinstance(x, int) or (isinstance(x, str))
13 + isinstance(x, (int, str))
   |
note: This is an unsafe fix and may change runtime behavior
```

## Lambda expressions in f-strings

The unsafe fix preserves the original spelling of an f-string target, including lambdas in its
interpolation or format specification.

```py
# snapshot: duplicate-isinstance-call
isinstance(f"{(lambda: 0)}", int) or isinstance(f"{(lambda: 0)}", str)
# snapshot: duplicate-isinstance-call
isinstance(f"{0:{(lambda: 0)}}", int) or isinstance(f"{0:{(lambda: 0)}}", str)
```

```snapshot
error[SIM101]: Multiple `isinstance` calls for expression, merge into a single call
 --> src/mdtest_snippet.py:2:1
  |
2 | isinstance(f"{(lambda: 0)}", int) or isinstance(f"{(lambda: 0)}", str)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge `isinstance` calls
  |
1 | # snapshot: duplicate-isinstance-call
  - isinstance(f"{(lambda: 0)}", int) or isinstance(f"{(lambda: 0)}", str)
2 + isinstance(f"{(lambda: 0)}", (int, str))
3 | # snapshot: duplicate-isinstance-call
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM101]: Multiple `isinstance` calls for expression, merge into a single call
 --> src/mdtest_snippet.py:4:1
  |
4 | isinstance(f"{0:{(lambda: 0)}}", int) or isinstance(f"{0:{(lambda: 0)}}", str)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge `isinstance` calls
  |
3 | # snapshot: duplicate-isinstance-call
  - isinstance(f"{0:{(lambda: 0)}}", int) or isinstance(f"{0:{(lambda: 0)}}", str)
4 + isinstance(f"{0:{(lambda: 0)}}", (int, str))
  |
note: This is an unsafe fix and may change runtime behavior
```

## Escapes in f-string format specifications

The merged call preserves the target expression verbatim. Re-rendering the f-string would change escapes for a quote or brace in the format specification ([#19601](https://github.com/astral-sh/ruff/issues/19601)).

```py
# snapshot: duplicate-isinstance-call
isinstance(f"{0:\x22}", int) or isinstance(f"{0:\x22}", str)
```

```snapshot
error[SIM101]: Multiple `isinstance` calls for expression, merge into a single call
 --> src/mdtest_snippet.py:2:1
  |
2 | isinstance(f"{0:\x22}", int) or isinstance(f"{0:\x22}", str)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge `isinstance` calls
  |
1 | # snapshot: duplicate-isinstance-call
  - isinstance(f"{0:\x22}", int) or isinstance(f"{0:\x22}", str)
2 + isinstance(f"{0:\x22}", (int, str))
3 | # snapshot: duplicate-isinstance-call
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: duplicate-isinstance-call
isinstance(f"{0:\x7b}", int) or isinstance(f"{0:\x7b}", str)
```

```snapshot
error[SIM101]: Multiple `isinstance` calls for expression, merge into a single call
 --> src/mdtest_snippet.py:4:1
  |
4 | isinstance(f"{0:\x7b}", int) or isinstance(f"{0:\x7b}", str)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge `isinstance` calls
  |
3 | # snapshot: duplicate-isinstance-call
  - isinstance(f"{0:\x7b}", int) or isinstance(f"{0:\x7b}", str)
4 + isinstance(f"{0:\x7b}", (int, str))
  |
note: This is an unsafe fix and may change runtime behavior
```
