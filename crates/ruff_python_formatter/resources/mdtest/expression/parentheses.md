# Redundant parentheses

## Lists

A list or list comprehension already has brackets. Keep the parentheses when a
comment needs them.

```py
f(([item for item in items]))
with ([context,]  # Keep inside the parentheses.
) as first, lock as second:
    pass
f((
    # Keep this comment inside the argument.
    [1, 2]
))
(
    # Keep this comment with the list.
    [1, 2]
).append(3)
```

```py {data-mdtest="snapshot"}
# --- stable
f(([item for item in items]))
with (
    (
        [
            context,
        ]  # Keep inside the parentheses.
    ) as first,
    lock as second,
):
    pass
f(
    (
        # Keep this comment inside the argument.
        [1, 2]
    )
)
(
    # Keep this comment with the list.
    [1, 2]
).append(3)

# --- preview
f([item for item in items])
with (
    (
        [
            context,
        ]  # Keep inside the parentheses.
    ) as first,
    lock as second,
):
    pass
f(
    (
        # Keep this comment inside the argument.
        [1, 2]
    )
)
(
    # Keep this comment with the list.
    [1, 2]
).append(3)
```
