# `unconventional-docstring-quotes` (`D300`)

<!-- fmt:off -->

```toml
target-version = "py315"
lint.select = ["D300"]
lint.pydocstyle.ignore-decorators = ["functools.wraps"]
lint.pydocstyle.property-decorators = ["gi.repository.GObject.Property"]
```

## Converting docstring quotes

Triple double quotes are accepted. A single-quoted docstring receives a fix when the conversion preserves its contents, including escaped backslashes. Ruff withholds the fix if the contents end in a double quote.

```py
def with_backslash():
    """Sum\\mary."""
```

```py
def ends_in_quote():
    # snapshot: unconventional-docstring-quotes
    'Sum\\mary."'
```

```snapshot
error[D300]: Use triple double quotes `"""`
 --> src/mdtest_snippet.py:5:5
  |
5 |     'Sum\\mary."'
  |     ^^^^^^^^^^^^^
help: Convert to triple double quotes
```

```py
def contains_quote():
    # snapshot: unconventional-docstring-quotes
    'Sum"\\mary.'
```

```snapshot
error[D300]: Use triple double quotes `"""`
 --> src/mdtest_snippet.py:8:5
  |
8 |     'Sum"\\mary.'
  |     ^^^^^^^^^^^^^
help: Convert to triple double quotes
  |
7 |     # snapshot: unconventional-docstring-quotes
  -     'Sum"\\mary.'
8 +     """Sum"\\mary."""
  |
```

## Embedded triple quotes

Docstrings containing triple-quote sequences are accepted for these spellings.

```py
# OK
def contains_triples(t):
    """('''|\""")"""


# OK
def contains_triples(t):
    '''(\'''|""")'''


# TODO: here should raise D300 for using double quotes instead,
# because escaped double quote does allow us.
def contains_triples(t):
    '''(\""")'''
```
