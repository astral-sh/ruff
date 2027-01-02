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
6  + def import_module_wrong(value: dict[str, str] = None):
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
11 + def import_module_with_values_wrong(value: dict[str, str] = None):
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
18 + def import_modules_wrong(value: dict[str, str] = None):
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
23 + def from_import_module_wrong(value: dict[str, str] = None):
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
28 + def from_imports_module_wrong(value: dict[str, str] = None):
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
34 + def import_and_from_imports_module_wrong(value: dict[str, str] = None):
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
38 + def import_docstring_module_wrong(value: dict[str, str] = None):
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
42 + def import_module_wrong(value: dict[str, str] = None):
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
48 + def import_module_wrong(value: dict[str, str] = None):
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
60 + def import_module_wrong(value: dict[str, str] = None):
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
65 + def import_module_wrong(value: dict[str, str] = None):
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
2 + def foo(a: list = None):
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
5 + def bar(a: dict = None):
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
9  + def baz(a: list = None):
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
15 + def qux(a: list = None):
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
20 + def quux(a: list = None):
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

## Moving multiline defaults in preview

```toml
preview = true
target-version = "py315"
lint.select = ["B006"]
```

### Multiline strings and bytes

Moving the default into the function body preserves the contents of multiline literals, including
empty lines (regression test for #27022).

<!-- fmt:off -->

```py
# snapshot: mutable-parameter-default
def f(value=["""first
second"""]):
    return value


# snapshot: mutable-parameter-default
def blank_line(value=["""first

second"""]):
    return value


# snapshot: mutable-parameter-default
def bytes_literal(value=[b"""first
second"""]):
    return value
```

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
 --> src/mdtest_snippet.py:2:13
  |
2 |   def f(value=["""first
  |  _____________^
3 | | second"""]):
  | |__________^
help: Replace with `None`; initialize within function
  |
1 | # snapshot: mutable-parameter-default
  - def f(value=["""first
  - second"""]):
2 + def f(value=None):
3 +     if value is None:
4 +         value = ["""first
5 + second"""]
6 |     return value
  |
note: This is an unsafe fix and may change runtime behavior

error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:8:22
   |
 8 |   def blank_line(value=["""first
   |  ______________________^
 9 | |
10 | | second"""]):
   | |__________^
help: Replace with `None`; initialize within function
   |
7  | # snapshot: mutable-parameter-default
   - def blank_line(value=["""first
8  + def blank_line(value=None):
9  +     if value is None:
10 +         value = ["""first
11 |
   - second"""]):
12 + second"""]
13 |     return value
   |
note: This is an unsafe fix and may change runtime behavior

error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:15:25
   |
15 |   def bytes_literal(value=[b"""first
   |  _________________________^
16 | | second"""]):
   | |__________^
help: Replace with `None`; initialize within function
   |
14 | # snapshot: mutable-parameter-default
   - def bytes_literal(value=[b"""first
   - second"""]):
15 + def bytes_literal(value=None):
16 +     if value is None:
17 +         value = [b"""first
18 + second"""]
19 |     return value
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

### Formatted and template strings

The fix also preserves the source of multiline f-strings and t-strings, including the expression
text exposed by debug expressions and template interpolations.

<!-- fmt:off -->

```py
# snapshot: mutable-parameter-default
def formatted(value=[f"""first
second {1}"""]):
    return value


# snapshot: mutable-parameter-default
def debug(value=[f"{(
1
)=}"]):
    return value


# snapshot: mutable-parameter-default
def template(value=[t"""first
second {1}"""]):
    return value


# snapshot: mutable-parameter-default
def interpolation(value=[t"{(
1
)}"]):
    return value
```

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
 --> src/mdtest_snippet.py:2:21
  |
2 |   def formatted(value=[f"""first
  |  _____________________^
3 | | second {1}"""]):
  | |______________^
help: Replace with `None`; initialize within function
  |
1 | # snapshot: mutable-parameter-default
  - def formatted(value=[f"""first
  - second {1}"""]):
2 + def formatted(value=None):
3 +     if value is None:
4 +         value = [f"""first
5 + second {1}"""]
6 |     return value
  |
note: This is an unsafe fix and may change runtime behavior

error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:8:17
   |
 8 |   def debug(value=[f"{(
   |  _________________^
 9 | | 1
10 | | )=}"]):
   | |_____^
help: Replace with `None`; initialize within function
   |
7  | # snapshot: mutable-parameter-default
   - def debug(value=[f"{(
8  + def debug(value=None):
9  +     if value is None:
10 +         value = [f"{(
11 | 1
   - )=}"]):
12 + )=}"]
13 |     return value
   |
note: This is an unsafe fix and may change runtime behavior

error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:15:20
   |
15 |   def template(value=[t"""first
   |  ____________________^
16 | | second {1}"""]):
   | |______________^
help: Replace with `None`; initialize within function
   |
14 | # snapshot: mutable-parameter-default
   - def template(value=[t"""first
   - second {1}"""]):
15 + def template(value=None):
16 +     if value is None:
17 +         value = [t"""first
18 + second {1}"""]
19 |     return value
   |
note: This is an unsafe fix and may change runtime behavior

error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:21:25
   |
21 |   def interpolation(value=[t"{(
   |  _________________________^
22 | | 1
23 | | )}"]):
   | |____^
help: Replace with `None`; initialize within function
   |
20 | # snapshot: mutable-parameter-default
   - def interpolation(value=[t"{(
21 + def interpolation(value=None):
22 +     if value is None:
23 +         value = [t"{(
24 | 1
   - )}"]):
25 + )}"]
26 |     return value
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

