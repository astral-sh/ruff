# Comment prefixes

Ruff normally inserts a space after the hash mark.

```py
#ordinary comment
```

```py {data-mdtest="snapshot"}
# ordinary comment
```

Tooling can depend on the character immediately following `#`. Ruff preserves these
prefixes verbatim.

```py
#! shebang-style comments are left as-is
#: Sphinx-style comments are left as-is
#' pweave-style comments are left as-is
#| Quarto cell options are left as-is
```
