# `unnecessary-escaped-quote` (`Q004`)

<!-- fmt:off -->

```toml
target-version = "py315"
lint.select = ["Q000", "Q001", "Q002", "Q003", "Q004"]
lint.flake8-quotes.inline-quotes = "double"
lint.flake8-quotes.multiline-quotes = "double"
lint.flake8-quotes.docstring-quotes = "double"
lint.flake8-quotes.avoid-escape = true
```

## Ordinary strings

An escape before a quote opposite to the outer delimiter is unnecessary. Raw strings and genuinely escaped backslashes are accepted.

```py
# snapshot: unnecessary-escaped-quote
this_should_raise_Q004 = "This is a \'string\'"
# snapshot: unnecessary-escaped-quote
this_should_raise_Q004 = "'This' is a \'string\'"
this_is_fine = 'This is a "string"'
this_is_fine = '\'This\' is a "string"'
this_is_fine = r"This is a \'string\'"
this_is_fine = R"This is a \'string\'"
this_should_raise_Q004 = (
    "This is a"
    # snapshot: unnecessary-escaped-quote
    "\'string\'"
)
```

```snapshot
error[Q004]: Unnecessary escape on inner quote character
 --> src/mdtest_snippet.py:2:26
  |
2 | this_should_raise_Q004 = "This is a \'string\'"
  |                          ^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
  |
1 | # snapshot: unnecessary-escaped-quote
  - this_should_raise_Q004 = "This is a \'string\'"
2 + this_should_raise_Q004 = "This is a 'string'"
3 | # snapshot: unnecessary-escaped-quote
  |


error[Q004]: Unnecessary escape on inner quote character
 --> src/mdtest_snippet.py:4:26
  |
4 | this_should_raise_Q004 = "'This' is a \'string\'"
  |                          ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
  |
3 | # snapshot: unnecessary-escaped-quote
  - this_should_raise_Q004 = "'This' is a \'string\'"
4 + this_should_raise_Q004 = "'This' is a 'string'"
5 | this_is_fine = 'This is a "string"'
  |


error[Q004]: Unnecessary escape on inner quote character
  --> src/mdtest_snippet.py:12:5
   |
12 |     "\'string\'"
   |     ^^^^^^^^^^^^
help: Remove backslash
   |
11 |     # snapshot: unnecessary-escaped-quote
   -     "\'string\'"
12 +     "'string'"
13 | )
   |
```

## F-strings

Ruff removes unnecessary quote escapes from f-strings and implicitly concatenated parts.

```py
# snapshot: unnecessary-escaped-quote
f"This is a \'string\'"  # Q004
# snapshot: unnecessary-escaped-quote
f"'This' is a \'string\'"  # Q004
f'This is a "string"'
f'\'This\' is a "string"'
fr"This is a \'string\'"
fR"This is a \'string\'"
this_should_raise_Q004 = (
    f"This is a"
    # snapshot: unnecessary-escaped-quote
    f"\'string\'"  # Q004
)
```

```snapshot
error[Q004]: Unnecessary escape on inner quote character
 --> src/mdtest_snippet.py:2:1
  |
2 | f"This is a \'string\'"  # Q004
  | ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
  |
1 | # snapshot: unnecessary-escaped-quote
  - f"This is a \'string\'"  # Q004
2 + f"This is a 'string'"  # Q004
3 | # snapshot: unnecessary-escaped-quote
  |


error[Q004]: Unnecessary escape on inner quote character
 --> src/mdtest_snippet.py:4:1
  |
4 | f"'This' is a \'string\'"  # Q004
  | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
  |
3 | # snapshot: unnecessary-escaped-quote
  - f"'This' is a \'string\'"  # Q004
4 + f"'This' is a 'string'"  # Q004
5 | f'This is a "string"'
  |


error[Q004]: Unnecessary escape on inner quote character
  --> src/mdtest_snippet.py:12:5
   |
12 |     f"\'string\'"  # Q004
   |     ^^^^^^^^^^^^^
help: Remove backslash
   |
11 |     # snapshot: unnecessary-escaped-quote
   -     f"\'string\'"  # Q004
12 +     f"'string'"  # Q004
13 | )
   |
```

