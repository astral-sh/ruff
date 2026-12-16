# `explicit-f-string-type-conversion` (`RUF010`)

```toml
target-version = "py315"
lint.select = ["RUF010"]
```

## Conversion flags

The built-in `str`, `repr`, and `ascii` calls inside f-string interpolations can be replaced by
conversion flags.

```py
bla = b"bla"
d = {"a": b"bla", "b": b"bla", "c": b"bla"}


def foo(one_arg):
    pass
```

```py
# snapshot: explicit-f-string-type-conversion
# snapshot: explicit-f-string-type-conversion
# snapshot: explicit-f-string-type-conversion
f"{str(bla)}, {repr(bla)}, {ascii(bla)}"  # RUF010
```

```snapshot
error[RUF010]: Use explicit conversion flag
  --> src/mdtest_snippet.py:10:4
   |
10 | f"{str(bla)}, {repr(bla)}, {ascii(bla)}"  # RUF010
   |    ^^^^^^^^
help: Replace with conversion flag
   |
9  | # snapshot: explicit-f-string-type-conversion
   - f"{str(bla)}, {repr(bla)}, {ascii(bla)}"  # RUF010
10 + f"{bla!s}, {repr(bla)}, {ascii(bla)}"  # RUF010
11 | # snapshot: explicit-f-string-type-conversion
   |


error[RUF010]: Use explicit conversion flag
  --> src/mdtest_snippet.py:10:16
   |
10 | f"{str(bla)}, {repr(bla)}, {ascii(bla)}"  # RUF010
   |                ^^^^^^^^^
help: Replace with conversion flag
   |
9  | # snapshot: explicit-f-string-type-conversion
   - f"{str(bla)}, {repr(bla)}, {ascii(bla)}"  # RUF010
10 + f"{str(bla)}, {bla!r}, {ascii(bla)}"  # RUF010
11 | # snapshot: explicit-f-string-type-conversion
   |


error[RUF010]: Use explicit conversion flag
  --> src/mdtest_snippet.py:10:29
   |
10 | f"{str(bla)}, {repr(bla)}, {ascii(bla)}"  # RUF010
   |                             ^^^^^^^^^^
help: Replace with conversion flag
   |
9  | # snapshot: explicit-f-string-type-conversion
   - f"{str(bla)}, {repr(bla)}, {ascii(bla)}"  # RUF010
10 + f"{str(bla)}, {repr(bla)}, {bla!a}"  # RUF010
11 | # snapshot: explicit-f-string-type-conversion
   |
```

The same conversions apply to values read from a dictionary.

```py
# snapshot: explicit-f-string-type-conversion
# error: 19 [explicit-f-string-type-conversion] "Use explicit conversion flag"
# error: 35 [explicit-f-string-type-conversion] "Use explicit conversion flag"
f"{str(d['a'])}, {repr(d['b'])}, {ascii(d['c'])}"  # RUF010
```

```snapshot
error[RUF010]: Use explicit conversion flag
  --> src/mdtest_snippet.py:14:4
   |
14 | f"{str(d['a'])}, {repr(d['b'])}, {ascii(d['c'])}"  # RUF010
   |    ^^^^^^^^^^^
help: Replace with conversion flag
   |
13 | # error: 35 [explicit-f-string-type-conversion] "Use explicit conversion flag"
   - f"{str(d['a'])}, {repr(d['b'])}, {ascii(d['c'])}"  # RUF010
14 + f"{d['a']!s}, {repr(d['b'])}, {ascii(d['c'])}"  # RUF010
15 | # snapshot: explicit-f-string-type-conversion
   |
```

Extra parentheses are removed from the calls; an interpolation that already uses a conversion flag
is accepted.

```py
# snapshot: explicit-f-string-type-conversion
# error: 19 [explicit-f-string-type-conversion] "Use explicit conversion flag"
# error: 34 [explicit-f-string-type-conversion] "Use explicit conversion flag"
f"{(str(bla))}, {(repr(bla))}, {(ascii(bla))}"  # RUF010

# snapshot: explicit-f-string-type-conversion
# error: 29 [explicit-f-string-type-conversion] "Use explicit conversion flag"
f"{bla!s}, {(repr(bla))}, {(ascii(bla))}"  # RUF010
```

