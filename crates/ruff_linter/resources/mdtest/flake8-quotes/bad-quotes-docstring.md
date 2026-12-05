# `bad-quotes-docstring` (`Q002`)

```toml
target-version = "py315"
lint.select = ["Q000", "Q001", "Q002", "Q003", "Q004"]
lint.flake8-quotes.inline-quotes = "single"
lint.flake8-quotes.multiline-quotes = "double"
lint.flake8-quotes.docstring-quotes = "single"
lint.flake8-quotes.avoid-escape = true
```

Implicitly concatenated docstrings are checked one string token at a time. A leading empty literal
has no fix when changing its quotes would form triple quotes; nonempty and later mismatched tokens
can be fixed independently.

## Prefer single quotes: module docstrings starting with an empty literal

The first statement is a module docstring. The later triple-quoted expression is not.

<!-- fmt:off -->

```py
# snapshot: bad-quotes-docstring
""'Start with empty string' ' and lint docstring safely'

def foo():
    pass
""" this is not a docstring """

```

```snapshot
error[Q002]: Double quote docstring found but single quotes preferred
 --> src/mdtest_snippet.py:2:1
  |
2 | ""'Start with empty string' ' and lint docstring safely'
  | ^^
help: Replace double quotes docstring with single quotes
```

<!-- fmt:on -->

## Prefer single quotes: module docstrings starting with a nonempty literal

The nonempty leading token can be fixed in the module docstring. The later triple-quoted
expression is not a docstring.

<!-- fmt:off -->

```py
# snapshot: bad-quotes-docstring
"Do not"' start with empty string' ' and lint docstring safely'

def foo():
    pass
""" this is not a docstring """

```

```snapshot
error[Q002]: Double quote docstring found but single quotes preferred
 --> src/mdtest_snippet.py:2:1
  |
2 | "Do not"' start with empty string' ' and lint docstring safely'
  | ^^^^^^^^
help: Replace double quotes docstring with single quotes
  |
1 | # snapshot: bad-quotes-docstring
  - "Do not"' start with empty string' ' and lint docstring safely'
2 + 'Do not'' start with empty string' ' and lint docstring safely'
3 |
  |
```

<!-- fmt:on -->

## Prefer single quotes: class docstrings starting with an empty literal

The same check applies to class and method docstrings, including a nested class on a single line.

<!-- fmt:off -->

```py
class SingleLineDocstrings():
    # snapshot: bad-quotes-docstring
    ""'Start with empty string' ' and lint docstring safely'
    """ Not a docstring """

    def foo(self, bar="""not a docstring"""):
        # snapshot: bad-quotes-docstring
        ""'Start with empty string' ' and lint docstring safely'
        pass

    # snapshot: bad-quotes-docstring
    class Nested(foo()[:]): ""'Start with empty string' ' and lint docstring safely'; pass

```

```snapshot
error[Q002]: Double quote docstring found but single quotes preferred
 --> src/mdtest_snippet.py:3:5
  |
3 |     ""'Start with empty string' ' and lint docstring safely'
  |     ^^
help: Replace double quotes docstring with single quotes


error[Q002]: Double quote docstring found but single quotes preferred
 --> src/mdtest_snippet.py:8:9
  |
8 |         ""'Start with empty string' ' and lint docstring safely'
  |         ^^
help: Replace double quotes docstring with single quotes


error[Q002]: Double quote docstring found but single quotes preferred
  --> src/mdtest_snippet.py:12:29
   |
12 |     class Nested(foo()[:]): ""'Start with empty string' ' and lint docstring safely'; pass
   |                             ^^
help: Replace double quotes docstring with single quotes
```

<!-- fmt:on -->

## Prefer single quotes: class docstrings starting with a nonempty literal

Nonempty leading tokens are fixed in class and method docstrings, including the nested class on a
single line.

<!-- fmt:off -->

```py
class SingleLineDocstrings():
    # snapshot: bad-quotes-docstring
    "Do not"' start with empty string' ' and lint docstring safely'
    """ Not a docstring """

    def foo(self, bar="""not a docstring"""):
        # snapshot: bad-quotes-docstring
        "Do not"' start with empty string' ' and lint docstring safely'
        pass

    # snapshot: bad-quotes-docstring
    class Nested(foo()[:]): "Do not"' start with empty string' ' and lint docstring safely'; pass

```

