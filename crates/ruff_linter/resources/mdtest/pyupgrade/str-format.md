# `str-format` (`UP032`)

```toml
lint.select = ["UP032"]
```

## Repeated arguments with side effects

A `str.format` argument is evaluated once, but an f-string re-evaluates it on every interpolation. So
when an argument is used more than once and can have a side effect, the call is left unconverted to
avoid running that side effect twice. This used to cover only call expressions; it now covers any
side-effecting expression, such as a subscript or a walrus binding. Even a builtin call like `list()`
counts, since the f-string would construct a new object on each interpolation.

```py
def foo(): ...


d = {}

"{x} {x}".format(x=foo())
"{x} {x}".format(x=d["k"])
"{x} {x}".format(x=(y := 1))
"{x.append} {x.append}".format(x=list())
```

## A single use is still converted

When the argument is interpolated once, the side effect runs once either way, so the fix is safe.

```py
def foo(): ...


"{x}".format(x=foo())  # snapshot: str-format
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:4:1
  |
4 | "{x}".format(x=foo())  # snapshot: str-format
  | ^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
3 |
  - "{x}".format(x=foo())  # snapshot: str-format
4 + f"{foo()}"  # snapshot: str-format
  |
```

## Dropping an argument with a side effect is an unsafe fix

An f-string only evaluates the arguments it interpolates, so dropping one that has a side effect or
can raise changes behavior.

Here the walrus binding is only made by the dropped argument:

```py
"{1}".format(x := 1, x)  # snapshot: str-format
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:1:1
  |
1 | "{1}".format(x := 1, x)  # snapshot: str-format
  | ^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
  - "{1}".format(x := 1, x)  # snapshot: str-format
1 + f"{x}"  # snapshot: str-format
2 | "1".format(1 / 0)  # snapshot: str-format
  |
note: This is an unsafe fix and may change runtime behavior
```

A dropped argument that can raise:

```py
"1".format(1 / 0)  # snapshot: str-format
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:2:1
  |
2 | "1".format(1 / 0)  # snapshot: str-format
  | ^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
1 | "{1}".format(x := 1, x)  # snapshot: str-format
  - "1".format(1 / 0)  # snapshot: str-format
2 + "1"  # snapshot: str-format
3 | "{a}".format(a=x, b=foo())  # snapshot: str-format
  |
note: This is an unsafe fix and may change runtime behavior
```

A dropped keyword argument with a side effect:

```py
"{a}".format(a=x, b=foo())  # snapshot: str-format
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:3:1
  |
3 | "{a}".format(a=x, b=foo())  # snapshot: str-format
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
2 | "1".format(1 / 0)  # snapshot: str-format
  - "{a}".format(a=x, b=foo())  # snapshot: str-format
3 + f"{x}"  # snapshot: str-format
4 | "a".format(x)  # snapshot: str-format
  |
note: This is an unsafe fix and may change runtime behavior
```

A plain name has no side effect, so dropping it is still a safe fix:

```py
"a".format(x)  # snapshot: str-format
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:4:1
  |
4 | "a".format(x)  # snapshot: str-format
  | ^^^^^^^^^^^^^
help: Convert to f-string
  |
3 | "{a}".format(a=x, b=foo())  # snapshot: str-format
  - "a".format(x)  # snapshot: str-format
4 + "a"  # snapshot: str-format
  |
```

## An attribute or item access next to a side effect is an unsafe fix

`str.format` evaluates every argument before it formats any field, but an f-string evaluates and
formats one field at a time. When a field looks up an item or attribute and another argument has a
side effect, the lookup can therefore observe a different state after the conversion.

```py
"{[x]} {}".format(d, len(d))  # snapshot: str-format
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:1:1
  |
1 | "{[x]} {}".format(d, len(d))  # snapshot: str-format
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
  - "{[x]} {}".format(d, len(d))  # snapshot: str-format
1 + f"{d['x']} {len(d)}"  # snapshot: str-format
2 | "{.real} {}".format(x, foo())  # snapshot: str-format
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
"{.real} {}".format(x, foo())  # snapshot: str-format
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:2:1
  |
2 | "{.real} {}".format(x, foo())  # snapshot: str-format
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
1 | "{[x]} {}".format(d, len(d))  # snapshot: str-format
  - "{.real} {}".format(x, foo())  # snapshot: str-format
2 + f"{x.real} {foo()}"  # snapshot: str-format
3 | "{[x]} {}".format(d, y)  # snapshot: str-format
  |
note: This is an unsafe fix and may change runtime behavior
```

Without a side effect, the order is not observable and the fix stays safe:

```py
"{[x]} {}".format(d, y)  # snapshot: str-format
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:3:1
  |
3 | "{[x]} {}".format(d, y)  # snapshot: str-format
  | ^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
2 | "{.real} {}".format(x, foo())  # snapshot: str-format
  - "{[x]} {}".format(d, y)  # snapshot: str-format
3 + f"{d['x']} {y}"  # snapshot: str-format
  |
```

## A leading empty literal is preserved

An empty literal in an implicit string concatenation contributes nothing to the f-string, but
dropping a leading one would orphan whatever precedes the first kept segment, such as a stray space,
an opening parenthesis, or a comment. A leading empty literal is left in place instead.

<!-- fmt:off -->

```py
"" "{}".format(x)  # snapshot: str-format
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:1:1
  |
1 | "" "{}".format(x)  # snapshot: str-format
  | ^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
  - "" "{}".format(x)  # snapshot: str-format
1 + "" f"{x}"  # snapshot: str-format
2 | "a" "" "{}".format(x)  # snapshot: str-format
  |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
"a" "" "{}".format(x)  # snapshot: str-format
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:2:1
  |
2 | "a" "" "{}".format(x)  # snapshot: str-format
  | ^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
1 | "" "{}".format(x)  # snapshot: str-format
  - "a" "" "{}".format(x)  # snapshot: str-format
2 + "a" f"{x}"  # snapshot: str-format
3 | x = ("" "{}").format(value)  # snapshot: str-format
  |
```

