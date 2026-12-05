# Allowed unused imports (`F401`)

```toml
target-version = "py315"
lint.select = ["F401"]
lint.pyflakes.allowed-unused-imports = ["hvplot.pandas"]
```

## Module prefix

The configured module and its submodules can be imported for their side effects, including
members imported from those modules.

```py
import hvplot.pandas
import hvplot.pandas.plots
from hvplot.pandas import scatter_matrix
from hvplot.pandas.plots import scatter_matrix
```

A similarly spelled module outside that prefix is still reported, with a safe deletion.

```py
# snapshot: unused-import
from hvplot.pandas_alias import scatter_matrix
```

```snapshot
error[F401]: `hvplot.pandas_alias.scatter_matrix` imported but unused
 --> src/mdtest_snippet.py:6:33
  |
6 | from hvplot.pandas_alias import scatter_matrix
  |                                 ^^^^^^^^^^^^^^
help: Remove unused import: `hvplot.pandas_alias.scatter_matrix`
  |
5 | # snapshot: unused-import
  - from hvplot.pandas_alias import scatter_matrix
  |
```
