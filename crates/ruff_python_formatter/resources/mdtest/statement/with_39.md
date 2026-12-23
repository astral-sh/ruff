# Parenthesized context managers on Python 3.9

```toml
target-version = "3.9"
```

With a target of Python 3.9 we can wrap the context managers in parentheses and put each one
on its own line.

## Several context managers

The trailing comma in the list passed to `some_argument` keeps the call expanded. We put each
context manager on its own line and keep `as cmd` beside the closing parenthesis of the call.

```py
with cmd, xxxxxxxx.some_kind_of_method(
    some_argument=[
        "first",
        "second",
        "third",
    ]
) as cmd, another, and_more as x:
    pass
```

```py {data-mdtest="snapshot"}
with (
    cmd,
    xxxxxxxx.some_kind_of_method(
        some_argument=[
            "first",
            "second",
            "third",
        ]
    ) as cmd,
    another,
    and_more as x,
):
    pass
```

## A single context manager

We can break inside a call without wrapping the whole expression in parentheses.

```py
with xxxxxxxx.some_kind_of_method(
    some_argument=[
        "first",
        "second",
        "third",
    ]
).another_method(): pass
```

```py {data-mdtest="snapshot"}
with xxxxxxxx.some_kind_of_method(
    some_argument=[
        "first",
        "second",
        "third",
    ]
).another_method():
    pass
```

## A binary expression as a context manager

The sum takes exactly 88 columns at this indentation. We keep the inner parentheses and put
`as b` beside the closing parenthesis.

```py
with (
    (
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    ) as b,
    c as d,
):
    pass
```

With only one level of indentation the sum and `as c` together take exactly 88 columns.

```py
with (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb as c):
    pass
```

```py {data-mdtest="snapshot"}
with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb as c
):
    pass
```

## A comment after the opening parenthesis

```py
with (  # outer comment
    CtxManager1(),
    CtxManager2(),
):
    pass
```