```snapshot
error[RUF010]: Use explicit conversion flag
  --> src/mdtest_snippet.py:18:5
   |
18 | f"{(str(bla))}, {(repr(bla))}, {(ascii(bla))}"  # RUF010
   |     ^^^^^^^^
help: Replace with conversion flag
   |
17 | # error: 34 [explicit-f-string-type-conversion] "Use explicit conversion flag"
   - f"{(str(bla))}, {(repr(bla))}, {(ascii(bla))}"  # RUF010
18 + f"{bla!s}, {(repr(bla))}, {(ascii(bla))}"  # RUF010
19 |
   |


error[RUF010]: Use explicit conversion flag
  --> src/mdtest_snippet.py:22:14
   |
22 | f"{bla!s}, {(repr(bla))}, {(ascii(bla))}"  # RUF010
   |              ^^^^^^^^^
help: Replace with conversion flag
   |
21 | # error: 29 [explicit-f-string-type-conversion] "Use explicit conversion flag"
   - f"{bla!s}, {(repr(bla))}, {(ascii(bla))}"  # RUF010
22 + f"{bla!s}, {bla!r}, {(ascii(bla))}"  # RUF010
23 | f"{foo(bla)}"  # OK
   |
```

Other calls, `str` calls with encoding arguments, existing flags, ordinary strings, and a shadowed
`ascii` are accepted.

```py
f"{foo(bla)}"  # OK

f"{str(bla, 'ascii')}, {str(bla, encoding='cp1255')}"  # OK

f"{bla!s} {[]!r} {'bar'!a}"  # OK

"Not an f-string {str(bla)}, {repr(bla)}, {ascii(bla)}"  # OK


def ascii_shadowing():
    def ascii(arg):
        pass

    f"{ascii(bla)}"  # OK
```

An f-string joined with neighboring strings is checked without changing the surrounding text.

```py
(
    f"Member of tuple mismatches type at index {i}. Expected {of_shape_i}. Got "
    " intermediary content "
    # snapshot: explicit-f-string-type-conversion
    f" that flows {repr(obj)} of type {type(obj)}.{additional_message}"  # RUF010
)
```

```snapshot
error[RUF010]: Use explicit conversion flag
  --> src/mdtest_snippet.py:41:20
   |
41 |     f" that flows {repr(obj)} of type {type(obj)}.{additional_message}"  # RUF010
   |                    ^^^^^^^^^
help: Replace with conversion flag
   |
40 |     # snapshot: explicit-f-string-type-conversion
   -     f" that flows {repr(obj)} of type {type(obj)}.{additional_message}"  # RUF010
41 +     f" that flows {obj!r} of type {type(obj)}.{additional_message}"  # RUF010
42 | )
   |
```

