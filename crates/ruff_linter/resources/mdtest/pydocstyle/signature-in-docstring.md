# `signature-in-docstring` (`D402`)

```toml
target-version = "py315"
lint.select = ["D402"]
lint.pydocstyle.ignore-decorators = ["functools.wraps"]
lint.pydocstyle.property-decorators = ["gi.repository.GObject.Property"]
```

## Function signatures in the summary

Ruff reports the function's name followed by `(` on the first docstring line when it starts the
line or follows a space, tab, comma, or semicolon.

```py
def foo():
    # snapshot: signature-in-docstring
    """Returns foo()."""
```

```snapshot
error[D402]: First line should not be the function's signature
 --> src/mdtest_snippet.py:3:5
  |
3 |     """Returns foo()."""
  |     ^^^^^^^^^^^^^^^^^^^^
```

A longer identifier like `prefix_foo` does not match. A signature after `;` still matches,
including when the summary begins with a quotation mark.

<!-- fmt:off -->

```py
def foo():
    """"Use prefix_foo()."""

def foo():
    # snapshot: signature-in-docstring
    """"Use this function; foo()."""

```

<!-- fmt:on -->

```snapshot
error[D402]: First line should not be the function's signature
 --> src/mdtest_snippet.py:9:5
  |
9 |     """"Use this function; foo()."""
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
