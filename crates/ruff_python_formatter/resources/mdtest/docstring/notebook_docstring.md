# A string at the start of a notebook cell

```toml
[[case]]
name = "notebook"
source-type = "Ipynb"

[[case]]
name = "module"
source-type = "Python"
```

In a Python module the first string is a docstring. At the start of a notebook cell we treat
it as an ordinary string.

```py
"""
    This looks like a docstring but is not in a notebook because notebooks can't be imported as a module.
    Ruff should leave it as is
""";

"another normal string"
```

```py {data-mdtest="snapshot"}
# --- notebook
"""
    This looks like a docstring but is not in a notebook because notebooks can't be imported as a module.
    Ruff should leave it as is
"""
"another normal string"

# --- module
"""
This looks like a docstring but is not in a notebook because notebooks can't be imported as a module.
Ruff should leave it as is
"""

"another normal string"
```
