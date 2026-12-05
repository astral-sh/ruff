# `unnecessary-encode-utf8` (`UP012`)

```toml
target-version = "py315"
lint.select = ["UP012"]
```

## UTF-8 encoding of literals

For ASCII literals, Ruff replaces a UTF-8 `encode` call with a bytes literal. Equivalent UTF-8
spellings and the default encoding produce the same result; these fixes are safe.

<!-- fmt:off -->

```py
# snapshot: unnecessary-encode-utf8
"foo".encode("utf-8")  # b"foo"
# snapshot: unnecessary-encode-utf8
"foo".encode("u8")  # b"foo"
# snapshot: unnecessary-encode-utf8
"foo".encode()  # b"foo"
# snapshot: unnecessary-encode-utf8
"foo".encode("UTF8")  # b"foo"
# snapshot: unnecessary-encode-utf8
U"foo".encode("utf-8")  # b"foo"
# snapshot: unnecessary-encode-utf8
"foo".encode(encoding="utf-8")  # b"foo"
```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
 --> src/mdtest_snippet.py:2:1
  |
2 | "foo".encode("utf-8")  # b"foo"
  | ^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
  |
1 | # snapshot: unnecessary-encode-utf8
  - "foo".encode("utf-8")  # b"foo"
2 + b"foo"  # b"foo"
3 | # snapshot: unnecessary-encode-utf8
  |


error[UP012]: Unnecessary call to `encode` as UTF-8
 --> src/mdtest_snippet.py:4:1
  |
4 | "foo".encode("u8")  # b"foo"
  | ^^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
  |
3 | # snapshot: unnecessary-encode-utf8
  - "foo".encode("u8")  # b"foo"
4 + b"foo"  # b"foo"
5 | # snapshot: unnecessary-encode-utf8
  |


error[UP012]: Unnecessary call to `encode` as UTF-8
 --> src/mdtest_snippet.py:6:1
  |
6 | "foo".encode()  # b"foo"
  | ^^^^^^^^^^^^^^
help: Rewrite as bytes literal
  |
5 | # snapshot: unnecessary-encode-utf8
  - "foo".encode()  # b"foo"
6 + b"foo"  # b"foo"
7 | # snapshot: unnecessary-encode-utf8
  |


error[UP012]: Unnecessary call to `encode` as UTF-8
 --> src/mdtest_snippet.py:8:1
  |
8 | "foo".encode("UTF8")  # b"foo"
  | ^^^^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
  |
7 | # snapshot: unnecessary-encode-utf8
  - "foo".encode("UTF8")  # b"foo"
8 + b"foo"  # b"foo"
9 | # snapshot: unnecessary-encode-utf8
  |


error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:10:1
   |
10 | U"foo".encode("utf-8")  # b"foo"
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
   |
9  | # snapshot: unnecessary-encode-utf8
   - U"foo".encode("utf-8")  # b"foo"
10 + b"foo"  # b"foo"
11 | # snapshot: unnecessary-encode-utf8
   |


error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:12:1
   |
12 | "foo".encode(encoding="utf-8")  # b"foo"
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
   |
11 | # snapshot: unnecessary-encode-utf8
   - "foo".encode(encoding="utf-8")  # b"foo"
12 + b"foo"  # b"foo"
13 | # snapshot: unnecessary-encode-utf8
   |
```

<!-- fmt:on -->

A multiline literal retains its spelling.

<!-- fmt:off -->

```py
# snapshot: unnecessary-encode-utf8
"""
Lorem

Ipsum
""".encode(
    "utf-8"
)
```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:14:1
   |
14 | / """
15 | | Lorem
16 | |
17 | | Ipsum
18 | | """.encode(
19 | |     "utf-8"
20 | | )
   | |_^
help: Rewrite as bytes literal
   |
13 | # snapshot: unnecessary-encode-utf8
   - """
14 + b"""
15 | Lorem
16 |
17 | Ipsum
   - """.encode(
   -     "utf-8"
   - )
18 + """
19 | (
   |
```

<!-- fmt:on -->

Implicitly concatenated literals each receive the bytes prefix.

<!-- fmt:off -->