```snapshot
error[Q002]: Double quote docstring found but single quotes preferred
 --> src/mdtest_snippet.py:3:5
  |
3 |     "Do not"' start with empty string' ' and lint docstring safely'
  |     ^^^^^^^^
help: Replace double quotes docstring with single quotes
  |
2 |     # snapshot: bad-quotes-docstring
  -     "Do not"' start with empty string' ' and lint docstring safely'
3 +     'Do not'' start with empty string' ' and lint docstring safely'
4 |     """ Not a docstring """
  |


error[Q002]: Double quote docstring found but single quotes preferred
 --> src/mdtest_snippet.py:8:9
  |
8 |         "Do not"' start with empty string' ' and lint docstring safely'
  |         ^^^^^^^^
help: Replace double quotes docstring with single quotes
  |
7 |         # snapshot: bad-quotes-docstring
  -         "Do not"' start with empty string' ' and lint docstring safely'
8 +         'Do not'' start with empty string' ' and lint docstring safely'
9 |         pass
  |


error[Q002]: Double quote docstring found but single quotes preferred
  --> src/mdtest_snippet.py:12:29
   |
12 |     class Nested(foo()[:]): "Do not"' start with empty string' ' and lint docstring safely'; pass
   |                             ^^^^^^^^
help: Replace double quotes docstring with single quotes
   |
11 |     # snapshot: bad-quotes-docstring
   -     class Nested(foo()[:]): "Do not"' start with empty string' ' and lint docstring safely'; pass
12 +     class Nested(foo()[:]): 'Do not'' start with empty string' ' and lint docstring safely'; pass
   |
```

<!-- fmt:on -->

## Prefer double quotes: module docstrings starting with an empty literal

```toml
target-version = "py315"
lint.select = ["Q000", "Q001", "Q002", "Q003", "Q004"]
lint.flake8-quotes.inline-quotes = "single"
lint.flake8-quotes.multiline-quotes = "single"
lint.flake8-quotes.docstring-quotes = "double"
lint.flake8-quotes.avoid-escape = true
```

The first statement is a module docstring. Its later single-quoted component is fixed
independently. The later expression is not a docstring; Q001 checks its triple quotes under the
single-quote multiline preference.

<!-- fmt:off -->

```py
# snapshot: bad-quotes-docstring
# snapshot: bad-quotes-docstring
''"Start with empty string" ' and lint docstring safely'

def foo():
    pass
# snapshot: bad-quotes-multiline-string
""" this is not a docstring """

```

```snapshot
error[Q002]: Single quote docstring found but double quotes preferred
 --> src/mdtest_snippet.py:3:1
  |
3 | ''"Start with empty string" ' and lint docstring safely'
  | ^^
help: Replace single quotes docstring with double quotes


error[Q002]: Single quote docstring found but double quotes preferred
 --> src/mdtest_snippet.py:3:29
  |
3 | ''"Start with empty string" ' and lint docstring safely'
  |                             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace single quotes docstring with double quotes
  |
2 | # snapshot: bad-quotes-docstring
  - ''"Start with empty string" ' and lint docstring safely'
3 + ''"Start with empty string" " and lint docstring safely"
4 |
  |


error[Q001]: Double quote multiline found but single quotes preferred
 --> src/mdtest_snippet.py:8:1
  |
8 | """ this is not a docstring """
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace double multiline quotes with single quotes
  |
7 | # snapshot: bad-quotes-multiline-string
  - """ this is not a docstring """
8 + ''' this is not a docstring '''
  |
```

<!-- fmt:on -->

## Prefer double quotes: module docstrings starting with a nonempty literal

```toml
target-version = "py315"
lint.select = ["Q000", "Q001", "Q002", "Q003", "Q004"]
lint.flake8-quotes.inline-quotes = "single"
lint.flake8-quotes.multiline-quotes = "single"
lint.flake8-quotes.docstring-quotes = "double"
lint.flake8-quotes.avoid-escape = true
```

The first statement is a module docstring. Its later single-quoted component is fixed
independently. The later expression is not a docstring; Q001 checks its triple quotes under the
single-quote multiline preference.

<!-- fmt:off -->

```py
# snapshot: bad-quotes-docstring
# snapshot: bad-quotes-docstring
'Do not'" start with empty string" ' and lint docstring safely'

def foo():
    pass
# snapshot: bad-quotes-multiline-string
""" this is not a docstring """

```

