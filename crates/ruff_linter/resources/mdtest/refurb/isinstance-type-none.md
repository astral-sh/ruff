# `isinstance-type-none` (`FURB168`)

```toml
target-version = "py315"
lint.select = ["FURB168"]
```

## Checks that only match None

An `isinstance` check for `type(None)` can use `is None` instead. The safe fix handles compound
tested expressions, a tuple of None types, and surrounding operators.

```py
foo: object


# snapshot: isinstance-type-none
if isinstance(foo, type(None)):
    pass

# snapshot: isinstance-type-none
if isinstance(foo and bar, type(None)):
    pass

# snapshot: isinstance-type-none
if isinstance(foo, (type(None), type(None), type(None))):
    pass

# snapshot: isinstance-type-none
if isinstance(foo, type(None)) is True:
    pass

# snapshot: isinstance-type-none
if -isinstance(foo, type(None)):
    pass
```

```snapshot
error[FURB168]: Prefer `is` operator over `isinstance` to check if an object is `None`
 --> src/mdtest_snippet.py:5:4
  |
5 | if isinstance(foo, type(None)):
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `is` operator
  |
4 | # snapshot: isinstance-type-none
  - if isinstance(foo, type(None)):
5 + if foo is None:
6 |     pass
  |


error[FURB168]: Prefer `is` operator over `isinstance` to check if an object is `None`
 --> src/mdtest_snippet.py:9:4
  |
9 | if isinstance(foo and bar, type(None)):
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `is` operator
   |
8  | # snapshot: isinstance-type-none
   - if isinstance(foo and bar, type(None)):
9  + if (foo and bar) is None:
10 |     pass
   |


error[FURB168]: Prefer `is` operator over `isinstance` to check if an object is `None`
  --> src/mdtest_snippet.py:13:4
   |
13 | if isinstance(foo, (type(None), type(None), type(None))):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `is` operator
   |
12 | # snapshot: isinstance-type-none
   - if isinstance(foo, (type(None), type(None), type(None))):
13 + if foo is None:
14 |     pass
   |


error[FURB168]: Prefer `is` operator over `isinstance` to check if an object is `None`
  --> src/mdtest_snippet.py:17:4
   |
17 | if isinstance(foo, type(None)) is True:
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `is` operator
   |
16 | # snapshot: isinstance-type-none
   - if isinstance(foo, type(None)) is True:
17 + if (foo is None) is True:
18 |     pass
   |


error[FURB168]: Prefer `is` operator over `isinstance` to check if an object is `None`
  --> src/mdtest_snippet.py:21:5
   |
21 | if -isinstance(foo, type(None)):
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `is` operator
   |
20 | # snapshot: isinstance-type-none
   - if -isinstance(foo, type(None)):
21 + if -(foo is None):
22 |     pass
   |
```

A union containing only None types can be rewritten, including a parenthesized nested union.

<!-- fmt:off -->

```py
# snapshot: isinstance-type-none
if isinstance(foo, None | type(None)):
    pass

# snapshot: isinstance-type-none
if isinstance(foo, type(None) | type(None)):
    pass

# A bit contrived, but is both technically valid and equivalent to the above.
# snapshot: isinstance-type-none
if isinstance(foo, (type(None) | ((((type(None))))) | ((None | type(None))))):
    pass

```

<!-- fmt:on -->

```snapshot
error[FURB168]: Prefer `is` operator over `isinstance` to check if an object is `None`
  --> src/mdtest_snippet.py:24:4
   |
24 | if isinstance(foo, None | type(None)):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `is` operator
   |
23 | # snapshot: isinstance-type-none
   - if isinstance(foo, None | type(None)):
24 + if foo is None:
25 |     pass
   |


error[FURB168]: Prefer `is` operator over `isinstance` to check if an object is `None`
  --> src/mdtest_snippet.py:28:4
   |
28 | if isinstance(foo, type(None) | type(None)):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `is` operator
   |
27 | # snapshot: isinstance-type-none
   - if isinstance(foo, type(None) | type(None)):
28 + if foo is None:
29 |     pass
   |


error[FURB168]: Prefer `is` operator over `isinstance` to check if an object is `None`
  --> src/mdtest_snippet.py:33:4
   |
33 | if isinstance(foo, (type(None) | ((((type(None))))) | ((None | type(None))))):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `is` operator
   |
32 | # snapshot: isinstance-type-none
   - if isinstance(foo, (type(None) | ((((type(None))))) | ((None | type(None))))):
33 + if foo is None:
34 |     pass
   |
```

The analogous `typing.Union` forms are recognized. Passing `None` directly to `isinstance` is not
rewritten.

```py
if isinstance(
    foo,  # Comment
    None,
):
    ...

from typing import Union

# snapshot: isinstance-type-none
if isinstance(foo, Union[None]):
    ...

# error: [isinstance-type-none] "Prefer `is` operator over `isinstance` to check if an object is `None`"
if isinstance(foo, Union[None, None]):
    ...

# error: [isinstance-type-none] "Prefer `is` operator over `isinstance` to check if an object is `None`"
if isinstance(foo, Union[None, type(None)]):
    ...
```

```snapshot
error[FURB168]: Prefer `is` operator over `isinstance` to check if an object is `None`
  --> src/mdtest_snippet.py:45:4
   |
45 | if isinstance(foo, Union[None]):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `is` operator
   |
44 | # snapshot: isinstance-type-none
   - if isinstance(foo, Union[None]):
45 + if foo is None:
46 |     ...
   |
```

Checks containing another type or invalid None-only type expressions are left unchanged.

<!-- fmt:off -->

```py
if isinstance(foo, int):
    pass

if isinstance(foo, (int)):
    pass

if isinstance(foo, (int, str)):
    pass

if isinstance(foo, (int, type(None), str)):
    pass

if isinstance(foo, str | None):
    pass

if isinstance(foo, Union[None, str]):
    ...

# This is a TypeError, which the rule ignores.
if isinstance(foo, None):
    pass

# This is also a TypeError, which the rule ignores.
if isinstance(foo, (None,)):
    pass

if isinstance(foo, None | None):
    pass

if isinstance(foo, (type(None) | ((((type(None))))) | ((None | None | type(None))))):
    pass

```

<!-- fmt:on -->

A locally shadowed `type` and empty type tuples or unions are also left unchanged
([#15776](https://github.com/astral-sh/ruff/issues/15776),
[#19047](https://github.com/astral-sh/ruff/issues/19047)).

```py
def _():
    def type(*args): ...

    if isinstance(foo, type(None)):
        ...


if isinstance(foo, ()):
    pass

if isinstance(foo, Union[()]):
    pass
```
