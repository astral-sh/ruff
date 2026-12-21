# Context managers

```toml
[[case]]
name = "py38"
target-version = "3.8"

[[case]]
name = "py39"
target-version = "3.9"
```

When targeting Python 3.8 we leave the first long `with` header on one line and preserve the
parentheses already present in the third. On Python 3.9 we can wrap both lists of context
managers.

## Blank lines after trailing comments

Both targets preserve the blank lines after the indented comments, including the two blank lines
after the third `with` block.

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

```py {data-mdtest="snapshot"}
# --- py38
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

# --- py39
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

We put parentheses around `b` to keep the comment above it. The comments after `a` and `as` move
beside the opening parenthesis and both comments after `b` follow the comma.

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

```py {data-mdtest="snapshot"}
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

With a single item we can still put the comments after `a` and `as` together. We put the long
target on its own line and its trailing comment after the closing parenthesis.

```py
with (
        a  # a
        as  # as
        # own line
        bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb  # b
): pass
```

```py {data-mdtest="snapshot"}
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

```py {data-mdtest="snapshot"}
with (
    a,
):  # magic trailing comma
    pass


with a:  # should remove brackets
    pass
```

Python 3.8 needs the alias outside the parentheses around the sum. On Python 3.9 the parentheses
can enclose the entire item, including `as c`.

```py
with aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb as c:
    pass
```

```py {data-mdtest="snapshot"}
# --- py38
with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) as c:
    pass

# --- py39
with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb as c
):
    pass
```

The generator expression and the tuple containing `*b` both need their parentheses. A bare
generator expression or a starred item on its own would be invalid here.

```py
with (name_2 for name_0 in name_4):
    pass
with (a, *b):
    pass
```

## Parentheses around context managers

The leading comment keeps the parentheses in place. Their original position determines whether
`as b` sits inside the pair or follows the closing parenthesis.

```py
with (
    # leading comment
    a) as b: pass

with (
    # leading comment
    a as b
): pass
```

```py {data-mdtest="snapshot"}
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

A comment below the whole item keeps the outer parentheses on both versions. With the comment
just above `b`, only Python 3.9 keeps both pairs.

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

```py {data-mdtest="snapshot"}
# --- py38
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

# --- py39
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

Moving the comment below `b` leaves the choice of parentheses unchanged.

```py
with (
    a as (
        b
        # trailing comment
    )
): pass
```

```py {data-mdtest="snapshot"}
# --- py38
with a as (
    b
    # trailing comment
):
    pass

# --- py39
with (
    a as (
        b
        # trailing comment
    )
):
    pass
```

On Python 3.8 we keep both comments with `a` and put `as b` after the closing parenthesis. On
Python 3.9 we can move `as b` up before the comments.

```py
with (
    a # trailing same line comment
    # trailing own line comment
    as b
): pass
```

```py {data-mdtest="snapshot"}
# --- py38
with (
    a  # trailing same line comment
    # trailing own line comment
) as b:
    pass

# --- py39
with (
    a as b  # trailing same line comment
    # trailing own line comment
):
    pass
```

When the input already has parentheses around `a`, the comments stay inside that pair. A comment
after `as` gives the target its own pair too.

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

```py {data-mdtest="snapshot"}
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

With no alias, a leading comment inside the parentheses is enough to keep the context expression
on a separate line.

```py
with (
    # comment
    a
):
    pass
```

A comment after the expression can be on the same line or on a line of its own. Both forms keep
the parentheses.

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

A leading comment can also introduce an item that binds a name with `as`.

```py
with (
    # comment
    a as b
):
    pass
```

Here the comment follows the bound name. We keep it inside the parentheses in either position.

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

With the list of context managers already parenthesized, we can break before each `+` in the
second item. The alias stays beside the last term.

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

On Python 3.9 we can wrap the whole list of context managers and break before the arithmetic
operators in the second item.

```py
with [
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    "bbbbbbbbbb",
    "cccccccccccccccccccccccccccccccccccccccccc",
    dddddddddddddddddddddddddddddddd,
] as example1, aaaaaaaaaaaaaaaaaaaaaaaaaa * bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb * cccccccccccccccccccccccccccc + ddddddddddddddddd as example2, CtxManager222222222222222() as example2:
    pass
```

