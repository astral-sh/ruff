# Delegating with `yield from`

We can remove the backslashes between `yield`, `from` and `l`. The assignment
`a = yield from l` needs no parentheses, but a list element and the condition in
`while (yield from l)` do.

```py
l = [1,2,3,4]


def foo():
    yield from l # some comment

    # weird indents
    yield\
                    from\
                        l
                    # indented trailing comment

    a = yield from l

    with (
        # Comment
        yield from l
        # Comment
    ):
        pass

    c = [(yield from l) , (
        yield from l

    )]

    while (
        yield from l
    ):
        pass

    yield (
        yield from l
    )

```

```py {data-mdtest="snapshot"}
l = [1, 2, 3, 4]


def foo():
    yield from l  # some comment

    # weird indents
    yield from l
    # indented trailing comment

    a = yield from l

    with (
        # Comment
        yield from l
        # Comment
    ):
        pass

    c = [(yield from l), (yield from l)]

    while (yield from l):
        pass

    yield (yield from l)
```