```py
(
    # snapshot: unnecessary-encode-utf8
    "Lorem "
    "Ipsum".encode()
)
```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:23:5
   |
23 | /     "Lorem "
24 | |     "Ipsum".encode()
   | |____________________^
help: Rewrite as bytes literal
   |
22 |     # snapshot: unnecessary-encode-utf8
   -     "Lorem "
   -     "Ipsum".encode()
23 +     b"Lorem "
24 +     b"Ipsum"
25 | )
   |
```

<!-- fmt:on -->

Comments between concatenated literals remain in place.

```py
(
    # snapshot: unnecessary-encode-utf8
    "Lorem "  # Comment
    "Ipsum".encode()  # Comment
)
```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:28:5
   |
28 | /     "Lorem "  # Comment
29 | |     "Ipsum".encode()  # Comment
   | |____________________^
help: Rewrite as bytes literal
   |
27 |     # snapshot: unnecessary-encode-utf8
   -     "Lorem "  # Comment
   -     "Ipsum".encode()  # Comment
28 +     b"Lorem "  # Comment
29 +     b"Ipsum"  # Comment
30 | )
   |
```

Adjacent literals on one line are converted together.

<!-- fmt:off -->

```py
(
    # snapshot: unnecessary-encode-utf8
    "Lorem " "Ipsum".encode()
)

```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:33:5
   |
33 |     "Lorem " "Ipsum".encode()
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
   |
32 |     # snapshot: unnecessary-encode-utf8
   -     "Lorem " "Ipsum".encode()
33 +     b"Lorem " b"Ipsum"
34 | )
   |
```

<!-- fmt:on -->

A variable receiver is not rewritten.

```py
string = "hello there"
string.encode("utf-8")
```

Calls with custom error handling are not rewritten.

```py
"foo".encode("utf-8", errors="replace")
"foo".encode("utf-8", "replace")
"foo".encode(errors="replace")
"foo".encode(encoding="utf-8", errors="replace")
```

Custom error handling is also retained for Unicode strings.

```py
"unicode text©".encode("utf-8", errors="replace")
"unicode text©".encode("utf-8", "replace")
"unicode text©".encode(errors="replace")
"unicode text©".encode(encoding="utf-8", errors="replace")
```

For non-ASCII literals, the default encoding argument is removed while the `encode` call remains.
A call without an explicit encoding is accepted.

```py
# snapshot: unnecessary-encode-utf8
"unicode text©".encode("utf-8")  # "unicode text©".encode()
"unicode text©".encode()
# snapshot: unnecessary-encode-utf8
"unicode text©".encode(encoding="UTF8")  # "unicode text©".encode()
```

```snapshot
error[UP012]: Unnecessary UTF-8 `encoding` argument to `encode`
  --> src/mdtest_snippet.py:47:1
   |
47 | "unicode text©".encode("utf-8")  # "unicode text©".encode()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `encoding` argument
   |
46 | # snapshot: unnecessary-encode-utf8
   - "unicode text©".encode("utf-8")  # "unicode text©".encode()
47 + "unicode text©".encode()  # "unicode text©".encode()
48 | "unicode text©".encode()
   |


error[UP012]: Unnecessary UTF-8 `encoding` argument to `encode`
  --> src/mdtest_snippet.py:50:1
   |
50 | "unicode text©".encode(encoding="UTF8")  # "unicode text©".encode()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `encoding` argument
   |
49 | # snapshot: unnecessary-encode-utf8
   - "unicode text©".encode(encoding="UTF8")  # "unicode text©".encode()
50 + "unicode text©".encode()  # "unicode text©".encode()
51 | # snapshot: unnecessary-encode-utf8
   |
```

A Unicode string prefix can be replaced by a bytes prefix.

<!-- fmt:off -->

```py
# snapshot: unnecessary-encode-utf8
u"foo".encode("utf-8")  # b"foo"
```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:52:1
   |
52 | u"foo".encode("utf-8")  # b"foo"
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
   |
51 | # snapshot: unnecessary-encode-utf8
   - u"foo".encode("utf-8")  # b"foo"
52 + b"foo"  # b"foo"
53 | # snapshot: unnecessary-encode-utf8
   |
```

