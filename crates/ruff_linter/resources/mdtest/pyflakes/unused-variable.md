# `unused-variable` (`F841`)

## Unpacking and chained assignments

```toml
target-version = "py315"
lint.select = ["F841"]
```

Unpacking a value whose contents Ruff cannot determine is accepted. When the right-hand side is
an explicit tuple literal, unused targets are instead renamed with an underscore.

```py
def f(tup):
    x, y = tup
```

<!-- fmt:off -->

```py
def f():
    # snapshot: unused-variable
    # snapshot: unused-variable
    x, y = 1, 2  # this triggers F841 as it's just a simple assignment where unpacking isn't needed
```

```snapshot
error[F841]: Local variable `x` is assigned to but never used
 --> src/mdtest_snippet.py:6:5
  |
6 |     x, y = 1, 2  # this triggers F841 as it's just a simple assignment where unpacking isn't needed
  |     ^
help: Remove assignment to unused variable `x`
  |
5 |     # snapshot: unused-variable
  -     x, y = 1, 2  # this triggers F841 as it's just a simple assignment where unpacking isn't needed
6 +     _x, y = 1, 2  # this triggers F841 as it's just a simple assignment where unpacking isn't needed
7 | def f():
  |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `y` is assigned to but never used
 --> src/mdtest_snippet.py:6:8
  |
6 |     x, y = 1, 2  # this triggers F841 as it's just a simple assignment where unpacking isn't needed
  |        ^
help: Remove assignment to unused variable `y`
  |
5 |     # snapshot: unused-variable
  -     x, y = 1, 2  # this triggers F841 as it's just a simple assignment where unpacking isn't needed
6 +     x, _y = 1, 2  # this triggers F841 as it's just a simple assignment where unpacking isn't needed
7 | def f():
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Reading selected unpacked targets and the chained assignment name is accepted. An unused chained
name can be removed from either assignment position.

```py
def f():
    (x, y) = coords = 1, 2
    if x > 1:
        print(coords)


def f():
    # snapshot: unused-variable
    (x, y) = coords = 1, 2


def f():
    # snapshot: unused-variable
    coords = (x, y) = 1, 2
```

```snapshot
error[F841]: Local variable `coords` is assigned to but never used
  --> src/mdtest_snippet.py:15:14
   |
15 |     (x, y) = coords = 1, 2
   |              ^^^^^^
help: Remove assignment to unused variable `coords`
   |
14 |     # snapshot: unused-variable
   -     (x, y) = coords = 1, 2
15 +     (x, y) = 1, 2
16 |
   |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `coords` is assigned to but never used
  --> src/mdtest_snippet.py:20:5
   |
20 |     coords = (x, y) = 1, 2
   |     ^^^^^^
help: Remove assignment to unused variable `coords`
   |
19 |     # snapshot: unused-variable
   -     coords = (x, y) = 1, 2
20 +     (x, y) = 1, 2
21 | def f():
   |
note: This is an unsafe fix and may change runtime behavior
```

Each unused target in two destructuring assignments has its own unsafe rename.

```py
def f():
    # snapshot: unused-variable
    # snapshot: unused-variable
    # snapshot: unused-variable
    # snapshot: unused-variable
    (a, b) = (x, y) = 1, 2  # this triggers F841 on everything
```

```snapshot
error[F841]: Local variable `a` is assigned to but never used
  --> src/mdtest_snippet.py:26:6
   |
26 |     (a, b) = (x, y) = 1, 2  # this triggers F841 on everything
   |      ^
help: Remove assignment to unused variable `a`
   |
25 |     # snapshot: unused-variable
   -     (a, b) = (x, y) = 1, 2  # this triggers F841 on everything
26 +     (_a, b) = (x, y) = 1, 2  # this triggers F841 on everything
   |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `b` is assigned to but never used
  --> src/mdtest_snippet.py:26:9
   |
26 |     (a, b) = (x, y) = 1, 2  # this triggers F841 on everything
   |         ^
help: Remove assignment to unused variable `b`
   |
25 |     # snapshot: unused-variable
   -     (a, b) = (x, y) = 1, 2  # this triggers F841 on everything
