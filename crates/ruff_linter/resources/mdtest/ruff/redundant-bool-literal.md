# `redundant-bool-literal` (`RUF038`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["RUF038"]
```

## Python annotations

A `Literal` containing both Boolean values can use `bool`. Duplicate values, return annotations, and reversed ordering are recognized too.

```py
from typing import Literal


# snapshot: redundant-bool-literal
def func1(arg1: Literal[True, False]): ...
```

```snapshot
error[RUF038]: `Literal[True, False]` can be replaced with `bool`
 --> src/mdtest_snippet.py:5:17
  |
5 | def func1(arg1: Literal[True, False]): ...
  |                 ^^^^^^^^^^^^^^^^^^^^
help: Replace with `bool`
  |
4 | # snapshot: redundant-bool-literal
  - def func1(arg1: Literal[True, False]): ...
5 + def func1(arg1: bool): ...
6 | # error: 17 [redundant-bool-literal] "`Literal[True, False]` can be replaced with `bool`"
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# error: 17 [redundant-bool-literal] "`Literal[True, False]` can be replaced with `bool`"
def func2(arg1: Literal[True, False, True]): ...


# error: 16 [redundant-bool-literal] "`Literal[True, False]` can be replaced with `bool`"
def func3() -> Literal[True, False]: ...
```

The replacement is applied within a union. A `Literal` that also contains other values is diagnosed without a fix.

```py
# snapshot: redundant-bool-literal
def func4(arg1: Literal[True, False] | bool): ...


# error: 17 [redundant-bool-literal] "`Literal[True, False]` can be replaced with `bool`"
def func5(arg1: Literal[False, True]): ...


# snapshot: redundant-bool-literal
def func6(arg1: Literal[True, False, "hello", "world"]): ...
```

```snapshot
error[RUF038]: `Literal[True, False]` can be replaced with `bool`
  --> src/mdtest_snippet.py:13:17
   |
13 | def func4(arg1: Literal[True, False] | bool): ...
   |                 ^^^^^^^^^^^^^^^^^^^^
help: Replace with `bool`
   |
12 | # snapshot: redundant-bool-literal
   - def func4(arg1: Literal[True, False] | bool): ...
13 + def func4(arg1: bool | bool): ...
14 |
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF038]: `Literal[True, False, ...]` can be replaced with `Literal[...] | bool`
  --> src/mdtest_snippet.py:21:17
   |
21 | def func6(arg1: Literal[True, False, "hello", "world"]): ...
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Literal[...] | bool`
```

An ordinary `bool` annotation and a single Boolean literal are accepted.

```py
def good_func1(arg1: bool): ...


def good_func2(arg1: Literal[True]): ...
```

## Stub annotations

The same check applies in stub files.

```pyi
from typing import Literal

# error: 17 [redundant-bool-literal] "`Literal[True, False]` can be replaced with `bool`"
def func1(arg1: Literal[True, False]): ...
```

```pyi
# snapshot: redundant-bool-literal
def func2(arg1: Literal[True, False, True]): ...

# error: 16 [redundant-bool-literal] "`Literal[True, False]` can be replaced with `bool`"
def func3() -> Literal[True, False]: ...
```

```snapshot
error[RUF038]: `Literal[True, False]` can be replaced with `bool`
 --> src/mdtest_snippet.pyi:6:17
  |
6 | def func2(arg1: Literal[True, False, True]): ...
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `bool`
  |
5 | # snapshot: redundant-bool-literal
  - def func2(arg1: Literal[True, False, True]): ...
6 + def func2(arg1: bool): ...
7 |
  |
note: This is an unsafe fix and may change runtime behavior
```

```pyi
# error: 17 [redundant-bool-literal] "`Literal[True, False]` can be replaced with `bool`"
def func4(arg1: Literal[True, False] | bool): ...

# error: 17 [redundant-bool-literal] "`Literal[True, False]` can be replaced with `bool`"
def func5(arg1: Literal[False, True]): ...

# error: 17 [redundant-bool-literal] "`Literal[True, False, ...]` can be replaced with `Literal[...] | bool`"
def func6(arg1: Literal[True, False, "hello", "world"]): ...
```

```pyi
def good_func1(arg1: bool): ...
def good_func2(arg1: Literal[True]): ...
```

## Subscripted members

Subscripted expressions inside `Literal[...]` are preserved, so `RUF038` reports without offering a collapsing fix.

```py
from typing import Literal

values = ["sentinel"]


# snapshot: redundant-bool-literal
def func_subscript(arg1: Literal[True, False, values[0]]): ...


# snapshot: redundant-bool-literal
def func_nested_subscript(arg1: Literal[True, False, Literal[values[0]]]): ...
```

```snapshot
error[RUF038]: `Literal[True, False, ...]` can be replaced with `Literal[...] | bool`
 --> src/mdtest_snippet.py:7:26
  |
7 | def func_subscript(arg1: Literal[True, False, values[0]]): ...
  |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Literal[...] | bool`


error[RUF038]: `Literal[True, False, ...]` can be replaced with `Literal[...] | bool`
  --> src/mdtest_snippet.py:11:33
   |
11 | def func_nested_subscript(arg1: Literal[True, False, Literal[values[0]]]): ...
   |                                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Literal[...] | bool`
```