<!-- fmt:on -->

A leading empty literal inside parentheses must keep the opening parenthesis, otherwise the fix would
introduce a syntax error by leaving the closing one unbalanced.

<!-- fmt:off -->

```py
x = ("" "{}").format(value)  # snapshot: str-format
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:3:5
  |
3 | x = ("" "{}").format(value)  # snapshot: str-format
  |     ^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
2 | "a" "" "{}".format(x)  # snapshot: str-format
  - x = ("" "{}").format(value)  # snapshot: str-format
3 + x = ("" f"{value}")  # snapshot: str-format
4 | foo(
  |
```

<!-- fmt:on -->

A comment between a leading empty literal and the f-string must not be dropped by a safe fix.

```py
foo(
    ""  # snapshot: str-format
    # comment
    "{}".format(value)
)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:5:5
  |
5 | /     ""  # snapshot: str-format
6 | |     # comment
7 | |     "{}".format(value)
  | |______________________^
help: Convert to f-string
  |
6 |     # comment
  -     "{}".format(value)
7 +     f"{value}"
8 | )
  |
```

When every segment is an empty literal, the leading one is still preserved, keeping the concatenation
and its parentheses balanced.

<!-- fmt:off -->

```py
y = ("" "").format(value)  # snapshot: str-format
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:9:5
  |
9 | y = ("" "").format(value)  # snapshot: str-format
  |     ^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
8 | )
  - y = ("" "").format(value)  # snapshot: str-format
9 + y = ("" "")  # snapshot: str-format
  |
```

<!-- fmt:on -->

## Format strings with no equivalent f-string are skipped

Some `str.format` calls parse fine but have no f-string that behaves the same, so UP032 leaves them
alone.

A signed name such as `+0` is a keyword, not a positional index, so the call raises `KeyError`.
There is no keyword argument to interpolate, so the call is skipped:

```py
"{+0}".format(0)
"{-0}".format(0)
```

A non-identifier attribute is `getattr(x, " a")`, whereas `f"{x. a}"` reads `x.a`:

```py
"{. a}".format(x)
```

A string key that contains the quote the f-string would wrap it in:

```py
"{[']}".format(x)
```

A string key containing a backslash. `str.format` takes the key literally, but quoted inside a
replacement field it becomes a regular string literal, where a backslash starts an escape sequence in
a raw string or escapes the closing quote at the end of the key:

```py
r"{[\n]}".format(x)
"{[\]}".format(x)
```

A conversion other than `s`, `r`, or `a` raises `ValueError`:

```py
"{!?}".format(0)
```

Mixing automatic and manual field numbering also raises `ValueError`:

```py
"{} {1}".format(x, y)
"{0} {}".format(x, y)
```

## A signed element index is a string key

Inside brackets, `str.format` only reads an all-digit index as an integer. A signed one is a string
key, so it converts to a quoted subscript rather than an integer one:

```py
"{0[+1]}".format(d)  # snapshot: str-format
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:1:1
  |
1 | "{0[+1]}".format(d)  # snapshot: str-format
  | ^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
  - "{0[+1]}".format(d)  # snapshot: str-format
1 + f"{d['+1']}"  # snapshot: str-format
  |
```

## Arguments that would misparse are parenthesized

Inside a replacement field, a leading `{` is read as an escaped brace and a lambda's `:` is read as
the start of the format specifier, so such arguments are wrapped in parentheses.

```py
"{}".format(lambda: 1)  # snapshot: str-format
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:1:1
  |
1 | "{}".format(lambda: 1)  # snapshot: str-format
  | ^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
  - "{}".format(lambda: 1)  # snapshot: str-format
1 + f"{(lambda: 1)}"  # snapshot: str-format
2 | "{.__name__}".format(lambda: 1)  # snapshot: str-format
  |
```

A lambda is also wrapped when the field accesses an attribute:

```py
"{.__name__}".format(lambda: 1)  # snapshot: str-format
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:2:1
  |
2 | "{.__name__}".format(lambda: 1)  # snapshot: str-format
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
1 | "{}".format(lambda: 1)  # snapshot: str-format
  - "{.__name__}".format(lambda: 1)  # snapshot: str-format
2 + f"{(lambda: 1).__name__}"  # snapshot: str-format
3 | "{}".format({} | {})  # snapshot: str-format
  |
```

An argument that merely starts with a dictionary or set display needs parentheses too:

```py
"{}".format({} | {})  # snapshot: str-format
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:3:1
  |
3 | "{}".format({} | {})  # snapshot: str-format
  | ^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
2 | "{.__name__}".format(lambda: 1)  # snapshot: str-format
  - "{}".format({} | {})  # snapshot: str-format
3 + f"{({} | {})}"  # snapshot: str-format
4 | "{}".format({1: 2}.keys())  # snapshot: str-format
  |
```

```py
"{}".format({1: 2}.keys())  # snapshot: str-format
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:4:1
  |
4 | "{}".format({1: 2}.keys())  # snapshot: str-format
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
3 | "{}".format({} | {})  # snapshot: str-format
  - "{}".format({1: 2}.keys())  # snapshot: str-format
4 + f"{({1: 2}.keys())}"  # snapshot: str-format
  |
```

## Valid conversions are unaffected

```py
"{!r}".format(x)  # snapshot: str-format
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:1:1
  |
1 | "{!r}".format(x)  # snapshot: str-format
  | ^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
  - "{!r}".format(x)  # snapshot: str-format
1 + f"{x!r}"  # snapshot: str-format
  |
```

## Format conversion forms

```toml
target-version = "py315"
lint.select = ["UP032"]
```

Positional fields become interpolations in their original order. Explicit indices and named fields
can change the interpolation order.

```py
# snapshot: str-format
"{} {}".format(a, b)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:2:1
  |
2 | "{} {}".format(a, b)
  | ^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
1 | # snapshot: str-format
  - "{} {}".format(a, b)
2 + f"{a} {b}"
3 | # snapshot: str-format
  |
```

