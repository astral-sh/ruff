# Context managers

```toml
[[case]]
name = "py38"
target-version = "3.8"

[[case]]
name = "py39"
target-version = "3.9"
```

We need to consider the target Python version before adding parentheses around a list of
context managers.

## Blank lines after trailing comments

```py
with aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa:
    pass
    # trailing

with a, a:  # after colon
    pass
    # trailing

with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
):
    pass
    # trailing


with (
        a  # a
        ,  # comma
        b  # c
        ): # colon
    pass
```

```snapshot
--- py38
with aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa:
    pass
    # trailing

with a, a:  # after colon
    pass
    # trailing

with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
):
    pass
    # trailing


with (
    a,  # a  # comma
    b,  # c
):  # colon
    pass

--- py39
with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
):
    pass
    # trailing

with a, a:  # after colon
    pass
    # trailing

with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
):
    pass
    # trailing


with (
    a,  # a  # comma
    b,  # c
):  # colon
    pass
```

## Comments around `as`

```py
with (
        a  # a
        as  # as
        # own line
        b  # b
        ,  # comma
        c  # c
        ): # colon
    pass  # body
    # body trailing own
```

```snapshot
with (
    a as (  # a  # as
        # own line
        b
    ),  # b  # comma
    c,  # c
):  # colon
    pass  # body
    # body trailing own
```

```py
with (
        a  # a
        as  # as
        # own line
        bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb  # b
): pass
```

```snapshot
with (
    a as (  # a  # as
        # own line
        bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    )  # b
):
    pass
```

## A trailing comma and parentheses

```py
with (a,):  # magic trailing comma
    pass


with (a):  # should remove brackets
    pass
```

```snapshot
with (
    a,
):  # magic trailing comma
    pass


with a:  # should remove brackets
    pass
```

```py
with aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb as c:
    pass
```

```snapshot
--- py38
with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) as c:
    pass

--- py39
with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb as c
):
    pass
```

```py
with (name_2 for name_0 in name_4):
    pass
with (a, *b):
    pass
```

## Parentheses around context managers

```py
with (
    # leading comment
    a) as b: pass

with (
    # leading comment
    a as b
): pass
```

```snapshot
with (
    # leading comment
    a
) as b:
    pass

with (
    # leading comment
    a as b
):
    pass
```

```py
with (
    a as b
    # trailing comment
): pass

with (
    a as (
        # leading comment
        b
    )
): pass
```

```snapshot
--- py38
with (
    a as b
    # trailing comment
):
    pass

with a as (
    # leading comment
    b
):
    pass

--- py39
with (
    a as b
    # trailing comment
):
    pass

with (
    a as (
        # leading comment
        b
    )
):
    pass
```

```py
with (
    a as (
        b
        # trailing comment
    )
): pass
```

```snapshot
--- py38
with a as (
    b
    # trailing comment
):
    pass

--- py39
with (
    a as (
        b
        # trailing comment
    )
):
    pass
```

```py
with (
    a # trailing same line comment
    # trailing own line comment
    as b
): pass
```

```snapshot
--- py38
with (
    a  # trailing same line comment
    # trailing own line comment
) as b:
    pass

--- py39
with (
    a as b  # trailing same line comment
    # trailing own line comment
):
    pass
```

```py
with (a # trailing same line comment
    # trailing own line comment
) as b: pass

with (
    (a
    # trailing own line comment
    )
    as # trailing as same line comment
    b # trailing b same line comment
): pass
```

```snapshot
with (
    a  # trailing same line comment
    # trailing own line comment
) as b:
    pass

with (
    (
        a
        # trailing own line comment
    ) as (  # trailing as same line comment
        b
    )  # trailing b same line comment
):
    pass
```

```py
with (
    # comment
    a
):
    pass
```

```py
with (
    a  # comment
):
    pass

with (
    a
    # comment
):
    pass
```

```py
with (
    # comment
    a as b
):
    pass
```

```py
with (
    a as b  # comment
):
    pass

with (
    a as b
    # comment
):
    pass
```

## Comments inside the list of context managers

```py
with (
    [
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "bbbbbbbbbb",
        "cccccccccccccccccccccccccccccccccccccccccc",
        dddddddddddddddddddddddddddddddd,
    ] as example1,
    aaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    + cccccccccccccccccccccccccccc
    + ddddddddddddddddd as example2,
    CtxManager2() as example2,
    CtxManager2() as example2,
    CtxManager2() as example2,
):
    pass
```

