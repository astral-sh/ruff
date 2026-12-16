# `mutable-parameter-default` (`B006`)

```toml
lint.select = ["B006", "B008"]
```

## `collections`

Mutable types from `collections` should trigger `mutable-parameter-default` (`B006`) instead of `function-call-in-parameter-default` (`B008`).

```py
import collections


def f(
    a=collections.ChainMap(),  # error: [mutable-parameter-default]
    b=collections.UserDict(),  # error: [mutable-parameter-default]
    c=collections.UserList(),  # error: [mutable-parameter-default]
    d=collections.UserString(""),  # error: [mutable-parameter-default]
):
    pass
```

## `weakref`

Weak reference container types from `weakref` should trigger `mutable-parameter-default` (`B006`) instead of `function-call-in-parameter-default` (`B008`).

```py
import weakref


def f(
    a=weakref.WeakKeyDictionary(),  # error: [mutable-parameter-default]
    b=weakref.WeakValueDictionary(),  # error: [mutable-parameter-default]
    c=weakref.WeakSet(),  # error: [mutable-parameter-default]
):
    pass
```

## Additional immutable calls

An annotation for a configured immutable type suppresses the mutable-default warning. A name that
was not imported does not resolve to the configured type and still receives the unsafe `None` fix.

```toml
target-version = "py315"
lint.select = ["B006"]
lint.flake8-bugbear.extend-immutable-calls = ["custom.ImmutableTypeA", "custom.ImmutableTypeB"]
```

```py
import custom
from custom import ImmutableTypeB


def okay(foo: ImmutableTypeB = []): ...


def okay(foo: custom.ImmutableTypeA = []): ...


def okay(foo: custom.ImmutableTypeB = []): ...
```

<!-- fmt:off -->

```py
# snapshot: mutable-parameter-default
def error_due_to_missing_import(foo: ImmutableTypeA = []):
    ...
```

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:13:55
   |
13 | def error_due_to_missing_import(foo: ImmutableTypeA = []):
   |                                                       ^^
help: Replace with `None`; initialize within function
   |
12 | # snapshot: mutable-parameter-default
   - def error_due_to_missing_import(foo: ImmutableTypeA = []):
13 + def error_due_to_missing_import(foo: ImmutableTypeA = None):
14 |     ...
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Moving initialization into the body

```toml
target-version = "py315"
lint.select = ["B006"]
```

### Widening parameter annotations

The fix updates annotations that don't accept `None` as well as the default value.

```py
from typing import Annotated


# snapshot: mutable-parameter-default
def squares(values: list[int] = []):
    return [value * value for value in values]


# snapshot: mutable-parameter-default
def copy(values: list[int] | None = []):
    return list(values)


# snapshot: mutable-parameter-default
def annotated(values: Annotated[list[int], "metadata"] = []):
    return list(values)


# snapshot: mutable-parameter-default
def forward_ref(values: Annotated["list[int]", "metadata"] = []):
    return list(values)
```

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
 --> src/mdtest_snippet.py:5:33
  |
5 | def squares(values: list[int] = []):
  |                                 ^^
help: Replace with `None`; initialize within function
  |
4 | # snapshot: mutable-parameter-default
  - def squares(values: list[int] = []):
5 + def squares(values: list[int] | None = None):
6 +     if values is None:
7 +         values = []
8 |     return [value * value for value in values]
  |
note: This is an unsafe fix and may change runtime behavior


error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:10:37
   |
10 | def copy(values: list[int] | None = []):
   |                                     ^^
help: Replace with `None`; initialize within function
   |
9  | # snapshot: mutable-parameter-default
   - def copy(values: list[int] | None = []):
10 + def copy(values: list[int] | None = None):
11 +     if values is None:
12 +         values = []
13 |     return list(values)
   |
note: This is an unsafe fix and may change runtime behavior


error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:15:58
   |
15 | def annotated(values: Annotated[list[int], "metadata"] = []):
   |                                                          ^^
help: Replace with `None`; initialize within function
   |
14 | # snapshot: mutable-parameter-default
   - def annotated(values: Annotated[list[int], "metadata"] = []):
15 + def annotated(values: Annotated[list[int] | None, "metadata"] = None):
16 +     if values is None:
17 +         values = []
18 |     return list(values)
   |
note: This is an unsafe fix and may change runtime behavior


error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:20:62
   |
20 | def forward_ref(values: Annotated["list[int]", "metadata"] = []):
   |                                                              ^^