<!-- fmt:on -->

The same conversion applies inside another call.

```py
# snapshot: unnecessary-encode-utf8
print("foo".encode())  # print(b"foo")
```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:54:7
   |
54 | print("foo".encode())  # print(b"foo")
   |       ^^^^^^^^^^^^^^
help: Rewrite as bytes literal
   |
53 | # snapshot: unnecessary-encode-utf8
   - print("foo".encode())  # print(b"foo")
54 + print(b"foo")  # print(b"foo")
55 | # snapshot: unnecessary-encode-utf8
   |
```

Parentheses around concatenated strings remain in the replacement.

<!-- fmt:off -->

```py
# snapshot: unnecessary-encode-utf8
(
    "abc"
    "def"
).encode()

```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:56:1
   |
56 | / (
57 | |     "abc"
58 | |     "def"
59 | | ).encode()
   | |__________^
help: Rewrite as bytes literal
   |
56 | (
   -     "abc"
   -     "def"
   - ).encode()
57 +     b"abc"
58 +     b"def"
59 + )
60 |
   |
```

<!-- fmt:on -->

Nested parentheses remain too.

<!-- fmt:off -->

```py
# snapshot: unnecessary-encode-utf8
((
    "abc"
    "def"
)).encode()

```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:62:1
   |
62 | / ((
63 | |     "abc"
64 | |     "def"
65 | | )).encode()
   | |___________^
help: Rewrite as bytes literal
   |
62 | ((
   -     "abc"
   -     "def"
   - )).encode()
63 +     b"abc"
64 +     b"def"
65 + ))
66 |
   |
```

<!-- fmt:on -->

Unicode strings inside parentheses also keep the call and lose only the default encoding argument.

```py
# snapshot: unnecessary-encode-utf8
("unicode text©").encode("utf-8")
# snapshot: unnecessary-encode-utf8
("unicode text©").encode(encoding="utf-8")
```

```snapshot
error[UP012]: Unnecessary UTF-8 `encoding` argument to `encode`
  --> src/mdtest_snippet.py:68:1
   |
68 | ("unicode text©").encode("utf-8")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `encoding` argument
   |
67 | # snapshot: unnecessary-encode-utf8
   - ("unicode text©").encode("utf-8")
68 + ("unicode text©").encode()
69 | # snapshot: unnecessary-encode-utf8
   |


error[UP012]: Unnecessary UTF-8 `encoding` argument to `encode`
  --> src/mdtest_snippet.py:70:1
   |
70 | ("unicode text©").encode(encoding="utf-8")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `encoding` argument
   |
69 | # snapshot: unnecessary-encode-utf8
   - ("unicode text©").encode(encoding="utf-8")
70 + ("unicode text©").encode()
71 | # snapshot: unnecessary-encode-utf8
   |
```

The same ASCII conversion is checked inside an invalid quoted annotation without panicking
([#11736](https://github.com/astral-sh/ruff/issues/11736)).

```py
# snapshot: unnecessary-encode-utf8
x: '"foo".encode("utf-8")'
```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:72:5
   |
72 | x: '"foo".encode("utf-8")'
   |     ^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
   |
71 | # snapshot: unnecessary-encode-utf8
   - x: '"foo".encode("utf-8")'
72 + x: 'b"foo"'
73 | # snapshot: unnecessary-encode-utf8
   |
```

A parenthesized pair of adjacent ASCII strings becomes a pair of bytes literals.

<!-- fmt:off -->

```py
# snapshot: unnecessary-encode-utf8
("a" "b").encode()

```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:74:1
   |
74 | ("a" "b").encode()
   | ^^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
   |
73 | # snapshot: unnecessary-encode-utf8
   - ("a" "b").encode()
74 + (b"a" b"b")
   |
```

<!-- fmt:on -->

## Formatted strings and encoding variables

Ruff keeps a formatted string's `encode` call and removes an explicit UTF-8 encoding argument.

```py
bar = "bar"
# snapshot: unnecessary-encode-utf8
f"foo{bar}".encode("utf-8")
```

```snapshot
error[UP012]: Unnecessary UTF-8 `encoding` argument to `encode`
 --> src/mdtest_snippet.py:3:1
  |
