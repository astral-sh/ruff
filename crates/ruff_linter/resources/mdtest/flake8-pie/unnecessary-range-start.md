# `unnecessary-range-start` (`PIE808`)

```toml
target-version = "py315"
lint.select = ["PIE808"]
```

## Zero start argument

With two positional arguments, an explicit zero start can be omitted.

```py
range(0, 10)  # snapshot: unnecessary-range-start
```

```snapshot
error[PIE808]: Unnecessary `start` argument in `range`
 --> src/mdtest_snippet.py:1:7
  |
1 | range(0, 10)  # snapshot: unnecessary-range-start
  |       ^
help: Remove `start` argument
  |
  - range(0, 10)  # snapshot: unnecessary-range-start
1 + range(10)  # snapshot: unnecessary-range-start
2 | import builtins
  |
```

The same check applies to a qualified builtin.

```py
import builtins
builtins.range(0, 10)  # snapshot: unnecessary-range-start
```

```snapshot
error[PIE808]: Unnecessary `start` argument in `range`
 --> src/mdtest_snippet.py:3:16
  |
3 | builtins.range(0, 10)  # snapshot: unnecessary-range-start
  |                ^
help: Remove `start` argument
  |
2 | import builtins
  - builtins.range(0, 10)  # snapshot: unnecessary-range-start
3 + builtins.range(10)  # snapshot: unnecessary-range-start
4 | range(x, 10)
  |
```

Nonzero starts, one-argument calls, calls with a step, and calls using keyword arguments are not changed.

```py
range(x, 10)
range(-15, 10)
range(10)
range(0)
range(0, 10, x)
range(0, 10, 1)
range(0, 10, step=1)
range(start=0, stop=10)
range(0, stop=10)
```

Parentheses around zero are removed with the argument ([#18805](https://github.com/astral-sh/ruff/pull/18805)).

```py
range((0), 42)  # snapshot: unnecessary-range-start
```

```snapshot
error[PIE808]: Unnecessary `start` argument in `range`
  --> src/mdtest_snippet.py:13:8
   |
13 | range((0), 42)  # snapshot: unnecessary-range-start
   |        ^
help: Remove `start` argument
   |
12 | range(0, stop=10)
   - range((0), 42)  # snapshot: unnecessary-range-start
13 + range(42)  # snapshot: unnecessary-range-start
14 | def f():
   |
```

A global declaration scanned inside a function does not shadow the builtin at module scope.

```py
def f():
    global range

range(0, 3)  # error: 7 [unnecessary-range-start] "Unnecessary `start` argument in `range`"

```