## Nested f-strings

On Python 3.12 and later, nested f-strings can reuse the outer delimiter in replacement fields. Ruff removes unnecessary escapes from each applicable nested literal separately.

```py
# snapshot: unnecessary-escaped-quote
f"\'foo\' {"foo"}"  # Q004
# snapshot: unnecessary-escaped-quote
f"\'foo\' {f"foo"}"  # Q004
# snapshot: unnecessary-escaped-quote
# snapshot: unnecessary-escaped-quote
f"\'foo\' {f"\'foo\'"} \'\'"  # Q004

f"normal {f"nested"} normal"
# snapshot: unnecessary-escaped-quote
f"\'normal\' {f"nested"} normal"  # Q004
# snapshot: unnecessary-escaped-quote
f"\'normal\' {f"nested"} 'single quotes'"
# snapshot: unnecessary-escaped-quote
# snapshot: unnecessary-escaped-quote
f"\'normal\' {f"\'nested\' {"other"} normal"} 'single quotes'"  # Q004
# snapshot: unnecessary-escaped-quote
# snapshot: unnecessary-escaped-quote
f"\'normal\' {f"\'nested\' {"other"} 'single quotes'"} normal"  # Q004
```

```snapshot
error[Q004]: Unnecessary escape on inner quote character
 --> src/mdtest_snippet.py:2:1
  |
2 | f"\'foo\' {"foo"}"  # Q004
  | ^^^^^^^^^^^^^^^^^^
help: Remove backslash
  |
1 | # snapshot: unnecessary-escaped-quote
  - f"\'foo\' {"foo"}"  # Q004
2 + f"'foo' {"foo"}"  # Q004
3 | # snapshot: unnecessary-escaped-quote
  |


error[Q004]: Unnecessary escape on inner quote character
 --> src/mdtest_snippet.py:4:1
  |
4 | f"\'foo\' {f"foo"}"  # Q004
  | ^^^^^^^^^^^^^^^^^^^
help: Remove backslash
  |
3 | # snapshot: unnecessary-escaped-quote
  - f"\'foo\' {f"foo"}"  # Q004
4 + f"'foo' {f"foo"}"  # Q004
5 | # snapshot: unnecessary-escaped-quote
  |


error[Q004]: Unnecessary escape on inner quote character
 --> src/mdtest_snippet.py:7:1
  |
7 | f"\'foo\' {f"\'foo\'"} \'\'"  # Q004
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
  |
6 | # snapshot: unnecessary-escaped-quote
  - f"\'foo\' {f"\'foo\'"} \'\'"  # Q004
7 + f"'foo' {f"\'foo\'"} ''"  # Q004
8 |
  |


error[Q004]: Unnecessary escape on inner quote character
 --> src/mdtest_snippet.py:7:12
  |
7 | f"\'foo\' {f"\'foo\'"} \'\'"  # Q004
  |            ^^^^^^^^^^
help: Remove backslash
  |
6 | # snapshot: unnecessary-escaped-quote
  - f"\'foo\' {f"\'foo\'"} \'\'"  # Q004
7 + f"\'foo\' {f"'foo'"} \'\'"  # Q004
8 |
  |


error[Q004]: Unnecessary escape on inner quote character
  --> src/mdtest_snippet.py:11:1
   |
11 | f"\'normal\' {f"nested"} normal"  # Q004
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
   |
10 | # snapshot: unnecessary-escaped-quote
   - f"\'normal\' {f"nested"} normal"  # Q004
11 + f"'normal' {f"nested"} normal"  # Q004
12 | # snapshot: unnecessary-escaped-quote
   |


error[Q004]: Unnecessary escape on inner quote character
  --> src/mdtest_snippet.py:13:1
   |
13 | f"\'normal\' {f"nested"} 'single quotes'"
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
   |
12 | # snapshot: unnecessary-escaped-quote
   - f"\'normal\' {f"nested"} 'single quotes'"
13 + f"'normal' {f"nested"} 'single quotes'"
14 | # snapshot: unnecessary-escaped-quote
   |


error[Q004]: Unnecessary escape on inner quote character
  --> src/mdtest_snippet.py:16:1
   |
16 | f"\'normal\' {f"\'nested\' {"other"} normal"} 'single quotes'"  # Q004
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
   |
15 | # snapshot: unnecessary-escaped-quote
   - f"\'normal\' {f"\'nested\' {"other"} normal"} 'single quotes'"  # Q004
16 + f"'normal' {f"\'nested\' {"other"} normal"} 'single quotes'"  # Q004
17 | # snapshot: unnecessary-escaped-quote
   |


error[Q004]: Unnecessary escape on inner quote character
  --> src/mdtest_snippet.py:16:15
   |
16 | f"\'normal\' {f"\'nested\' {"other"} normal"} 'single quotes'"  # Q004
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
   |
15 | # snapshot: unnecessary-escaped-quote
   - f"\'normal\' {f"\'nested\' {"other"} normal"} 'single quotes'"  # Q004
16 + f"\'normal\' {f"'nested' {"other"} normal"} 'single quotes'"  # Q004
17 | # snapshot: unnecessary-escaped-quote
   |


error[Q004]: Unnecessary escape on inner quote character
  --> src/mdtest_snippet.py:19:1
   |
19 | f"\'normal\' {f"\'nested\' {"other"} 'single quotes'"} normal"  # Q004
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
   |
18 | # snapshot: unnecessary-escaped-quote
   - f"\'normal\' {f"\'nested\' {"other"} 'single quotes'"} normal"  # Q004
19 + f"'normal' {f"\'nested\' {"other"} 'single quotes'"} normal"  # Q004
   |


error[Q004]: Unnecessary escape on inner quote character
  --> src/mdtest_snippet.py:19:15
   |
19 | f"\'normal\' {f"\'nested\' {"other"} 'single quotes'"} normal"  # Q004
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
   |
18 | # snapshot: unnecessary-escaped-quote
   - f"\'normal\' {f"\'nested\' {"other"} 'single quotes'"} normal"  # Q004
19 + f"\'normal\' {f"'nested' {"other"} 'single quotes'"} normal"  # Q004
   |
```

