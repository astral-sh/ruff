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

# Comment before a parenthesized assignment value

The comment on the first lambda parameter moves to the end of the line. When Ruff
wraps the value in parentheses, it must keep both the value and the next statement.

```py
x: (lambda a,  # This comment makes the flat assignment one character too long.
           b: []) = 42
after = 1
```

```py {data-mdtest="snapshot"}
x: lambda a, b: [] = (  # This comment makes the flat assignment one character too long.
    42
)
after = 1
```
