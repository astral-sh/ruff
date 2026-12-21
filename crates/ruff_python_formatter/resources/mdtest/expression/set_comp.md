# Set comprehensions

The trailing comma in `[1,]` forces the list to expand. We put `for` below the element, even
though the whole set comprehension would otherwise fit on one line.

```py
{i for i in []}

{i for i in [1,]}

{
    a  # a
    for # for
    c  # c
    in  # in
    e  # e
}
```

```py {data-mdtest="snapshot"}
# --- stable
{i for i in []}

{
    i
    for i in [
        1,
    ]
}

{
    a  # a
    for c in e  # for  # c  # in  # e
}

# --- preview
{i for i in []}

{
    i
    for i in [
        1,
    ]
}

{
    a  # a
    for c in  # for  # c  # in
    e  # e
}
```

Even the two `if` keywords have their own leading and trailing comments. We preserve their order
and keep the comments on the conditions separate.

```py
{
    # above a
    a  # a
    # above for
    for # for
    # above c
    c  # c
    # above in
    in  # in
    # above e
    e  # e
    # above if
    if  # if
    # above f
    f  # f
    # above if2
    if  # if2
    # above g
    g  # g
}
```

```py {data-mdtest="snapshot"}
{
    # above a
    a  # a
    # above for
    for  # for
    # above c
    c  # c
    # above in
    in  # in
    # above e
    e  # e
    # above if
    if  # if
    # above f
    f  # f
    # above if2
    if  # if2
    # above g
    g  # g
}
```

The element breaks before each `+` and the comparison breaks before each `<`. Splitting inside
the nested list shortens the target, but the iterable is too long even on its own.

```py
{
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb + [dddddddddddddddddd, eeeeeeeeeeeeeeeeeee]
    for
    ccccccccccccccccccccccccccccccccccccccc,
    ddddddddddddddddddd, [eeeeeeeeeeeeeeeeeeeeee, fffffffffffffffffffffffff]
    in
    eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeffffffffffffffffffffffffggggggggggggggggggggghhhhhhhhhhhhhhothermoreeand_even_moreddddddddddddddddddddd
    if
    fffffffffffffffffffffffffffffffffffffffffff < gggggggggggggggggggggggggggggggggggggggggggggg < hhhhhhhhhhhhhhhhhhhhhhhhhh
    if
    gggggggggggggggggggggggggggggggggggggggggggg
}
```

```py {data-mdtest="snapshot"}
{
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    + [dddddddddddddddddd, eeeeeeeeeeeeeeeeeee]
    for ccccccccccccccccccccccccccccccccccccccc, ddddddddddddddddddd, [
        eeeeeeeeeeeeeeeeeeeeee,
        fffffffffffffffffffffffff,
    ] in eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeffffffffffffffffffffffffggggggggggggggggggggghhhhhhhhhhhhhhothermoreeand_even_moreddddddddddddddddddddd
    if fffffffffffffffffffffffffffffffffffffffffff
    < gggggggggggggggggggggggggggggggggggggggggggggg
    < hhhhhhhhhhhhhhhhhhhhhhhhhh
    if gggggggggggggggggggggggggggggggggggggggggggg
}
```

The first comprehension [fits on a line of its
own](https://github.com/astral-sh/ruff/issues/5911) inside the braces. With a longer target we
need to break before both `for` and `if`.

```py
selected_choices = {
    str(v) for v in value if str(v) not in self.choices.field.empty_values
}

selected_choices = {
    str(v)
    for vvvvvvvvvvvvvvvvvvvvvvv in value if str(v) not in self.choices.field.empty_values
}
```

```py {data-mdtest="snapshot"}
selected_choices = {
    str(v) for v in value if str(v) not in self.choices.field.empty_values
}

selected_choices = {
    str(v)
    for vvvvvvvvvvvvvvvvvvvvvvv in value
    if str(v) not in self.choices.field.empty_values
}
```