## Escaped backslashes

An extra backslash can be removed without unescaping the backslash that remains.

```py
# Make sure we do not unescape quotes
this_is_fine = "This is an \\'escaped\\' quote"
# snapshot: unnecessary-escaped-quote
this_should_raise_Q004 = "This is an \\\'escaped\\\' quote with an extra backslash"  # Q004
```

```snapshot
error[Q004]: Unnecessary escape on inner quote character
 --> src/mdtest_snippet.py:4:26
  |
4 | this_should_raise_Q004 = "This is an \\\'escaped\\\' quote with an extra backslash"  # Q004
  |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
  |
3 | # snapshot: unnecessary-escaped-quote
  - this_should_raise_Q004 = "This is an \\\'escaped\\\' quote with an extra backslash"  # Q004
4 + this_should_raise_Q004 = "This is an \\'escaped\\' quote with an extra backslash"  # Q004
  |
```

## Accepted single-quoted strings

```toml
target-version = "py315"
lint.select = ["Q000", "Q001", "Q002", "Q003", "Q004"]
lint.flake8-quotes.inline-quotes = "single"
lint.flake8-quotes.multiline-quotes = "single"
lint.flake8-quotes.docstring-quotes = "single"
lint.flake8-quotes.avoid-escape = true
```

Raw strings, genuinely escaped backslashes, and strings that require their escapes are accepted.

