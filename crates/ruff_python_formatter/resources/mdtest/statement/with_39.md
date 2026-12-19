# Parenthesized context managers on Python 3.9

```toml
target-version = "3.9"
```

With a target of Python 3.9 we can wrap the context managers in parentheses and put each one
on its own line.

## Several context managers

Putting the context managers on separate lines makes it easier to tell where one ends and the
next begins.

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

```snapshot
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

```snapshot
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

```py
with (
    (
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    ) as b,
    c as d,
):
    pass
```

```py
with (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb as c):
    pass
```

```snapshot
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