help: Replace with `None`; initialize within function
```

### Widening on Python 3.9

```toml
target-version = "py39"
```

```py
# snapshot: mutable-parameter-default
def squares(values: list[int] = []):
    return [value * value for value in values]
```

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
 --> src/mdtest_snippet.py:2:33
  |
2 | def squares(values: list[int] = []):
  |                                 ^^
help: Replace with `None`; initialize within function
  |
1 | # snapshot: mutable-parameter-default
  - def squares(values: list[int] = []):
2 + from typing import Optional
3 + def squares(values: Optional[list[int]] = None):
4 +     if values is None:
5 +         values = []
6 |     return [value * value for value in values]
  |
note: This is an unsafe fix and may change runtime behavior
```

### Initialization after imports and docstrings

The fix inserts the initialization after leading imports, before the function's other statements.

```py
# Move mutable arguments below imports and docstrings
# https://github.com/astral-sh/ruff/issues/7616


# snapshot: mutable-parameter-default
def import_module_wrong(value: dict[str, str] = {}):
    import os


# snapshot: mutable-parameter-default
def import_module_with_values_wrong(value: dict[str, str] = {}):
    import os

    return 2


# snapshot: mutable-parameter-default
def import_modules_wrong(value: dict[str, str] = {}):
    import os
    import sys
    import itertools
```

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
 --> src/mdtest_snippet.py:6:49
  |
6 | def import_module_wrong(value: dict[str, str] = {}):
  |                                                 ^^
help: Replace with `None`; initialize within function
   |
5  | # snapshot: mutable-parameter-default
   - def import_module_wrong(value: dict[str, str] = {}):
6  + def import_module_wrong(value: dict[str, str] | None = None):
7  |     import os
8  +     if value is None:
9  +         value = {}
10 |
   |
note: This is an unsafe fix and may change runtime behavior


error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:11:61
   |
11 | def import_module_with_values_wrong(value: dict[str, str] = {}):
   |                                                             ^^
help: Replace with `None`; initialize within function
   |
10 | # snapshot: mutable-parameter-default
   - def import_module_with_values_wrong(value: dict[str, str] = {}):
11 + def import_module_with_values_wrong(value: dict[str, str] | None = None):
12 |     import os
13 |
14 +     if value is None:
15 +         value = {}
16 |     return 2
   |
note: This is an unsafe fix and may change runtime behavior


error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:18:50
   |
18 | def import_modules_wrong(value: dict[str, str] = {}):
   |                                                  ^^
help: Replace with `None`; initialize within function
   |
17 | # snapshot: mutable-parameter-default
   - def import_modules_wrong(value: dict[str, str] = {}):
18 + def import_modules_wrong(value: dict[str, str] | None = None):
19 |     import os
20 |     import sys
21 |     import itertools
22 +     if value is None:
23 +         value = {}
24 | # snapshot: mutable-parameter-default
   |
note: This is an unsafe fix and may change runtime behavior
```

The same placement applies to `from` imports and a combination of import forms.

```py
# snapshot: mutable-parameter-default
def from_import_module_wrong(value: dict[str, str] = {}):
    from os import path


# snapshot: mutable-parameter-default
def from_imports_module_wrong(value: dict[str, str] = {}):
    from os import path
    from sys import version_info


# snapshot: mutable-parameter-default
def import_and_from_imports_module_wrong(value: dict[str, str] = {}):
    import os
    from sys import version_info
```

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:23:54
   |
23 | def from_import_module_wrong(value: dict[str, str] = {}):
   |                                                      ^^
help: Replace with `None`; initialize within function
   |
22 | # snapshot: mutable-parameter-default
   - def from_import_module_wrong(value: dict[str, str] = {}):
23 + def from_import_module_wrong(value: dict[str, str] | None = None):
24 |     from os import path
25 +     if value is None:
26 +         value = {}
27 |
   |
note: This is an unsafe fix and may change runtime behavior


error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:28:55
   |
28 | def from_imports_module_wrong(value: dict[str, str] = {}):
   |                                                       ^^
help: Replace with `None`; initialize within function
   |
27 | # snapshot: mutable-parameter-default
   - def from_imports_module_wrong(value: dict[str, str] = {}):
28 + def from_imports_module_wrong(value: dict[str, str] | None = None):
29 |     from os import path
30 |     from sys import version_info
31 +     if value is None:
32 +         value = {}
33 |
   |
note: This is an unsafe fix and may change runtime behavior


error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:34:66
   |
34 | def import_and_from_imports_module_wrong(value: dict[str, str] = {}):
   |                                                                  ^^
help: Replace with `None`; initialize within function
   |
33 | # snapshot: mutable-parameter-default
   - def import_and_from_imports_module_wrong(value: dict[str, str] = {}):
34 + def import_and_from_imports_module_wrong(value: dict[str, str] | None = None):
35 |     import os
36 |     from sys import version_info
37 +     if value is None:
38 +         value = {}
39 | # snapshot: mutable-parameter-default
   |
note: This is an unsafe fix and may change runtime behavior
```

