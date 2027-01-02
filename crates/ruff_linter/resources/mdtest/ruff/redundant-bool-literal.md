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

## Type definition contexts

`RUF038` applies across type aliases, type variables, casts, `Annotated` type targets, and string annotations.

```py
from typing import Annotated, Literal, NewType, TypeAlias, TypeAliasType, TypeVar, cast

# error: [redundant-bool-literal]
type Pep695 = Literal[True, False]
# error: [redundant-bool-literal]
Pep613: TypeAlias = Literal[True, False]
# error: [redundant-bool-literal]
TAT = TypeAliasType("TAT", Literal[True, False])
# error: [redundant-bool-literal]
T1 = TypeVar("T1", bound=Literal[True, False])
# error: [redundant-bool-literal]
T2 = TypeVar("T2", default=Literal[True, False])
# error: [redundant-bool-literal]
NT = NewType("NT", Literal[True, False])
# error: [redundant-bool-literal]
v = cast(Literal[True, False], True)
# error: [redundant-bool-literal]
ann: Annotated[Literal[True, False], "meta"] = True
# error: [redundant-bool-literal]
quoted: "Literal[True, False]" = True
```

```pyi
from typing import Annotated, Literal, TypeAlias

# error: [redundant-bool-literal]
type StubPep695 = Literal[True, False]
# error: [redundant-bool-literal]
StubPep613: TypeAlias = Literal[True, False]
# error: [redundant-bool-literal]
stub_ann: Annotated[Literal[True, False], "meta"]
stub_meta_only: Annotated[int, Literal[True, False]]
```

## Deferred annotations

Annotations deferred via `from __future__ import annotations` are still checked.

```py
from __future__ import annotations

from typing import Literal


# error: [redundant-bool-literal]
def deferred_func(arg1: Literal[True, False]): ...
```

## Runtime expressions

Runtime uses of `Literal[...]`, unannotated assignments in `.py` files, and `Annotated` metadata are ignored.

```py
from typing import Annotated, Literal, get_args

values = ["sentinel"]
print(get_args(Literal[True, False]))
print(get_args(Literal[True, False, values[0]]))
alias_runtime = Literal[True, False]
meta_only: Annotated[int, Literal[True, False]] = 1
isinstance(True, Literal[True, False])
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

## Non-literal subscript members

Non-`Literal` subscript expressions inside a `Literal` are treated as additional members rather
than dropped, so `Literal[True, False, values[0]]` is not replaced with `bool`.

```py
from typing import Literal, TypeAlias

values = ["sentinel"]

# snapshot: redundant-bool-literal
Flag: TypeAlias = Literal[True, False, values[0]]

# error: 21 [redundant-bool-literal] "`Literal[True, False, ...]` can be replaced with `Literal[...] | bool`"
Nested: TypeAlias = Literal[Literal[True], False, values[0]]

# error: 22 [redundant-bool-literal] "`Literal[True, False, ...]` can be replaced with `Literal[...] | bool`"
Generic: TypeAlias = Literal[True, False, dict[str, int]]
```

```snapshot
error[RUF038]: `Literal[True, False, ...]` can be replaced with `Literal[...] | bool`
 --> src/mdtest_snippet.py:6:19
  |
6 | Flag: TypeAlias = Literal[True, False, values[0]]
  |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Literal[...] | bool`
```
