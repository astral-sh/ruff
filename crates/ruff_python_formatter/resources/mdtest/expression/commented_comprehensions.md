# Comments in comprehensions

A comment before the first expression forces the brackets onto separate lines.
In preview, the comprehension can still fit on a single line between them.

```py
words = {
    # Normalize the spellings.
    word.lower() for word in text
}
by_name = {
    # Prefer later records.
    item.name: item for item in items
}
values = (
    # Skip missing values.
    item for item in items if item
)
```

```py {data-mdtest="snapshot"}
# --- stable
words = {
    # Normalize the spellings.
    word.lower()
    for word in text
}
by_name = {
    # Prefer later records.
    item.name: item
    for item in items
}
values = (
    # Skip missing values.
    item
    for item in items
    if item
)
```

Keep comments inside parentheses around the first expression. Comments
outside the expression still precede the comprehension as a whole.

```py
values = [
    (
        # Group these terms.
        x + y
    )
    for x, y in pairs
]
consume((
    # Collect the first component.
    ([x]) for x, y in pairs
))
```

```py {data-mdtest="snapshot"}
values = [
    (
        # Group these terms.
        x + y
    )
    for x, y in pairs
]
consume(
    (
        # Collect the first component.
        ([x])
        for x, y in pairs
    )
)
```
