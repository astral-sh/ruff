# Attribute access

When the expression before the dot spans multiple lines, parentheses can be necessary to keep
the attribute access attached to it.

## Simple attributes

Python normalizes `𝓪.𝓫.𝓬` to `a.b.c` when parsing it. We keep the original spelling of both
the name and its attributes.

```py
from argparse import Namespace

a = Namespace()

𝓪.𝓫.𝓬
```

A comment on its own line separates `a` from `.b`. A second `#` on the line with `.b` is still
part of the same trailing comment.

```py
(
    a
    # comment
    .b  # trailing comment
)

(
    a
    # comment
    .b  # trailing dot comment  # trailing identifier comment
)

(
    a
    # comment
    .b  # trailing identifier comment
)
```

A comment immediately after the dot forces `b` onto another line. We preserve the intervening
comment too.

```py
(
    a
    # comment
    .  # trailing dot comment
    # in between
    b  # trailing identifier comment
)
```

Without comments we leave even a very long chain of plain attributes on one line.

```py
a.aaaaaaaaaaaaaaaaaaaaa.lllllllllllllllllllllllllllloooooooooong.chaaaaaaaaaaaaaaaaaaaaaaiiiiiiiiiiiiiiiiiiiiiiinnnnnnnn.ooooooooooooooooooooooooofffffffff.aaaaaaaaaattr
```

## Parentheses around the receiver

The comments around the dot between `b` and `c` force the chain onto several lines. Without
the enclosing parentheses, the assignment would end after `a.b`, leaving the next dot at the
start of an invalid statement.

```py
x10 = (
    a
    .b
    # comment 1
    .  # comment 2
    # comment 3
    c
    .d
)
```

```py {data-mdtest="snapshot"}
x10 = (
    a.b
    # comment 1
    .  # comment 2
    # comment 3
    c.d
)
```

Here `.d` is outside the parentheses. The comment between `.b` and the next dot only requires
parentheses around the receiver of `.d`.

```py
x11 = (
    a
    .b
    # comment 1
    .  # comment 2
    # comment 3
    c
    ).d
```

```py {data-mdtest="snapshot"}
x11 = (
    a.b
    # comment 1
    .  # comment 2
    # comment 3
    c
).d
```

With parentheses around both the receiver and the entire chain, we can drop the outer pair and
put `.d` next to the closing parenthesis.

```py
x12 = (
    (
    a
    .b
    # comment 1
    .  # comment 2
    # comment 3
    c
    )
    .d
)
```

```py {data-mdtest="snapshot"}
x12 = (
    a.b
    # comment 1
    .  # comment 2
    # comment 3
    c
).d
```

We can put `a.b` on one line unless a comment on its own line separates the name from the dot. A
comment above `a` still leaves room to join `a` and `.b`.

```py
x20 = (
    a
    .b
)
x21 = (
    # leading name own line
    a  # trailing name end-of-line
    .b
)
x22 = (
    a
    # outermost leading own line
    .b # outermost trailing end-of-line
)
```

```py {data-mdtest="snapshot"}
x20 = a.b
x21 = (
    # leading name own line
    a.b  # trailing name end-of-line
)
x22 = (
    a
    # outermost leading own line
    .b  # outermost trailing end-of-line
)
```

A comment before the dot keeps `.b` together. A comment just after the dot keeps `a.` together
and pushes `b` onto the next line.

```py
x31 = (
    a
    # own line between nodes 1
    .b
)
x321 = (
    a
    . # end-of-line dot comment
    b
)
x322 = (
    a
    . # end-of-line dot comment 2
    b
    .c
)
```

```py {data-mdtest="snapshot"}
x31 = (
    a
    # own line between nodes 1
    .b
)
x321 = (
    a.  # end-of-line dot comment
    b
)
x322 = (
    a.  # end-of-line dot comment 2
    b.c
)
```

The comment can also occupy its own line after the dot. With a string literal as the receiver
the comment here comes before the dot instead.

```py
x331 = (
    a.
    # own line between nodes 3
    b
)
x332 = (
    ""
    # own line between nodes
    .find
)
```

We can remove the parentheses around the entire access. In `(a + a).b` we still need the inner
pair to access the attribute of the sum.

```py
x8 = (
    (a + a)
    .b
)

x51 = (
    a.b.c
)
x52 = a.askjdfahdlskjflsajfadhsaf.akjdsf.aksjdlfadhaljsashdfljaf.askjdflhasfdlashdlfaskjfd.asdkjfksahdfkjafs
x53 = (
    a.askjdfahdlskjflsajfadhsaf.akjdsf.aksjdlfadhaljsashdfljaf.askjdflhasfdlashdlfaskjfd.asdkjfksahdfkjafs
)
```

