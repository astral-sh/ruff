# Mutable parameter defaults at the end of a file (`B006`)

```toml
target-version = "py315"
lint.select = ["B006"]
```

## Docstring only

Ruff treats a function whose only statement is a docstring as a stub. The fix replaces the default
with `None` and leaves the body alone, regardless of what follows the closing quotes.

### With a final newline

```py
# snapshot: mutable-parameter-default
def foobar(foor, bar={}):
    """ """
```

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
 --> src/mdtest_snippet.py:2:22
  |
2 | def foobar(foor, bar={}):
  |                      ^^
help: Replace with `None`; initialize within function
  |
1 | # snapshot: mutable-parameter-default
  - def foobar(foor, bar={}):
2 + def foobar(foor, bar=None):
3 |     """ """
  |
note: This is an unsafe fix and may change runtime behavior
```

### Without a final newline

```py {data-mdtest-trailing-newline="false"}
# snapshot: mutable-parameter-default
def foobar(foor, bar={}):
    """ """
```

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
 --> src/mdtest_snippet.py:2:22
  |
2 | def foobar(foor, bar={}):
  |                      ^^
help: Replace with `None`; initialize within function
  |
1 | # snapshot: mutable-parameter-default
  - def foobar(foor, bar={}):
2 + def foobar(foor, bar=None):
3 |     """ """
  |
note: This is an unsafe fix and may change runtime behavior
```

### With trailing spaces and no final newline

The file ends with spaces after the closing quotes. The fix used to introduce a
[syntax error](https://github.com/astral-sh/ruff/issues/7155).

<!-- fmt:off -->

```py {data-mdtest-trailing-newline="false"}
# snapshot: mutable-parameter-default
def foobar(foor, bar={}):
    """
    """                    
```

<!-- fmt:on -->

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
 --> src/mdtest_snippet.py:2:22
  |
2 | def foobar(foor, bar={}):
  |                      ^^
help: Replace with `None`; initialize within function
  |
1 | # snapshot: mutable-parameter-default
  - def foobar(foor, bar={}):
2 + def foobar(foor, bar=None):
3 |     """
  |
note: This is an unsafe fix and may change runtime behavior
```

## Import only

When an import is the last statement, the fix starts a new line after the import and inserts the
initialization there.

### Without a final newline

```py {data-mdtest-trailing-newline="false"}
# snapshot: mutable-parameter-default
def foobar(foor, bar={}):
    import os
```

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
 --> src/mdtest_snippet.py:2:22
  |
2 | def foobar(foor, bar={}):
  |                      ^^
help: Replace with `None`; initialize within function
  |
1 | # snapshot: mutable-parameter-default
  - def foobar(foor, bar={}):
  -     import os
2 + def foobar(foor, bar=None):
3 +     import os
4 +     if bar is None:
5 +         bar = {}
  |
note: This is an unsafe fix and may change runtime behavior
```

### With trailing spaces and no final newline

The spaces stay on the import line.

<!-- fmt:off -->

```py {data-mdtest-trailing-newline="false"}
# snapshot: mutable-parameter-default
def foobar(foor, bar={}):
    import os                    
```

<!-- fmt:on -->

```snapshot
error[B006]: Do not use mutable data structures for parameter defaults
 --> src/mdtest_snippet.py:2:22
  |
2 | def foobar(foor, bar={}):
  |                      ^^
help: Replace with `None`; initialize within function
  |
1 | # snapshot: mutable-parameter-default
  - def foobar(foor, bar={}):
  -     import os                    
2 + def foobar(foor, bar=None):
3 +     import os                    
4 +     if bar is None:
5 +         bar = {}
  |
note: This is an unsafe fix and may change runtime behavior
```