### Line continuations and implicit concatenation

A backslash-continued string and a multiline part of an implicitly concatenated string also retain
their original contents.

<!-- fmt:off -->

```py
# snapshot: mutable-parameter-default
def continued(value=["first\
second"]):
    return value


# snapshot: mutable-parameter-default
def concatenated(value=[
    "first"
    """second
third""",
]):
    return value
```

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
 --> src/mdtest_snippet.py:2:21
  |
2 |   def continued(value=["first\
  |  _____________________^
3 | | second"]):
  | |________^
help: Replace with `None`; initialize within function
  |
1 | # snapshot: mutable-parameter-default
  - def continued(value=["first\
  - second"]):
2 + def continued(value=None):
3 +     if value is None:
4 +         value = ["first\
5 + second"]
6 |     return value
  |
note: This is an unsafe fix and may change runtime behavior

error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:8:24
   |
 8 |   def concatenated(value=[
   |  ________________________^
 9 | |     "first"
10 | |     """second
11 | | third""",
12 | | ]):
   | |_^
help: Replace with `None`; initialize within function
   |
7  | # snapshot: mutable-parameter-default
   - def concatenated(value=[
8  + def concatenated(value=None):
9  +     if value is None:
10 +         value = [
11 |     "first"
12 |     """second
13 | third""",
   - ]):
14 + ]
15 |     return value
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

### Nested defaults

The fix preserves multiline string contents at a deeper indentation level and when the literal is
nested in a call or an assignment expression.

<!-- fmt:off -->

```py
class C:
    # snapshot: mutable-parameter-default
    def method(self, value=["""first
    second"""]):
        return value


# snapshot: mutable-parameter-default
def dictionary(value=dict(text="""first
second""")):
    return value


# snapshot: mutable-parameter-default
def assignment(value=(saved := ["""first
second"""])):
    return value
```

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
 --> src/mdtest_snippet.py:3:28
  |
3 |       def method(self, value=["""first
  |  ____________________________^
4 | |     second"""]):
  | |______________^
help: Replace with `None`; initialize within function
  |
2 |     # snapshot: mutable-parameter-default
  -     def method(self, value=["""first
  -     second"""]):
3 +     def method(self, value=None):
4 +         if value is None:
5 +             value = ["""first
6 +     second"""]
7 |         return value
  |
note: This is an unsafe fix and may change runtime behavior

error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:9:22
   |
 9 |   def dictionary(value=dict(text="""first
   |  ______________________^
10 | | second""")):
   | |__________^
help: Replace with `None`; initialize within function
   |
8  | # snapshot: mutable-parameter-default
   - def dictionary(value=dict(text="""first
   - second""")):
9  + def dictionary(value=None):
10 +     if value is None:
11 +         value = dict(text="""first
12 + second""")
13 |     return value
   |
note: This is an unsafe fix and may change runtime behavior

error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:15:23
   |
15 |   def assignment(value=(saved := ["""first
   |  _______________________^
16 | | second"""])):
   | |__________^
help: Replace with `None`; initialize within function
   |
14 | # snapshot: mutable-parameter-default
   - def assignment(value=(saved := ["""first
   - second"""])):
15 + def assignment(value=None):
16 +     if value is None:
17 +         value = (saved := ["""first
18 + second"""])
19 |     return value
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

### Multiline expressions with single-line string literals

When each string literal occupies a single line, the fix indents the entire expression, even if
implicit concatenation spans multiple lines.

<!-- fmt:off -->

```py
def list_default(
    # snapshot: mutable-parameter-default
    value=[
        "first",
        "second",
    ],
):
    return value


def single_line_parts(
    # snapshot: mutable-parameter-default
    value=[
        "first"
        "second",
    ],
):
    return value
```

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
 --> src/mdtest_snippet.py:3:11
  |
3 |       value=[
  |  ___________^
4 | |         "first",
5 | |         "second",
6 | |     ],
  | |_____^
help: Replace with `None`; initialize within function
   |
2  |     # snapshot: mutable-parameter-default
   -     value=[
   -         "first",
   -         "second",
   -     ],
3  +     value=None,
4  | ):
5  +     if value is None:
6  +         value = [
7  +             "first",
8  +             "second",
9  +         ]
10 |     return value
   |
note: This is an unsafe fix and may change runtime behavior

error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:13:11
   |
13 |       value=[
   |  ___________^
14 | |         "first"
15 | |         "second",
16 | |     ],
   | |_____^
help: Replace with `None`; initialize within function
   |
12 |     # snapshot: mutable-parameter-default
   -     value=[
   -         "first"
   -         "second",
   -     ],
13 +     value=None,
14 | ):
15 +     if value is None:
16 +         value = [
17 +             "first"
18 +             "second",
19 +         ]
20 |     return value
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

