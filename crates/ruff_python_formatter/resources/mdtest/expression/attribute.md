# Attribute access

When the expression before the dot spans multiple lines, parentheses can be necessary to keep
the attribute access attached to it.

## Simple attributes

```py
from argparse import Namespace

a = Namespace()

# Preserve the source spelling of identifiers that normalize to ASCII.
𝓪.𝓫.𝓬
```

```py
(
    a
    # comment
    .b  # trailing comment
)
```

```py
(
    a
    # comment
    .b  # trailing dot comment  # trailing identifier comment
)
```

```py
(
    a
    # comment
    .b  # trailing identifier comment
)
```

```py
(
    a
    # comment
    .  # trailing dot comment
    # in between
    b  # trailing identifier comment
)
```

```py
a.aaaaaaaaaaaaaaaaaaaaa.lllllllllllllllllllllllllllloooooooooong.chaaaaaaaaaaaaaaaaaaaaaaiiiiiiiiiiiiiiiiiiiiiiinnnnnnnn.ooooooooooooooooooooooooofffffffff.aaaaaaaaaattr
```

## Parentheses around the receiver

```py
# Test that we add parentheses around the outermost attribute access in an attribute
# chain if and only if we need them, that is if there are own line comments inside
# the chain.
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

```snapshot
# Test that we add parentheses around the outermost attribute access in an attribute
# chain if and only if we need them, that is if there are own line comments inside
# the chain.
x10 = (
    a.b
    # comment 1
    .  # comment 2
    # comment 3
    c.d
)
```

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

```snapshot
x11 = (
    a.b
    # comment 1
    .  # comment 2
    # comment 3
    c
).d
```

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

```snapshot
x12 = (
    a.b
    # comment 1
    .  # comment 2
    # comment 3
    c
).d
```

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

```snapshot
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

```snapshot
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

```snapshot
x8 = (a + a).b

x51 = a.b.c
x52 = a.askjdfahdlskjflsajfadhsaf.akjdsf.aksjdlfadhaljsashdfljaf.askjdflhasfdlashdlfaskjfd.asdkjfksahdfkjafs
x53 = a.askjdfahdlskjflsajfadhsaf.akjdsf.aksjdlfadhaljsashdfljaf.askjdflhasfdlashdlfaskjfd.asdkjfksahdfkjafs
```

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

```snapshot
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

```py
(
    (
        a
    )
            # dangling before dot own-line
    .b
)
```

```snapshot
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

```snapshot
result = (
    (await query_the_thing(mypy_doesnt_understand))  # type: ignore[x]
    .foo()
    .bar()
)
```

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

```snapshot
(
    (
        a  # trailing end-of-line
        # trailing own-line
    )  # trailing closing parentheses
    # dangling before dot
    .b  # trailing end-of-line
)
```

Regression test for [#19350](https://github.com/astral-sh/ruff/issues/19350).

```py
variable = (
    (something)  # a comment
    .first_method("some string")
)
```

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

```snapshot
variable = something.first_method(  # a commentdddddddddddddddddddddddddddddd
    "some string"
)

if (
    (something)  # a commentdddddddddddddddddddddddddddddd
    .first_method("some string")
):
    pass
```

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

```snapshot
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

```py
variable = ( # 1
    # 2
    (something)  # 3
    # 4
    .first_method("some string") # 5
    # 6
) # 7
```

```snapshot
variable = (  # 1
    # 2
    (something)  # 3
    # 4
    .first_method("some string")  # 5
    # 6
)  # 7
```

```py
if (
    (something
    # trailing own line on value
    )
    .first_method("some string")
): ...
```

```snapshot
if (
    something
    # trailing own line on value
).first_method("some string"):
    ...
```

```py
variable = (
    (something
    # 1
    )  # 2
    .first_method("some string")
)

```

```snapshot
variable = (
    (
        something
        # 1
    )  # 2
    .first_method("some string")
)
```
