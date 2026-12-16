# `unnecessary-literal-within-dict-call` (`C418`)

```toml
target-version = "py315"
lint.select = ["C418"]
```

## Dictionary arguments

Wrapping a dictionary literal in `dict` is redundant; the unsafe fix removes the outer call.

```py
# snapshot: unnecessary-literal-within-dict-call
dict({})
```

```snapshot
error[C418]: Unnecessary dict literal passed to `dict()` (remove the outer call to `dict()`)
 --> src/mdtest_snippet.py:2:1
  |
2 | dict({})
  | ^^^^^^^^
help: Remove outer `dict()` call
  |
1 | # snapshot: unnecessary-literal-within-dict-call
  - dict({})
2 + {}
3 | # snapshot: unnecessary-literal-within-dict-call
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-within-dict-call
dict({'a': 1})
```

<!-- fmt:on -->

```snapshot
error[C418]: Unnecessary dict literal passed to `dict()` (remove the outer call to `dict()`)
 --> src/mdtest_snippet.py:4:1
  |
4 | dict({'a': 1})
  | ^^^^^^^^^^^^^^
help: Remove outer `dict()` call
  |
3 | # snapshot: unnecessary-literal-within-dict-call
  - dict({'a': 1})
4 + {'a': 1}
5 | # snapshot: unnecessary-literal-within-dict-call
  |
note: This is an unsafe fix and may change runtime behavior
```

The same check applies to dictionary comprehensions, including a multiline call.

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-within-dict-call
dict({'x': 1 for x in range(10)})
```

```snapshot
error[C418]: Unnecessary dict comprehension passed to `dict()` (remove the outer call to `dict()`)
 --> src/mdtest_snippet.py:6:1
  |
6 | dict({'x': 1 for x in range(10)})
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outer `dict()` call
  |
5 | # snapshot: unnecessary-literal-within-dict-call
  - dict({'x': 1 for x in range(10)})
6 + {'x': 1 for x in range(10)}
7 | # snapshot: unnecessary-literal-within-dict-call
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-within-dict-call
dict(
    {'x': 1 for x in range(10)}
)
```

<!-- fmt:on -->

```snapshot
error[C418]: Unnecessary dict comprehension passed to `dict()` (remove the outer call to `dict()`)
  --> src/mdtest_snippet.py:8:1
   |
 8 | / dict(
 9 | |     {'x': 1 for x in range(10)}
10 | | )
   | |_^
help: Remove outer `dict()` call
  |
7 | # snapshot: unnecessary-literal-within-dict-call
  - dict(
  -     {'x': 1 for x in range(10)}
  - )
8 + {'x': 1 for x in range(10)}
9 | dict({}, a=1)
  |
note: This is an unsafe fix and may change runtime behavior
```

Additional keyword arguments are accepted.

```py
dict({}, a=1)
dict({x: 1 for x in range(1)}, a=1)
```

Multiple positional arguments are accepted.

```py
# Skip when too many positional arguments
# See https://github.com/astral-sh/ruff/issues/15810
dict({"A": 1}, {"B": 2})
```

## Unpacking comprehensions

Python 3.15 dictionary unpacking comprehensions are recognized too.

```py
dicts = [{"a": 1}, {"b": 2}]

# snapshot: unnecessary-literal-within-dict-call
dict({**d for d in dicts})
```

```snapshot
error[C418]: Unnecessary dict comprehension passed to `dict()` (remove the outer call to `dict()`)
 --> src/mdtest_snippet.py:4:1
  |
4 | dict({**d for d in dicts})
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outer `dict()` call
  |
3 | # snapshot: unnecessary-literal-within-dict-call
  - dict({**d for d in dicts})
4 + {**d for d in dicts}
  |
note: This is an unsafe fix and may change runtime behavior
```
