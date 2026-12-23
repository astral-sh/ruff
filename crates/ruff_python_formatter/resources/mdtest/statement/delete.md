# Deleting several targets

A comma separates targets in a `del` statement. We can put parentheses around the targets to
break the statement across lines.

```py
x = 1
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa = 1
a, b, c, d = 1, 2, 3, 4

del a, b, c, d
del a, b, c, d  # Trailing
```

A long list of targets needs parentheses to span multiple lines. A comment after the last target
can also affect whether the list fits.

```py
del a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a
del a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a  # Trailing

del (
    a,
    a
)
```

```py {data-mdtest="snapshot"}
del (
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
)
del (
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
    a,
)  # Trailing

del (a, a)
```

We keep a comment inside the empty tuple separate from the comments surrounding the next `del`
statement.

```py
del (
    # Dangling comment
)

# Delete something
del x  # Deleted something
# Done deleting
```

With comments on both sides of the target, we need the parentheses even though there's only one
name to delete.

```py
# Delete something
del (
    # Deleting something
    x  # Deleted something
    # Finishing deletes
)  # Completed
# Done deleting

# Delete something
del (
    # Deleting something
    x  # Deleted something
    # Finishing deletes
)  # Completed
# Done deleting
```

A trailing comma after the name stays before its end-of-line comment.

```py
# Delete something
del (
    # Deleting something
    x,  # Deleted something
    # Finishing deletes
)  # Completed
# Done deleting
```

Several comments can follow the last target inside the parentheses. The comment after `)` still
belongs to the statement.

```py
# Delete something
del (
    # Deleting something
    x  # Deleted something
    # Finishing deletes
    # Dangling comment
)  # Completed
# Done deleting
```

The trailing comment pushes this statement over the line length. When we split the targets, the
comment moves to the closing parenthesis.

```py
# NOTE: This shouldn't format. See https://github.com/astral-sh/ruff/issues/5630.
# Delete something
del x, aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, b, c, d  # Delete these
# Ready to delete
```

```py {data-mdtest="snapshot"}
# NOTE: This shouldn't format. See https://github.com/astral-sh/ruff/issues/5630.
# Delete something
del (
    x,
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
    b,
    c,
    d,
)  # Delete these
# Ready to delete
```

The comment after the last comma stays inside the parentheses, while `# Completed` stays beside
the closing parenthesis.

```py
# Delete something
del (
    x,
    # Deleting this
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
    b,
    c,
    d,
    # Deleted
)  # Completed
# Done
```

Even an empty tuple can contain comments. We keep these separate from the comment after
`del ()`.

```py
del (  # dangling end of line comment
)

del (  # dangling end of line comment
    # dangling own line comment
)  # trailing statement comment
```