### Cross-line calls relying on parameter parentheses

When a call default has a line break before its argument list, moving it out of the parameter list
requires parentheses so Python does not split the assignment into two statements.

<!-- fmt:off -->

```py
import collections


# snapshot: mutable-parameter-default
def split_call(value=list
        ("""first
second""")):
    return value


# snapshot: mutable-parameter-default
def split_attr_call(value=collections
        .UserList("""first
second""")):
    return value


# snapshot: mutable-parameter-default
def split_call_single_line(value=list
    ([1, 2])):
    return value
```

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
 --> src/mdtest_snippet.py:5:22
  |
5 |   def split_call(value=list
  |  ______________________^
6 | |         ("""first
7 | | second""")):
  | |__________^
help: Replace with `None`; initialize within function
   |
4  | # snapshot: mutable-parameter-default
   - def split_call(value=list
5  + def split_call(value=None):
6  +     if value is None:
7  +         value = (list
8  |         ("""first
   - second""")):
9  + second"""))
10 |     return value
   |
note: This is an unsafe fix and may change runtime behavior

error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:12:27
   |
12 |   def split_attr_call(value=collections
   |  ___________________________^
13 | |         .UserList("""first
14 | | second""")):
   | |__________^
help: Replace with `None`; initialize within function
   |
11 | # snapshot: mutable-parameter-default
   - def split_attr_call(value=collections
12 + def split_attr_call(value=None):
13 +     if value is None:
14 +         value = (collections
15 |         .UserList("""first
   - second""")):
16 + second"""))
17 |     return value
   |
note: This is an unsafe fix and may change runtime behavior

error[B006]: Do not use mutable data structures for parameter defaults
  --> src/mdtest_snippet.py:19:34
   |
19 |   def split_call_single_line(value=list
   |  __________________________________^
20 | |     ([1, 2])):
   | |____________^
help: Replace with `None`; initialize within function
   |
18 | # snapshot: mutable-parameter-default
   - def split_call_single_line(value=list
   -     ([1, 2])):
19 + def split_call_single_line(value=None):
20 +     if value is None:
21 +         value = (list
22 +         ([1, 2]))
23 |     return value
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
