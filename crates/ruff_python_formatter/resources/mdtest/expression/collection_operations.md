# Operations on collections

```toml
line-width = 32
```

In preview, break before the operator when both collections fit on separate lines.
Leave room for the operator on the second line.

```py
values = [first, second] + [third, fourth, fifth]
values = [first, second] + [third, fourth, fifth, last]
```

```py {data-mdtest="snapshot"}
# --- stable
values = [first, second] + [
    third,
    fourth,
    fifth,
]
values = [first, second] + [
    third,
    fourth,
    fifth,
    last,
]

# --- preview
values = (
    [first, second]
    + [third, fourth, fifth]
)
values = [first, second] + [
    third,
    fourth,
    fifth,
    last,
]
```

Keep comments attached to the operator.

```py
values = (
    [first, second]
    +  # fallback
    [third, fourth, fifth]
)
```