26 +     (a, _b) = (x, y) = 1, 2  # this triggers F841 on everything
   |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `x` is assigned to but never used
  --> src/mdtest_snippet.py:26:15
   |
26 |     (a, b) = (x, y) = 1, 2  # this triggers F841 on everything
   |               ^
help: Remove assignment to unused variable `x`
   |
25 |     # snapshot: unused-variable
   -     (a, b) = (x, y) = 1, 2  # this triggers F841 on everything
26 +     (a, b) = (_x, y) = 1, 2  # this triggers F841 on everything
   |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `y` is assigned to but never used
  --> src/mdtest_snippet.py:26:18
   |
26 |     (a, b) = (x, y) = 1, 2  # this triggers F841 on everything
   |                  ^
help: Remove assignment to unused variable `y`
   |
25 |     # snapshot: unused-variable
   -     (a, b) = (x, y) = 1, 2  # this triggers F841 on everything
26 +     (a, b) = (x, _y) = 1, 2  # this triggers F841 on everything
   |
note: This is an unsafe fix and may change runtime behavior
```

## Slice indexes and local type aliases

```toml
target-version = "py315"
lint.select = ["F841"]
```

Using a local variable in a slice index and using a local alias in an annotation both count as uses
(regressions for [#1552](https://github.com/astral-sh/ruff/issues/1552) and
[#2603](https://github.com/astral-sh/ruff/issues/2603)).

```py
from __future__ import annotations


def f():
    x = 0
    list()[x:]


def f():
    KeyTupleT = tuple[str, ...]

    keys_checked: set[KeyTupleT] = set()
    return keys_checked
```

## Binding behavior with all Pyflakes rules enabled

```toml
target-version = "py315"
lint.select = ["F"]
```

### Builtin after an exception target

The exception target `len` is unused. After the handler, `len` resolves to the built-in function;
Ruff safely removes the unused target.

```py
try:
    pass
# snapshot: unused-variable
except Exception as len:
    pass

print(len)
```

```snapshot
error[F841]: Local variable `len` is assigned to but never used
 --> src/mdtest_snippet.py:4:21
  |
4 | except Exception as len:
  |                     ^^^
help: Remove assignment to unused variable `len`
  |
3 | # snapshot: unused-variable
  - except Exception as len:
4 + except Exception:
5 |     pass
  |
```

### Class implicit __qualname__

A class’s implicit `__qualname__` does not use a local assignment in the enclosing function.

```py
def f():
    # snapshot: unused-variable
    __qualname__ = 1

    class Foo:
        __qualname__
```

```snapshot
error[F841]: Local variable `__qualname__` is assigned to but never used
 --> src/mdtest_snippet.py:3:5
  |
3 |     __qualname__ = 1
  |     ^^^^^^^^^^^^
help: Remove assignment to unused variable `__qualname__`
  |
2 |     # snapshot: unused-variable
  -     __qualname__ = 1
3 |
  |
note: This is an unsafe fix and may change runtime behavior
```

TODO: Report unused starred unpacking targets in preview mode.

### Starred final target

In stable mode, destructuring an arbitrary iterable does not report its starred target as unused.

```py
def f():
    a, *b = range(10)
```

### Parenthesized starred first target

The same rule applies to a starred first target inside parenthesized unpacking.

```py
def f():
    (*a, b) = range(10)
```

### Starred middle target in a list

A starred middle target in list unpacking is accepted too.

```py
def f():
    [a, *b, c] = range(10)
```

### Assignment after a bare annotation

A bare annotation does not make the subsequent assignment used.

```py
def f():
    x: int
    # snapshot: unused-variable
    x = 3
```

```snapshot
error[F841]: Local variable `x` is assigned to but never used
 --> src/mdtest_snippet.py:4:5
  |
4 |     x = 3
  |     ^
help: Remove assignment to unused variable `x`
  |
3 |     # snapshot: unused-variable
  -     x = 3
  |
note: This is an unsafe fix and may change runtime behavior
```

### Exception target shadows a local binding

Ruff reports the unused exception target and does not report the later load as undefined.

```py
def f():
    x = 1

    try:
        1 / 0
    # snapshot: unused-variable
    except Exception as x:
        pass

    # No error here, though it should arguably be an F821 error. `x` will
    # be unbound after the `except` block (assuming an exception is raised
    # and caught).
    print(x)
