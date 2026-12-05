# `bad-quotes-inline-string` (`Q000`)

```toml
target-version = "py315"
lint.select = ["Q000", "Q001", "Q002", "Q003", "Q004"]
lint.flake8-quotes.inline-quotes = "single"
lint.flake8-quotes.multiline-quotes = "single"
lint.flake8-quotes.docstring-quotes = "single"
lint.flake8-quotes.avoid-escape = true
```

## Prefer single quotes

Inline double-quoted strings are reported. The fix preserves a Unicode or f-string prefix. An f-string containing a single-quoted expression is left unchanged to avoid introducing a quote conflict.

<!-- fmt:off -->

```py
# snapshot: bad-quotes-inline-string
this_should_be_linted = "double quote string"
# snapshot: bad-quotes-inline-string
this_should_be_linted = u"double quote string"
# snapshot: bad-quotes-inline-string
this_should_be_linted = f"double quote string"
this_should_be_linted = f"double {'quote'} string"

```

<!-- fmt:on -->

```snapshot
error[Q000]: Double quotes found but single quotes preferred
 --> src/mdtest_snippet.py:2:25
  |
2 | this_should_be_linted = "double quote string"
  |                         ^^^^^^^^^^^^^^^^^^^^^
help: Replace double quotes with single quotes
  |
1 | # snapshot: bad-quotes-inline-string
  - this_should_be_linted = "double quote string"
2 + this_should_be_linted = 'double quote string'
3 | # snapshot: bad-quotes-inline-string
  |


error[Q000]: Double quotes found but single quotes preferred
 --> src/mdtest_snippet.py:4:25
  |
4 | this_should_be_linted = u"double quote string"
  |                         ^^^^^^^^^^^^^^^^^^^^^^
help: Replace double quotes with single quotes
  |
3 | # snapshot: bad-quotes-inline-string
  - this_should_be_linted = u"double quote string"
4 + this_should_be_linted = u'double quote string'
5 | # snapshot: bad-quotes-inline-string
  |


error[Q000]: Double quotes found but single quotes preferred
 --> src/mdtest_snippet.py:6:25
  |
6 | this_should_be_linted = f"double quote string"
  |                         ^^^^^^^^^^^^^^^^^^^^^^
help: Replace double quotes with single quotes
  |
5 | # snapshot: bad-quotes-inline-string
  - this_should_be_linted = f"double quote string"
6 + this_should_be_linted = f'double quote string'
7 | this_should_be_linted = f"double {'quote'} string"
  |
```

## Avoid escapes with single quotes

A string can keep the other delimiter when changing it would require escaping the preferred quote.

```py
s = 'double "quotes" wrapped in singles are ignored'
s = "single 'quotes' wrapped in doubles are ignored"
```

## Suppress the single-quote preference with noqa

A `noqa` comment on the first source line suppresses the quotation diagnostic.

```py
this_should_not_be_linted = "double quote string"  # noqa
```

## Adjacent literals with single quotes

An empty literal is reported but cannot be changed when doing so would form a triple-quoted string. A nonempty adjacent literal can be fixed.

<!-- fmt:off -->

```py
# snapshot: bad-quotes-inline-string
s = ""'Start with empty string' ' and lint docstring safely'
# snapshot: bad-quotes-inline-string
s = "Do not"' start with empty string' ' and lint docstring safely'

```

<!-- fmt:on -->

```snapshot
error[Q000]: Double quotes found but single quotes preferred
 --> src/mdtest_snippet.py:2:5
  |
2 | s = ""'Start with empty string' ' and lint docstring safely'
  |     ^^
help: Replace double quotes with single quotes


error[Q000]: Double quotes found but single quotes preferred
 --> src/mdtest_snippet.py:4:5
  |
4 | s = "Do not"' start with empty string' ' and lint docstring safely'
  |     ^^^^^^^^
help: Replace double quotes with single quotes
  |
3 | # snapshot: bad-quotes-inline-string
  - s = "Do not"' start with empty string' ' and lint docstring safely'
4 + s = 'Do not'' start with empty string' ' and lint docstring safely'
  |
```

## Prefer double quotes

```toml
target-version = "py315"
lint.select = ["Q000", "Q001", "Q002", "Q003", "Q004"]
lint.flake8-quotes.inline-quotes = "double"
lint.flake8-quotes.multiline-quotes = "double"
lint.flake8-quotes.docstring-quotes = "double"
lint.flake8-quotes.avoid-escape = true
```

The reverse preference also preserves Unicode and f-string prefixes. Conflicting inner f-string quotes, an already double-quoted annotation, and nested f-strings are accepted.

<!-- fmt:off -->