```snapshot
error[Q002]: Single quote docstring found but double quotes preferred
 --> src/mdtest_snippet.py:3:1
  |
3 | 'Do not'" start with empty string" ' and lint docstring safely'
  | ^^^^^^^^
help: Replace single quotes docstring with double quotes
  |
2 | # snapshot: bad-quotes-docstring
  - 'Do not'" start with empty string" ' and lint docstring safely'
3 + "Do not"" start with empty string" ' and lint docstring safely'
4 |
  |


error[Q002]: Single quote docstring found but double quotes preferred
 --> src/mdtest_snippet.py:3:36
  |
3 | 'Do not'" start with empty string" ' and lint docstring safely'
  |                                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace single quotes docstring with double quotes
  |
2 | # snapshot: bad-quotes-docstring
  - 'Do not'" start with empty string" ' and lint docstring safely'
3 + 'Do not'" start with empty string" " and lint docstring safely"
4 |
  |


error[Q001]: Double quote multiline found but single quotes preferred
 --> src/mdtest_snippet.py:8:1
  |
8 | """ this is not a docstring """
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace double multiline quotes with single quotes
  |
7 | # snapshot: bad-quotes-multiline-string
  - """ this is not a docstring """
8 + ''' this is not a docstring '''
  |
```

<!-- fmt:on -->

## Prefer double quotes: class docstrings starting with an empty literal

```toml
target-version = "py315"
lint.select = ["Q000", "Q001", "Q002", "Q003", "Q004"]
lint.flake8-quotes.inline-quotes = "single"
lint.flake8-quotes.multiline-quotes = "single"
lint.flake8-quotes.docstring-quotes = "double"
lint.flake8-quotes.avoid-escape = true
```

Both the leading and later mismatched tokens are checked in each class and method docstring,
including the single-line nested class.

<!-- fmt:off -->

```py
class SingleLineDocstrings():
    # snapshot: bad-quotes-docstring
    # snapshot: bad-quotes-docstring
    ''"Start with empty string" ' and lint docstring safely'
    ''' Not a docstring '''

    def foo(self, bar='''not a docstring'''):
        # snapshot: bad-quotes-docstring
        # snapshot: bad-quotes-docstring
        ''"Start with empty string" ' and lint docstring safely'
        pass

    # snapshot: bad-quotes-docstring
    # snapshot: bad-quotes-docstring
    class Nested(foo()[:]): ''"Start with empty string" ' and lint docstring safely'; pass

```

```snapshot
error[Q002]: Single quote docstring found but double quotes preferred
 --> src/mdtest_snippet.py:4:5
  |
4 |     ''"Start with empty string" ' and lint docstring safely'
  |     ^^
help: Replace single quotes docstring with double quotes


error[Q002]: Single quote docstring found but double quotes preferred
 --> src/mdtest_snippet.py:4:33
  |
4 |     ''"Start with empty string" ' and lint docstring safely'
  |                                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace single quotes docstring with double quotes
  |
3 |     # snapshot: bad-quotes-docstring
  -     ''"Start with empty string" ' and lint docstring safely'
4 +     ''"Start with empty string" " and lint docstring safely"
5 |     ''' Not a docstring '''
  |


error[Q002]: Single quote docstring found but double quotes preferred
  --> src/mdtest_snippet.py:10:9
   |
10 |         ''"Start with empty string" ' and lint docstring safely'
   |         ^^
help: Replace single quotes docstring with double quotes


error[Q002]: Single quote docstring found but double quotes preferred
  --> src/mdtest_snippet.py:10:37
   |
10 |         ''"Start with empty string" ' and lint docstring safely'
   |                                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace single quotes docstring with double quotes
   |
9  |         # snapshot: bad-quotes-docstring
   -         ''"Start with empty string" ' and lint docstring safely'
10 +         ''"Start with empty string" " and lint docstring safely"
11 |         pass
   |


error[Q002]: Single quote docstring found but double quotes preferred
  --> src/mdtest_snippet.py:15:29
   |
15 |     class Nested(foo()[:]): ''"Start with empty string" ' and lint docstring safely'; pass
   |                             ^^
help: Replace single quotes docstring with double quotes


error[Q002]: Single quote docstring found but double quotes preferred
  --> src/mdtest_snippet.py:15:57
   |
15 |     class Nested(foo()[:]): ''"Start with empty string" ' and lint docstring safely'; pass
   |                                                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace single quotes docstring with double quotes
   |
14 |     # snapshot: bad-quotes-docstring
   -     class Nested(foo()[:]): ''"Start with empty string" ' and lint docstring safely'; pass
15 +     class Nested(foo()[:]): ''"Start with empty string" " and lint docstring safely"; pass
   |
```