A docstring remains first, followed by the imports and then the initialization.

```py
# snapshot: mutable-parameter-default
def import_docstring_module_wrong(value: dict[str, str] = {}):
    """Docstring"""
    import os
```

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:38:59
   |
38 | def import_docstring_module_wrong(value: dict[str, str] = {}):
   |                                                           ^^
help: Replace with `None`; initialize within function
   |
37 | # snapshot: mutable-parameter-default
   - def import_docstring_module_wrong(value: dict[str, str] = {}):
38 + def import_docstring_module_wrong(value: dict[str, str] | None = None):
39 |     """Docstring"""
40 |     import os
41 +     if value is None:
42 +         value = {}
43 | # snapshot: mutable-parameter-default
   |
note: This is an unsafe fix and may change runtime behavior
```

The fix keeps a line containing only imports before the initialization. If that line also contains
another statement, the initialization goes before the entire line.

<!-- fmt:off -->

```py
# snapshot: mutable-parameter-default
def import_module_wrong(value: dict[str, str] = {}):
    """Docstring"""
    import os; import sys


# snapshot: mutable-parameter-default
def import_module_wrong(value: dict[str, str] = {}):
    """Docstring"""
    import os; import sys; x = 1


# error: [mutable-parameter-default] "Do not use mutable data structures for parameter defaults"
def import_module_wrong(value: dict[str, str] = {}):
    """Docstring"""
    import os; import sys


# snapshot: mutable-parameter-default
def import_module_wrong(value: dict[str, str] = {}):
    import os; import sys


# snapshot: mutable-parameter-default
def import_module_wrong(value: dict[str, str] = {}):
    import os; import sys; x = 1


# error: [mutable-parameter-default] "Do not use mutable data structures for parameter defaults"
def import_module_wrong(value: dict[str, str] = {}):
    import os; import sys
```

<!-- fmt:on -->

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:42:49
   |
42 | def import_module_wrong(value: dict[str, str] = {}):
   |                                                 ^^
help: Replace with `None`; initialize within function
   |
41 | # snapshot: mutable-parameter-default
   - def import_module_wrong(value: dict[str, str] = {}):
42 + def import_module_wrong(value: dict[str, str] | None = None):
43 |     """Docstring"""
44 |     import os; import sys
45 +     if value is None:
46 +         value = {}
47 |
   |
note: This is an unsafe fix and may change runtime behavior


error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:48:49
   |
48 | def import_module_wrong(value: dict[str, str] = {}):
   |                                                 ^^
help: Replace with `None`; initialize within function
   |
47 | # snapshot: mutable-parameter-default
   - def import_module_wrong(value: dict[str, str] = {}):
48 + def import_module_wrong(value: dict[str, str] | None = None):
49 |     """Docstring"""
50 +     if value is None:
51 +         value = {}
52 |     import os; import sys; x = 1
   |
note: This is an unsafe fix and may change runtime behavior


error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:60:49
   |
60 | def import_module_wrong(value: dict[str, str] = {}):
   |                                                 ^^
help: Replace with `None`; initialize within function
   |
59 | # snapshot: mutable-parameter-default
   - def import_module_wrong(value: dict[str, str] = {}):
60 + def import_module_wrong(value: dict[str, str] | None = None):
61 |     import os; import sys
62 +     if value is None:
63 +         value = {}
64 |
   |
note: This is an unsafe fix and may change runtime behavior


error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:65:49
   |
65 | def import_module_wrong(value: dict[str, str] = {}):
   |                                                 ^^
help: Replace with `None`; initialize within function
   |
64 | # snapshot: mutable-parameter-default
   - def import_module_wrong(value: dict[str, str] = {}):
65 + def import_module_wrong(value: dict[str, str] | None = None):
66 +     if value is None:
67 +         value = {}
68 |     import os; import sys; x = 1
   |
note: This is an unsafe fix and may change runtime behavior
```

