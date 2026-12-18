# Comments inside nested parentheses

When we remove redundant parentheses, comments still need to stay with the expression they
describe.

```py
list_with_parenthesized_elements1 = [
    # comment leading outer
    (
        # comment leading inner
            1 + 2 # comment trailing inner
    ) # comment trailing outer
]
```

```snapshot
list_with_parenthesized_elements1 = [
    # comment leading outer
    (
        # comment leading inner
        1 + 2  # comment trailing inner
    )  # comment trailing outer
]
```

```py
list_with_parenthesized_elements2 = [
    # leading outer
    (1 + 2)
]
list_with_parenthesized_elements3 = [
    # leading outer
    (1 + 2) # trailing outer
]
list_with_parenthesized_elements4 = [
    # leading outer
    (1 + 2), # trailing outer
]
list_with_parenthesized_elements5 = [
    (1), # trailing outer
    (2), # trailing outer
]
```

```snapshot
list_with_parenthesized_elements2 = [
    # leading outer
    (1 + 2)
]
list_with_parenthesized_elements3 = [
    # leading outer
    (1 + 2)  # trailing outer
]
list_with_parenthesized_elements4 = [
    # leading outer
    (1 + 2),  # trailing outer
]
list_with_parenthesized_elements5 = [
    (1),  # trailing outer
    (2),  # trailing outer
]
```

```py
nested_parentheses1 = (
    (
        (
            1
        ) # i
    ) # j
) # k
```

```snapshot
nested_parentheses1 = 1  # i  # j  # k
```

```py
nested_parentheses2 = [
    (
        (
            (
                1
            ) # i
            # i2
        ) # j
        # j2
    ) # k
    # k2
]
```

```snapshot
nested_parentheses2 = [
    (
        1  # i
        # i2
        # j
        # j2
    )  # k
    # k2
]
```

```py
nested_parentheses3 = (
    ( # a
        ( # b
            1
        ) # i
    ) # j
) # k
```

```snapshot
nested_parentheses3 = (  # a
    # b
    1  # i  # j
)  # k
```

```py
nested_parentheses4 = [
    # a
    ( # b
        # c
        ( # d
            # e
            ( #f
                1
            ) # i
            # i2
        ) # j
        # j2
    ) # k
    # k2
]
```

```snapshot
nested_parentheses4 = [
    # a
    (  # b
        # c
        # d
        # e
        # f
        1  # i
        # i2
        # j
        # j2
    )  # k
    # k2
]
```

```py
x = (
    # unary comment
    not
    # in-between comment
    (
        # leading inner
        "a"
    ),
    not # in-between comment
    (
        # leading inner
        "b"
    ),
    not
    (  # in-between comment
        # leading inner
        "c"
    ),
    # 1
    not # 2
    ( # 3
        # 4
        "d"
    )
)
```

```snapshot
x = (
    # unary comment
    not
    # in-between comment
    (
        # leading inner
        "a"
    ),
    not (  # in-between comment
        # leading inner
        "b"
    ),
    not (  # in-between comment
        # leading inner
        "c"
    ),
    # 1
    not (  # 2  # 3
        # 4
        "d"
    ),
)
```

```py
if (
    # unary comment
    not
    # in-between comment
    (
            # leading inner
            1
    )
):
    pass
```

```snapshot
if (
    # unary comment
    not
    # in-between comment
    (
        # leading inner
        1
    )
):
    pass
```

Regression test for [#7892](https://github.com/astral-sh/ruff/issues/7892).

```py
x = (
    # a
    ( # b
        1
    )
)
```

```snapshot
x = (
    # a
    # b
    1
)
```