```py
this_is_fine = "This is a 'string'"
this_is_fine = "\"This\" is a 'string'"
this_is_fine = r'This is a \"string\"'
this_is_fine = R'This is a \"string\"'

f"This is a 'string'"
f"\"This\" is a 'string'"
fr'This is a \"string\"'
fR'This is a \"string\"'

f'normal {f'nested'} normal'


this_is_fine = 'This is an \\"escaped\\" quote'
```

## Escaped bytes literals

An unnecessary quote escape is removed from a bytes literal without rewriting its other byte escapes.

```py
# snapshot: unnecessary-escaped-quote
x = b"\xe7\xeb\x0c\xa1\x1b\x83tN\xce=x\xe9\xbe\x01\xb9\x13B_\xba\xe7\x0c2\xce\'rm\x0e\xcd\xe9.\xf8\xd2"  # Q004
```

```snapshot
error[Q004]: Unnecessary escape on inner quote character
 --> src/mdtest_snippet.py:2:5
  |
2 | x = b"\xe7\xeb\x0c\xa1\x1b\x83tN\xce=x\xe9\xbe\x01\xb9\x13B_\xba\xe7\x0c2\xce\'rm\x0e\xcd\xe9.\xf8\xd2"  # Q004
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
  |
1 | # snapshot: unnecessary-escaped-quote
  - x = b"\xe7\xeb\x0c\xa1\x1b\x83tN\xce=x\xe9\xbe\x01\xb9\x13B_\xba\xe7\x0c2\xce\'rm\x0e\xcd\xe9.\xf8\xd2"  # Q004
2 + x = b"\xe7\xeb\x0c\xa1\x1b\x83tN\xce=x\xe9\xbe\x01\xb9\x13B_\xba\xe7\x0c2\xce'rm\x0e\xcd\xe9.\xf8\xd2"  # Q004
  |
```

## Prefer single quotes

```toml
target-version = "py315"
lint.select = ["Q000", "Q001", "Q002", "Q003", "Q004"]
lint.flake8-quotes.inline-quotes = "single"
lint.flake8-quotes.multiline-quotes = "single"
lint.flake8-quotes.docstring-quotes = "single"
lint.flake8-quotes.avoid-escape = true
```

### Ordinary strings

Escaped double quotes are unnecessary inside single-quoted strings. The fix removes only the unnecessary escapes, including in concatenated literals and in the presence of escaped backslashes.

```py
# snapshot: unnecessary-escaped-quote
this_should_raise_Q004 = 'This is a \"string\"'
```

```snapshot
error[Q004]: Unnecessary escape on inner quote character
 --> src/mdtest_snippet.py:2:26
  |
2 | this_should_raise_Q004 = 'This is a \"string\"'
  |                          ^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
  |
1 | # snapshot: unnecessary-escaped-quote
  - this_should_raise_Q004 = 'This is a \"string\"'
2 + this_should_raise_Q004 = 'This is a "string"'
3 | # snapshot: unnecessary-escaped-quote
  |
```

```py
# snapshot: unnecessary-escaped-quote
this_should_raise_Q004 = 'This is \\ a \\\"string\"'
```

```snapshot
error[Q004]: Unnecessary escape on inner quote character
 --> src/mdtest_snippet.py:4:26
  |
4 | this_should_raise_Q004 = 'This is \\ a \\\"string\"'
  |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
  |
3 | # snapshot: unnecessary-escaped-quote
  - this_should_raise_Q004 = 'This is \\ a \\\"string\"'
4 + this_should_raise_Q004 = 'This is \\ a \\"string"'
5 | # error: 16 [unnecessary-escaped-quote]
  |
```

```py
# error: 16 [unnecessary-escaped-quote]
this_is_fine = '"This" is a \"string\"'
```

```py
this_should_raise_Q004 = (
    'This is a'
    # snapshot: unnecessary-escaped-quote
    '\"string\"'
)
```