```py {data-mdtest="snapshot"}
# --- py39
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

The comment after the opening parenthesis introduces the whole list. Each call fits on a line
with its alias.

```py
with (  # comment
    CtxManager1() as example1,
    CtxManager2() as example2,
    CtxManager3() as example3,
):
    pass
```

The outer comment belongs to the list of context managers. The inner comment keeps the
parentheses around the first call, before `as example1`.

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

When `as` follows the closing parenthesis, the enclosed comment belongs to just that context
expression. Each item can have its own such comment.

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

```py {data-mdtest="snapshot"}
# --- py39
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

Here `as example` follows the closing parenthesis. The comma separates tuple elements inside one
context expression.

```py
with (  # outer comment
    CtxManager1(),
    CtxManager2(),
) as example:
    pass
```

The tuple is a single context expression, so `as example` applies to the whole tuple. The first
element has its own parentheses to hold the inner comment.

```py
with (  # outer comment
    (  # inner comment
        CtxManager1()
    ),
    CtxManager2(),
) as example:
    pass
```

The comments on either side of `as` have to survive both layouts. Python 3.8 requires `as` to
stay outside the parentheses around the context expression.

```py
with (test  # bar
      as  # foo
      (
          # test
          foo)):
    pass
```

```py {data-mdtest="snapshot"}
# --- py38
with (
    test  # bar
) as (  # foo
    # test
    foo
):
    pass

# --- py39
with (
    test as (  # bar  # foo
        # test
        foo
    )
):
    pass
```

The parentheses around the target keep the line break after `as` legal. Moving `# test` outside
them could leave a line ending in a bare `as`
([#6621](https://github.com/astral-sh/ruff/issues/6621)).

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

```py {data-mdtest="snapshot"}
# --- py38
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

# --- py39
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

Parentheses around two short items are optional. An intervening comment keeps the list expanded.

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

```py {data-mdtest="snapshot"}
with a as b, c as d:
    pass

with (
    a as b,
    # foo
    c as d,
):
    pass
```

Here the comment belongs to the opening parenthesis of the target. On Python 3.8 we drop the
outer pair, while on Python 3.9 we keep the existing layout.

```py
with (
    a as (  # foo
        b
    )
):
    pass
```

```py {data-mdtest="snapshot"}
# --- py38
with a as (  # foo
    b
):
    pass
```

## Aliases

The trailing comma belongs to the call's argument list. We can expand that list, drop the
surrounding parentheses and put `as b` after the call.

```py
with (
    f(a, ) as b

):
    pass
```

```py {data-mdtest="snapshot"}
with f(
    a,
) as b:
    pass
```

The assignment expression needs its parentheses. The subscript can break inside its own
brackets, so the outer parentheses around the second item can go.

```py
with (x := 1) as d:
    pass

with (x[1, 2,] as d):
    pass
```

```py {data-mdtest="snapshot"}
with (x := 1) as d:
    pass

with x[
    1,
    2,
] as d:
    pass
```

A trailing comma makes the call to `f` expand. On Python 3.8 we preserve an existing pair of
parentheses around the items, but only introduce a new pair on Python 3.9.

```py
with (f(a, ) as b, c as d):
    pass

with f(a, ) as b, c as d:
    pass
```

```py {data-mdtest="snapshot"}
# --- py38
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

# --- py39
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

On Python 3.9 the placement of the original parentheses matters. If they enclose only the sum we
keep `as b` outside. Otherwise we can include the alias when we wrap the whole item.

```py
with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) as b:
    pass

with aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb as b:
    pass
```

```py {data-mdtest="snapshot"}
# --- py38
with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) as b:
    pass

with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) as b:
    pass

# --- py39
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

With a second context manager, Python 3.9 lets us wrap the entire list and keep the parentheses
around the sum. If only the list was parenthesized to begin with, we break before `+` on both
versions.

```py
with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) as b, c as d:
    pass

with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb as b, c as d):
    pass
```

```py {data-mdtest="snapshot"}
# --- py38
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

# --- py39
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

