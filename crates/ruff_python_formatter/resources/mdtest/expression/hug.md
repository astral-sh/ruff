# Brackets inside calls

In preview we can keep the opening bracket of an argument next to the opening parenthesis of
the call even when the argument spans multiple lines.

```py
func([1, 2, 3,])

func(  # comment
[1, 2, 3,])
```

```snapshot
--- stable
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

--- preview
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

```py
func(
    # comment
[1, 2, 3,])

func([1, 2, 3,]  # comment
)
```

```snapshot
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

```py
func([1, 2, 3,]
    # comment
)

func([  # comment
    1, 2, 3,]
)
```

```snapshot
--- stable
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

--- preview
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

```snapshot
--- stable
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

--- preview
func(([
    1,
    2,
    3,
]))


func((
    1,
    2,
    3,
))
```

```py
# Ensure that comprehensions hug too.
func([(x, y,) for (x, y) in z])

# Ensure that dictionaries hug too.
func({1: 2, 3: 4, 5: 6,})
```

```snapshot
--- stable
# Ensure that comprehensions hug too.
func(
    [
        (
            x,
            y,
        )
        for (x, y) in z
    ]
)

# Ensure that dictionaries hug too.
func(
    {
        1: 2,
        3: 4,
        5: 6,
    }
)

--- preview
# Ensure that comprehensions hug too.
func([
    (
        x,
        y,
    )
    for (x, y) in z
])

# Ensure that dictionaries hug too.
func({
    1: 2,
    3: 4,
    5: 6,
})
```

```py
# Ensure that the same behavior is applied to parenthesized expressions.
([1, 2, 3,])

( # comment
    [1, 2, 3,])
```

```snapshot
--- stable
# Ensure that the same behavior is applied to parenthesized expressions.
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

--- preview
# Ensure that the same behavior is applied to parenthesized expressions.
([
    1,
    2,
    3,
])

(  # comment
    [
        1,
        2,
        3,
    ]
)
```

```py
(
    [  # comment
    1, 2, 3,])

# Ensure that starred arguments are also hugged.
foo(
    *[
        a_long_function_name(a_long_variable_name)
        for a_long_variable_name in some_generator
    ]
)
```

```snapshot
--- stable
(
    [  # comment
        1,
        2,
        3,
    ]
)

# Ensure that starred arguments are also hugged.
foo(
    *[
        a_long_function_name(a_long_variable_name)
        for a_long_variable_name in some_generator
    ]
)

--- preview
([  # comment
    1,
    2,
    3,
])

# Ensure that starred arguments are also hugged.
foo(*[
    a_long_function_name(a_long_variable_name)
    for a_long_variable_name in some_generator
])
```

```py
foo(
    *  # comment
    [
        a_long_function_name(a_long_variable_name)
        for a_long_variable_name in some_generator
    ]
)
```

```snapshot
foo(
    # comment
    *[
        a_long_function_name(a_long_variable_name)
        for a_long_variable_name in some_generator
    ]
)
```

```py
foo(
    **[
        a_long_function_name(a_long_variable_name)
        for a_long_variable_name in some_generator
    ]
)
```

```snapshot
--- preview
foo(**[
    a_long_function_name(a_long_variable_name)
    for a_long_variable_name in some_generator
])
```

```py
foo(
    **  # comment
    [
        a_long_function_name(a_long_variable_name)
        for a_long_variable_name in some_generator
    ]
)
```

```snapshot
foo(
    # comment
    **[
        a_long_function_name(a_long_variable_name)
        for a_long_variable_name in some_generator
    ]
)
```

```py
# Ensure that multi-argument calls are _not_ hugged.
func([1, 2, 3,], bar)

func([(x, y,) for (x, y) in z], bar)
```

```snapshot
# Ensure that multi-argument calls are _not_ hugged.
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

```py
# Ensure that nested lists are hugged.
func([
    [
        1,
        2,
        3,
    ]
])
```

```snapshot
--- stable
# Ensure that nested lists are hugged.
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

```snapshot
--- stable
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

```snapshot
--- stable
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

```py
func([
    [  # comment
        1,
        2,
        3,
    ]
])
```

```snapshot
--- stable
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

```py
func([  # comment
    [
        1,
        2,
        3,
    ]
])
```

```snapshot
--- stable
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