Ruff reports a mutable default but does not offer a fix when the function body starts on the
header line, including when a backslash continues that line.

<!-- fmt:off -->

```py
# snapshot: mutable-parameter-default
def import_module_wrong(value: dict[str, str] = {}): import os


# snapshot: mutable-parameter-default
def import_module_wrong(value: dict[str, str] = {}): import os; import sys


# snapshot: mutable-parameter-default
def import_module_wrong(value: dict[str, str] = {}): \
    import os
```

<!-- fmt:on -->

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:73:49
   |
73 | def import_module_wrong(value: dict[str, str] = {}): import os
   |                                                 ^^
help: Replace with `None`; initialize within function


error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:77:49
   |
77 | def import_module_wrong(value: dict[str, str] = {}): import os; import sys
   |                                                 ^^
help: Replace with `None`; initialize within function


error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:81:49
   |
81 | def import_module_wrong(value: dict[str, str] = {}): \
   |                                                 ^^
help: Replace with `None`; initialize within function
```

### Stub-like functions

For a body that only raises `NotImplementedError` or `NotImplemented`, the fix replaces the
default without adding initialization that could never run. Other exceptions still receive the
normal initialization after the docstring.

```py
# snapshot: mutable-parameter-default
def foo(a: list = []):
    raise NotImplementedError("")
```

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
 --> src/mdtest_snippet.py:2:19
  |
2 | def foo(a: list = []):
  |                   ^^
help: Replace with `None`; initialize within function
  |
1 | # snapshot: mutable-parameter-default
  - def foo(a: list = []):
2 + def foo(a: list | None = None):
3 |     raise NotImplementedError("")
  |
note: This is an unsafe fix and may change runtime behavior
```

A leading docstring does not change whether the body is considered a stub.

```py
# snapshot: mutable-parameter-default
def bar(a: dict = {}):
    """This one also has a docstring"""
    raise NotImplementedError("and has some text in here")
```

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
 --> src/mdtest_snippet.py:5:19
  |
5 | def bar(a: dict = {}):
  |                   ^^
help: Replace with `None`; initialize within function
  |
4 | # snapshot: mutable-parameter-default
  - def bar(a: dict = {}):
5 + def bar(a: dict | None = None):
6 |     """This one also has a docstring"""
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: mutable-parameter-default
def baz(a: list = []):
    """This one raises a different exception"""
    raise IndexError()


# snapshot: mutable-parameter-default
def qux(a: list = []):
    raise NotImplementedError


# snapshot: mutable-parameter-default
def quux(a: list = []):
    raise NotImplemented
```

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
 --> src/mdtest_snippet.py:9:19
  |
9 | def baz(a: list = []):
  |                   ^^
help: Replace with `None`; initialize within function
   |
8  | # snapshot: mutable-parameter-default
   - def baz(a: list = []):
9  + def baz(a: list | None = None):
10 |     """This one raises a different exception"""
11 +     if a is None:
12 +         a = []
13 |     raise IndexError()
   |
note: This is an unsafe fix and may change runtime behavior


error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:15:19
   |
15 | def qux(a: list = []):
   |                   ^^
help: Replace with `None`; initialize within function
   |
14 | # snapshot: mutable-parameter-default
   - def qux(a: list = []):
15 + def qux(a: list | None = None):
16 |     raise NotImplementedError
   |
note: This is an unsafe fix and may change runtime behavior


error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:20:20
   |
20 | def quux(a: list = []):
   |                    ^^
help: Replace with `None`; initialize within function
   |
19 | # snapshot: mutable-parameter-default
   - def quux(a: list = []):
20 + def quux(a: list | None = None):
21 |     raise NotImplemented
   |
note: This is an unsafe fix and may change runtime behavior
```

### Stub files

Mutable defaults in stub files are accepted.

```pyi
# we disable this rule for pyi files

def mquantiles(
    a: _ArrayLikeFloat_co,
    prob: _ArrayLikeFloat_co = [0.25, 0.5, 0.75],
    alphap: AnyReal = 0.4,
    betap: AnyReal = 0.4,
    axis: CanIndex | None = None,
    limit: tuple[AnyReal, AnyReal] | tuple[()] = (),
) -> _MArrayND: ...
```