```py
# snapshot: bad-quotes-inline-string
this_should_be_linted = 'single quote string'
# snapshot: bad-quotes-inline-string
this_should_be_linted = u'double quote string'
# snapshot: bad-quotes-inline-string
this_should_be_linted = f'double quote string'
this_should_be_linted = f'double {"quote"} string'

# https://github.com/astral-sh/ruff/issues/10546
x: "Literal['foo', 'bar']"
# https://github.com/astral-sh/ruff/issues/10761
f"Before {f'x {x}' if y else f'foo {z}'} after"

```

<!-- fmt:on -->

```snapshot
error[Q000]: Single quotes found but double quotes preferred
 --> src/mdtest_snippet.py:2:25
  |
2 | this_should_be_linted = 'single quote string'
  |                         ^^^^^^^^^^^^^^^^^^^^^
help: Replace single quotes with double quotes
  |
1 | # snapshot: bad-quotes-inline-string
  - this_should_be_linted = 'single quote string'
2 + this_should_be_linted = "single quote string"
3 | # snapshot: bad-quotes-inline-string
  |


error[Q000]: Single quotes found but double quotes preferred
 --> src/mdtest_snippet.py:4:25
  |
4 | this_should_be_linted = u'double quote string'
  |                         ^^^^^^^^^^^^^^^^^^^^^^
help: Replace single quotes with double quotes
  |
3 | # snapshot: bad-quotes-inline-string
  - this_should_be_linted = u'double quote string'
4 + this_should_be_linted = u"double quote string"
5 | # snapshot: bad-quotes-inline-string
  |


error[Q000]: Single quotes found but double quotes preferred
 --> src/mdtest_snippet.py:6:25
  |
6 | this_should_be_linted = f'double quote string'
  |                         ^^^^^^^^^^^^^^^^^^^^^^
help: Replace single quotes with double quotes
  |
5 | # snapshot: bad-quotes-inline-string
  - this_should_be_linted = f'double quote string'
6 + this_should_be_linted = f"double quote string"
7 | this_should_be_linted = f'double {"quote"} string'
  |
```

## Avoid escapes with double quotes

```toml
target-version = "py315"
lint.select = ["Q000", "Q001", "Q002", "Q003", "Q004"]
lint.flake8-quotes.inline-quotes = "double"
lint.flake8-quotes.multiline-quotes = "double"
lint.flake8-quotes.docstring-quotes = "double"
lint.flake8-quotes.avoid-escape = true
```

A string can keep the other delimiter when changing it would require escaping the preferred quote.

```py
s = "single 'quotes' wrapped in doubles are ignored"
s = 'double "quotes" wrapped in singles are ignored'
```

## Suppress the double-quote preference with noqa

```toml
target-version = "py315"
lint.select = ["Q000", "Q001", "Q002", "Q003", "Q004"]
lint.flake8-quotes.inline-quotes = "double"
lint.flake8-quotes.multiline-quotes = "double"
lint.flake8-quotes.docstring-quotes = "double"
lint.flake8-quotes.avoid-escape = true
```

A `noqa` comment on the first source line suppresses the quotation diagnostic.

<!-- fmt:off -->

```py
this_should_not_be_linted = 'single quote string'  # noqa

```

<!-- fmt:on -->

## Adjacent literals with double quotes

```toml
target-version = "py315"
lint.select = ["Q000", "Q001", "Q002", "Q003", "Q004"]
lint.flake8-quotes.inline-quotes = "double"
lint.flake8-quotes.multiline-quotes = "double"
lint.flake8-quotes.docstring-quotes = "double"
lint.flake8-quotes.avoid-escape = true
```

The empty literal has no fix when replacing it would create triple quotes. Other adjacent single-quoted literals are fixed independently.

<!-- fmt:off -->

```py
# snapshot: bad-quotes-inline-string
# snapshot: bad-quotes-inline-string
s = ''"Start with empty string" ' and lint docstring safely'
# snapshot: bad-quotes-inline-string
# snapshot: bad-quotes-inline-string
s = 'Do not'" start with empty string" ' and lint docstring safely'

```

<!-- fmt:on -->