Dictionary displays and dictionary-union expressions retain the parentheses needed inside an
f-string ([#16325](https://github.com/astral-sh/ruff/issues/16325)).

```py
# snapshot: explicit-f-string-type-conversion
f"{str({})}"

# snapshot: explicit-f-string-type-conversion
f"{str({} | {})}"
```

```snapshot
error[RUF010]: Use explicit conversion flag
  --> src/mdtest_snippet.py:44:4
   |
44 | f"{str({})}"
   |    ^^^^^^^
help: Replace with conversion flag
   |
43 | # snapshot: explicit-f-string-type-conversion
   - f"{str({})}"
44 + f"{ {}!s}"
45 |
   |


error[RUF010]: Use explicit conversion flag
  --> src/mdtest_snippet.py:47:4
   |
47 | f"{str({} | {})}"
   |    ^^^^^^^^^^^^
help: Replace with conversion flag
   |
46 | # snapshot: explicit-f-string-type-conversion
   - f"{str({} | {})}"
47 + f"{ {} | {}!s}"
48 | import builtins
   |
```

The qualified `builtins.repr` call is recognized too.

```py
import builtins

# snapshot: explicit-f-string-type-conversion
f"{builtins.repr(1)}"
```

```snapshot
error[RUF010]: Use explicit conversion flag
  --> src/mdtest_snippet.py:51:4
   |
51 | f"{builtins.repr(1)}"
   |    ^^^^^^^^^^^^^^^^
help: Replace with conversion flag
   |
50 | # snapshot: explicit-f-string-type-conversion
   - f"{builtins.repr(1)}"
51 + f"{1!r}"
52 | # snapshot: explicit-f-string-type-conversion
   |
```

Lambda, assignment, keyword-argument, and generator expressions keep the grouping required by the
replacement.

```py
# snapshot: explicit-f-string-type-conversion
f"{repr(lambda: 1)}"

# snapshot: explicit-f-string-type-conversion
f"{repr(x := 2)}"

# snapshot: explicit-f-string-type-conversion
f"{str(object=3)}"

# snapshot: explicit-f-string-type-conversion
f"{str(x for x in [])}"

# snapshot: explicit-f-string-type-conversion
f"{str((x for x in []))}"
```

```snapshot
error[RUF010]: Use explicit conversion flag
  --> src/mdtest_snippet.py:53:4
   |
53 | f"{repr(lambda: 1)}"
   |    ^^^^^^^^^^^^^^^
help: Replace with conversion flag
   |
52 | # snapshot: explicit-f-string-type-conversion
   - f"{repr(lambda: 1)}"
53 + f"{(lambda: 1)!r}"
54 |
   |


error[RUF010]: Use explicit conversion flag
  --> src/mdtest_snippet.py:56:4
   |
56 | f"{repr(x := 2)}"
   |    ^^^^^^^^^^^^
help: Replace with conversion flag
   |
55 | # snapshot: explicit-f-string-type-conversion
   - f"{repr(x := 2)}"
56 + f"{(x := 2)!r}"
57 |
   |


error[RUF010]: Use explicit conversion flag
  --> src/mdtest_snippet.py:59:4
   |
59 | f"{str(object=3)}"
   |    ^^^^^^^^^^^^^
help: Replace with conversion flag
   |
58 | # snapshot: explicit-f-string-type-conversion
   - f"{str(object=3)}"
59 + f"{3!s}"
60 |
   |


error[RUF010]: Use explicit conversion flag
  --> src/mdtest_snippet.py:62:4
   |
62 | f"{str(x for x in [])}"
   |    ^^^^^^^^^^^^^^^^^^
help: Replace with conversion flag
   |
61 | # snapshot: explicit-f-string-type-conversion
   - f"{str(x for x in [])}"
62 + f"{(x for x in [])!s}"
63 |
   |


error[RUF010]: Use explicit conversion flag
  --> src/mdtest_snippet.py:65:4
   |
65 | f"{str((x for x in []))}"
   |    ^^^^^^^^^^^^^^^^^^^^
help: Replace with conversion flag
   |
64 | # snapshot: explicit-f-string-type-conversion
   - f"{str((x for x in []))}"
65 + f"{(x for x in [])!s}"
66 | f"{str(1)=}"
   |
```

Debug-text interpolations are accepted: changing their expression would also change the displayed
text.

```py
f"{str(1)=}"
f"{ascii(1)=}"
f"{repr(1)=}"
f"{str('hello')=}"
f"{ascii('hello')=}"
f"{repr('hello')=}"
```

Removing a comment inside the conversion call makes the fix unsafe
([#19745](https://github.com/astral-sh/ruff/issues/19745)).

<!-- fmt:off -->

```py
# snapshot: explicit-f-string-type-conversion
f"{ascii(
    # comment
    1
)}"

```

```snapshot
error[RUF010]: Use explicit conversion flag
  --> src/mdtest_snippet.py:73:4
   |
73 |   f"{ascii(
   |  ____^
74 | |     # comment
75 | |     1
76 | | )}"
   | |_^
help: Replace with conversion flag
   |
72 | # snapshot: explicit-f-string-type-conversion
   - f"{ascii(
   -     # comment
   -     1
   - )}"
73 + f"{1!a}"
74 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# error: 4 [explicit-f-string-type-conversion] "Use explicit conversion flag"
f"{repr(
    # comment
    1
)}"

```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# error: 4 [explicit-f-string-type-conversion] "Use explicit conversion flag"
f"{str(
    # comment
    1
)}"

```

<!-- fmt:on -->

Comments after the argument can also be removed by the unsafe fix.

<!-- fmt:off -->

```py
# snapshot: explicit-f-string-type-conversion
f"{ascii(1  # comment
)}"