```py
# snapshot: str-format
"{1} {0}".format(a, b)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:4:1
  |
4 | "{1} {0}".format(a, b)
  | ^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
3 | # snapshot: str-format
  - "{1} {0}".format(a, b)
4 + f"{b} {a}"
5 | # snapshot: str-format
  |
```

```py
# snapshot: str-format
"{0} {1} {0}".format(a, b)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:6:1
  |
6 | "{0} {1} {0}".format(a, b)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
5 | # snapshot: str-format
  - "{0} {1} {0}".format(a, b)
6 + f"{a} {b} {a}"
7 | # snapshot: str-format
  |
```

Attribute and subscript fields keep their access paths.

```py
# snapshot: str-format
"{x.y}".format(x=z)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:8:1
  |
8 | "{x.y}".format(x=z)
  | ^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
7 | # snapshot: str-format
  - "{x.y}".format(x=z)
8 + f"{z.y}"
9 | # snapshot: str-format
  |
```

```py
# snapshot: str-format
"{x} {y} {x}".format(x=a, y=b)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:10:1
   |
10 | "{x} {y} {x}".format(x=a, y=b)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
9  | # snapshot: str-format
   - "{x} {y} {x}".format(x=a, y=b)
10 + f"{a} {b} {a}"
11 | # snapshot: str-format
   |
```

```py
# snapshot: str-format
"{.x} {.y}".format(a, b)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:12:1
   |
12 | "{.x} {.y}".format(a, b)
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
11 | # snapshot: str-format
   - "{.x} {.y}".format(a, b)
12 + f"{a.x} {b.y}"
13 | # snapshot: str-format
   |
```

Calls and other expressions can be interpolated directly.

```py
# snapshot: str-format
"{} {}".format(a.b, c.d)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:14:1
   |
14 | "{} {}".format(a.b, c.d)
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
13 | # snapshot: str-format
   - "{} {}".format(a.b, c.d)
14 + f"{a.b} {c.d}"
15 | # snapshot: str-format
   |
```

```py
# snapshot: str-format
"{}".format(a())
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:16:1
   |
16 | "{}".format(a())
   | ^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
15 | # snapshot: str-format
   - "{}".format(a())
16 + f"{a()}"
17 | # snapshot: str-format
   |
```

```py
# snapshot: str-format
"{}".format(a.b())
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:18:1
   |
18 | "{}".format(a.b())
   | ^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
17 | # snapshot: str-format
   - "{}".format(a.b())
18 + f"{a.b()}"
19 | # error: 1 [str-format] "Use f-string instead of `format` call"
   |
```

```py
# error: 1 [str-format] "Use f-string instead of `format` call"
"{}".format(a.b().c())
```

```py
# snapshot: str-format
"hello {}!".format(name)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:22:1
   |
22 | "hello {}!".format(name)
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
21 | # snapshot: str-format
   - "hello {}!".format(name)
22 + f"hello {name}!"
23 | # snapshot: str-format
   |
```

```py
# snapshot: str-format
"{}{b}{}".format(a, c, b=b)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:24:1
   |
24 | "{}{b}{}".format(a, c, b=b)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
23 | # snapshot: str-format
   - "{}{b}{}".format(a, c, b=b)
24 + f"{a}{b}{c}"
25 | # snapshot: str-format
   |
```

Literal spelling and quote style are preserved where needed.

```py
# snapshot: str-format
"{}".format(0x0)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:26:1
   |
26 | "{}".format(0x0)
   | ^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
25 | # snapshot: str-format
   - "{}".format(0x0)
26 + f"{0x0}"
27 | # snapshot: str-format
   |
```

```py
# snapshot: str-format
"""{} {}""".format(a, b)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:28:1
   |
28 | """{} {}""".format(a, b)
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
27 | # snapshot: str-format
   - """{} {}""".format(a, b)
28 + f"""{a} {b}"""
29 | # snapshot: str-format
   |
```

```py
# snapshot: str-format
"foo{}".format(1)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:30:1
   |
30 | "foo{}".format(1)
   | ^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
29 | # snapshot: str-format
   - "foo{}".format(1)
30 + f"foo{1}"
31 | # snapshot: str-format
   |
```

```py
# snapshot: str-format
r"foo{}".format(1)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:32:1
   |
32 | r"foo{}".format(1)
   | ^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
31 | # snapshot: str-format
   - r"foo{}".format(1)
32 + rf"foo{1}"
33 | # snapshot: str-format
   |
```

A format call can appear in an assignment or another call.

```py
# snapshot: str-format
x = "{a}".format(a=1)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:34:5
   |
34 | x = "{a}".format(a=1)
   |     ^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
33 | # snapshot: str-format
   - x = "{a}".format(a=1)
34 + x = f"{1}"
35 | # snapshot: str-format
   |
```

```py
# snapshot: str-format
print("foo {} ".format(x))
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:36:7
   |
36 | print("foo {} ".format(x))
   |       ^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
35 | # snapshot: str-format
   - print("foo {} ".format(x))
36 + print(f"foo {x} ")
37 | # snapshot: str-format
   |
```

Nested attributes and subscripts remain part of the interpolation.

```py
# snapshot: str-format
"{a[b]}".format(a=a)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:38:1
   |
38 | "{a[b]}".format(a=a)
   | ^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
37 | # snapshot: str-format
   - "{a[b]}".format(a=a)
38 + f"{a['b']}"
39 | # snapshot: str-format
   |
```

```py
# snapshot: str-format
"{a.a[b]}".format(a=a)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:40:1
   |
40 | "{a.a[b]}".format(a=a)
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
39 | # snapshot: str-format
   - "{a.a[b]}".format(a=a)
40 + f"{a.a['b']}"
41 | # snapshot: str-format
   |
```

Escaped braces stay literal.