```py
with [
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    "bbbbbbbbbb",
    "cccccccccccccccccccccccccccccccccccccccccc",
    dddddddddddddddddddddddddddddddd,
] as example1, aaaaaaaaaaaaaaaaaaaaaaaaaa * bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb * cccccccccccccccccccccccccccc + ddddddddddddddddd as example2, CtxManager222222222222222() as example2:
    pass
```

```snapshot
--- py39
with (
    [
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "bbbbbbbbbb",
        "cccccccccccccccccccccccccccccccccccccccccc",
        dddddddddddddddddddddddddddddddd,
    ] as example1,
    aaaaaaaaaaaaaaaaaaaaaaaaaa
    * bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    * cccccccccccccccccccccccccccc
    + ddddddddddddddddd as example2,
    CtxManager222222222222222() as example2,
):
    pass
```

```py
with (  # comment
    CtxManager1() as example1,
    CtxManager2() as example2,
    CtxManager3() as example3,
):
    pass
```

```py
with (  # outer comment
    (  # inner comment
        CtxManager1()
    ) as example1,
    CtxManager2() as example2,
    CtxManager3() as example3,
):
    pass
```

```py
with (  # outer comment
    CtxManager()
) as example:
    pass

with (  # outer comment
    CtxManager()
) as example, (  # inner comment
    CtxManager2()
) as example2:
    pass
```

```snapshot
--- py39
with (  # outer comment
    CtxManager()
) as example:
    pass

with (
    (  # outer comment
        CtxManager()
    ) as example,
    (  # inner comment
        CtxManager2()
    ) as example2,
):
    pass
```

```py
with (  # outer comment
    CtxManager1(),
    CtxManager2(),
) as example:
    pass
```

```py
with (  # outer comment
    (  # inner comment
        CtxManager1()
    ),
    CtxManager2(),
) as example:
    pass
```

```py
with (test  # bar
      as  # foo
      (
          # test
          foo)):
    pass
```

```snapshot
--- py38
with (
    test  # bar
) as (  # foo
    # test
    foo
):
    pass

--- py39
with (
    test as (  # bar  # foo
        # test
        foo
    )
):
    pass
```

```py
with test as (
    # test
    foo):
    pass

with (test  # bar
      as  # foo
      (  # baz
          # test
          foo)):
    pass
```

```snapshot
--- py38
with test as (
    # test
    foo
):
    pass

with (
    test  # bar
) as (  # foo  # baz
    # test
    foo
):
    pass

--- py39
with (
    test as (
        # test
        foo
    )
):
    pass

with (
    test as (  # bar  # foo  # baz
        # test
        foo
    )
):
    pass
```

```py
with (a as b, c as d):
    pass

with (
    a as b,
    # foo
    c as d
):
    pass
```

```snapshot
with a as b, c as d:
    pass

with (
    a as b,
    # foo
    c as d,
):
    pass
```

```py
with (
    a as (  # foo
        b
    )
):
    pass
```

```snapshot
--- py38
with a as (  # foo
    b
):
    pass
```

## Aliases

```py
with (
    f(a, ) as b

):
    pass
```

```snapshot
with f(
    a,
) as b:
    pass
```

```py
with (x := 1) as d:
    pass

with (x[1, 2,] as d):
    pass
```

```snapshot
with (x := 1) as d:
    pass

with x[
    1,
    2,
] as d:
    pass
```

```py
with (f(a, ) as b, c as d):
    pass

with f(a, ) as b, c as d:
    pass
```

```snapshot
--- py38
with (
    f(
        a,
    ) as b,
    c as d,
):
    pass

with f(
    a,
) as b, c as d:
    pass

--- py39
with (
    f(
        a,
    ) as b,
    c as d,
):
    pass

with (
    f(
        a,
    ) as b,
    c as d,
):
    pass
```

```py
with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) as b:
    pass

with aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb as b:
    pass
```

```snapshot
--- py38
with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) as b:
    pass

with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) as b:
    pass

--- py39
with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) as b:
    pass

with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb as b
):
    pass
```

```py
with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) as b, c as d:
    pass

with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb as b, c as d):
    pass
```

```snapshot
--- py38
with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) as b, c as d:
    pass

with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb as b,
    c as d,
):
    pass

--- py39
with (
    (
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    ) as b,
    c as d,
):
    pass

with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb as b,
    c as d,
):
    pass
```

```py
with (
    (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb) as b, c as d):
    pass

with (foo() as bar, baz() as bop):
    pass
```

```snapshot
with (
    (
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    ) as b,
    c as d,
):
    pass

with foo() as bar, baz() as bop:
    pass
```

