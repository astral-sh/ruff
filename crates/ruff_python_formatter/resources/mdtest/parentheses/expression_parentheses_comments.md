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

```py {data-mdtest="snapshot"}
list_with_parenthesized_elements1 = [
    # comment leading outer
    (
        # comment leading inner
        1 + 2  # comment trailing inner
    )  # comment trailing outer
]
```

With the comment outside the parentheses, the sum fits on one line. If the element has a
trailing comma, the comment stays after the comma.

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

```py {data-mdtest="snapshot"}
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

Removing all three pairs of parentheses brings the comments on their closing delimiters together
after `1`. We keep them in order from the innermost pair out.

```py
nested_parentheses1 = (
    (
        (
            1
        ) # i
    ) # j
) # k
```

```py {data-mdtest="snapshot"}
nested_parentheses1 = 1  # i  # j  # k
```

We keep one pair of parentheses around `1` so the comments between the closing parentheses stay
inside the expression. Only `# k` and `# k2` remain outside.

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

```py {data-mdtest="snapshot"}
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

Removing the two inner pairs moves `# a` up beside `= (` and leaves `# b` on its own line above
`1`.

```py
nested_parentheses3 = (
    ( # a
        ( # b
            1
        ) # i
    ) # j
) # k
```

```py {data-mdtest="snapshot"}
nested_parentheses3 = (  # a
    # b
    1  # i  # j
)  # k
```

Here both opening and closing parentheses have comments. The comments before `1` stay in order
from the outside in, and the comments after it stay in order from the inside out.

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

```py {data-mdtest="snapshot"}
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

An end-of-line comment after `not` can move past the opening parenthesis. A comment on its own
line between `not` and `(` keeps them on separate lines.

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

```py {data-mdtest="snapshot"}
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

In an `if` condition we keep both pairs of parentheses. We align the comment above `1` with the
operand of `not`.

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

```py {data-mdtest="snapshot"}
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

When we remove the inner parentheses, [both comments stay inside the outer
pair](https://github.com/astral-sh/ruff/issues/7892). We keep `# a` above `# b`.

```py
x = (
    # a
    ( # b
        1
    )
)
```

```py {data-mdtest="snapshot"}
x = (
    # a
    # b
    1
)
```