```py
# snapshot: str-format
"{}{{}}{}".format(escaped, y)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:42:1
   |
42 | "{}{{}}{}".format(escaped, y)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
41 | # snapshot: str-format
   - "{}{{}}{}".format(escaped, y)
42 + f"{escaped}{{}}{y}"
43 | # snapshot: str-format
   |
```

```py
# snapshot: str-format
"{}".format(a)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:44:1
   |
44 | "{}".format(a)
   | ^^^^^^^^^^^^^^
help: Convert to f-string
   |
43 | # snapshot: str-format
   - "{}".format(a)
44 + f"{a}"
45 |
   |
```

<!-- fmt:off -->

```py

# snapshot: str-format
'({}={{0!e}})'.format(a)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:47:1
   |
47 | '({}={{0!e}})'.format(a)
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
46 | # snapshot: str-format
   - '({}={{0!e}})'.format(a)
47 + f'({a}={{0!e}})'
48 | # snapshot: str-format
   |
```

<!-- fmt:on -->

Field conversion works with each of the supported quote styles.

```py
# snapshot: str-format
"{[b]}".format(a)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:49:1
   |
49 | "{[b]}".format(a)
   | ^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
48 | # snapshot: str-format
   - "{[b]}".format(a)
49 + f"{a['b']}"
50 |
   |
```

<!-- fmt:off -->

```py

# snapshot: str-format
'{[b]}'.format(a)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:52:1
   |
52 | '{[b]}'.format(a)
   | ^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
51 | # snapshot: str-format
   - '{[b]}'.format(a)
52 + f'{a["b"]}'
53 | # snapshot: str-format
   |
```

<!-- fmt:on -->

```py
# snapshot: str-format
"""{[b]}""".format(a)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:54:1
   |
54 | """{[b]}""".format(a)
   | ^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
53 | # snapshot: str-format
   - """{[b]}""".format(a)
54 + f"""{a["b"]}"""
55 |
   |
```

<!-- fmt:off -->

```py

# snapshot: str-format
'''{[b]}'''.format(a)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:57:1
   |
57 | '''{[b]}'''.format(a)
   | ^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
56 | # snapshot: str-format
   - '''{[b]}'''.format(a)
57 + f'''{a["b"]}'''
58 |
   |
```

<!-- fmt:on -->

Multiline calls and triple-quoted strings retain their required layout.

<!-- fmt:off -->

```py

# snapshot: str-format
"{}".format(
    1
)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:60:1
   |
60 | / "{}".format(
61 | |     1
62 | | )
   | |_^
help: Convert to f-string
   |
59 | # snapshot: str-format
   - "{}".format(
   -     1
   - )
60 + f"{1}"
61 | # snapshot: str-format
   |
```

<!-- fmt:on -->

```py
# snapshot: str-format
"123456789 {}".format(
    1111111111111111111111111111111111111111111111111111111111111111111111111,
)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:64:1
   |
64 | / "123456789 {}".format(
65 | |     1111111111111111111111111111111111111111111111111111111111111111111111111,
66 | | )
   | |_^
help: Convert to f-string
   |
63 | # snapshot: str-format
   - "123456789 {}".format(
   -     1111111111111111111111111111111111111111111111111111111111111111111111111,
   - )
64 + f"123456789 {1111111111111111111111111111111111111111111111111111111111111111111111111}"
65 | # snapshot: str-format
   |
```

```py
# snapshot: str-format
"""
{}
""".format(1)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:68:1
   |
68 | / """
69 | | {}
70 | | """.format(1)
   | |_____________^
help: Convert to f-string
   |
67 | # snapshot: str-format
68 + f"""
69 + {1}
70 | """
   - {}
   - """.format(1)
71 |
   |
```

<!-- fmt:off -->

```py

# snapshot: str-format
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa = """
{}
""".format(
    111111
)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:73:85
   |
73 |   aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa = """
   |  _____________________________________________________________________________________^
74 | | {}
75 | | """.format(
76 | |     111111
77 | | )
   | |_^
help: Convert to f-string
   |
72 | # snapshot: str-format
   - aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa = """
   - {}
   - """.format(
   -     111111
   - )
73 + aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa = f"""
74 + {111111}
75 + """
76 |
   |
```

<!-- fmt:on -->

Implicitly concatenated literals are converted without losing intervening comments or empty
segments.

<!-- fmt:off -->

```py

# snapshot: str-format
"{a}" "{b}".format(a=1, b=1)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:80:1
   |
80 | "{a}" "{b}".format(a=1, b=1)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
79 | # snapshot: str-format
   - "{a}" "{b}".format(a=1, b=1)
80 + f"{1}" f"{1}"
81 |
   |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py

# snapshot: str-format
(
    "{a}"
    "{b}"
).format(a=1, b=1)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:83:1
   |
83 | / (
84 | |     "{a}"
85 | |     "{b}"
86 | | ).format(a=1, b=1)
   | |__________________^
help: Convert to f-string
   |
83 | (
   -     "{a}"
   -     "{b}"
   - ).format(a=1, b=1)
84 +     f"{1}"
85 +     f"{1}"
86 + )
87 |
   |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py

# snapshot: str-format
(
    "{a}"
    ""
    "{b}"
    ""
).format(a=1, b=1)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:89:1
   |
89 | / (
90 | |     "{a}"
91 | |     ""
92 | |     "{b}"
93 | |     ""
94 | | ).format(a=1, b=1)
   | |__________________^
help: Convert to f-string
   |
89 | (
   -     "{a}"
   -     ""
   -     "{b}"
   -     ""
   - ).format(a=1, b=1)
90 +     f"{1}"
91 +     f"{1}"
92 + )
93 |
   |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py

# snapshot: str-format
(
    "{a}"
    "b"
).format(a=1)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:97:1
    |
 97 | / (
 98 | |     "{a}"
 99 | |     "b"
100 | | ).format(a=1)
    | |_____________^
help: Convert to f-string
    |
97  | (
    -     "{a}"
98  +     f"{1}"
99  |     "b"
    - ).format(a=1)
100 + )
101 |
    |
```

