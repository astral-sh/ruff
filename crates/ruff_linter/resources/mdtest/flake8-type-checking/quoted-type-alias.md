# `quoted-type-alias` (`TC008`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["TC007", "TC008"]
```

Both alias rules are enabled to check that their fixes do not undo each other.

## Runtime aliases

Runtime aliases can remove quotes when the expression remains available at runtime.

```py
from __future__ import annotations

from typing import TypeAlias, TYPE_CHECKING

from foo import Foo

if TYPE_CHECKING:
    from typing import Dict

    OptStr: TypeAlias = str | None
    Bar: TypeAlias = Foo[int]
else:
    Bar = Foo
```

The safe fix removes a single-quoted literal.

<!-- fmt:off -->

```py
# snapshot: quoted-type-alias
a: TypeAlias = 'int'  # TC008
```

```snapshot
error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:15:16
   |
15 | a: TypeAlias = 'int'  # TC008
   |                ^^^^^
help: Remove quotes
   |
14 | # snapshot: quoted-type-alias
   - a: TypeAlias = 'int'  # TC008
15 + a: TypeAlias = int  # TC008
16 | b: TypeAlias = "Dict"  # OK
   |
```

<!-- fmt:on -->

Names imported only for type checking remain quoted; a runtime union can be unquoted.

```py
b: TypeAlias = "Dict"  # OK
# error: 16 [quoted-type-alias]
c: TypeAlias = "Foo"  # TC008
d: TypeAlias = "Foo[str]"  # OK
e: TypeAlias = "Foo.bar"  # OK
# snapshot: quoted-type-alias
f: TypeAlias = "Foo | None"  # TC008
```

```snapshot
error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:22:16
   |
22 | f: TypeAlias = "Foo | None"  # TC008
   |                ^^^^^^^^^^^^
help: Remove quotes
   |
21 | # snapshot: quoted-type-alias
   - f: TypeAlias = "Foo | None"  # TC008
22 + f: TypeAlias = Foo | None  # TC008
23 | g: TypeAlias = "OptStr"  # OK
   |
```

The rule can also remove quotes within a subscript.

```py
g: TypeAlias = "OptStr"  # OK
# error: 16 [quoted-type-alias]
h: TypeAlias = "Bar"  # TC008
# snapshot: quoted-type-alias
i: TypeAlias = Foo["str"]  # TC008
```

```snapshot
error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:27:20
   |
27 | i: TypeAlias = Foo["str"]  # TC008
   |                    ^^^^^
help: Remove quotes
   |
26 | # snapshot: quoted-type-alias
   - i: TypeAlias = Foo["str"]  # TC008
27 + i: TypeAlias = Foo[str]  # TC008
28 | j: TypeAlias = "Baz"  # OK
   |
```

Forward references remain quoted. A quoted operand in a union is checked when TC010 is not enabled.

```py
j: TypeAlias = "Baz"  # OK
k: TypeAlias = "k | None"  # OK
# snapshot: quoted-type-alias
l: TypeAlias = "int" | None  # TC008 (because TC010 is not enabled)
```

```snapshot
error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:31:16
   |
31 | l: TypeAlias = "int" | None  # TC008 (because TC010 is not enabled)
   |                ^^^^^
help: Remove quotes
   |
30 | # snapshot: quoted-type-alias
   - l: TypeAlias = "int" | None  # TC008 (because TC010 is not enabled)
31 + l: TypeAlias = int | None  # TC008 (because TC010 is not enabled)
32 | # snapshot: quoted-type-alias
   |
```

A comment outside the string literal remains after replacing that literal.

<!-- fmt:off -->

```py
# snapshot: quoted-type-alias
m: TypeAlias = ('int'  # TC008
    | None)
```

```snapshot
error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:33:17
   |