With both pairs already present, the sum fits on one indented line inside the inner pair. The
outer pair lets us put the two context managers on separate lines. Two short calls with aliases
fit together without it.

```py
with (
    (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb) as b, c as d):
    pass

with (foo() as bar, baz() as bop):
    pass
```

```py {data-mdtest="snapshot"}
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

A single conditional expression can span three lines inside the parentheses, with `if` and
`else` each starting a line.

```py
if True:
    with (
        anyio.CancelScope(shield=True)
        if get_running_loop()
        else contextlib.nullcontext()
    ):
        pass
```

For a chain of boolean expressions, we break before both `and` operators even though the list
itself fits on one line.

```py
if True:
    with (
        anyio.CancelScope(shield=True)
        and B and [aaaaaaaa, bbbbbbbbbbbbb, cccccccccc, dddddddddddd, eeeeeeeeeeeee]
    ):
        pass
```

```py {data-mdtest="snapshot"}
if True:
    with (
        anyio.CancelScope(shield=True)
        and B
        and [aaaaaaaa, bbbbbbbbbbbbb, cccccccccc, dddddddddddd, eeeeeeeeeeeee]
    ):
        pass
```

Starting with the conditional on one long line gives the same layout. We add the parentheses
needed to break before `if` and `else`.

```py
if True:
    with anyio.CancelScope(shield=True) if get_running_loop() else contextlib.nullcontext():
        pass
```

```py {data-mdtest="snapshot"}
if True:
    with (
        anyio.CancelScope(shield=True)
        if get_running_loop()
        else contextlib.nullcontext()
    ):
        pass
```

Python 3.9 lets us include `as c` inside the parentheses and put `Child` and `Document` on
separate lines. On Python 3.8 we keep the alias outside and break inside the second call.

```py
if True:
    with anyio.CancelScope(shield=True) if get_running_loop() else contextlib.nullcontext() as c:
        pass

with Child(aaaaaaaaa, bbbbbbbbbbbbbbb, cccccc), Document(aaaaa, bbbbbbbbbb, ddddddddddddd):
    pass
```

```py {data-mdtest="snapshot"}
# --- py38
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

# --- py39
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

The call to `open` can break inside its own parentheses. We drop the outer pair, which used to
reappear on the second formatting pass
([#10267](https://github.com/astral-sh/ruff/issues/10267)).

```py
with (
    open(
        "/etc/hosts"  # This is an incredibly long comment that has been replaced for sanitization
    )
):
    pass
```

```py {data-mdtest="snapshot"}
with open(
    "/etc/hosts"  # This is an incredibly long comment that has been replaced for sanitization
):
    pass
```

The sum fits on an indented line by itself. On Python 3.8 we can keep it together by leaving
`as b` outside. On Python 3.9 we bring the alias inside and break before `+`.

```py
with aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb:
    pass

with aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb as b:
    pass
```

```py {data-mdtest="snapshot"}
# --- py38
with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
):
    pass

with (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) as b:
    pass

# --- py39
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

We split the long conditional before `if` and `else` on both targets. With Python 3.9 the alias
fits after `nullcontext()` inside the parentheses. With Python 3.8 it follows the closing
parenthesis.

```py
if True:
    with anyio.CancelScope(shield=True) if get_running_loop() else contextlib.nullcontext() as b:
        pass
```

```py {data-mdtest="snapshot"}
# --- py38
if True:
    with (
        anyio.CancelScope(shield=True)
        if get_running_loop()
        else contextlib.nullcontext()
    ) as b:
        pass

# --- py39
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

```py {data-mdtest="snapshot"}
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

```py {data-mdtest="snapshot"}
with (a, b) as pair:
    pass
with (a, *b):
    pass
with (x := a, b):
    pass
with ():
    pass
```

## Trailing comments on a single context manager

The outer parentheses already enclose `# Bar`, so we don't need another pair around the
conditional expression ([#14001](https://github.com/astral-sh/ruff/issues/14001)).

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

A comment after the opening parenthesis can coexist with the comment below the conditional
expression.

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

We can drop the inner parentheses around the conditional expression and still keep the trailing
comment inside the outer pair.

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

```py {data-mdtest="snapshot"}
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
