# Unbreakable assignment values

Moving a value to a new line only helps if it fits there. This also applies to
assignments where the annotation or target could split.

```toml
line-width = 32
```

```py
items[0] = "a string longer than the entire line"
items[0] = "a string that fits alone"
item: list[str] = LONGER_THAN_THE_ENTIRE_LINE_ALREADY
items[
    0,  # Keep this index.
] = LONGER_THAN_THE_ENTIRE_LINE_ALREADY
```

```py {data-mdtest="snapshot"}
# --- stable
items[0] = (
    "a string longer than the entire line"
)
items[0] = (
    "a string that fits alone"
)
item: list[str] = (
    LONGER_THAN_THE_ENTIRE_LINE_ALREADY
)
items[
    0,  # Keep this index.
] = LONGER_THAN_THE_ENTIRE_LINE_ALREADY

# --- preview
items[0] = "a string longer than the entire line"
items[0] = (
    "a string that fits alone"
)
item: list[str] = LONGER_THAN_THE_ENTIRE_LINE_ALREADY
items[
    0,  # Keep this index.
] = LONGER_THAN_THE_ENTIRE_LINE_ALREADY
```
