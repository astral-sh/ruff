# Brackets inside calls

In preview we can keep the opening bracket of an argument next to the opening parenthesis of
the call even when the argument spans multiple lines.

```py
func([1, 2, 3,])

func(  # comment
[1, 2, 3,])
```

```py {data-mdtest="snapshot"}
# --- stable
func(
    [
        1,
        2,
        3,
    ]
)

func(  # comment
    [
        1,
        2,
        3,
    ]
)

# --- preview
func([
    1,
    2,
    3,
])

func(  # comment
    [
        1,
        2,
        3,
    ]
)
```

A comment before or after the sole argument belongs between the call's parentheses and the
list's brackets. We keep those delimiters on separate lines in both styles.

```py
func(
    # comment
[1, 2, 3,])

func([1, 2, 3,]  # comment
)
```

```py {data-mdtest="snapshot"}
func(
    # comment
    [
        1,
        2,
        3,
    ]
)

func(
    [
        1,
        2,
        3,
    ]  # comment
)
```

A comment after the list still separates the closing delimiters. A comment after the opening
bracket is inside the list, so preview can put `[` next to `func(`.

```py
func([1, 2, 3,]
    # comment
)

func([  # comment
    1, 2, 3,]
)
```

```py {data-mdtest="snapshot"}
# --- stable
func(
    [
        1,
        2,
        3,
    ]
    # comment
)

func(
    [  # comment
        1,
        2,
        3,
    ]
)

# --- preview
func(
    [
        1,
        2,
        3,
    ]
    # comment
)

func([  # comment
    1,
    2,
    3,
])
```

Preview drops the extra parentheses around the list and keeps the opening delimiters together.
The tuple still needs its own parentheses.

```py
func(([1, 2, 3,]))


func(
    (
        1,
        2,
        3,
    )
)
```

```py {data-mdtest="snapshot"}
# --- stable
func(
    (
        [
            1,
            2,
            3,
        ]
    )
)


func(
    (
        1,
        2,
        3,
    )
)

# --- preview
func([
    1,
    2,
    3,
])


func((
    1,
    2,
    3,
))
```

The trailing comma can belong to a tuple inside a comprehension or to the dictionary itself. In
preview both arguments start on the same line as `func(`.

```py
func([(x, y,) for (x, y) in z])

func({1: 2, 3: 4, 5: 6,})
```

```py {data-mdtest="snapshot"}
# --- stable
func(
    [
        (
            x,
            y,
        )
        for (x, y) in z
    ]
)

func(
    {
        1: 2,
        3: 4,
        5: 6,
    }
)

# --- preview
func([
    (
        x,
        y,
    )
    for (x, y) in z
])

func({
    1: 2,
    3: 4,
    5: 6,
})
```

Without a call, preview drops the outer parentheses around the uncommented list. A comment on
the opening parenthesis keeps the parentheses and forces the list onto the next line.

```py
([1, 2, 3,])

( # comment
    [1, 2, 3,])
```

```py {data-mdtest="snapshot"}
# --- stable
(
    [
        1,
        2,
        3,
    ]
)

(  # comment
    [
        1,
        2,
        3,
    ]
)

# --- preview
[
    1,
    2,
    3,
]

(  # comment
    [
        1,
        2,
        3,
    ]
)
```

Moving the comment inside the list lets preview drop the outer parentheses. In a call, a single
unpacked comprehension can start with `foo(*[` in preview.

```py
(
    [  # comment
    1, 2, 3,])

foo(
    *[
        a_long_function_name(a_long_variable_name)
        for a_long_variable_name in some_generator
    ]
)
```

```py {data-mdtest="snapshot"}
# --- stable
(
    [  # comment
        1,
        2,
        3,
    ]
)

foo(
    *[
        a_long_function_name(a_long_variable_name)
        for a_long_variable_name in some_generator
    ]
)

# --- preview
[  # comment
    1,
    2,
    3,
]

foo(*[
    a_long_function_name(a_long_variable_name)
    for a_long_variable_name in some_generator
])
```

The comment between `*` and the list moves above the whole argument. We keep `*[` together on
the line below it.

```py
foo(
    *  # comment
    [
        a_long_function_name(a_long_variable_name)
        for a_long_variable_name in some_generator
    ]
)
```

```py {data-mdtest="snapshot"}
foo(
    # comment
    *[
        a_long_function_name(a_long_variable_name)
        for a_long_variable_name in some_generator
    ]
)
```

With two stars and no comment, preview keeps `**[` directly after the opening parenthesis.

```py
foo(
    **[
        a_long_function_name(a_long_variable_name)
        for a_long_variable_name in some_generator
    ]
)
```

```py {data-mdtest="snapshot"}
# --- preview
foo(**[
    a_long_function_name(a_long_variable_name)
    for a_long_variable_name in some_generator
])
```

A comment after `**` moves above the argument just as it does after a single `*`. Both styles
start the argument on a new line.

```py
foo(
    **  # comment
    [
        a_long_function_name(a_long_variable_name)
        for a_long_variable_name in some_generator
    ]
)
```

```py {data-mdtest="snapshot"}
foo(
    # comment
    **[
        a_long_function_name(a_long_variable_name)
        for a_long_variable_name in some_generator
    ]
)
```

Adding `bar` as a second argument puts the list on its own line inside the call. This also
applies when it's the tuple inside a comprehension that forces the break.

```py
func([1, 2, 3,], bar)

func([(x, y,) for (x, y) in z], bar)
```

```py {data-mdtest="snapshot"}
func(
    [
        1,
        2,
        3,
    ],
    bar,
)

func(
    [
        (
            x,
            y,
        )
        for (x, y) in z
    ],
    bar,
)
```

In preview we keep `func([` and `])` together around the outer list. Comments before or after
the nested list are still inside the outer brackets, so they don't separate those delimiters.

```py
func([
    [
        1,
        2,
        3,
    ]
])
```

```py {data-mdtest="snapshot"}
# --- stable
func(
    [
        [
            1,
            2,
            3,
        ]
    ]
)
```

A comment introducing the nested list stays inside the outer list. It does not separate the
outer bracket from the call.

```py
func([
    # comment
    [
        1,
        2,
        3,
    ]
])
```

```py {data-mdtest="snapshot"}
# --- stable
func(
    [
        # comment
        [
            1,
            2,
            3,
        ]
    ]
)
```

A comment after the nested list stays above the outer closing bracket. Preview can still put
`])` on the last line.

```py
func([
    [
        1,
        2,
        3,
    ]
    # comment
])
```

```py {data-mdtest="snapshot"}
# --- stable
func(
    [
        [
            1,
            2,
            3,
        ]
        # comment
    ]
)
```

A comment on an opening bracket stays with that bracket. In preview it follows `func([` for the
outer list and starts one line lower for the inner list.

```py
func([
    [  # comment
        1,
        2,
        3,
    ]
])
```

```py {data-mdtest="snapshot"}
# --- stable
func(
    [
        [  # comment
            1,
            2,
            3,
        ]
    ]
)
```

Moving that comment to the outer bracket puts it beside `func([` in preview.

```py
func([  # comment
    [
        1,
        2,
        3,
    ]
])
```

```py {data-mdtest="snapshot"}
# --- stable
func(
    [  # comment
        [
            1,
            2,
            3,
        ]
    ]
)
```