```py {data-mdtest="snapshot"}
x8 = (a + a).b

x51 = a.b.c
x52 = a.askjdfahdlskjflsajfadhsaf.akjdsf.aksjdlfadhaljsashdfljaf.askjdflhasfdlashdlfaskjfd.asdkjfksahdfkjafs
x53 = a.askjdfahdlskjflsajfadhsaf.akjdsf.aksjdlfadhaljsashdfljaf.askjdflhasfdlashdlfaskjfd.asdkjfksahdfkjafs
```

The comment introduces the whole attribute access, so the parentheses around `a.b` stay.

```py
x6 = (
    # Check assumption with enclosing nodes
    a.b
)
```

## Comments and parentheses

Regression test for [#6181](https://github.com/astral-sh/ruff/issues/6181).

```py
(#
()).a

(
    (
        a # trailing end-of-line
        # trailing own-line
    ) # dangling before dot end-of-line
    .b # trailing end-of-line
)
```

```py {data-mdtest="snapshot"}
(  #
    ()
).a

(
    (
        a  # trailing end-of-line
        # trailing own-line
    )  # dangling before dot end-of-line
    .b  # trailing end-of-line
)
```

We can put `(a)` on one line. The comment between the closing parenthesis and the dot stays
outside that pair.

```py
(
    (
        a
    )
            # dangling before dot own-line
    .b
)
```

```py {data-mdtest="snapshot"}
(
    (a)
    # dangling before dot own-line
    .b
)
```

Regression test for [#7370](https://github.com/astral-sh/ruff/issues/7370).

```py
result = (
    f(111111111111111111111111111111111111111111111111111111111111111111111111111111111)
    + 1
).bit_length()
```

Regression test for [#16151](https://github.com/astral-sh/ruff/issues/16151).

```py
result = (
   (await query_the_thing(mypy_doesnt_understand))  # type: ignore[x]
   .foo()
   .bar()
)
```

```py {data-mdtest="snapshot"}
result = (
    (await query_the_thing(mypy_doesnt_understand))  # type: ignore[x]
    .foo()
    .bar()
)
```

The closing parenthesis has its own trailing comment. Both that comment and the one before the
dot need to stay outside the parentheses around `a`.

```py
(
    (
        a # trailing end-of-line
        # trailing own-line
    ) # trailing closing parentheses
    # dangling before dot
    .b # trailing end-of-line
)
```

```py {data-mdtest="snapshot"}
(
    (
        a  # trailing end-of-line
        # trailing own-line
    )  # trailing closing parentheses
    # dangling before dot
    .b  # trailing end-of-line
)
```

The comment after `(something)` forces a line break before the dot. Dropping the outer
parentheses would leave `.first_method` at the start of a new statement
([#19350](https://github.com/astral-sh/ruff/issues/19350)).

```py
variable = (
    (something)  # a comment
    .first_method("some string")
)
```

When the receiver is a bare name, the comment can move to the call's opening parenthesis. With a
parenthesized receiver in the condition below it stays beside `(something)`.

```py
variable = (
    something # a commentdddddddddddddddddddddddddddddd
    .first_method("some string")
)

if (
    (something)  # a commentdddddddddddddddddddddddddddddd
    .first_method("some string")
): pass
```

```py {data-mdtest="snapshot"}
variable = something.first_method(  # a commentdddddddddddddddddddddddddddddd
    "some string"
)

if (
    (something)  # a commentdddddddddddddddddddddddddddddd
    .first_method("some string")
):
    pass
```

Move the comment inside the receiver's parentheses and we can put the dot just after `)`. In the
condition, the second comment still needs the outer parentheses.

```py
variable = (
    (something # a comment
    ).first_method("some string")
)

if (
    (something # a comment
    ).first_method("some string") # second comment
): pass
```

```py {data-mdtest="snapshot"}
variable = (
    something  # a comment
).first_method("some string")

if (
    (
        something  # a comment
    ).first_method("some string")  # second comment
):
    pass
```

Here both pairs of parentheses have comments. The comments before and after the dot stay inside
the outer pair, while `# 7` stays outside.

```py
variable = ( # 1
    # 2
    (something)  # 3
    # 4
    .first_method("some string") # 5
    # 6
) # 7
```

```py {data-mdtest="snapshot"}
variable = (  # 1
    # 2
    (something)  # 3
    # 4
    .first_method("some string")  # 5
    # 6
)  # 7
```

A comment on its own line inside the receiver can stay there when we drop the parentheses around
the condition.

```py
if (
    (something
    # trailing own line on value
    )
    .first_method("some string")
): ...
```

```py {data-mdtest="snapshot"}
if (
    something
    # trailing own line on value
).first_method("some string"):
    ...
```

Adding `# 2` after the receiver forces the dot onto the next line again. We need both pairs of
parentheses.

```py
variable = (
    (something
    # 1
    )  # 2
    .first_method("some string")
)

```

```py {data-mdtest="snapshot"}
variable = (
    (
        something
        # 1
    )  # 2
    .first_method("some string")
)
```
