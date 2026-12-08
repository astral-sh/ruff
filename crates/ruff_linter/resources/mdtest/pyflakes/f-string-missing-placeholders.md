# `f-string-missing-placeholders` (`F541`)

```toml
lint.select = ["F541"]
```

## Docstring positions

Removing the `f` prefix from an f-string in a docstring position turns it into a docstring, so the
fix is unsafe there. See [#18807].

### Module docstring

```py
f"module docstring"  # snapshot: f-string-missing-placeholders
```

```snapshot
error[F541]: f-string without any placeholders
 --> src/mdtest_snippet.py:1:1
  |
1 | f"module docstring"  # snapshot: f-string-missing-placeholders
  | ^^^^^^^^^^^^^^^^^^^
help: Remove extraneous `f` prefix
  |
  - f"module docstring"  # snapshot: f-string-missing-placeholders
1 + "module docstring"  # snapshot: f-string-missing-placeholders
  |
note: This is an unsafe fix and may change runtime behavior
```

### Function and class docstrings

```py
def function():
    f"function docstring"  # snapshot: f-string-missing-placeholders


class Class:
    f"class docstring"  # snapshot: f-string-missing-placeholders
```

```snapshot
error[F541]: f-string without any placeholders
 --> src/mdtest_snippet.py:2:5
  |
2 |     f"function docstring"  # snapshot: f-string-missing-placeholders
  |     ^^^^^^^^^^^^^^^^^^^^^
help: Remove extraneous `f` prefix
  |
1 | def function():
  -     f"function docstring"  # snapshot: f-string-missing-placeholders
2 +     "function docstring"  # snapshot: f-string-missing-placeholders
3 |
  |
note: This is an unsafe fix and may change runtime behavior


error[F541]: f-string without any placeholders
 --> src/mdtest_snippet.py:6:5
  |
6 |     f"class docstring"  # snapshot: f-string-missing-placeholders
  |     ^^^^^^^^^^^^^^^^^^
help: Remove extraneous `f` prefix
  |
5 | class Class:
  -     f"class docstring"  # snapshot: f-string-missing-placeholders
6 +     "class docstring"  # snapshot: f-string-missing-placeholders
  |
note: This is an unsafe fix and may change runtime behavior
```

### Attribute docstrings

A string literal following a simple assignment at module level or in a class body is an attribute
docstring, which documentation tools pick up.

```py
a = 1
f"attribute docstring"  # snapshot: f-string-missing-placeholders

b: int = 2
f"annotated attribute docstring"  # snapshot: f-string-missing-placeholders


class Class:
    c = 1
    f"attribute docstring in a class body"  # snapshot: f-string-missing-placeholders
```

```snapshot
error[F541]: f-string without any placeholders
 --> src/mdtest_snippet.py:2:1
  |
2 | f"attribute docstring"  # snapshot: f-string-missing-placeholders
  | ^^^^^^^^^^^^^^^^^^^^^^
help: Remove extraneous `f` prefix
  |
1 | a = 1
  - f"attribute docstring"  # snapshot: f-string-missing-placeholders
2 + "attribute docstring"  # snapshot: f-string-missing-placeholders
3 |
  |
note: This is an unsafe fix and may change runtime behavior


error[F541]: f-string without any placeholders
 --> src/mdtest_snippet.py:5:1
  |
5 | f"annotated attribute docstring"  # snapshot: f-string-missing-placeholders
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove extraneous `f` prefix
  |
4 | b: int = 2
  - f"annotated attribute docstring"  # snapshot: f-string-missing-placeholders
5 + "annotated attribute docstring"  # snapshot: f-string-missing-placeholders
6 |
  |
note: This is an unsafe fix and may change runtime behavior


error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:10:5
   |
10 |     f"attribute docstring in a class body"  # snapshot: f-string-missing-placeholders
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove extraneous `f` prefix
   |
9  |     c = 1
   -     f"attribute docstring in a class body"  # snapshot: f-string-missing-placeholders
10 +     "attribute docstring in a class body"  # snapshot: f-string-missing-placeholders
11 | class Class:
   |
note: This is an unsafe fix and may change runtime behavior
```

This also applies to assignments nested within a class body.

```py
class Class:
    if condition:
        value = 1
        f"attribute docstring"  # snapshot: f-string-missing-placeholders
```

```snapshot
error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:14:9
   |
14 |         f"attribute docstring"  # snapshot: f-string-missing-placeholders
   |         ^^^^^^^^^^^^^^^^^^^^^^
help: Remove extraneous `f` prefix
   |
13 |         value = 1
   -         f"attribute docstring"  # snapshot: f-string-missing-placeholders
14 +         "attribute docstring"  # snapshot: f-string-missing-placeholders
   |
note: This is an unsafe fix and may change runtime behavior
```

## Not docstring positions

The fix stays safe when removing the prefix does not create a docstring:

```py
c = d = 3
f"multiple targets"  # snapshot: f-string-missing-placeholders

e, g = 4, 5
f"tuple target"  # snapshot: f-string-missing-placeholders

print(1)
f"after a statement that is not an assignment"  # snapshot: f-string-missing-placeholders

y = f"assigned"  # snapshot: f-string-missing-placeholders


def function():
    i = 1
    f"inside a function body"  # snapshot: f-string-missing-placeholders


def nested():
    print(f"nested in a call")  # snapshot: f-string-missing-placeholders
```

```snapshot
error[F541]: f-string without any placeholders
 --> src/mdtest_snippet.py:2:1
  |
2 | f"multiple targets"  # snapshot: f-string-missing-placeholders
  | ^^^^^^^^^^^^^^^^^^^
help: Remove extraneous `f` prefix
  |
1 | c = d = 3
  - f"multiple targets"  # snapshot: f-string-missing-placeholders
2 + "multiple targets"  # snapshot: f-string-missing-placeholders
3 |
  |


error[F541]: f-string without any placeholders
 --> src/mdtest_snippet.py:5:1
  |
5 | f"tuple target"  # snapshot: f-string-missing-placeholders
  | ^^^^^^^^^^^^^^^
help: Remove extraneous `f` prefix
  |
4 | e, g = 4, 5
  - f"tuple target"  # snapshot: f-string-missing-placeholders
5 + "tuple target"  # snapshot: f-string-missing-placeholders
6 |
  |


error[F541]: f-string without any placeholders
 --> src/mdtest_snippet.py:8:1
  |
8 | f"after a statement that is not an assignment"  # snapshot: f-string-missing-placeholders
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove extraneous `f` prefix
  |
7 | print(1)
  - f"after a statement that is not an assignment"  # snapshot: f-string-missing-placeholders
8 + "after a statement that is not an assignment"  # snapshot: f-string-missing-placeholders
9 |
  |


error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:10:5
   |
10 | y = f"assigned"  # snapshot: f-string-missing-placeholders
   |     ^^^^^^^^^^^
help: Remove extraneous `f` prefix
   |
9  |
   - y = f"assigned"  # snapshot: f-string-missing-placeholders
10 + y = "assigned"  # snapshot: f-string-missing-placeholders
11 |
   |


error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:15:5
   |
15 |     f"inside a function body"  # snapshot: f-string-missing-placeholders
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove extraneous `f` prefix
   |
14 |     i = 1
   -     f"inside a function body"  # snapshot: f-string-missing-placeholders
15 +     "inside a function body"  # snapshot: f-string-missing-placeholders
16 |
   |


error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:19:11
   |
19 |     print(f"nested in a call")  # snapshot: f-string-missing-placeholders
   |           ^^^^^^^^^^^^^^^^^^^
help: Remove extraneous `f` prefix
   |
18 | def nested():
   -     print(f"nested in a call")  # snapshot: f-string-missing-placeholders
19 +     print("nested in a call")  # snapshot: f-string-missing-placeholders
   |
```

## Placeholder-free string segments

```toml
target-version = "py315"
lint.select = ["F541"]
```

An ordinary string and an f-string with a replacement field are accepted. A placeholder-free
f-string loses its unnecessary `f` prefix.

<!-- fmt:off -->

```py
a = "abc"
b = f"ghi{'jkl'}"

# snapshot: f-string-missing-placeholders
c = f"def"
# error: 5 [f-string-missing-placeholders] "f-string without any placeholders"
d = f"def" + "ghi"
e = (
    # snapshot: f-string-missing-placeholders
    f"def" +
    "ghi"
)
```

```snapshot
error[F541]: f-string without any placeholders
 --> src/mdtest_snippet.py:5:5
  |
5 | c = f"def"
  |     ^^^^^^
help: Remove extraneous `f` prefix
  |
4 | # snapshot: f-string-missing-placeholders
  - c = f"def"
5 + c = "def"
6 | # error: 5 [f-string-missing-placeholders] "f-string without any placeholders"
  |


error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:10:5
   |
10 |     f"def" +
   |     ^^^^^^
help: Remove extraneous `f` prefix
   |
9  |     # snapshot: f-string-missing-placeholders
   -     f"def" +
10 +     "def" +
11 |     "ghi"
   |
```

<!-- fmt:on -->

Each placeholder-free f-string segment in implicit concatenation is checked, including uppercase and
raw-string prefixes.

<!-- fmt:off -->

```py
f = (
    # error: 5 [f-string-missing-placeholders] "f-string without any placeholders"
    f"a"
    # snapshot: f-string-missing-placeholders
    F"b"
    "c"
    # snapshot: f-string-missing-placeholders
    rf"d"
    # snapshot: f-string-missing-placeholders
    fr"e"
)
# snapshot: f-string-missing-placeholders
g = f""

```

```snapshot
error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:17:5
   |
17 |     F"b"
   |     ^^^^
help: Remove extraneous `f` prefix
   |
16 |     # snapshot: f-string-missing-placeholders
   -     F"b"
17 +     "b"
18 |     "c"
   |


error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:20:5
   |
20 |     rf"d"
   |     ^^^^^
help: Remove extraneous `f` prefix
   |
19 |     # snapshot: f-string-missing-placeholders
   -     rf"d"
20 +     r"d"
21 |     # snapshot: f-string-missing-placeholders
   |


error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:22:5
   |
22 |     fr"e"
   |     ^^^^^
help: Remove extraneous `f` prefix
   |
21 |     # snapshot: f-string-missing-placeholders
   -     fr"e"
22 +     r"e"
23 | )
   |


error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:25:5
   |
25 | g = f""
   |     ^^^
help: Remove extraneous `f` prefix
   |
24 | # snapshot: f-string-missing-placeholders
   - g = f""
25 + g = ""
26 |
   |
```

<!-- fmt:on -->

A nested format field is accepted; a placeholder-free segment remains reportable when concatenated
with ordinary strings.

<!-- fmt:off -->

```py
g = f"ghi{123:{45}}"

# snapshot: f-string-missing-placeholders
h = "x" "y" f"z"

```

```snapshot
error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:30:13
   |
30 | h = "x" "y" f"z"
   |             ^^^^
help: Remove extraneous `f` prefix
   |
29 | # snapshot: f-string-missing-placeholders
   - h = "x" "y" f"z"
30 + h = "x" "y" "z"
31 |
   |
```

<!-- fmt:on -->

A nested f-string with a real format field is accepted. Empty nested f-strings and strings
containing only escaped braces are simplified.

<!-- fmt:off -->

```py
v = 23.234234

f"{v:0.2f}"
f"{f'{v:0.2f}'}"

# snapshot: f-string-missing-placeholders
f"{v:{f'0.2f'}}"
# snapshot: f-string-missing-placeholders
f"{f''}"
# snapshot: f-string-missing-placeholders
f"{{test}}"
# snapshot: f-string-missing-placeholders
f'{{ 40 }}'
# snapshot: f-string-missing-placeholders
f"{{a {{x}}"
# snapshot: f-string-missing-placeholders
f"{{{{x}}}}"
```

```snapshot
error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:38:7
   |
38 | f"{v:{f'0.2f'}}"
   |       ^^^^^^^
help: Remove extraneous `f` prefix
   |
37 | # snapshot: f-string-missing-placeholders
   - f"{v:{f'0.2f'}}"
38 + f"{v:{'0.2f'}}"
39 | # snapshot: f-string-missing-placeholders
   |


error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:40:4
   |
40 | f"{f''}"
   |    ^^^
help: Remove extraneous `f` prefix
   |
39 | # snapshot: f-string-missing-placeholders
   - f"{f''}"
40 + f"{''}"
41 | # snapshot: f-string-missing-placeholders
   |


error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:42:1
   |
42 | f"{{test}}"
   | ^^^^^^^^^^^
help: Remove extraneous `f` prefix
   |
41 | # snapshot: f-string-missing-placeholders
   - f"{{test}}"
42 + "{test}"
43 | # snapshot: f-string-missing-placeholders
   |


error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:44:1
   |
44 | f'{{ 40 }}'
   | ^^^^^^^^^^^
help: Remove extraneous `f` prefix
   |
43 | # snapshot: f-string-missing-placeholders
   - f'{{ 40 }}'
44 + '{ 40 }'
45 | # snapshot: f-string-missing-placeholders
   |


error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:46:1
   |
46 | f"{{a {{x}}"
   | ^^^^^^^^^^^^
help: Remove extraneous `f` prefix
   |
45 | # snapshot: f-string-missing-placeholders
   - f"{{a {{x}}"
46 + "{a {x}"
47 | # snapshot: f-string-missing-placeholders
   |


error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:48:1
   |
48 | f"{{{{x}}}}"
   | ^^^^^^^^^^^^
help: Remove extraneous `f` prefix
   |
47 | # snapshot: f-string-missing-placeholders
   - f"{{{{x}}}}"
48 + "{{x}}"
49 | # snapshot: f-string-missing-placeholders
   |
```

<!-- fmt:on -->

Adjacent literals preserve their prefixes and contents as each extraneous f-string prefix is
removed.

<!-- fmt:off -->

```py
# snapshot: f-string-missing-placeholders
""f""
# snapshot: f-string-missing-placeholders
''f""
# snapshot: f-string-missing-placeholders
(""f""r"")
# snapshot: f-string-missing-placeholders
f"{v:{f"0.2f"}}"
# snapshot: f-string-missing-placeholders
f"\{{x}}"

```

```snapshot
error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:50:3
   |
50 | ""f""
   |   ^^^
help: Remove extraneous `f` prefix
   |
49 | # snapshot: f-string-missing-placeholders
   - ""f""
50 + "" ""
51 | # snapshot: f-string-missing-placeholders
   |


error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:52:3
   |
52 | ''f""
   |   ^^^
help: Remove extraneous `f` prefix
   |
51 | # snapshot: f-string-missing-placeholders
   - ''f""
52 + ''""
53 | # snapshot: f-string-missing-placeholders
   |


error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:54:4
   |
54 | (""f""r"")
   |    ^^^
help: Remove extraneous `f` prefix
   |
53 | # snapshot: f-string-missing-placeholders
   - (""f""r"")
54 + ("" ""r"")
55 | # snapshot: f-string-missing-placeholders
   |


error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:56:7
   |
56 | f"{v:{f"0.2f"}}"
   |       ^^^^^^^
help: Remove extraneous `f` prefix
   |
55 | # snapshot: f-string-missing-placeholders
   - f"{v:{f"0.2f"}}"
56 + f"{v:{"0.2f"}}"
57 | # snapshot: f-string-missing-placeholders
   |


error[F541]: f-string without any placeholders
  --> src/mdtest_snippet.py:58:1
   |
58 | f"\{{x}}"
   | ^^^^^^^^^
help: Remove extraneous `f` prefix
   |
57 | # snapshot: f-string-missing-placeholders
   - f"\{{x}}"
58 + "\{x}"
   |
```

<!-- fmt:on -->

[#18807]: https://github.com/astral-sh/ruff/issues/18807