```snapshot
error[Q004]: Unnecessary escape on inner quote character
  --> src/mdtest_snippet.py:10:5
   |
10 |     '\"string\"'
   |     ^^^^^^^^^^^^
help: Remove backslash
   |
9  |     # snapshot: unnecessary-escaped-quote
   -     '\"string\"'
10 +     '"string"'
11 | )
   |
```

```py
# snapshot: unnecessary-escaped-quote
this_should_raise_Q004 = 'This is an \\\"escaped\\\" quote with an extra backslash'
```

```snapshot
error[Q004]: Unnecessary escape on inner quote character
  --> src/mdtest_snippet.py:13:26
   |
13 | this_should_raise_Q004 = 'This is an \\\"escaped\\\" quote with an extra backslash'
   |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
   |
12 | # snapshot: unnecessary-escaped-quote
   - this_should_raise_Q004 = 'This is an \\\"escaped\\\" quote with an extra backslash'
13 + this_should_raise_Q004 = 'This is an \\"escaped\\" quote with an extra backslash'
   |
```

### F-strings

The same rule applies to f-string literal segments and implicit concatenation.

```py
# snapshot: unnecessary-escaped-quote
f'This is a \"string\"'  # Q004
```

```snapshot
error[Q004]: Unnecessary escape on inner quote character
 --> src/mdtest_snippet.py:2:1
  |
2 | f'This is a \"string\"'  # Q004
  | ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
  |
1 | # snapshot: unnecessary-escaped-quote
  - f'This is a \"string\"'  # Q004
2 + f'This is a "string"'  # Q004
3 | # snapshot: unnecessary-escaped-quote
  |
```

```py
# snapshot: unnecessary-escaped-quote
f'This is \\ a \\\"string\"'  # Q004
```

```snapshot
error[Q004]: Unnecessary escape on inner quote character
 --> src/mdtest_snippet.py:4:1
  |
4 | f'This is \\ a \\\"string\"'  # Q004
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
  |
3 | # snapshot: unnecessary-escaped-quote
  - f'This is \\ a \\\"string\"'  # Q004
4 + f'This is \\ a \\"string"'  # Q004
5 | # error: 1 [unnecessary-escaped-quote]
  |
```

```py
# error: 1 [unnecessary-escaped-quote]
f'"This" is a \"string\"'
```

```py
this_should_raise_Q004 = (
    f'This is a'
    # snapshot: unnecessary-escaped-quote
    f'\"string\"'  # Q004
)
```

```snapshot
error[Q004]: Unnecessary escape on inner quote character
  --> src/mdtest_snippet.py:10:5
   |
10 |     f'\"string\"'  # Q004
   |     ^^^^^^^^^^^^^
help: Remove backslash
   |
9  |     # snapshot: unnecessary-escaped-quote
   -     f'\"string\"'  # Q004
10 +     f'"string"'  # Q004
11 | )
   |
```

### Nested f-strings

Ruff reports unnecessary escapes independently in outer and nested f-string literals; each fix preserves the surrounding expression. These examples require Python 3.12 or later.

```py
# snapshot: unnecessary-escaped-quote
f'\"foo\" {'nested'}'  # Q004
```

```snapshot
error[Q004]: Unnecessary escape on inner quote character
 --> src/mdtest_snippet.py:2:1
  |
2 | f'\"foo\" {'nested'}'  # Q004
  | ^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
  |
1 | # snapshot: unnecessary-escaped-quote
  - f'\"foo\" {'nested'}'  # Q004
2 + f'"foo" {'nested'}'  # Q004
3 | # error: 1 [unnecessary-escaped-quote]
  |
```

```py
# error: 1 [unnecessary-escaped-quote]
f'\"foo\" {f'nested'}'  # Q004
```

```py
# snapshot: unnecessary-escaped-quote
# snapshot: unnecessary-escaped-quote
f'\"foo\" {f'\"nested\"'} \"\"'  # Q004
```

