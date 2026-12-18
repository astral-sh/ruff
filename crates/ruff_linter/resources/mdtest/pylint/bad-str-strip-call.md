# `bad-str-strip-call` (`PLE1310`)

```toml
target-version = "py315"
lint.select = ["PLE1310"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Literal character sets

Ruff reports duplicate characters in the literal passed to `strip`; `strip` treats its argument as
a set of characters rather than as a substring.

```py
# snapshot: bad-str-strip-call
"Hello World".strip("Hello")
```

```snapshot
error[PLE1310]: String `strip` call contains duplicate characters
 --> src/mdtest_snippet.py:2:21
  |
2 | "Hello World".strip("Hello")
  |                     ^^^^^^^
```

Ruff recognizes Unicode- and raw-prefixed literals. Escape sequences are evaluated before checking
for repeated characters.

<!-- fmt:off -->

```py
# snapshot: bad-str-strip-call
"Hello World".strip(u"Hello")

# snapshot: bad-str-strip-call
"Hello World".strip(r"Hello")

# error: 21 [bad-str-strip-call] "String `strip` call contains duplicate characters"
"Hello World".strip("Hello\t")

# error: 21 [bad-str-strip-call] "String `strip` call contains duplicate characters"
"Hello World".strip(r"Hello\t")

# error: 21 [bad-str-strip-call] "String `strip` call contains duplicate characters"
"Hello World".strip("Hello\\")

# error: 21 [bad-str-strip-call] "String `strip` call contains duplicate characters"
"Hello World".strip(r"Hello\\")
```

```snapshot
error[PLE1310]: String `strip` call contains duplicate characters
 --> src/mdtest_snippet.py:4:21
  |
4 | "Hello World".strip(u"Hello")
  |                     ^^^^^^^^


error[PLE1310]: String `strip` call contains duplicate characters
 --> src/mdtest_snippet.py:7:21
  |
7 | "Hello World".strip(r"Hello")
  |                     ^^^^^^^^
```

<!-- fmt:on -->

Unicode characters are checked as well.

```py
# snapshot: bad-str-strip-call
"Hello World".strip("🤣🤣🤣🤣🙃👀😀")
```

```snapshot
error[PLE1310]: String `strip` call contains duplicate characters
  --> src/mdtest_snippet.py:21:21
   |
21 | "Hello World".strip("🤣🤣🤣🤣🙃👀😀")
   |                     ^^^^^^^^^^^^^^^^
```

The diagnostic can span a multiline literal.

```py
"Hello World".strip(
    # snapshot: bad-str-strip-call
    """
there are a lot of characters to strip
"""
)
```

```snapshot
error[PLE1310]: String `strip` call contains duplicate characters
  --> src/mdtest_snippet.py:24:5
   |
24 | /     """
25 | | there are a lot of characters to strip
26 | | """
   | |___^
```

Explicitly continued adjacent literals form one argument.

<!-- fmt:off -->

```py

# snapshot: bad-str-strip-call
"Hello World".strip("can we get a long " \
                    "string of characters to strip " \
                    "please?")
```

```snapshot
error[PLE1310]: String `strip` call contains duplicate characters
  --> src/mdtest_snippet.py:30:21
   |
30 |   "Hello World".strip("can we get a long " \
   |  _____________________^
31 | |                     "string of characters to strip " \
32 | |                     "please?")
   | |_____________________________^
```

<!-- fmt:on -->

The same applies to implicit string concatenation.

<!-- fmt:off -->

```py

"Hello World".strip(
    # snapshot: bad-str-strip-call
    "can we get a long "
    "string of characters to strip "
    "please?"
)
```

```snapshot
error[PLE1310]: String `strip` call contains duplicate characters
  --> src/mdtest_snippet.py:36:5
   |
36 | /     "can we get a long "
37 | |     "string of characters to strip "
38 | |     "please?"
   | |_____________^