3 | f"foo{bar}".encode("utf-8")
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `encoding` argument
  |
2 | # snapshot: unnecessary-encode-utf8
  - f"foo{bar}".encode("utf-8")
3 + f"foo{bar}".encode()
4 | encoding = "latin"
  |
```

A non-UTF-8 encoding supplied by a variable is retained. The UTF-8 argument is also removed from
a formatted string with debug expressions.

```py
encoding = "latin"
"foo".encode(encoding)
f"foo{bar}".encode(encoding)
# snapshot: unnecessary-encode-utf8
f"{a=} {b=}".encode(
    "utf-8",
)
```

```snapshot
error[UP012]: Unnecessary UTF-8 `encoding` argument to `encode`
  --> src/mdtest_snippet.py:8:1
   |
 8 | / f"{a=} {b=}".encode(
 9 | |     "utf-8",
10 | | )
   | |_^
help: Remove unnecessary `encoding` argument
  |
7 | # snapshot: unnecessary-encode-utf8
  - f"{a=} {b=}".encode(
  -     "utf-8",
  - )
8 + f"{a=} {b=}".encode()
9 | # snapshot: unnecessary-encode-utf8
  |
```

Parentheses around the formatted string do not change either positional or keyword argument removal.

```py
# snapshot: unnecessary-encode-utf8
(f"foo{bar}").encode("utf-8")
```

```snapshot
error[UP012]: Unnecessary UTF-8 `encoding` argument to `encode`
  --> src/mdtest_snippet.py:12:1
   |
12 | (f"foo{bar}").encode("utf-8")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `encoding` argument
   |
11 | # snapshot: unnecessary-encode-utf8
   - (f"foo{bar}").encode("utf-8")
12 + (f"foo{bar}").encode()
13 | # snapshot: unnecessary-encode-utf8
   |
```

```py
# snapshot: unnecessary-encode-utf8
(f"foo{bar}").encode(encoding="utf-8")
```

```snapshot
error[UP012]: Unnecessary UTF-8 `encoding` argument to `encode`
  --> src/mdtest_snippet.py:14:1
   |
14 | (f"foo{bar}").encode(encoding="utf-8")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `encoding` argument
   |
13 | # snapshot: unnecessary-encode-utf8
   - (f"foo{bar}").encode(encoding="utf-8")
14 + (f"foo{bar}").encode()
15 | (t"foo{bar}").encode("utf-8")
   |
```

Template strings do not have an `encode` method, so Ruff does not rewrite these calls.

```py
(t"foo{bar}").encode("utf-8")
(t"foo{bar}").encode(encoding="utf-8")
```

## Raw string prefixes

An ASCII raw string can become a raw bytes literal without changing the backslashes in its source.
Ruff preserves the capitalization of the raw prefix.

```py
# snapshot: unnecessary-encode-utf8
r"foo\o".encode("utf-8")  # br"foo\o"
```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
 --> src/mdtest_snippet.py:2:1
  |
2 | r"foo\o".encode("utf-8")  # br"foo\o"
  | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
  |
1 | # snapshot: unnecessary-encode-utf8
  - r"foo\o".encode("utf-8")  # br"foo\o"
2 + br"foo\o"  # br"foo\o"
3 | # snapshot: unnecessary-encode-utf8
  |
```

```py
# snapshot: unnecessary-encode-utf8
R"foo\o".encode("utf-8")  # br"foo\o"
```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
 --> src/mdtest_snippet.py:4:1
  |
4 | R"foo\o".encode("utf-8")  # br"foo\o"
  | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
  |
3 | # snapshot: unnecessary-encode-utf8
  - R"foo\o".encode("utf-8")  # br"foo\o"
4 + bR"foo\o"  # br"foo\o"
  |
```

## Escapes and implicit concatenation

A backslash at the end of a multiline literal remains in place when Ruff adds the bytes prefix.

<!-- fmt:off -->

```py
# snapshot: unnecessary-encode-utf8
'''\
'''.encode()