```snapshot
error[Q004]: Unnecessary escape on inner quote character
 --> src/mdtest_snippet.py:7:1
  |
7 | f'\"foo\" {f'\"nested\"'} \"\"'  # Q004
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
  |
6 | # snapshot: unnecessary-escaped-quote
  - f'\"foo\" {f'\"nested\"'} \"\"'  # Q004
7 + f'"foo" {f'\"nested\"'} ""'  # Q004
8 | # error: 1 [unnecessary-escaped-quote]
  |


error[Q004]: Unnecessary escape on inner quote character
 --> src/mdtest_snippet.py:7:12
  |
7 | f'\"foo\" {f'\"nested\"'} \"\"'  # Q004
  |            ^^^^^^^^^^^^^
help: Remove backslash
  |
6 | # snapshot: unnecessary-escaped-quote
  - f'\"foo\" {f'\"nested\"'} \"\"'  # Q004
7 + f'\"foo\" {f'"nested"'} \"\"'  # Q004
8 | # error: 1 [unnecessary-escaped-quote]
  |
```

```py
# error: 1 [unnecessary-escaped-quote]
f'\"normal\" {f'nested'} normal'  # Q004
```

```py
# error: 1 [unnecessary-escaped-quote]
f'\"normal\" {f'nested'} "double quotes"'
```

```py
# snapshot: unnecessary-escaped-quote
# snapshot: unnecessary-escaped-quote
f'\"normal\" {f'\"nested\" {'other'} normal'} "double quotes"'  # Q004
```

```snapshot
error[Q004]: Unnecessary escape on inner quote character
  --> src/mdtest_snippet.py:14:1
   |
14 | f'\"normal\" {f'\"nested\" {'other'} normal'} "double quotes"'  # Q004
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
   |
13 | # snapshot: unnecessary-escaped-quote
   - f'\"normal\" {f'\"nested\" {'other'} normal'} "double quotes"'  # Q004
14 + f'"normal" {f'\"nested\" {'other'} normal'} "double quotes"'  # Q004
15 | # snapshot: unnecessary-escaped-quote
   |


error[Q004]: Unnecessary escape on inner quote character
  --> src/mdtest_snippet.py:14:15
   |
14 | f'\"normal\" {f'\"nested\" {'other'} normal'} "double quotes"'  # Q004
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
   |
13 | # snapshot: unnecessary-escaped-quote
   - f'\"normal\" {f'\"nested\" {'other'} normal'} "double quotes"'  # Q004
14 + f'\"normal\" {f'"nested" {'other'} normal'} "double quotes"'  # Q004
15 | # snapshot: unnecessary-escaped-quote
   |
```

```py
# snapshot: unnecessary-escaped-quote
# snapshot: unnecessary-escaped-quote
f'\"normal\" {f'\"nested\" {'other'} "double quotes"'} normal'  # Q004
```

```snapshot
error[Q004]: Unnecessary escape on inner quote character
  --> src/mdtest_snippet.py:17:1
   |
17 | f'\"normal\" {f'\"nested\" {'other'} "double quotes"'} normal'  # Q004
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
   |
16 | # snapshot: unnecessary-escaped-quote
   - f'\"normal\" {f'\"nested\" {'other'} "double quotes"'} normal'  # Q004
17 + f'"normal" {f'\"nested\" {'other'} "double quotes"'} normal'  # Q004
   |


error[Q004]: Unnecessary escape on inner quote character
  --> src/mdtest_snippet.py:17:15
   |
17 | f'\"normal\" {f'\"nested\" {'other'} "double quotes"'} normal'  # Q004
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove backslash
   |
16 | # snapshot: unnecessary-escaped-quote
   - f'\"normal\" {f'\"nested\" {'other'} "double quotes"'} normal'  # Q004
17 + f'\"normal\" {f'"nested" {'other'} "double quotes"'} normal'  # Q004
   |
```