```

```snapshot
error[F841]: Local variable `x` is assigned to but never used
 --> src/mdtest_snippet.py:7:25
  |
7 |     except Exception as x:
  |                         ^
help: Remove assignment to unused variable `x`
  |
6 |     # snapshot: unused-variable
  -     except Exception as x:
7 +     except Exception:
8 |         pass
  |
```

### Two exception targets shadow a local binding

Each handler has its own unused target; the later load is still accepted.

```py
def f():
    x = 1

    try:
        1 / 0
    # snapshot: unused-variable
    except ValueError as x:
        pass
    # snapshot: unused-variable
    except ImportError as x:
        pass

    # No error here, though it should arguably be an F821 error. `x` will
    # be unbound after the `except` block (assuming an exception is raised
    # and caught).
    print(x)
```

```snapshot
error[F841]: Local variable `x` is assigned to but never used
 --> src/mdtest_snippet.py:7:26
  |
7 |     except ValueError as x:
  |                          ^
help: Remove assignment to unused variable `x`
  |
6 |     # snapshot: unused-variable
  -     except ValueError as x:
7 +     except ValueError:
8 |         pass
  |

error[F841]: Local variable `x` is assigned to but never used
  --> src/mdtest_snippet.py:10:27
   |
10 |     except ImportError as x:
   |                           ^
help: Remove assignment to unused variable `x`
   |
9  |     # snapshot: unused-variable
   -     except ImportError as x:
10 +     except ImportError:
11 |         pass
   |
```

### Exception target shadows a previously read binding

An earlier read of the shadowed name does not count as a use of the exception target. Each unused
handler is reported, while subsequent reads and deletion of the shadowed local name are accepted.

```py
e = None
print(e)
try:
    0 / 1
# error: 21 [unused-variable] "Local variable `e` is assigned to but never used"
except Exception as e:
    pass
print(e)
try:
    1 / 0
# error: 29 [unused-variable] "Local variable `e` is assigned to but never used"
except ZeroDivisionError as e:
    pass
print(e)
del e
```

Using the exception target inside the handler body suppresses the unused-variable diagnostic, while
an unused `except*` target shadowing a previously read binding is still reported.

```py
used_e = None
print(used_e)
try:
    0 / 1
except Exception as used_e:
    print(used_e)

group_e = None
print(group_e)
try:
    0 / 1
# error: 22 [unused-variable] "Local variable `group_e` is assigned to but never used"
except* Exception as group_e:
    pass
```

### Nested exception target shadows a used exception target

Reading the outer exception target does not count as a use of an inner shadowing exception target.

```py
try:
    1 / 0
except Exception as e:
    print(e)
    try:
        1 / 0
    # error: 26 [unused-variable] "Local variable `e` is assigned to but never used"
    except ValueError as e:
        pass
```

### Nested exception targets and a module binding

Both exception targets are unused. The inner exception target makes `x` local to the nested function, but Ruff does not report the later load as undefined.

```py
x = 1


def f():
    try:
        pass
    # snapshot: unused-variable
    except ValueError as x:
        pass

    def g():
        try:
            pass
        # snapshot: unused-variable
        except ValueError as x:
            pass

        # Ruff does not report this load as undefined.
        print(x)
```

```snapshot
error[F841]: Local variable `x` is assigned to but never used
 --> src/mdtest_snippet.py:8:26
  |
8 |     except ValueError as x:
  |                          ^
help: Remove assignment to unused variable `x`
  |
7 |     # snapshot: unused-variable
  -     except ValueError as x:
8 +     except ValueError:
9 |         pass
  |

error[F841]: Local variable `x` is assigned to but never used
  --> src/mdtest_snippet.py:15:30
   |
15 |         except ValueError as x:
   |                              ^
help: Remove assignment to unused variable `x`
   |
14 |         # snapshot: unused-variable
   -         except ValueError as x:
15 +         except ValueError:
16 |             pass
   |
```

### Exception target and a module binding

An exception target makes the name local to the function. Ruff marks removal of the unused target as safe and reports the later read as a local name referenced before assignment.

```py
x = 1


