# `bad-quotes-multiline-string` (`Q001`)

```toml
target-version = "py315"
lint.select = ["Q000", "Q001", "Q002", "Q003", "Q004"]
lint.flake8-quotes.inline-quotes = "single"
lint.flake8-quotes.multiline-quotes = "single"
lint.flake8-quotes.docstring-quotes = "single"
lint.flake8-quotes.avoid-escape = true
```

## Prefer triple single quotes

A triple double-quoted string is fixed by replacing both delimiters. A string already using the
preferred quotes is accepted. A string whose new ending would create four adjacent quotes is also
left unchanged.

<!-- fmt:off -->

```py
# snapshot: bad-quotes-multiline-string
s = """ This "should"
be
"linted" """

s = ''' This "should"
"not" be
"linted" '''

s = """'This should not be linted due to having would-be quadruple end quote'"""

```

```snapshot
error[Q001]: Double quote multiline found but single quotes preferred
 --> src/mdtest_snippet.py:2:5
  |
2 |   s = """ This "should"
  |  _____^
3 | | be
4 | | "linted" """
  | |____________^
help: Replace double multiline quotes with single quotes
  |
1 | # snapshot: bad-quotes-multiline-string
  - s = """ This "should"
2 + s = ''' This "should"
3 | be
  - "linted" """
4 + "linted" '''
5 |
  |
```

<!-- fmt:on -->

## Prefer triple double quotes

```toml
target-version = "py315"
lint.select = ["Q000", "Q001", "Q002", "Q003", "Q004"]
lint.flake8-quotes.inline-quotes = "double"
lint.flake8-quotes.multiline-quotes = "double"
lint.flake8-quotes.docstring-quotes = "double"
lint.flake8-quotes.avoid-escape = true
```

The reverse preference replaces both triple single-quote delimiters and keeps the corresponding accepted strings unchanged.

<!-- fmt:off -->

```py
# snapshot: bad-quotes-multiline-string
s = ''' This 'should'
be
'linted' '''

s = """ This 'should'
'not' be
'linted' """

s = '''"This should not be linted due to having would-be quadruple end quote"'''

```

```snapshot
error[Q001]: Single quote multiline found but double quotes preferred
 --> src/mdtest_snippet.py:2:5
  |
2 |   s = ''' This 'should'
  |  _____^
3 | | be
4 | | 'linted' '''
  | |____________^
help: Replace single multiline quotes with double quotes
  |
1 | # snapshot: bad-quotes-multiline-string
  - s = ''' This 'should'
2 + s = """ This 'should'
3 | be
  - 'linted' '''
4 + 'linted' """
5 |
  |
```

<!-- fmt:on -->