<!-- fmt:on -->

## Prefer double quotes: class docstrings starting with a nonempty literal

```toml
target-version = "py315"
lint.select = ["Q000", "Q001", "Q002", "Q003", "Q004"]
lint.flake8-quotes.inline-quotes = "single"
lint.flake8-quotes.multiline-quotes = "single"
lint.flake8-quotes.docstring-quotes = "double"
lint.flake8-quotes.avoid-escape = true
```

Both mismatched tokens are fixed independently in class and method docstrings, including the
single-line nested class.

<!-- fmt:off -->

```py
class SingleLineDocstrings():
    # snapshot: bad-quotes-docstring
    # snapshot: bad-quotes-docstring
    'Do not'" start with empty string" ' and lint docstring safely'
    ''' Not a docstring '''

    def foo(self, bar='''not a docstring'''):
        # snapshot: bad-quotes-docstring
        # snapshot: bad-quotes-docstring
        'Do not'" start with empty string" ' and lint docstring safely'
        pass

    # snapshot: bad-quotes-docstring
    # snapshot: bad-quotes-docstring
    class Nested(foo()[:]): 'Do not'" start with empty string" ' and lint docstring safely'; pass

```

```snapshot
error[Q002]: Single quote docstring found but double quotes preferred
 --> src/mdtest_snippet.py:4:5
  |
4 |     'Do not'" start with empty string" ' and lint docstring safely'
  |     ^^^^^^^^
help: Replace single quotes docstring with double quotes
  |
3 |     # snapshot: bad-quotes-docstring
  -     'Do not'" start with empty string" ' and lint docstring safely'
4 +     "Do not"" start with empty string" ' and lint docstring safely'
5 |     ''' Not a docstring '''
  |


error[Q002]: Single quote docstring found but double quotes preferred
 --> src/mdtest_snippet.py:4:40
  |
4 |     'Do not'" start with empty string" ' and lint docstring safely'
  |                                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace single quotes docstring with double quotes
  |
3 |     # snapshot: bad-quotes-docstring
  -     'Do not'" start with empty string" ' and lint docstring safely'
4 +     'Do not'" start with empty string" " and lint docstring safely"
5 |     ''' Not a docstring '''
  |


error[Q002]: Single quote docstring found but double quotes preferred
  --> src/mdtest_snippet.py:10:9
   |
10 |         'Do not'" start with empty string" ' and lint docstring safely'
   |         ^^^^^^^^
help: Replace single quotes docstring with double quotes
   |
9  |         # snapshot: bad-quotes-docstring
   -         'Do not'" start with empty string" ' and lint docstring safely'
10 +         "Do not"" start with empty string" ' and lint docstring safely'
11 |         pass
   |


error[Q002]: Single quote docstring found but double quotes preferred
  --> src/mdtest_snippet.py:10:44
   |
10 |         'Do not'" start with empty string" ' and lint docstring safely'
   |                                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace single quotes docstring with double quotes
   |
9  |         # snapshot: bad-quotes-docstring
   -         'Do not'" start with empty string" ' and lint docstring safely'
10 +         'Do not'" start with empty string" " and lint docstring safely"
11 |         pass
   |


error[Q002]: Single quote docstring found but double quotes preferred
  --> src/mdtest_snippet.py:15:29
   |
15 |     class Nested(foo()[:]): 'Do not'" start with empty string" ' and lint docstring safely'; pass
   |                             ^^^^^^^^
help: Replace single quotes docstring with double quotes
   |
14 |     # snapshot: bad-quotes-docstring
   -     class Nested(foo()[:]): 'Do not'" start with empty string" ' and lint docstring safely'; pass
15 +     class Nested(foo()[:]): "Do not"" start with empty string" ' and lint docstring safely'; pass
   |


error[Q002]: Single quote docstring found but double quotes preferred
  --> src/mdtest_snippet.py:15:64
   |
15 |     class Nested(foo()[:]): 'Do not'" start with empty string" ' and lint docstring safely'; pass
   |                                                                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace single quotes docstring with double quotes
   |
14 |     # snapshot: bad-quotes-docstring
   -     class Nested(foo()[:]): 'Do not'" start with empty string" ' and lint docstring safely'; pass
15 +     class Nested(foo()[:]): 'Do not'" start with empty string" " and lint docstring safely"; pass
   |
```

<!-- fmt:on -->