```py
if True:
    with (
        anyio.CancelScope(shield=True)
        if get_running_loop()
        else contextlib.nullcontext()
    ):
        pass
```

```py
if True:
    with (
        anyio.CancelScope(shield=True)
        and B and [aaaaaaaa, bbbbbbbbbbbbb, cccccccccc, dddddddddddd, eeeeeeeeeeeee]
    ):
        pass
```

```snapshot
if True:
    with (
        anyio.CancelScope(shield=True)
        and B
        and [aaaaaaaa, bbbbbbbbbbbbb, cccccccccc, dddddddddddd, eeeeeeeeeeeee]
    ):
        pass
```

```py
if True:
    with anyio.CancelScope(shield=True) if get_running_loop() else contextlib.nullcontext():
        pass
```

```snapshot
if True:
    with (
        anyio.CancelScope(shield=True)
        if get_running_loop()
        else contextlib.nullcontext()
    ):
        pass
```

```py
if True:
    with anyio.CancelScope(shield=True) if get_running_loop() else contextlib.nullcontext() as c:
        pass

with Child(aaaaaaaaa, bbbbbbbbbbbbbbb, cccccc), Document(aaaaa, bbbbbbbbbb, ddddddddddddd):
    pass
```

```snapshot
--- py38
if True:
    with (
        anyio.CancelScope(shield=True)
        if get_running_loop()
        else contextlib.nullcontext()
    ) as c:
        pass

with Child(aaaaaaaaa, bbbbbbbbbbbbbbb, cccccc), Document(
    aaaaa, bbbbbbbbbb, ddddddddddddd
):
    pass

--- py39
if True:
    with (
        anyio.CancelScope(shield=True)
        if get_running_loop()
        else contextlib.nullcontext() as c
    ):
        pass

with (
    Child(aaaaaaaaa, bbbbbbbbbbbbbbb, cccccc),
    Document(aaaaa, bbbbbbbbbb, ddddddddddddd),
):
    pass
```

## A single context manager

Regression test for [#10267](https://github.com/astral-sh/ruff/issues/10267).

```py
with (
    open(
        "/etc/hosts"  # This is an incredibly long comment that has been replaced for sanitization
    )
):
    pass
```

```snapshot
with open(
    "/etc/hosts"  # This is an incredibly long comment that has been replaced for sanitization
):
    pass
```

```py
with aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb:
    pass

with aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb as b:
    pass
```

```snapshot
--- py38
with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass

with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) as b:
    pass

--- py39
with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass

with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb as b
):
    pass
```

```py
if True:
    with anyio.CancelScope(shield=True) if get_running_loop() else contextlib.nullcontext() as b:
        pass
```

```snapshot
--- py38
if True:
    with (
        anyio.CancelScope(shield=True)
        if get_running_loop()
        else contextlib.nullcontext()
    ) as b:
        pass

--- py39
if True:
    with (
        anyio.CancelScope(shield=True)
        if get_running_loop()
        else contextlib.nullcontext() as b
    ):
        pass
```

## Tuple context managers

The extra parentheses in `with ((a, b)):` distinguish one tuple from the two context
managers in `with (a, b):`.

```py
with ((a, b)):
    pass
with (a, b):
    pass
with ((a,)):
    pass
with (((x := a), b)):
    pass
```

```snapshot
with ((a, b)):
    pass
with a, b:
    pass
with ((a,)):
    pass
with (((x := a), b)):
    pass
```

An alias, a starred element, an unparenthesized assignment expression or an empty
tuple makes the outer parentheses unnecessary.

```py
with ((a, b)) as pair:
    pass
with ((a, *b)):
    pass
with ((x := a, b)):
    pass
with (()):
    pass
```

```snapshot
with (a, b) as pair:
    pass
with (a, *b):
    pass
with (x := a, b):
    pass
with ():
    pass
```

## Comments inside calls

Regression test for [#14001](https://github.com/astral-sh/ruff/issues/14001).

```py
with (
    open(
        "some/path.txt",
        "rb",
    )
    if True
    else open("other/path.txt")
    # Bar
):
    pass
```

```py
with (  # trailing comment
    open(
        "some/path.txt",
        "rb",
    )
    if True
    else open("other/path.txt")
    # Bar
):
    pass
```

```py
with (
    (
        open(
            "some/path.txt",
            "rb",
        )
        if True
        else open("other/path.txt")
    )
    # Bar
):
    pass
```

```snapshot
with (
    open(
        "some/path.txt",
        "rb",
    )
    if True
    else open("other/path.txt")
    # Bar
):
    pass
```
