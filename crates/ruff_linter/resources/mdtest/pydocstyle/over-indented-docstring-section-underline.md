# `over-indented-docstring-section-underline` (`D215`)

```toml
target-version = "py315"
lint.select = ["D215"]
lint.pydocstyle.ignore-decorators = ["functools.wraps"]
lint.pydocstyle.property-decorators = ["gi.repository.GObject.Property"]
```

## Indentation of a section underline

Ruff reports the over-indented section underline. For this one-dash underline, the fix removes the
dash together with its indentation, leaving an empty line.

```py
# snapshot: over-indented-docstring-section-underline
"""
TODO:
    -
"""
```

```snapshot
error[D215]: Section underline is over-indented ("TODO")
 --> src/mdtest_snippet.py:4:5
  |
4 |     -
  |     ^
help: Remove over-indentation from "TODO" underline
  |
3 | TODO:
  -     -
4 +
5 | """
  |
```