def f():
    try:
        pass
    # snapshot: unused-variable
    except ValueError as x:
        pass

    # error: 11 [undefined-local] "Local variable `x` referenced before assignment"
    print(x)
```

```snapshot
error[F841]: Local variable `x` is assigned to but never used
 --> src/mdtest_snippet.py:8:26
  |
8 |     except ValueError as x:
  |                          ^
help: Remove assignment to unused variable `x`
  |
7 |     # snapshot: unused-variable
  -     except ValueError as x:
8 +     except ValueError:
9 |         pass
  |
```

### Repeated exception targets

Each sequential handler has an unused target, and repeating the handler does not make the later read valid.

```py
x = 1


def f():
    try:
        pass
    # error: 26 [unused-variable] "Local variable `x` is assigned to but never used"
    except ValueError as x:
        pass

    try:
        pass
    # snapshot: unused-variable
    except ValueError as x:
        pass

    # error: 11 [undefined-local] "Local variable `x` referenced before assignment"
    print(x)
```

```snapshot
error[F841]: Local variable `x` is assigned to but never used
  --> src/mdtest_snippet.py:14:26
   |
14 |     except ValueError as x:
   |                          ^
help: Remove assignment to unused variable `x`
   |
13 |     # snapshot: unused-variable
   -     except ValueError as x:
14 +     except ValueError:
15 |         pass
   |
```

### Exception target and a class binding

A class attribute does not supply the unbound name inside a nested function. Ruff removes the unused exception target and reports the later read as undefined.

```py
class C:
    x = 1

    def f():
        try:
            pass
        # snapshot: unused-variable
        except ValueError as x:
            pass

        # error: 15 [undefined-name] "Undefined name `x`"
        print(x)
```

```snapshot
error[F841]: Local variable `x` is assigned to but never used
 --> src/mdtest_snippet.py:8:30
  |
8 |         except ValueError as x:
  |                              ^
help: Remove assignment to unused variable `x`
  |
7 |         # snapshot: unused-variable
  -         except ValueError as x:
8 +         except ValueError:
9 |             pass
  |
```

## Context manager targets

```toml
target-version = "py315"
lint.select = ["F841"]
```

Unused names bound by a context manager can be removed. A destructured target whose contents Ruff cannot determine is accepted.

<!-- fmt:off -->

```py
def f():
    # snapshot: unused-variable
    with foo() as x1:
        pass

    with foo() as (x2, y2):
        pass

    # snapshot: unused-variable
    # snapshot: unused-variable
    # snapshot: unused-variable
    with (foo() as x3, foo() as y3, foo() as z3):
        pass

```

```snapshot
error[F841]: Local variable `x1` is assigned to but never used
 --> src/mdtest_snippet.py:3:19
  |
3 |     with foo() as x1:
  |                   ^^
help: Remove assignment to unused variable `x1`
  |
2 |     # snapshot: unused-variable
  -     with foo() as x1:
3 +     with foo():
4 |         pass
  |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `x3` is assigned to but never used
  --> src/mdtest_snippet.py:12:20
   |
12 |     with (foo() as x3, foo() as y3, foo() as z3):
   |                    ^^
help: Remove assignment to unused variable `x3`
   |
11 |     # snapshot: unused-variable
   -     with (foo() as x3, foo() as y3, foo() as z3):
12 +     with (foo(), foo() as y3, foo() as z3):
13 |         pass
   |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `y3` is assigned to but never used
  --> src/mdtest_snippet.py:12:33
   |
12 |     with (foo() as x3, foo() as y3, foo() as z3):
   |                                 ^^
help: Remove assignment to unused variable `y3`
   |
11 |     # snapshot: unused-variable
   -     with (foo() as x3, foo() as y3, foo() as z3):
12 +     with (foo() as x3, foo(), foo() as z3):
13 |         pass
   |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `z3` is assigned to but never used
  --> src/mdtest_snippet.py:12:46
   |
12 |     with (foo() as x3, foo() as y3, foo() as z3):
   |                                              ^^
help: Remove assignment to unused variable `z3`
   |