<!-- fmt:on -->

The replacement inserts whitespace when it would otherwise join a preceding keyword.

<!-- fmt:off -->

```py


def d(osname, version, release):
    # snapshot: str-format
    return"{}-{}.{}".format(osname, version, release)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:105:11
    |
105 |     return"{}-{}.{}".format(osname, version, release)
    |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
    |
104 |     # snapshot: str-format
    -     return"{}-{}.{}".format(osname, version, release)
105 +     return f"{osname}-{version}.{release}"
106 |
    |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py


def e():
    # snapshot: str-format
    yield"{}".format(1)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:110:10
    |
110 |     yield"{}".format(1)
    |          ^^^^^^^^^^^^^^
help: Convert to f-string
    |
109 |     # snapshot: str-format
    -     yield"{}".format(1)
110 +     yield f"{1}"
111 |
    |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py


# snapshot: str-format
assert"{}".format(1)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:114:7
    |
114 | assert"{}".format(1)
    |       ^^^^^^^^^^^^^^
help: Convert to f-string
    |
113 | # snapshot: str-format
    - assert"{}".format(1)
114 + assert f"{1}"
115 | async def c():
    |
```

<!-- fmt:on -->

Awaited expressions can be interpolated in asynchronous functions.

```py
async def c():
    # snapshot: str-format
    return "{}".format(await 3)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:117:12
    |
117 |     return "{}".format(await 3)
    |            ^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
    |
116 |     # snapshot: str-format
    -     return "{}".format(await 3)
117 +     return f"{await 3}"
118 | async def c():
    |
```

```py
async def c():
    # snapshot: str-format
    return "{}".format(1 + await 3)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:120:12
    |
120 |     return "{}".format(1 + await 3)
    |            ^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
    |
119 |     # snapshot: str-format
    -     return "{}".format(1 + await 3)
120 +     return f"{1 + await 3}"
121 | # snapshot: str-format
    |
```

Arithmetic expressions remain inside the interpolation.

```py
# snapshot: str-format
"{}".format(1 * 2)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:122:1
    |
122 | "{}".format(1 * 2)
    | ^^^^^^^^^^^^^^^^^^
help: Convert to f-string
    |
121 | # snapshot: str-format
    - "{}".format(1 * 2)
122 + f"{1 * 2}"
123 |
    |
```

A Unicode character-name escape remains intact in the generated f-string.

<!-- fmt:off -->

```py

# snapshot: str-format
"\N{snowman} {}".format(a)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:125:1
    |
125 | "\N{snowman} {}".format(a)
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
    |
124 | # snapshot: str-format
    - "\N{snowman} {}".format(a)
125 + f"\N{snowman} {a}"
126 | "{".format(a)
    |
```

<!-- fmt:on -->

Malformed fields, unmatched arguments, byte strings, and nested format specifications are not
converted.

```py
"{".format(a)
"}".format(a)
"{} {}".format(*a)
"{x} {x}".format(arg)
"{x.y} {x.z}".format(arg)
b"{} {}".format(a, b)
"{:{}}".format(x, y)
"{}{}".format(a)
```

<!-- fmt:off -->

```py

"" "{}".format(a["\\"])
```

<!-- fmt:on -->

```py
"{}".format(a["b"])
r'"\N{snowman} {}".format(a)'
```

Line length and multiline arguments can prevent a conversion.

```py
# snapshot: str-format
"123456789 {}".format(
    11111111111111111111111111111111111111111111111111111111111111111111111111,
)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:139:1
    |
139 | / "123456789 {}".format(
140 | |     11111111111111111111111111111111111111111111111111111111111111111111111111,
141 | | )
    | |_^
help: Convert to f-string
    |
138 | # snapshot: str-format
    - "123456789 {}".format(
    -     11111111111111111111111111111111111111111111111111111111111111111111111111,
    - )
139 + f"123456789 {11111111111111111111111111111111111111111111111111111111111111111111111111}"
140 |
    |
```

<!-- fmt:off -->

```py

# snapshot: str-format
"""
{}
{}
{}
""".format(
1,
2,
111111111111111111111111111111111111111111111111111111111111111111111111111111111111111,
)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:144:1
    |
144 | / """
145 | | {}
146 | | {}
147 | | {}
148 | | """.format(
149 | | 1,
150 | | 2,
151 | | 111111111111111111111111111111111111111111111111111111111111111111111111111111111111111,
152 | | )
    | |_^
help: Convert to f-string
    |
143 | # snapshot: str-format
144 + f"""
145 + {1}
146 + {2}
147 + {111111111111111111111111111111111111111111111111111111111111111111111111111111111111111}
148 | """
    - {}
    - {}
    - {}
    - """.format(
    - 1,
    - 2,
    - 111111111111111111111111111111111111111111111111111111111111111111111111111111111111111,
    - )
149 |
    |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py

# snapshot: str-format
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa = """{}
""".format(
    111111
)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:155:84
    |
155 |   aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa = """{}
    |  ____________________________________________________________________________________^
156 | | """.format(
157 | |     111111
158 | | )
    | |_^
help: Convert to f-string
    |
154 | # snapshot: str-format
    - aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa = """{}
    - """.format(
    -     111111
    - )
155 + aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa = f"""{111111}
156 + """
157 | "{}".format(
    |
```

<!-- fmt:on -->

```py
"{}".format(
    [
        1,
        2,
        3,
    ]
)
```

```py
"{a}".format(
    a=[
        1,
        2,
        3,
    ]
)
```

<!-- fmt:off -->

```py

(
    "{a}"
    "{1 + 2}"
).format(a=1)
```

<!-- fmt:on -->

```py
"{}".format(**c)
```

```py
# snapshot: str-format
"{}".format(
    1  # comment
)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:180:1
    |
180 | / "{}".format(
181 | |     1  # comment
182 | | )
    | |_^
help: Convert to f-string
```

