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