```

<!-- fmt:on -->

Escaped characters within adjacent literals remain part of that argument.

<!-- fmt:off -->

```py

"Hello World".strip(
    # snapshot: bad-str-strip-call
    "can \t we get a long"
    "string \t of characters to strip"
    "please?"
)
```

```snapshot
error[PLE1310]: String `strip` call contains duplicate characters
  --> src/mdtest_snippet.py:43:5
   |
43 | /     "can \t we get a long"
44 | |     "string \t of characters to strip"
45 | |     "please?"
   | |_____________^
```

<!-- fmt:on -->

An argument with no repeated characters is accepted.

<!-- fmt:off -->

```py

"Hello World".strip(
    "abc def"
    "ghi"
)
```

<!-- fmt:on -->

The `lstrip` and `rstrip` messages suggest `removeprefix` and `removesuffix`, respectively. Byte
literals are also checked.

<!-- fmt:off -->

```py

# snapshot: bad-str-strip-call
u''.strip('http://')

# snapshot: bad-str-strip-call
u''.lstrip('http://')

# snapshot: bad-str-strip-call
b''.rstrip(b'http://')
```

```snapshot
error[PLE1310]: String `strip` call contains duplicate characters
  --> src/mdtest_snippet.py:54:11
   |
54 | u''.strip('http://')
   |           ^^^^^^^^^


error[PLE1310]: String `lstrip` call contains duplicate characters (did you mean `removeprefix`?)
  --> src/mdtest_snippet.py:57:12
   |
57 | u''.lstrip('http://')
   |            ^^^^^^^^^


error[PLE1310]: String `rstrip` call contains duplicate characters (did you mean `removesuffix`?)
  --> src/mdtest_snippet.py:60:12
   |
60 | b''.rstrip(b'http://')
   |            ^^^^^^^^^^
```

<!-- fmt:on -->

A unique character set or a call without an argument is accepted.

```py
# OK
"".strip("Hi")

# OK
"".strip()
```

Repeated backslashes are detected across escaped and raw spellings
([#15968](https://github.com/astral-sh/ruff/issues/15968)).

<!-- fmt:off -->

```py


# error: 10 [bad-str-strip-call] "String `strip` call contains duplicate characters"
''.strip('\\b\\x09')
# error: 10 [bad-str-strip-call] "String `strip` call contains duplicate characters"
''.strip(r'\b\x09')
# error: 10 [bad-str-strip-call] "String `strip` call contains duplicate characters"
''.strip('\\\x5C')
```

<!-- fmt:on -->

Ruff also recognizes receivers bound to byte or string values.

```py
b = b""
# snapshot: bad-str-strip-call
b.strip(b"//")

foo: str = ""
bar: bytes = b""
# snapshot: bad-str-strip-call
foo.rstrip("//")
# snapshot: bad-str-strip-call
bar.lstrip(b"//")
```

```snapshot
error[PLE1310]: String `strip` call contains duplicate characters
  --> src/mdtest_snippet.py:76:9
   |
76 | b.strip(b"//")
   |         ^^^^^


error[PLE1310]: String `rstrip` call contains duplicate characters (did you mean `removesuffix`?)
  --> src/mdtest_snippet.py:81:12
   |
81 | foo.rstrip("//")
   |            ^^^^


error[PLE1310]: String `lstrip` call contains duplicate characters (did you mean `removeprefix`?)
  --> src/mdtest_snippet.py:83:12
   |
83 | bar.lstrip(b"//")
   |            ^^^^^
```

Mismatched argument types, unique escapes, extra or missing arguments, nonliteral arguments, and
unrelated methods are accepted.

```py
b"".strip("//")
"".strip(b"//")

"\\test".strip("\\")

"".strip("//", foo)
b"".lstrip(b"//", foo="bar")
"".rstrip()

"".strip(foo)
b"".strip(bar)

"".mobius_strip("")
```
