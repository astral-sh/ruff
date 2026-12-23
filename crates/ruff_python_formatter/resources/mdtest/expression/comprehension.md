# Comprehension iterables

```toml
line-width = 40
```

## Long names

In preview we can break after `in` when the name fits on a line of its own. If the name
would still be too long, we leave it next to `in`.

```py
[
    row
    for row in customer_records_by_region
]
any(
    row
    for row in an_unusually_long_variable_name_for_the_rows
)
```

```py {data-mdtest="snapshot"}
# --- preview
[
    row
    for row in (
        customer_records_by_region
    )
]
any(
    row
    for row in an_unusually_long_variable_name_for_the_rows
)
```

## Calls and subscripts

Prefer breaking inside the call or subscript when its opening bracket fits after `in`.

```py
{
    row
    for row in read_records(
        source, encoding
    )
    if row
}
[
    item
    for item in records_by_id[
        customer_id
    ]
]
```

With a longer target, even the opening parenthesis of `read_records` would exceed the line
width. In preview we wrap the call and leave the filter outside. The second call also needs
to split its arguments. The resulting trailing comma should preserve both breaks.

```py
[transaction_record for transaction_record in read_records(source, encoding) if transaction_record]
[transaction_record for transaction_record in read_records(initial_records, current_records)]
```

```py {data-mdtest="snapshot"}
# --- stable
[
    transaction_record
    for transaction_record in read_records(
        source, encoding
    )
    if transaction_record
]
[
    transaction_record
    for transaction_record in read_records(
        initial_records, current_records
    )
]

# --- preview
[
    transaction_record
    for transaction_record in (
        read_records(source, encoding)
    )
    if transaction_record
]
[
    transaction_record
    for transaction_record in (
        read_records(
            initial_records,
            current_records,
        )
    )
]
```

## Tuple targets

Expanding the tuple target leaves enough space for the iterable after `in`.

```py
[(key, value) for (key, value) in regional_customer_records]
```

```py {data-mdtest="snapshot"}
[
    (key, value)
    for (
        key,
        value,
    ) in regional_customer_records
]
```

## Nested comprehensions

The inner generator wraps its iterable in preview. The outer call still exceeds the line
width because Ruff measures the inner `for` clause without the added parentheses. Ideally
both iterables would wrap, as they do in Black.

```py
[row for row in read_customer_transactions(key for key in current_customer_codes)]
```

```py {data-mdtest="snapshot"}
# --- stable
[
    row
    for row in read_customer_transactions(
        key
        for key in current_customer_codes
    )
]

# --- preview
[
    row
    for row in read_customer_transactions(
        key
        for key in (
            current_customer_codes
        )
    )
]
```

## Comments

The comment after the target moves to the end of the clause. It should stay there when the
comprehension is formatted again, even though it makes the line too long.

```py
all(row for row  # Only include active users
    in all_records)
```

```py {data-mdtest="snapshot"}
all(
    row
    for row in all_records  # Only include active users
)
```

A comment can follow the generator's closing parenthesis. If there's a trailing comma,
it moves before the comment. In both cases the iterable keeps its original grouping.

```py
next((key for (key,) in records_by_customer_region)  # first record
)
next((key for key in (records))  # first record
,)
```

```py {data-mdtest="snapshot"}
next(
    (
        key
        for (
            key,
        ) in records_by_customer_region
    )  # first record
)
next(
    (
        key for key in (records)
    ),  # first record
)
```

## Single-line replacement fields

Wrapping an iterable must not introduce line breaks in a single-line f-string expression.

```py
f"items: {[item for item in available_items]}"
```

## Implicit string concatenation

Merging the two literals in the receiver leaves the grouping around the call intact.

```py
[x for x in ("a " "b".split())]
```

```py {data-mdtest="snapshot"}
[x for x in ("a b".split())]
```