33 | m: TypeAlias = ('int'  # TC008
   |                 ^^^^^
help: Remove quotes
   |
32 | # snapshot: quoted-type-alias
   - m: TypeAlias = ('int'  # TC008
33 + m: TypeAlias = (int  # TC008
34 |     | None)
   |
```

<!-- fmt:on -->

Merging adjacent string literals removes their intervening comment, so the fix is unsafe.

<!-- fmt:off -->

```py
# snapshot: quoted-type-alias
n: TypeAlias = ('int'  # TC008 (fix removes comment currently)
    ' | None')
```

```snapshot
error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:36:17
   |
36 |   n: TypeAlias = ('int'  # TC008 (fix removes comment currently)
   |  _________________^
37 | |     ' | None')
   | |_____________^
help: Remove quotes
   |
35 | # snapshot: quoted-type-alias
   - n: TypeAlias = ('int'  # TC008 (fix removes comment currently)
   -     ' | None')
36 + n: TypeAlias = (int | None)
37 | # snapshot: quoted-type-alias
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

PEP 695 aliases can remove quotes even when the referenced name is not available at runtime.

```py
# snapshot: quoted-type-alias
type B = "Dict"  # TC008
# snapshot: quoted-type-alias
type D = "Foo[str]"  # TC008
# snapshot: quoted-type-alias
type E = "Foo.bar"  # TC008
# error: 10 [quoted-type-alias]
type G = "OptStr"  # TC008
```

```snapshot
error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:39:10
   |
39 | type B = "Dict"  # TC008
   |          ^^^^^^
help: Remove quotes
   |
38 | # snapshot: quoted-type-alias
   - type B = "Dict"  # TC008
39 + type B = Dict  # TC008
40 | # snapshot: quoted-type-alias
   |


error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:41:10
   |
41 | type D = "Foo[str]"  # TC008
   |          ^^^^^^^^^^
help: Remove quotes
   |
40 | # snapshot: quoted-type-alias
   - type D = "Foo[str]"  # TC008
41 + type D = Foo[str]  # TC008
42 | # snapshot: quoted-type-alias
   |


error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:43:10
   |
43 | type E = "Foo.bar"  # TC008
   |          ^^^^^^^^^
help: Remove quotes
   |
42 | # snapshot: quoted-type-alias
   - type E = "Foo.bar"  # TC008
43 + type E = Foo.bar  # TC008
44 | # error: 10 [quoted-type-alias]
   |
```

The same rule handles nested strings, forward references, and union operands in PEP 695 aliases.

```py
# snapshot: quoted-type-alias
type I = Foo["str"]  # TC008
# error: 10 [quoted-type-alias]
type J = "Baz"  # TC008
# snapshot: quoted-type-alias
type K = "K | None"  # TC008
# snapshot: quoted-type-alias
type L = "int" | None  # TC008 (because TC010 is not enabled)
```

```snapshot
error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:47:14
   |
47 | type I = Foo["str"]  # TC008
   |              ^^^^^
help: Remove quotes
   |
46 | # snapshot: quoted-type-alias
   - type I = Foo["str"]  # TC008
47 + type I = Foo[str]  # TC008
48 | # error: 10 [quoted-type-alias]
   |


error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:51:10
   |
51 | type K = "K | None"  # TC008
   |          ^^^^^^^^^^
help: Remove quotes
   |
50 | # snapshot: quoted-type-alias
   - type K = "K | None"  # TC008
51 + type K = K | None  # TC008
52 | # snapshot: quoted-type-alias
   |


error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:53:10
   |
53 | type L = "int" | None  # TC008 (because TC010 is not enabled)
   |          ^^^^^
help: Remove quotes
   |
52 | # snapshot: quoted-type-alias
   - type L = "int" | None  # TC008 (because TC010 is not enabled)
53 + type L = int | None  # TC008 (because TC010 is not enabled)
54 | # snapshot: quoted-type-alias
   |
```

A continued PEP 695 union preserves the comment following the string.

<!-- fmt:off -->

```py
# snapshot: quoted-type-alias
type M = ('int'  # TC008
    | None)
```

```snapshot
error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:55:11
   |
55 | type M = ('int'  # TC008
   |           ^^^^^
help: Remove quotes
   |
54 | # snapshot: quoted-type-alias
   - type M = ('int'  # TC008
55 + type M = (int  # TC008
56 |     | None)
   |
```

<!-- fmt:on -->

Removing an intervening comment is unsafe for a PEP 695 alias as well.

<!-- fmt:off -->

```py
# snapshot: quoted-type-alias
type N = ('int'  # TC008 (fix removes comment currently)
    ' | None')
```

```snapshot
error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:58:11
   |
58 |   type N = ('int'  # TC008 (fix removes comment currently)
   |  ___________^
59 | |     ' | None')
   | |_____________^
help: Remove quotes
   |
57 | # snapshot: quoted-type-alias
   - type N = ('int'  # TC008 (fix removes comment currently)
   -     ' | None')
58 + type N = (int | None)
59 | class Baz:
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A PEP 695 alias can refer to its containing class without quotes, including from a nested class.

```py
class Baz:
    a: TypeAlias = "Baz"  # OK
    # snapshot: quoted-type-alias
    type A = "Baz"  # TC008

    class Nested:
        a: TypeAlias = "Baz"  # OK
        # error: 18 [quoted-type-alias]
        type A = "Baz"  # TC008
```

```snapshot
error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:63:14
   |
63 |     type A = "Baz"  # TC008
   |              ^^^^^
help: Remove quotes
   |
62 |     # snapshot: quoted-type-alias
   -     type A = "Baz"  # TC008
63 +     type A = Baz  # TC008
64 |
   |
```

A multiline unquoted union needs parentheses around the resulting expression.

```py
# O should have parenthesis added
# snapshot: quoted-type-alias
o: TypeAlias = """int
| None"""
# snapshot: quoted-type-alias
type O = """int
| None"""
```

```snapshot
error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:71:16
   |
71 |   o: TypeAlias = """int
   |  ________________^
72 | | | None"""
   | |_________^
help: Remove quotes
   |
70 | # snapshot: quoted-type-alias
   - o: TypeAlias = """int
   - | None"""
71 + o: TypeAlias = (int
72 + | None)
73 | # snapshot: quoted-type-alias
   |


error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:74:10
   |
74 |   type O = """int
   |  __________^
75 | | | None"""
   | |_________^
help: Remove quotes
   |
73 | # snapshot: quoted-type-alias
   - type O = """int
   - | None"""
74 + type O = (int
75 + | None)
76 |
   |
```

Existing outer parentheses can contain the multiline expression without another pair.

<!-- fmt:off -->

```py

# P, Q, and R should not have parenthesis added
# snapshot: quoted-type-alias
p: TypeAlias = ("""int
| None""")
# snapshot: quoted-type-alias
type P = ("""int
| None""")
```

```snapshot
error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:79:17
   |
79 |   p: TypeAlias = ("""int
   |  _________________^
80 | | | None""")
   | |_________^
help: Remove quotes
   |
78 | # snapshot: quoted-type-alias
   - p: TypeAlias = ("""int
   - | None""")
79 + p: TypeAlias = (int
80 + | None)
81 | # snapshot: quoted-type-alias
   |


error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:82:11
   |
82 |   type P = ("""int
   |  ___________^
83 | | | None""")
   | |_________^
help: Remove quotes
   |
81 | # snapshot: quoted-type-alias
   - type P = ("""int
   - | None""")
82 + type P = (int
83 + | None)
84 | # snapshot: quoted-type-alias
   |
```

<!-- fmt:on -->

Parentheses inside the string are preserved when the string is unquoted.

```py
# snapshot: quoted-type-alias
q: TypeAlias = """(int
| None)"""
# error: 10 [quoted-type-alias]
type Q = """(int
| None)"""
```

```snapshot
error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:85:16
   |
85 |   q: TypeAlias = """(int
   |  ________________^
86 | | | None)"""
   | |__________^
help: Remove quotes
   |
84 | # snapshot: quoted-type-alias
   - q: TypeAlias = """(int
   - | None)"""
85 + q: TypeAlias = (int
86 + | None)
87 | # error: 10 [quoted-type-alias]
   |
```

A single-line triple-quoted alias does not need parentheses.

```py
# snapshot: quoted-type-alias
r: TypeAlias = """int | None"""
# error: 10 [quoted-type-alias]
type R = """int | None"""
```

```snapshot
error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:91:16
   |
91 | r: TypeAlias = """int | None"""
   |                ^^^^^^^^^^^^^^^^
help: Remove quotes
   |
90 | # snapshot: quoted-type-alias
   - r: TypeAlias = """int | None"""
91 + r: TypeAlias = int | None
92 | # error: 10 [quoted-type-alias]
   |
```

## Typing execution context

Within `TYPE_CHECKING`, aliases can remove quotes around names that need not exist at runtime. A use before its definition remains quoted; removing a comment between concatenated string literals is unsafe.

<!-- fmt:off -->

```py
from __future__ import annotations

from typing import TypeAlias, TYPE_CHECKING

from foo import Foo

if TYPE_CHECKING:
    from typing import Dict

    OptStr: TypeAlias = str | None
    Bar: TypeAlias = Foo[int]

    # error: 20 [quoted-type-alias]
    a: TypeAlias = 'int'  # TC008
    # snapshot: quoted-type-alias
    b: TypeAlias = 'Dict'  # TC008
    # error: 20 [quoted-type-alias]
    c: TypeAlias = 'Foo'   # TC008
    # error: 20 [quoted-type-alias]
    d: TypeAlias = 'Foo[str]'  # TC008
    # error: 20 [quoted-type-alias]
    e: TypeAlias = 'Foo.bar'  # TC008
    # error: 20 [quoted-type-alias]
    f: TypeAlias = 'Foo | None'  # TC008
    # error: 20 [quoted-type-alias]
    g: TypeAlias = 'OptStr'   # TC008
    # error: 20 [quoted-type-alias]
    h: TypeAlias = 'Bar'   # TC008
    # snapshot: quoted-type-alias
    i: TypeAlias = Foo['str']   # TC008
    j: TypeAlias = 'Baz'   # OK (this would be treated as use before define)
    k: TypeAlias = 'k | None'  # False negative in type checking block
    # error: 20 [quoted-type-alias]
    l: TypeAlias = 'int' | None  # TC008 (because TC010 is not enabled)
    # error: 21 [quoted-type-alias]
    m: TypeAlias = ('int'  # TC008
        | None)
    # snapshot: quoted-type-alias
    n: TypeAlias = ('int'  # TC008 (fix removes comment currently)
        ' | None')


    class Baz: ...
```

```snapshot
error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:16:20
   |
16 |     b: TypeAlias = 'Dict'  # TC008
   |                    ^^^^^^
help: Remove quotes
   |
15 |     # snapshot: quoted-type-alias
   -     b: TypeAlias = 'Dict'  # TC008
16 +     b: TypeAlias = Dict  # TC008
17 |     # error: 20 [quoted-type-alias]
   |


error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:30:24
   |
30 |     i: TypeAlias = Foo['str']   # TC008
   |                        ^^^^^
help: Remove quotes
   |
29 |     # snapshot: quoted-type-alias
   -     i: TypeAlias = Foo['str']   # TC008
30 +     i: TypeAlias = Foo[str]   # TC008
31 |     j: TypeAlias = 'Baz'   # OK (this would be treated as use before define)
   |


error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:39:21
   |
39 |       n: TypeAlias = ('int'  # TC008 (fix removes comment currently)
   |  _____________________^
40 | |         ' | None')
   | |_________________^
help: Remove quotes
   |
38 |     # snapshot: quoted-type-alias
   -     n: TypeAlias = ('int'  # TC008 (fix removes comment currently)
   -         ' | None')
39 +     n: TypeAlias = (int | None)
40 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Python before 3.10

```toml
lint.preview = false
target-version = "py39"
lint.select = ["TC008"]
```

On Python 3.9, quoted type unions remain quoted. Operators in `Annotated` metadata do not make the annotation a type union.

```py
from __future__ import annotations

from typing import Annotated, TypeAlias, TYPE_CHECKING

a: TypeAlias = "int | None"  # OK
b: TypeAlias = "Annotated[int, 1 | 2]"  # False negative in runtime context

if TYPE_CHECKING:
    c: TypeAlias = "int | None"  # OK
    # snapshot: quoted-type-alias
    d: TypeAlias = "Annotated[int, 1 | 2]"  # TC008
    # snapshot: quoted-type-alias
    e: TypeAlias = "Annotated[int, 1 + 2]"  # TC008
    f: TypeAlias = "dict[str, int | None]"  # OK
```

```snapshot
error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:11:20
   |
11 |     d: TypeAlias = "Annotated[int, 1 | 2]"  # TC008
   |                    ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove quotes
   |
10 |     # snapshot: quoted-type-alias
   -     d: TypeAlias = "Annotated[int, 1 | 2]"  # TC008
11 +     d: TypeAlias = Annotated[int, 1 | 2]  # TC008
12 |     # snapshot: quoted-type-alias
   |


error[TC008]: Remove quotes from type alias
  --> src/mdtest_snippet.py:13:20
   |
13 |     e: TypeAlias = "Annotated[int, 1 + 2]"  # TC008
   |                    ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove quotes
   |
12 |     # snapshot: quoted-type-alias
   -     e: TypeAlias = "Annotated[int, 1 + 2]"  # TC008
13 +     e: TypeAlias = Annotated[int, 1 + 2]  # TC008
14 |     f: TypeAlias = "dict[str, int | None]"  # OK
   |
```

## Comments in string annotations

A trailing comment inside the string must not hide the rest of the union.

```py
# snapshot: quoted-type-alias
type X = "int # comment" | None
```

```snapshot
error[TC008]: Remove quotes from type alias
 --> src/mdtest_snippet.py:2:10
  |
2 | type X = "int # comment" | None
  |          ^^^^^^^^^^^^^^^
help: Remove quotes
  |
1 | # snapshot: quoted-type-alias
  - type X = "int # comment" | None
2 + type X = (int # comment
3 + ) | None
4 | # snapshot: quoted-type-alias
  |
```

An escaped newline can put the comment on a separate line.

```py
# snapshot: quoted-type-alias
type Y = "int\n# comment" | None
```

```snapshot
error[TC008]: Remove quotes from type alias
 --> src/mdtest_snippet.py:4:10
  |
4 | type Y = "int\n# comment" | None
  |          ^^^^^^^^^^^^^^^^
help: Remove quotes
  |
3 | # snapshot: quoted-type-alias
  - type Y = "int\n# comment" | None
4 + type Y = (int
5 + # comment
6 + ) | None
7 | from typing import Literal
  |
```

A hash inside a nested string literal is part of the type.

```py
from typing import Literal

# snapshot: quoted-type-alias
type Z = "Literal['#']"
```

```snapshot
error[TC008]: Remove quotes from type alias
 --> src/mdtest_snippet.py:8:10
  |
8 | type Z = "Literal['#']"
  |          ^^^^^^^^^^^^^^
help: Remove quotes
  |
7 | # snapshot: quoted-type-alias
  - type Z = "Literal['#']"
8 + type Z = Literal['#']
  |
```