11 |     # snapshot: unused-variable
   -     with (foo() as x3, foo() as y3, foo() as z3):
12 +     with (foo() as x3, foo() as y3, foo()):
13 |         pass
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Parentheses around the context manager or target do not prevent the fix; tuple targets remain accepted.

<!-- fmt:off -->

```py
def f():
    # snapshot: unused-variable
    with Nested(m) as (cm):
        pass


def f():
    # snapshot: unused-variable
    with (Nested(m) as (cm),):
        pass


def f():
    with Nested(m) as (x, y):
        pass


def f():
    # snapshot: unused-variable
    with (Nested(m)) as (cm):
        pass

```

```snapshot
error[F841]: Local variable `cm` is assigned to but never used
  --> src/mdtest_snippet.py:17:24
   |
17 |     with Nested(m) as (cm):
   |                        ^^
help: Remove assignment to unused variable `cm`
   |
16 |     # snapshot: unused-variable
   -     with Nested(m) as (cm):
17 +     with Nested(m):
18 |         pass
   |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `cm` is assigned to but never used
  --> src/mdtest_snippet.py:23:25
   |
23 |     with (Nested(m) as (cm),):
   |                         ^^
help: Remove assignment to unused variable `cm`
   |
22 |     # snapshot: unused-variable
   -     with (Nested(m) as (cm),):
23 +     with (Nested(m),):
24 |         pass
   |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `cm` is assigned to but never used
  --> src/mdtest_snippet.py:34:26
   |
34 |     with (Nested(m)) as (cm):
   |                          ^^
help: Remove assignment to unused variable `cm`
   |
33 |     # snapshot: unused-variable
   -     with (Nested(m)) as (cm):
34 +     with (Nested(m)):
35 |         pass
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Unpacking and chained targets

```toml
target-version = "py315"
lint.select = ["F841"]
```

Unused names in explicit tuple unpacking can be renamed, while unused links in a chained assignment can be removed.

```py
def f():
    # snapshot: unused-variable
    # snapshot: unused-variable
    (x1, y1) = (1, 2)
    # snapshot: unused-variable
    (x2, y2) = coords2 = (1, 2)
    # snapshot: unused-variable
    coords3 = (x3, y3) = (1, 2)
```

```snapshot
error[F841]: Local variable `x1` is assigned to but never used
 --> src/mdtest_snippet.py:4:6
  |
4 |     (x1, y1) = (1, 2)
  |      ^^
help: Remove assignment to unused variable `x1`
  |
3 |     # snapshot: unused-variable
  -     (x1, y1) = (1, 2)
4 +     (_x1, y1) = (1, 2)
5 |     # snapshot: unused-variable
  |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `y1` is assigned to but never used
 --> src/mdtest_snippet.py:4:10
  |
4 |     (x1, y1) = (1, 2)
  |          ^^
help: Remove assignment to unused variable `y1`
  |
3 |     # snapshot: unused-variable
  -     (x1, y1) = (1, 2)
4 +     (x1, _y1) = (1, 2)
5 |     # snapshot: unused-variable
  |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `coords2` is assigned to but never used
 --> src/mdtest_snippet.py:6:16
  |
6 |     (x2, y2) = coords2 = (1, 2)
  |                ^^^^^^^
help: Remove assignment to unused variable `coords2`
  |
5 |     # snapshot: unused-variable
  -     (x2, y2) = coords2 = (1, 2)
6 +     (x2, y2) = (1, 2)
7 |     # snapshot: unused-variable
  |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `coords3` is assigned to but never used
 --> src/mdtest_snippet.py:8:5
  |
8 |     coords3 = (x3, y3) = (1, 2)
  |     ^^^^^^^
help: Remove assignment to unused variable `coords3`
  |
7 |     # snapshot: unused-variable
  -     coords3 = (x3, y3) = (1, 2)
8 +     (x3, y3) = (1, 2)
9 | def f():
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
def f():
    # snapshot: unused-variable
    # snapshot: unused-variable
    toplevel = tt = lexer.get_token()


def f():
    # snapshot: unused-variable
    toplevel = (a, b) = lexer.get_token()


def f():
    # snapshot: unused-variable
    (a, b) = toplevel = lexer.get_token()