```

```snapshot
error[RUF010]: Use explicit conversion flag
  --> src/mdtest_snippet.py:91:4
   |
91 |   f"{ascii(1  # comment
   |  ____^
92 | | )}"
   | |_^
help: Replace with conversion flag
   |
90 | # snapshot: explicit-f-string-type-conversion
   - f"{ascii(1  # comment
   - )}"
91 + f"{1!a}"
92 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: explicit-f-string-type-conversion
f"{repr((
    1
)  # comment
)}"

```

```snapshot
error[RUF010]: Use explicit conversion flag
  --> src/mdtest_snippet.py:95:4
   |
95 |   f"{repr((
   |  ____^
96 | |     1
97 | | )  # comment
98 | | )}"
   | |_^
help: Replace with conversion flag
   |
94 | # snapshot: explicit-f-string-type-conversion
   - f"{repr((
95 + f"{(
96 |     1
   - )  # comment
   - )}"
97 + )!r}"
98 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: explicit-f-string-type-conversion
f"{str((
    1
)
    # comment
)}"

```

```snapshot
error[RUF010]: Use explicit conversion flag
   --> src/mdtest_snippet.py:101:4
    |
101 |   f"{str((
    |  ____^
102 | |     1
103 | | )
104 | |     # comment
105 | | )}"
    | |_^
help: Replace with conversion flag
    |
100 | # snapshot: explicit-f-string-type-conversion
    - f"{str((
101 + f"{(
102 |     1
    - )
    -     # comment
    - )}"
103 + )!s}"
104 |
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A comment preserved inside extra parentheses keeps the fix safe.

<!-- fmt:off -->

```py
# snapshot: explicit-f-string-type-conversion
f"{ascii((
    # comment
    1
))}"

```

```snapshot
error[RUF010]: Use explicit conversion flag
   --> src/mdtest_snippet.py:108:4
    |
108 |   f"{ascii((
    |  ____^
109 | |     # comment
110 | |     1
111 | | ))}"
    | |__^
help: Replace with conversion flag
    |
107 | # snapshot: explicit-f-string-type-conversion
    - f"{ascii((
108 + f"{(
109 |     # comment
110 |     1
    - ))}"
111 + )!a}"
112 |
    |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: explicit-f-string-type-conversion
f"{repr((
    1  # comment
))}"

```

```snapshot
error[RUF010]: Use explicit conversion flag
   --> src/mdtest_snippet.py:114:4
    |
114 |   f"{repr((
    |  ____^
115 | |     1  # comment
116 | | ))}"
    | |__^
help: Replace with conversion flag
    |
113 | # snapshot: explicit-f-string-type-conversion
    - f"{repr((
114 + f"{(
115 |     1  # comment
    - ))}"
116 + )!r}"
117 |
    |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: explicit-f-string-type-conversion
f"{repr((
    1
    # comment
))}"

```

```snapshot
error[RUF010]: Use explicit conversion flag
   --> src/mdtest_snippet.py:119:4
    |
119 |   f"{repr((
    |  ____^
120 | |     1
121 | |     # comment
122 | | ))}"
    | |__^
help: Replace with conversion flag
    |
118 | # snapshot: explicit-f-string-type-conversion
    - f"{repr((
119 + f"{(
120 |     1
121 |     # comment
    - ))}"
122 + )!r}"
123 |
    |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# error: 4 [explicit-f-string-type-conversion] "Use explicit conversion flag"
f"{repr((
    # comment
    1
))}"

```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# error: 4 [explicit-f-string-type-conversion] "Use explicit conversion flag"
f"{str((
    # comment
    1
))}"

```

<!-- fmt:on -->