```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
 --> src/mdtest_snippet.py:2:1
  |
2 | / '''\
3 | | '''.encode()
  | |____________^
help: Rewrite as bytes literal
  |
1 | # snapshot: unnecessary-encode-utf8
  - '''\
  - '''.encode()
2 + b'''\
3 + '''
4 |
  |
```

<!-- fmt:on -->

The bytes prefix is applied separately to each segment in an implicit concatenation, including raw
segments and segments spelling control-character escapes.

<!-- fmt:off -->

```py
# snapshot: unnecessary-encode-utf8
("a" "\b").encode()

```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
 --> src/mdtest_snippet.py:6:1
  |
6 | ("a" "\b").encode()
  | ^^^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
  |
5 | # snapshot: unnecessary-encode-utf8
  - ("a" "\b").encode()
6 + (b"a" b"\b")
7 |
  |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: unnecessary-encode-utf8
("\a" "b").encode()

```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
 --> src/mdtest_snippet.py:9:1
  |
9 | ("\a" "b").encode()
  | ^^^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
   |
8  | # snapshot: unnecessary-encode-utf8
   - ("\a" "b").encode()
9  + (b"\a" b"b")
10 |
   |
```

<!-- fmt:on -->

```py
# snapshot: unnecessary-encode-utf8
("\a" r"\b").encode()
```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:12:1
   |
12 | ("\a" r"\b").encode()
   | ^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
   |
11 | # snapshot: unnecessary-encode-utf8
   - ("\a" r"\b").encode()
12 + (b"\a" br"\b")
13 | # snapshot: unnecessary-encode-utf8
   |
```

```py
# snapshot: unnecessary-encode-utf8
(r"\a" "\b").encode()
```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:14:1
   |
14 | (r"\a" "\b").encode()
   | ^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
   |
13 | # snapshot: unnecessary-encode-utf8
   - (r"\a" "\b").encode()
14 + (br"\a" b"\b")
15 | # snapshot: unnecessary-encode-utf8
   |
```

Escaped quotation marks and backslashes keep their source spelling in the bytes literal.

<!-- fmt:off -->

```py
# snapshot: unnecessary-encode-utf8
"\'".encode()

```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:16:1
   |
16 | "\'".encode()
   | ^^^^^^^^^^^^^
help: Rewrite as bytes literal
   |
15 | # snapshot: unnecessary-encode-utf8
   - "\'".encode()
16 + b"\'"
17 |
   |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: unnecessary-encode-utf8
'\\\\\\\\ '.encode()  # 4 backslashes

```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:19:1
   |
19 | '\\\\\\\\ '.encode()  # 4 backslashes
   | ^^^^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
   |
18 | # snapshot: unnecessary-encode-utf8
   - '\\\\\\\\ '.encode()  # 4 backslashes
19 + b'\\\\\\\\ '  # 4 backslashes
20 |
   |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: unnecessary-encode-utf8
'\\\\\\\  '.encode()  # `\ ` is invalid but only causes a SyntaxWarning

```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:22:1
   |
22 | '\\\\\\\  '.encode()  # `\ ` is invalid but only causes a SyntaxWarning
   | ^^^^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
   |
21 | # snapshot: unnecessary-encode-utf8
   - '\\\\\\\  '.encode()  # `\ ` is invalid but only causes a SyntaxWarning
22 + b'\\\\\\\  '  # `\ ` is invalid but only causes a SyntaxWarning
23 |
   |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: unnecessary-encode-utf8
'\\a'.encode()

```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:25:1
   |
25 | '\\a'.encode()
   | ^^^^^^^^^^^^^^
help: Rewrite as bytes literal
   |
24 | # snapshot: unnecessary-encode-utf8
   - '\\a'.encode()
25 + b'\\a'
26 |
   |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: unnecessary-encode-utf8
'a\\\b'.encode()

```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:28:1
   |
28 | 'a\\\b'.encode()
   | ^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
   |
27 | # snapshot: unnecessary-encode-utf8
   - 'a\\\b'.encode()
28 + b'a\\\b'
29 |
   |
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: unnecessary-encode-utf8
'\\ u0000 '.encode()