def f():
    # snapshot: unused-variable
    # snapshot: unused-variable
    toplevel = tt = 1
```

```snapshot
error[F841]: Local variable `toplevel` is assigned to but never used
  --> src/mdtest_snippet.py:12:5
   |
12 |     toplevel = tt = lexer.get_token()
   |     ^^^^^^^^
help: Remove assignment to unused variable `toplevel`
   |
11 |     # snapshot: unused-variable
   -     toplevel = tt = lexer.get_token()
12 +     tt = lexer.get_token()
13 |
   |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `tt` is assigned to but never used
  --> src/mdtest_snippet.py:12:16
   |
12 |     toplevel = tt = lexer.get_token()
   |                ^^
help: Remove assignment to unused variable `tt`
   |
11 |     # snapshot: unused-variable
   -     toplevel = tt = lexer.get_token()
12 +     toplevel = lexer.get_token()
13 |
   |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `toplevel` is assigned to but never used
  --> src/mdtest_snippet.py:17:5
   |
17 |     toplevel = (a, b) = lexer.get_token()
   |     ^^^^^^^^
help: Remove assignment to unused variable `toplevel`
   |
16 |     # snapshot: unused-variable
   -     toplevel = (a, b) = lexer.get_token()
17 +     (a, b) = lexer.get_token()
18 |
   |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `toplevel` is assigned to but never used
  --> src/mdtest_snippet.py:22:14
   |
22 |     (a, b) = toplevel = lexer.get_token()
   |              ^^^^^^^^
help: Remove assignment to unused variable `toplevel`
   |
21 |     # snapshot: unused-variable
   -     (a, b) = toplevel = lexer.get_token()
22 +     (a, b) = lexer.get_token()
23 |
   |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `toplevel` is assigned to but never used
  --> src/mdtest_snippet.py:28:5
   |
28 |     toplevel = tt = 1
   |     ^^^^^^^^
help: Remove assignment to unused variable `toplevel`
   |
27 |     # snapshot: unused-variable
   -     toplevel = tt = 1
28 +     tt = 1
29 | def f():
   |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `tt` is assigned to but never used
  --> src/mdtest_snippet.py:28:16
   |
28 |     toplevel = tt = 1
   |                ^^
help: Remove assignment to unused variable `tt`
   |
27 |     # snapshot: unused-variable
   -     toplevel = tt = 1
28 +     toplevel = 1
29 | def f():
   |
note: This is an unsafe fix and may change runtime behavior
```

Parenthesized assignment targets retain their grouping.

<!-- fmt:off -->

```py
def f():
    (x) = foo()
    ((x)) = foo()
    # snapshot: unused-variable
    (x) = (y.z) = foo()
```

```snapshot
error[F841]: Local variable `x` is assigned to but never used
  --> src/mdtest_snippet.py:33:6
   |
33 |     (x) = (y.z) = foo()
   |      ^
help: Remove assignment to unused variable `x`
   |
32 |     # snapshot: unused-variable
   -     (x) = (y.z) = foo()
33 +     (y.z) = foo()
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Unused exception targets

```toml
target-version = "py315"
lint.select = ["F841"]
```

An unused exception alias can be removed safely, including a tuple exception type and irregular spacing before the colon.

```py
def f():
    try:
        1 / 0
    # snapshot: unused-variable
    except ValueError as x1:
        pass

    try:
        1 / 0
    # snapshot: unused-variable
    except (ValueError, ZeroDivisionError) as x2:
        pass
```

```snapshot
error[F841]: Local variable `x1` is assigned to but never used
 --> src/mdtest_snippet.py:5:26
  |
5 |     except ValueError as x1:
  |                          ^^
help: Remove assignment to unused variable `x1`
  |
4 |     # snapshot: unused-variable
  -     except ValueError as x1:
5 +     except ValueError:
6 |         pass
  |

error[F841]: Local variable `x2` is assigned to but never used
  --> src/mdtest_snippet.py:11:47
   |
11 |     except (ValueError, ZeroDivisionError) as x2:
   |                                               ^^
help: Remove assignment to unused variable `x2`
   |
10 |     # snapshot: unused-variable
   -     except (ValueError, ZeroDivisionError) as x2:
11 +     except (ValueError, ZeroDivisionError):
12 |         pass
   |
```

