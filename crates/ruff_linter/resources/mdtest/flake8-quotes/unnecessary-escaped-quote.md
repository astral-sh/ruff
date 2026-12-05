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