```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:31:1
   |
31 | '\\ u0000 '.encode()
   | ^^^^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
   |
30 | # snapshot: unnecessary-encode-utf8
   - '\\ u0000 '.encode()
31 + b'\\ u0000 '
32 |
   |
```

<!-- fmt:on -->

Unicode escapes and invalid octal escapes are left unchanged. A non-UTF-8 encoding also remains
unchanged, including in a regression involving a NUL escape
([#24389](https://github.com/astral-sh/ruff/issues/24389)).

<!-- fmt:off -->

```py
"\N{DIGIT ONE}".encode()
"\u0031".encode()
"\U00000031".encode()

'\477'.encode()

"\
" "\u0001".encode()
IMR_HEADER = "$IMURAW\0".encode("ascii")
"\000\N{DIGIT ONE}".encode()

```

<!-- fmt:on -->

## Spacing around adjacent keywords

Replacing an encoded string in a compact expression inserts the spaces needed after `and` and
before `or` while preserving the compact assignment and indentation ([#7455](https://github.com/astral-sh/ruff/issues/7455#issuecomment-1722459882)).

<!-- markdownlint-disable MD010 -->

<!-- fmt:off -->

```py
def _match_ignore(line):
    # snapshot: unnecessary-encode-utf8
	input=stdin and'\n'.encode()or None
```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
 --> src/mdtest_snippet.py:3:17
  |
3 |     input=stdin and'\n'.encode()or None
  |                    ^^^^^^^^^^^^^
help: Rewrite as bytes literal
  |
2 |     # snapshot: unnecessary-encode-utf8
  - 	input=stdin and'\n'.encode()or None
3 + 	input=stdin and b'\n' or None
  |
```

<!-- fmt:on -->

<!-- markdownlint-enable MD010 -->

## Escapes in encoded literals

Converting a string literal to bytes preserves its original escape spelling.

<!-- fmt:off -->

```py
# snapshot: unnecessary-encode-utf8
'\x20\\'.encode()
# snapshot: unnecessary-encode-utf8
'\0\b0'.encode()
# snapshot: unnecessary-encode-utf8
'\01\fc'.encode()
# snapshot: unnecessary-encode-utf8
'\143\\'.encode()

# snapshot: unnecessary-encode-utf8
'\"'.encode()
```

```snapshot
error[UP012]: Unnecessary call to `encode` as UTF-8
 --> src/mdtest_snippet.py:2:1
  |
2 | '\x20\\'.encode()
  | ^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
  |
1 | # snapshot: unnecessary-encode-utf8
  - '\x20\\'.encode()
2 + b'\x20\\'
3 | # snapshot: unnecessary-encode-utf8
  |


error[UP012]: Unnecessary call to `encode` as UTF-8
 --> src/mdtest_snippet.py:4:1
  |
4 | '\0\b0'.encode()
  | ^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
  |
3 | # snapshot: unnecessary-encode-utf8
  - '\0\b0'.encode()
4 + b'\0\b0'
5 | # snapshot: unnecessary-encode-utf8
  |


error[UP012]: Unnecessary call to `encode` as UTF-8
 --> src/mdtest_snippet.py:6:1
  |
6 | '\01\fc'.encode()
  | ^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
  |
5 | # snapshot: unnecessary-encode-utf8
  - '\01\fc'.encode()
6 + b'\01\fc'
7 | # snapshot: unnecessary-encode-utf8
  |


error[UP012]: Unnecessary call to `encode` as UTF-8
 --> src/mdtest_snippet.py:8:1
  |
8 | '\143\\'.encode()
  | ^^^^^^^^^^^^^^^^^
help: Rewrite as bytes literal
  |
7 | # snapshot: unnecessary-encode-utf8
  - '\143\\'.encode()
8 + b'\143\\'
9 |
  |


error[UP012]: Unnecessary call to `encode` as UTF-8
  --> src/mdtest_snippet.py:11:1
   |
11 | '\"'.encode()
   | ^^^^^^^^^^^^^
help: Rewrite as bytes literal
   |
10 | # snapshot: unnecessary-encode-utf8
   - '\"'.encode()
11 + b'\"'
   |
```

<!-- fmt:on -->