<!-- fmt:off -->

```py
def f() -> None:
    try:
        print("hello")
    # snapshot: unused-variable
    except A as e :
        print("oh no!")

```

```snapshot
error[F841]: Local variable `e` is assigned to but never used
  --> src/mdtest_snippet.py:17:17
   |
17 |     except A as e :
   |                 ^
help: Remove assignment to unused variable `e`
   |
16 |     # snapshot: unused-variable
   -     except A as e :
17 +     except A:
18 |         print("oh no!")
   |
```

<!-- fmt:on -->

## Pattern capture targets

```toml
target-version = "py315"
lint.select = ["F841"]
```

Unused names captured by a match pattern are reported without a fix.

```py
def f(provided: int) -> int:
    match provided:
        # snapshot: unused-variable
        case [_, *x]:
            pass


def f(provided: int) -> int:
    match provided:
        # snapshot: unused-variable
        case x:
            pass


def f(provided: int) -> int:
    match provided:
        # snapshot: unused-variable
        # snapshot: unused-variable
        case Foo(bar) as x:
            pass


def f(provided: int) -> int:
    match provided:
        # snapshot: unused-variable
        case {"foo": 0, **x}:
            pass


def f(provided: int) -> int:
    match provided:
        # snapshot: unused-variable
        case {**x}:
            pass
```

```snapshot
error[F841]: Local variable `x` is assigned to but never used
 --> src/mdtest_snippet.py:4:19
  |
4 |         case [_, *x]:
  |                   ^
help: Remove assignment to unused variable `x`

error[F841]: Local variable `x` is assigned to but never used
  --> src/mdtest_snippet.py:11:14
   |
11 |         case x:
   |              ^
help: Remove assignment to unused variable `x`

error[F841]: Local variable `bar` is assigned to but never used
  --> src/mdtest_snippet.py:19:18
   |
19 |         case Foo(bar) as x:
   |                  ^^^
help: Remove assignment to unused variable `bar`

error[F841]: Local variable `x` is assigned to but never used
  --> src/mdtest_snippet.py:19:26
   |
19 |         case Foo(bar) as x:
   |                          ^
help: Remove assignment to unused variable `x`

error[F841]: Local variable `x` is assigned to but never used
  --> src/mdtest_snippet.py:26:27
   |
26 |         case {"foo": 0, **x}:
   |                           ^
help: Remove assignment to unused variable `x`

error[F841]: Local variable `x` is assigned to but never used
  --> src/mdtest_snippet.py:33:17
   |
33 |         case {**x}:
   |                 ^
help: Remove assignment to unused variable `x`
```

## Global assignments

```toml
target-version = "py315"
lint.select = ["F841"]
```

Assignments to a declared global do not introduce unused local variables.

```py
global CONSTANT


def f() -> None:
    global CONSTANT
    CONSTANT = 1
    CONSTANT = 2
```

## Removing unused assignments

```toml
target-version = "py315"
lint.select = ["F841"]
```

An unused assignment can be deleted with an unsafe fix. Used assignments remain in place.

```py
def f():
    # snapshot: unused-variable
    x = 1
    # error: 5 [unused-variable] "Local variable `y` is assigned to but never used"
    y = 2

    z = 3
    print(z)
```

```snapshot
error[F841]: Local variable `x` is assigned to but never used
 --> src/mdtest_snippet.py:3:5
  |
3 |     x = 1
  |     ^
help: Remove assignment to unused variable `x`
  |
2 |     # snapshot: unused-variable
  -     x = 1
3 |     # error: 5 [unused-variable] "Local variable `y` is assigned to but never used"
  |
note: This is an unsafe fix and may change runtime behavior
```

The same deletion applies to an assignment with a type annotation.

```py
def f():
    # snapshot: unused-variable
    x: int = 1
    # error: 5 [unused-variable] "Local variable `y` is assigned to but never used"
    y: int = 2

    z: int = 3
    print(z)
```

