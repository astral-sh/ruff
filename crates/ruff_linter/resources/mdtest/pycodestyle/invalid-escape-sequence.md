# `invalid-escape-sequence` (`W605`)

<!-- fmt:off -->

```toml
target-version = "py315"
lint.select = ["W605"]
```

## Raw string replacement

An invalid escape in a plain string can be fixed by adding a raw-string prefix.

```py
f(
    # snapshot: invalid-escape-sequence
    '\_'
)

```

```snapshot
error[W605]: Invalid escape sequence: `\_`
 --> src/mdtest_snippet.py:3:6
  |
3 |     '\_'
  |      ^^
help: Use a raw string literal
  |
2 |     # snapshot: invalid-escape-sequence
  -     '\_'
3 +     r'\_'
4 | )
  |
```

## Valid escapes and suppression

Raw strings, escaped backslashes, and suppressed diagnostics remain accepted. If the string already contains an escaped backslash, the fix escapes the invalid sequence instead of making the whole string raw.

```py
regex = r'\.png$'
regex = '\\.png$'
regex = r'''
\.png$
'''
regex = r'''
\\.png$
'''
s = '\\'
regex = '\w'  # noqa
regex = '''
\w
'''  # noqa

# snapshot: invalid-escape-sequence
regex = '\\\_'

```

```snapshot
error[W605]: Invalid escape sequence: `\_`
  --> src/mdtest_snippet.py:16:12
   |
16 | regex = '\\\_'
   |            ^^
help: Add backslash to escape sequence
   |
15 | # snapshot: invalid-escape-sequence
   - regex = '\\\_'
16 + regex = '\\\\_'
   |
```

## Unicode prefix

For a Unicode-prefixed string, the raw-string fix replaces the prefix.

```py
# snapshot: invalid-escape-sequence
u'foo\ bar'

```

```snapshot
error[W605]: Invalid escape sequence: `\ `
 --> src/mdtest_snippet.py:2:6
  |
2 | u'foo\ bar'
  |      ^^
help: Use a raw string literal
  |
1 | # snapshot: invalid-escape-sequence
  - u'foo\ bar'
2 + r'foo\ bar'
  |
```

## Escaped literals and keyword adjacency

A literal containing only an invalid escape can use a raw prefix. If the literal already has a valid escape, the fix instead escapes the invalid backslash.

```py
# snapshot: invalid-escape-sequence
regex = '\.png$'
```

```snapshot
error[W605]: Invalid escape sequence: `\.`
 --> src/mdtest_snippet.py:2:10
  |
2 | regex = '\.png$'
  |          ^^
help: Use a raw string literal
  |
1 | # snapshot: invalid-escape-sequence
  - regex = '\.png$'
2 + regex = r'\.png$'
3 | # snapshot: invalid-escape-sequence
  |
```

```py
# snapshot: invalid-escape-sequence
value = 'new line\nand invalid escape \_ here'
```

```snapshot
error[W605]: Invalid escape sequence: `\_`
 --> src/mdtest_snippet.py:4:39
  |
4 | value = 'new line\nand invalid escape \_ here'
  |                                       ^^
help: Add backslash to escape sequence
  |
3 | # snapshot: invalid-escape-sequence
  - value = 'new line\nand invalid escape \_ here'
4 + value = 'new line\nand invalid escape \\_ here'
5 | def f():
  |
```

A raw prefix after `return` includes the space needed to keep the keyword separate from the literal.

```py
def f():
    # snapshot: invalid-escape-sequence
    return'\.png$'
```

```snapshot
error[W605]: Invalid escape sequence: `\.`
 --> src/mdtest_snippet.py:7:12
  |
7 |     return'\.png$'
  |            ^^
help: Use a raw string literal
  |
6 |     # snapshot: invalid-escape-sequence
  -     return'\.png$'
7 +     return r'\.png$'
8 | # snapshot: invalid-escape-sequence
  |
```

Valid escapes can appear before or after the invalid one.

```py
# snapshot: invalid-escape-sequence
"foo \. bar \t"
# error: 13 [invalid-escape-sequence]
"foo \t bar \."
```

```snapshot
error[W605]: Invalid escape sequence: `\.`
 --> src/mdtest_snippet.py:9:6
  |
9 | "foo \. bar \t"
  |      ^^
help: Add backslash to escape sequence
   |
8  | # snapshot: invalid-escape-sequence
   - "foo \. bar \t"
9  + "foo \\. bar \t"
10 | # error: 13 [invalid-escape-sequence]
   |
```

## Multiline literals

A raw prefix fixes an invalid escape even when the highlighted sequence appears on a later line of
the literal.

```py
# snapshot: invalid-escape-sequence
regex = '''
\.png$
'''
```

```snapshot
error[W605]: Invalid escape sequence: `\.`
 --> src/mdtest_snippet.py:3:1
  |
3 | \.png$
  | ^^
help: Use a raw string literal
  |
1 | # snapshot: invalid-escape-sequence
  - regex = '''
2 + regex = r'''
3 | \.png$
  |
```

```py
# snapshot: invalid-escape-sequence
"""
multi-line
literal
with \_ somewhere
in the middle
"""
```

```snapshot
error[W605]: Invalid escape sequence: `\_`
 --> src/mdtest_snippet.py:9:6
  |
9 | with \_ somewhere
  |      ^^
help: Use a raw string literal
  |
5 | # snapshot: invalid-escape-sequence
  - """
6 + r"""
7 | multi-line
  |
```

## Continued literals

A continued literal already contains a valid escaped newline, so the fix escapes the invalid
backslash instead of adding a raw prefix.

```py
(
    # snapshot: invalid-escape-sequence
    "foo \
    bar \. baz"
)
```

```snapshot
error[W605]: Invalid escape sequence: `\.`
 --> src/mdtest_snippet.py:4:9
  |
4 |     bar \. baz"
  |         ^^
help: Add backslash to escape sequence
  |
3 |     "foo \
  -     bar \. baz"
4 +     bar \\. baz"
5 | )
  |
```