A replacement can exceed the configured line length when it remains shorter than the original
line.

<!-- fmt:off -->

```py


# The fixed string will exceed the line length, but it's still smaller than the
# existing line length, so it's fine.
# snapshot: str-format
"<Customer: {}, {}, {}, {}, {}>".format(self.internal_ids, self.external_ids, self.properties, self.tags, self.others)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:188:1
    |
188 | "<Customer: {}, {}, {}, {}, {}>".format(self.internal_ids, self.external_ids, self.properties, self.tags, self.others)
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
    |
187 | # snapshot: str-format
    - "<Customer: {}, {}, {}, {}, {}>".format(self.internal_ids, self.external_ids, self.properties, self.tags, self.others)
188 + f"<Customer: {self.internal_ids}, {self.external_ids}, {self.properties}, {self.tags}, {self.others}>"
189 |
    |
```

<!-- fmt:on -->

Trailing empty literal segments are removed while the surrounding exception call remains.

<!-- fmt:off -->

```py

# When fixing, trim the trailing empty string.
# snapshot: str-format
raise ValueError("Conflicting configuration dicts: {!r} {!r}"
                 "".format(new_dict, d))
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:192:18
    |
192 |   raise ValueError("Conflicting configuration dicts: {!r} {!r}"
    |  __________________^
193 | |                  "".format(new_dict, d))
    | |_______________________________________^
help: Convert to f-string
    |
191 | # snapshot: str-format
    - raise ValueError("Conflicting configuration dicts: {!r} {!r}"
    -                  "".format(new_dict, d))
192 + raise ValueError(f"Conflicting configuration dicts: {new_dict!r} {d!r}")
193 |
    |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py

# When fixing, trim the trailing empty string.
# snapshot: str-format
raise ValueError("Conflicting configuration dicts: {!r} {!r}"
                 .format(new_dict, d))
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:197:18
    |
197 |   raise ValueError("Conflicting configuration dicts: {!r} {!r}"
    |  __________________^
198 | |                  .format(new_dict, d))
    | |_____________________________________^
help: Convert to f-string
    |
196 | # snapshot: str-format
    - raise ValueError("Conflicting configuration dicts: {!r} {!r}"
    -                  .format(new_dict, d))
197 + raise ValueError(f"Conflicting configuration dicts: {new_dict!r} {d!r}"
198 +                  )
199 |
    |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py

raise ValueError(
    # snapshot: str-format
    "Conflicting configuration dicts: {!r} {!r}"
    "".format(new_dict, d)
)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:202:5
    |
202 | /     "Conflicting configuration dicts: {!r} {!r}"
203 | |     "".format(new_dict, d)
    | |__________________________^
help: Convert to f-string
    |
201 |     # snapshot: str-format
    -     "Conflicting configuration dicts: {!r} {!r}"
    -     "".format(new_dict, d)
202 +     f"Conflicting configuration dicts: {new_dict!r} {d!r}"
203 | )
    |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py

raise ValueError(
    # snapshot: str-format
    "Conflicting configuration dicts: {!r} {!r}"
    "".format(new_dict, d)

)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:208:5
    |
208 | /     "Conflicting configuration dicts: {!r} {!r}"
209 | |     "".format(new_dict, d)
    | |__________________________^
help: Convert to f-string
    |
207 |     # snapshot: str-format
    -     "Conflicting configuration dicts: {!r} {!r}"
    -     "".format(new_dict, d)
208 +     f"Conflicting configuration dicts: {new_dict!r} {d!r}"
209 |
    |
```

<!-- fmt:on -->

Literal braces in neighboring concatenated strings are unescaped or retained as appropriate.

<!-- fmt:off -->

```py

# The first string will be converted to an f-string and the curly braces in the second should be converted to be unescaped
# snapshot: str-format
(
    "{}"
    "{{}}"
).format(a)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:215:1
    |
215 | / (
216 | |     "{}"
217 | |     "{{}}"
218 | | ).format(a)
    | |___________^
help: Convert to f-string
    |
215 | (
216 +     f"{a}"
217 |     "{}"
    -     "{{}}"
    - ).format(a)
218 + )
219 |
    |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py

# snapshot: str-format
("{}" "{{}}").format(a)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:221:1
    |
221 | ("{}" "{{}}").format(a)
    | ^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
    |
220 | # snapshot: str-format
    - ("{}" "{{}}").format(a)
221 + (f"{a}" "{}")
222 |
    |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py


# Both strings will be converted to an f-string and the curly braces in the second should left escaped
# snapshot: str-format
(
    "{}"
    "{{{}}}"
).format(a, b)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:226:1
    |
226 | / (
227 | |     "{}"
228 | |     "{{{}}}"
229 | | ).format(a, b)
    | |______________^
help: Convert to f-string
    |
226 | (
    -     "{}"
    -     "{{{}}}"
    - ).format(a, b)
227 +     f"{a}"
228 +     f"{{{b}}}"
229 + )
230 |
    |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py

# snapshot: str-format
("{}" "{{{}}}").format(a, b)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:232:1
    |
232 | ("{}" "{{{}}}").format(a, b)
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
    |
231 | # snapshot: str-format
    - ("{}" "{{{}}}").format(a, b)
232 + (f"{a}" f"{{{b}}}")
233 | # The dictionary should be parenthesized.
    |
```

<!-- fmt:on -->

Dictionary expressions are parenthesized when necessary inside an interpolation.

```py
# The dictionary should be parenthesized.
# snapshot: str-format
"{}".format({0: 1}[0])
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:235:1
    |
235 | "{}".format({0: 1}[0])
    | ^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
    |
234 | # snapshot: str-format
    - "{}".format({0: 1}[0])
235 + f"{({0: 1}[0])}"
236 | # The dictionary should be parenthesized.
    |
```