```snapshot
error[F841]: Local variable `x` is assigned to but never used
  --> src/mdtest_snippet.py:11:5
   |
11 |     x: int = 1
   |     ^
help: Remove assignment to unused variable `x`
   |
10 |     # snapshot: unused-variable
   -     x: int = 1
11 |     # error: 5 [unused-variable] "Local variable `y` is assigned to but never used"
   |
note: This is an unsafe fix and may change runtime behavior
```

For a chained assignment, Ruff removes only the unused target and keeps the target used later.

```py
def f():
    # snapshot: unused-variable
    toplevel = tt = lexer.get_token()
    if not tt:
        break
```

```snapshot
error[F841]: Local variable `toplevel` is assigned to but never used
  --> src/mdtest_snippet.py:19:5
   |
19 |     toplevel = tt = lexer.get_token()
   |     ^^^^^^^^
help: Remove assignment to unused variable `toplevel`
   |
18 |     # snapshot: unused-variable
   -     toplevel = tt = lexer.get_token()
19 +     tt = lexer.get_token()
20 |     if not tt:
   |
note: This is an unsafe fix and may change runtime behavior
```

Deleting the last unused assignment preserves the other statements in the function. A blank line before the assignment does not prevent its deletion.

```py
def f():
    # error: 5 [unused-variable] "Local variable `x` is assigned to but never used"
    x = 1
    y = 2  # snapshot: unused-variable


def f():
    # error: 5 [unused-variable] "Local variable `x` is assigned to but never used"
    x = 1

    y = 2  # snapshot: unused-variable


pass
```

```snapshot
error[F841]: Local variable `y` is assigned to but never used
  --> src/mdtest_snippet.py:25:5
   |
25 |     y = 2  # snapshot: unused-variable
   |     ^
help: Remove assignment to unused variable `y`
   |
24 |     x = 1
   -     y = 2  # snapshot: unused-variable
25 |
   |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `y` is assigned to but never used
  --> src/mdtest_snippet.py:32:5
   |
32 |     y = 2  # snapshot: unused-variable
   |     ^
help: Remove assignment to unused variable `y`
   |
31 |
   -     y = 2  # snapshot: unused-variable
32 |
   |
note: This is an unsafe fix and may change runtime behavior
```

## Continued conditional expressions

Removing an unused binding retains calls whose result is discarded, but removes assignments whose
conditional expressions have no side effects. Parenthesized and backslash-continued expressions
keep their source spelling in the edit.

```toml
target-version = "py315"
lint.select = ["F841"]
```

<!-- fmt:off -->

```py
"""Test case for fixing F841 violations."""


def f(a, b):
    # snapshot: unused-variable
    x = (
        a()
        if a is not None
        else b
    )

    # snapshot: unused-variable
    y = \
        a() if a is not None else b


def f(a, b):
    # snapshot: unused-variable
    x = (
        a
        if a is not None
        else b
    )

    # snapshot: unused-variable
    y = \
        a if a is not None else b


pass

```

```snapshot
error[F841]: Local variable `x` is assigned to but never used
 --> src/mdtest_snippet.py:6:5
  |
6 |     x = (
  |     ^
help: Remove assignment to unused variable `x`
  |
5 |     # snapshot: unused-variable
  -     x = (
6 +     (
7 |         a()
  |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `y` is assigned to but never used
  --> src/mdtest_snippet.py:13:5
   |
13 |     y = \
   |     ^
help: Remove assignment to unused variable `y`
   |
12 |     # snapshot: unused-variable
   -     y = \
   -         a() if a is not None else b
13 +     a() if a is not None else b
14 |
   |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `x` is assigned to but never used
  --> src/mdtest_snippet.py:19:5
   |
19 |     x = (
   |     ^
help: Remove assignment to unused variable `x`
   |
18 |     # snapshot: unused-variable
   -     x = (
   -         a
   -         if a is not None
   -         else b
   -     )
19 |
   |
note: This is an unsafe fix and may change runtime behavior

error[F841]: Local variable `y` is assigned to but never used
  --> src/mdtest_snippet.py:26:5
   |
26 |     y = \
   |     ^
help: Remove assignment to unused variable `y`
   |
25 |     # snapshot: unused-variable
   -     y = \
   -         a if a is not None else b
26 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