```snapshot
error[Q000]: Single quotes found but double quotes preferred
 --> src/mdtest_snippet.py:3:5
  |
3 | s = ''"Start with empty string" ' and lint docstring safely'
  |     ^^
help: Replace single quotes with double quotes


error[Q000]: Single quotes found but double quotes preferred
 --> src/mdtest_snippet.py:3:33
  |
3 | s = ''"Start with empty string" ' and lint docstring safely'
  |                                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace single quotes with double quotes
  |
2 | # snapshot: bad-quotes-inline-string
  - s = ''"Start with empty string" ' and lint docstring safely'
3 + s = ''"Start with empty string" " and lint docstring safely"
4 | # snapshot: bad-quotes-inline-string
  |


error[Q000]: Single quotes found but double quotes preferred
 --> src/mdtest_snippet.py:6:5
  |
6 | s = 'Do not'" start with empty string" ' and lint docstring safely'
  |     ^^^^^^^^
help: Replace single quotes with double quotes
  |
5 | # snapshot: bad-quotes-inline-string
  - s = 'Do not'" start with empty string" ' and lint docstring safely'
6 + s = "Do not"" start with empty string" ' and lint docstring safely'
  |


error[Q000]: Single quotes found but double quotes preferred
 --> src/mdtest_snippet.py:6:40
  |
6 | s = 'Do not'" start with empty string" ' and lint docstring safely'
  |                                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace single quotes with double quotes
  |
5 | # snapshot: bad-quotes-inline-string
  - s = 'Do not'" start with empty string" ' and lint docstring safely'
6 + s = 'Do not'" start with empty string" " and lint docstring safely"
  |
```

## Implicit concatenation preferring single quotes

```toml
target-version = "py315"
lint.select = ["Q000", "Q001", "Q002", "Q003", "Q004"]
lint.flake8-quotes.inline-quotes = "single"
lint.flake8-quotes.multiline-quotes = "single"
lint.flake8-quotes.docstring-quotes = "single"
lint.flake8-quotes.avoid-escape = true
```

Ruff checks every part of an implicitly concatenated string. It accepts the whole concatenation when changing quotes would require escaping a quote in any part. The same exception applies when the parts use explicit line continuations.

<!-- fmt:off -->

```py
x = (
    # snapshot: bad-quotes-inline-string
    "This"
    # error: 5 [bad-quotes-inline-string] "Double quotes found but single quotes preferred"
    "is"
    # error: 5 [bad-quotes-inline-string] "Double quotes found but single quotes preferred"
    "not"
)

x = (
    "This"
    "is 'actually'"
    "fine"
)

x = (
    "This" \
    "is 'actually'" \
    "fine"
)

if True:
    "This can use 'double' quotes"
# snapshot: bad-quotes-inline-string
"But this needs to be changed"
```

```snapshot
error[Q000]: Double quotes found but single quotes preferred
 --> src/mdtest_snippet.py:3:5
  |
3 |     "This"
  |     ^^^^^^
help: Replace double quotes with single quotes
  |
2 |     # snapshot: bad-quotes-inline-string
  -     "This"
3 +     'This'
4 |     # error: 5 [bad-quotes-inline-string] "Double quotes found but single quotes preferred"
  |


error[Q000]: Double quotes found but single quotes preferred
  --> src/mdtest_snippet.py:25:1
   |
25 | "But this needs to be changed"
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace double quotes with single quotes
   |
24 | # snapshot: bad-quotes-inline-string
   - "But this needs to be changed"
25 + 'But this needs to be changed'
   |
```

<!-- fmt:on -->

## Implicit concatenation preferring double quotes

```toml
target-version = "py315"
lint.select = ["Q000", "Q001", "Q002", "Q003", "Q004"]
lint.flake8-quotes.inline-quotes = "double"
lint.flake8-quotes.multiline-quotes = "double"
lint.flake8-quotes.docstring-quotes = "double"
lint.flake8-quotes.avoid-escape = true
```

Ruff checks every part of an implicitly concatenated string. It accepts the whole concatenation when changing quotes would require escaping a quote in any part. The same exception applies when the parts use explicit line continuations.

<!-- fmt:off -->

```py
x = (
    # snapshot: bad-quotes-inline-string
    'This'
    # error: 5 [bad-quotes-inline-string] "Single quotes found but double quotes preferred"
    'is'
    # error: 5 [bad-quotes-inline-string] "Single quotes found but double quotes preferred"
    'not'
)

x = (
    'This'
    'is "actually"'
    'fine'
)

x = (
    'This' \
    'is "actually"' \
    'fine'
)

if True:
    'This can use "single" quotes'
# snapshot: bad-quotes-inline-string
'But this needs to be changed'
```

```snapshot
error[Q000]: Single quotes found but double quotes preferred
 --> src/mdtest_snippet.py:3:5
  |
3 |     'This'
  |     ^^^^^^
help: Replace single quotes with double quotes
  |
2 |     # snapshot: bad-quotes-inline-string
  -     'This'
3 +     "This"
4 |     # error: 5 [bad-quotes-inline-string] "Single quotes found but double quotes preferred"
  |


error[Q000]: Single quotes found but double quotes preferred
  --> src/mdtest_snippet.py:25:1
   |
25 | 'But this needs to be changed'
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace single quotes with double quotes
   |
24 | # snapshot: bad-quotes-inline-string
   - 'But this needs to be changed'
25 + "But this needs to be changed"
   |
```

<!-- fmt:on -->