```py
# The dictionary should be parenthesized.
# snapshot: str-format
"{}".format({0: 1}.bar)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:238:1
    |
238 | "{}".format({0: 1}.bar)
    | ^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
    |
237 | # snapshot: str-format
    - "{}".format({0: 1}.bar)
238 + f"{({0: 1}.bar)}"
239 | # The dictionary should be parenthesized.
    |
```

```py
# The dictionary should be parenthesized.
# snapshot: str-format
"{}".format({0: 1}())
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:241:1
    |
241 | "{}".format({0: 1}())
    | ^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
    |
240 | # snapshot: str-format
    - "{}".format({0: 1}())
241 + f"{({0: 1}())}"
242 | # The string shouldn't be converted, since it would require repeating the function call.
    |
```

A repeated side-effecting argument is left unchanged. Distinct calls already present in separate
arguments can be interpolated.

```py
# The string shouldn't be converted, since it would require repeating the function call.
"{x} {x}".format(x=foo())
"{0} {0}".format(foo())
```

```py
# The string _should_ be converted, since the function call is repeated in the arguments.
# snapshot: str-format
"{0} {1}".format(foo(), foo())
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:247:1
    |
247 | "{0} {1}".format(foo(), foo())
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
    |
246 | # snapshot: str-format
    - "{0} {1}".format(foo(), foo())
247 + f"{foo()} {foo()}"
248 |
    |
```

A call with an empty format string can be removed while leaving the empty literal.

<!-- fmt:off -->

```py

# The call should be removed, but the string itself should remain.
# snapshot: str-format
''.format(self.project)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:251:1
    |
251 | ''.format(self.project)
    | ^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
    |
250 | # snapshot: str-format
    - ''.format(self.project)
251 + ''
252 | # The call should be removed, but the string itself should remain.
    |
```

<!-- fmt:on -->

```py
# The call should be removed, but the string itself should remain.
# snapshot: str-format
"".format(self.project)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:254:1
    |
254 | "".format(self.project)
    | ^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
    |
253 | # snapshot: str-format
    - "".format(self.project)
254 + ""
255 | # Not a valid type annotation but this test shouldn't result in a panic.
    |
```

Quoted annotations containing invalid-looking format calls do not crash the rule.

```py
# Not a valid type annotation but this test shouldn't result in a panic.
# Refer: https://github.com/astral-sh/ruff/issues/11736
# snapshot: str-format
x: "'{} + {}'.format(x, y)"
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:258:5
    |
258 | x: "'{} + {}'.format(x, y)"
    |     ^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
    |
257 | # snapshot: str-format
    - x: "'{} + {}'.format(x, y)"
258 + x: "f'{x} + {y}'"
259 | # Regression https://github.com/astral-sh/ruff/issues/21000
    |
```

A named expression is parenthesized inside the interpolation.

```py
# Regression https://github.com/astral-sh/ruff/issues/21000
# Fix should parenthesize walrus
if __name__ == "__main__":
    number = 0
    # snapshot: str-format
    string = "{}".format(number := number + 1)
    print(string)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:264:14
    |
264 |     string = "{}".format(number := number + 1)
    |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
    |
263 |     # snapshot: str-format
    -     string = "{}".format(number := number + 1)
264 +     string = f"{(number := number + 1)}"
265 |     print(string)
    |
```

Named character escapes are also preserved in ordinary and raw format strings. In a raw string,
Ruff interprets braces in the literal `\N{...}` text as format fields.

<!-- fmt:off -->

```py

# Unicode escape
# snapshot: str-format
"\N{angle}AOB = {angle}°".format(angle=180)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:269:1
    |
269 | "\N{angle}AOB = {angle}°".format(angle=180)
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
    |
268 | # snapshot: str-format
    - "\N{angle}AOB = {angle}°".format(angle=180)
269 + f"\N{angle}AOB = {180}°"
270 | # Raw string with \N{...}
    |
```

<!-- fmt:on -->

```py
# Raw string with \N{...}
# snapshot: str-format
r"\N{angle}AOB = {angle}°".format(angle=180)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
   --> src/mdtest_snippet.py:272:1
    |
272 | r"\N{angle}AOB = {angle}°".format(angle=180)
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
    |
271 | # snapshot: str-format
    - r"\N{angle}AOB = {angle}°".format(angle=180)
272 + rf"\N{180}AOB = {180}°"
    |
```

## Format call at byte zero

```toml
target-version = "py315"
lint.select = ["UP032"]
```

The call can begin at byte zero. Ruff still produces the same safe replacement without requiring
preceding source text.

`UP032_1.py`:

```py
"{} {}".format(a, b)  # snapshot: str-format
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/UP032_1.py:1:1
  |
1 | "{} {}".format(a, b)  # snapshot: str-format
  | ^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
  - "{} {}".format(a, b)  # snapshot: str-format
1 + f"{a} {b}"  # snapshot: str-format
  |
```

## Attribute fields and argument expressions

```toml
target-version = "py315"
lint.select = ["UP032"]
```

Attribute fields on decimal integers, floating-point literals, complex literals, and binary
literals retain the access.

```py
# snapshot: str-format
"{.real}".format(1)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:2:1
  |
2 | "{.real}".format(1)
  | ^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
1 | # snapshot: str-format
  - "{.real}".format(1)
2 + f"{(1).real}"
3 | # snapshot: str-format
  |
```

```py
# snapshot: str-format
"{0.real}".format(1)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:4:1
  |
4 | "{0.real}".format(1)
  | ^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
3 | # snapshot: str-format
  - "{0.real}".format(1)
4 + f"{(1).real}"
5 | # snapshot: str-format
  |
```

```py
# snapshot: str-format
"{a.real}".format(a=1)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:6:1
  |
6 | "{a.real}".format(a=1)
  | ^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
5 | # snapshot: str-format
  - "{a.real}".format(a=1)
6 + f"{(1).real}"
7 | # snapshot: str-format
  |
```

