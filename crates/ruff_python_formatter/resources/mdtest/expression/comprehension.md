# Comprehension iterables

```toml
line-width = 40
```

Adjacent string literals can merge into a single short iterable.

```py
[x for x in ("a" "b")]
[x for (x) in "abcdefghijklmnopqrstuvwxyz" "xyz"]
```

```py {data-mdtest="snapshot"}
# --- stable
[x for x in ("ab")]
[
    x
    for (
        x
    ) in "abcdefghijklmnopqrstuvwxyzxyz"
]

# --- preview
[x for x in "ab"]
[
    x
    for (x) in (
        "abcdefghijklmnopqrstuvwxyzxyz"
    )
]
```

In preview, a long iterable can move to its own line before splitting the arguments to the call.
The filter stays outside the parentheses.

```py
{row for row in read_records(source, encoding) if row}
```

```py {data-mdtest="snapshot"}
# --- stable
{
    row
    for row in read_records(
        source, encoding
    )
    if row
}

# --- preview
{
    row
    for row in (
        read_records(source, encoding)
    )
    if row
}
```

If moving the iterable to its own line wouldn't help, a long name stays on the same line as `in`.

```py
any(row for row in an_unusually_long_variable_name_for_the_rows)
any(row for row in read_records(first_source, second_source))
```

```py {data-mdtest="snapshot"}
any(
    row
    for row in an_unusually_long_variable_name_for_the_rows
)
any(
    row
    for row in read_records(
        first_source, second_source
    )
)
```