```py
# snapshot: str-format
"{.real}".format(1.0)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
 --> src/mdtest_snippet.py:8:1
  |
8 | "{.real}".format(1.0)
  | ^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
  |
7 | # snapshot: str-format
  - "{.real}".format(1.0)
8 + f"{1.0.real}"
9 | # error: 1 [str-format] "Use f-string instead of `format` call"
  |
```

```py
# error: 1 [str-format] "Use f-string instead of `format` call"
"{0.real}".format(1.0)
```

```py
# error: 1 [str-format] "Use f-string instead of `format` call"
"{a.real}".format(a=1.0)
```

```py
# snapshot: str-format
"{.real}".format(1j)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:14:1
   |
14 | "{.real}".format(1j)
   | ^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
13 | # snapshot: str-format
   - "{.real}".format(1j)
14 + f"{1j.real}"
15 | # error: 1 [str-format] "Use f-string instead of `format` call"
   |
```

```py
# error: 1 [str-format] "Use f-string instead of `format` call"
"{0.real}".format(1j)
```

```py
# error: 1 [str-format] "Use f-string instead of `format` call"
"{a.real}".format(a=1j)
```

```py
# snapshot: str-format
"{.real}".format(0b01)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:20:1
   |
20 | "{.real}".format(0b01)
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
19 | # snapshot: str-format
   - "{.real}".format(0b01)
20 + f"{0b01.real}"
21 | # error: 1 [str-format] "Use f-string instead of `format` call"
   |
```

```py
# error: 1 [str-format] "Use f-string instead of `format` call"
"{0.real}".format(0b01)
```

```py
# error: 1 [str-format] "Use f-string instead of `format` call"
"{a.real}".format(a=0b01)
```

Other expressions can be interpolated directly, with parentheses where required.

```py
# snapshot: str-format
"{}".format(1 + 2)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:26:1
   |
26 | "{}".format(1 + 2)
   | ^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
25 | # snapshot: str-format
   - "{}".format(1 + 2)
26 + f"{1 + 2}"
27 | # snapshot: str-format
   |
```

```py
# snapshot: str-format
"{}".format([1, 2])
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:28:1
   |
28 | "{}".format([1, 2])
   | ^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
27 | # snapshot: str-format
   - "{}".format([1, 2])
28 + f"{[1, 2]}"
29 | # snapshot: str-format
   |
```

```py
# snapshot: str-format
"{}".format({1, 2})
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:30:1
   |
30 | "{}".format({1, 2})
   | ^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
29 | # snapshot: str-format
   - "{}".format({1, 2})
30 + f"{({1, 2})}"
31 | # snapshot: str-format
   |
```

```py
# snapshot: str-format
"{}".format({1: 2, 3: 4})
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:32:1
   |
32 | "{}".format({1: 2, 3: 4})
   | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
31 | # snapshot: str-format
   - "{}".format({1: 2, 3: 4})
32 + f"{({1: 2, 3: 4})}"
33 | # snapshot: str-format
   |
```

```py
# snapshot: str-format
"{}".format((i for i in range(2)))
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:34:1
   |
34 | "{}".format((i for i in range(2)))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
33 | # snapshot: str-format
   - "{}".format((i for i in range(2)))
34 + f"{(i for i in range(2))}"
35 | # snapshot: str-format
   |
```

The same expression forms can be used as the receiver of an attribute field.

```py
# snapshot: str-format
"{.real}".format(1 + 2)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:36:1
   |
36 | "{.real}".format(1 + 2)
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
35 | # snapshot: str-format
   - "{.real}".format(1 + 2)
36 + f"{(1 + 2).real}"
37 | # snapshot: str-format
   |
```

```py
# snapshot: str-format
"{.real}".format([1, 2])
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:38:1
   |
38 | "{.real}".format([1, 2])
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
37 | # snapshot: str-format
   - "{.real}".format([1, 2])
38 + f"{[1, 2].real}"
39 | # snapshot: str-format
   |
```

```py
# snapshot: str-format
"{.real}".format({1, 2})
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:40:1
   |
40 | "{.real}".format({1, 2})
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
39 | # snapshot: str-format
   - "{.real}".format({1, 2})
40 + f"{({1, 2}).real}"
41 | # snapshot: str-format
   |
```

```py
# snapshot: str-format
"{.real}".format({1: 2, 3: 4})
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:42:1
   |
42 | "{.real}".format({1: 2, 3: 4})
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
41 | # snapshot: str-format
   - "{.real}".format({1: 2, 3: 4})
42 + f"{({1: 2, 3: 4}).real}"
43 | # https://github.com/astral-sh/ruff/issues/21017
   |
```

Underscores in numeric literals are preserved.

```py
# https://github.com/astral-sh/ruff/issues/21017
# snapshot: str-format
"{.real}".format(1_2)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:45:1
   |
45 | "{.real}".format(1_2)
   | ^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
44 | # snapshot: str-format
   - "{.real}".format(1_2)
45 + f"{(1_2).real}"
46 | # error: 1 [str-format] "Use f-string instead of `format` call"
   |
```

```py
# error: 1 [str-format] "Use f-string instead of `format` call"
"{0.real}".format(1_2)
```

```py
# snapshot: str-format
"{a.real}".format(a=1_2)
```

```snapshot
error[UP032]: Use f-string instead of `format` call
  --> src/mdtest_snippet.py:49:1
   |
49 | "{a.real}".format(a=1_2)
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to f-string
   |
48 | # snapshot: str-format
   - "{a.real}".format(a=1_2)
49 + f"{(1_2).real}"
   |
```

## Multiline translation input

```toml
target-version = "py315"
lint.select = ["UP032"]
```

A multiline format call inside a translation function remains unchanged when conversion would
disrupt its layout.

<!-- fmt:off -->

```py
from django.utils.translation import gettext

long = 'long'
split_to = 'split_to'
gettext(
    'some super {} and complicated string so that the error code '
    'E501 Triggers when this is not {} multi-line'.format(
        long, split_to)
)

```

<!-- fmt:on -->
