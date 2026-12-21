# List comprehensions

The trailing comma in `[1,]` forces us to expand the iterable and break before `for`. In the last
comprehension, stable moves all four comments after `e`. In preview, the first three follow `in`
and `e` keeps its own comment on the next line.

```py
[i for i in []]

[i for i in [1,]]

[
    a  # a
    for # for
    c  # c
    in  # in
    e  # e
]
```

```py {data-mdtest="snapshot"}
# --- stable
[i for i in []]

[
    i
    for i in [
        1,
    ]
]

[
    a  # a
    for c in e  # for  # c  # in  # e
]

# --- preview
[i for i in []]

[
    i
    for i in [
        1,
    ]
]

[
    a  # a
    for c in  # for  # c  # in
    e  # e
]
```

A comment above each keyword keeps it on a separate line from the preceding expression. We
preserve the comments on both filters in source order.

```py
[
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
]
```

```py {data-mdtest="snapshot"}
[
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
]
```

We break the element before `+`, the target inside its nested list and the first filter before
`<`. The iterable is a single name that still exceeds the line limit.

```py
[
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
]
```

```py {data-mdtest="snapshot"}
[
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
]
```

Regression test for [#5911](https://github.com/astral-sh/ruff/issues/5911).

```py
selected_choices = [
    str(v) for v in value if str(v) not in self.choices.field.empty_values
]

selected_choices = [
    str(v)
    for vvvvvvvvvvvvvvvvvvvvvvv in value if str(v) not in self.choices.field.empty_values
]
```

```py {data-mdtest="snapshot"}
selected_choices = [
    str(v) for v in value if str(v) not in self.choices.field.empty_values
]

selected_choices = [
    str(v)
    for vvvvvvvvvvvvvvvvvvvvvvv in value
    if str(v) not in self.choices.field.empty_values
]
```

Whether the tuple supplies the iterable or the element, splitting between its items leaves the
sum on one line. The last comprehension needs breaks only before `for` and `if`.

```py
[i for i in (aaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, ccccccccccccccccccccc)]
[(aaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, ccccccccccccccccccccc) for i in b]

a = [
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    for f in bbbbbbbbbbbbbbb
    if f not in ccccccccccc
]
```

```py {data-mdtest="snapshot"}
[
    i
    for i in (
        aaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        ccccccccccccccccccccc,
    )
]
[
    (
        aaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        ccccccccccccccccccccc,
    )
    for i in b
]

a = [
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    for f in bbbbbbbbbbbbbbb
    if f not in ccccccccccc
]
```

A trailing comma expands the list used as the element. The loop and filter start below its
closing bracket.

```py
a = [
    [1, 2, 3,]
    for f in bbbbbbbbbbbbbbb
    if f not in ccccccccccc
]
```

```py {data-mdtest="snapshot"}
a = [
    [
        1,
        2,
        3,
    ]
    for f in bbbbbbbbbbbbbbb
    if f not in ccccccccccc
]
```

Indenting the first comprehension leaves room for the loop and filter together. The second needs
a line for each clause, including the filter with the assignment expression.

```py
aaaaaaaaaaaaaaaaaaaaa = [
    o for o in self.registry.values if o.__class__ is not ModelAdmin
]

[
    task
    for head_name in head_nodes
    if (task := self.get_task_by_name(head_name))
    if not None
]
```

A call with a trailing comma can force a line break in either the element or the iterable. In
both cases we also give the `if` clause its own line.

```py
[
    f(x, y,)
    for head_name in head_nodes if head_name
]

[
    f(x, y)
    for head_name in f(x, y,) if head_name
]
```

```py {data-mdtest="snapshot"}
[
    f(
        x,
        y,
    )
    for head_name in head_nodes
    if head_name
]

[
    f(x, y)
    for head_name in f(
        x,
        y,
    )
    if head_name
]
```

The comma after `y` expands the target and pushes `if` onto a new line. In the second
comprehension, stable joins `in` and `b` on one line with both comments. In preview we wrap
`b + c` in parentheses so the comments stay on separate lines.

```py
[
    x
    for (x, y,) in z if head_name
]

[
     1 for components in  # pylint: disable=undefined-loop-variable
     b +  # integer 1 may only have decimal 01-09
     c  # negative decimal
]
```

```py {data-mdtest="snapshot"}
# --- stable
[
    x
    for (
        x,
        y,
    ) in z
    if head_name
]

[
    1
    for components in b  # pylint: disable=undefined-loop-variable  # integer 1 may only have decimal 01-09
    + c  # negative decimal
]

# --- preview
[
    x
    for (
        x,
        y,
    ) in z
    if head_name
]

[
    1
    for components in  # pylint: disable=undefined-loop-variable
    (
        b  # integer 1 may only have decimal 01-09
        + c
    )  # negative decimal
]
```

A single name can keep its parentheses on either side of `in` in stable mode. In preview we
remove the parentheses around the iterable and keep those around the target.

```py
[x for (x) in y]
[x for x in (y)]
```

```py {data-mdtest="snapshot"}
# --- preview
[x for (x) in y]
[x for x in y]
```

Leading comments can force us to keep parentheses around the target, the iterable and the
condition independently.

```py
y = [
    a
    for (
        # comment
        a
    ) in (
        # comment
        x
    )
    if (
        # asdasd
        "askldaklsdnmklasmdlkasmdlkasmdlkasmdasd"
        != "as,mdnaskldmlkasdmlaksdmlkasdlkasdm"
        and "zxcm,.nzxclm,zxnckmnzxckmnzxczxc" != "zxcasdasdlmnasdlknaslkdnmlaskdm"
    )
    if (
        # comment
        x
    )
]
```

A comment before the opening parenthesis stays on its own line outside it. Moving `# outside` up
next to `if` would make it an end-of-line comment. On a second pass it could move again, this
time after `(condition)` ([#32000](https://github.com/astral-sh/ruff/pull/32000)).

```py
[
    x
    for x in
    # outside
    (
        # inside
        items
    )
    if
    # outside
    (condition)
]
```

Here the target has comments on both sides of its opening parenthesis. Only the inner comment
belongs inside the parentheses.

```py
[
    x
    for
    # outside
    (  # inside
        x
    ) in items
]
```

A comment can also come between `for` and an unpacking target. The names and `in x` still fit
together.

```py
y = [
    a
    for
        # comment
        a, b
     in x
    if  True
]
```

```py {data-mdtest="snapshot"}
y = [
    a
    for
    # comment
    a, b in x
    if True
]
```

A comment inside the target's parentheses forces a break before `a`. We put the names on
separate lines and keep `in x` beside the closing parenthesis.

```py
y = [
    a
    for (
        # comment
        a, b
    )
    in x
    if  True
]
```

```py {data-mdtest="snapshot"}
y = [
    a
    for (
        # comment
        a,
        b,
    ) in x
    if True
]
```

Comments between keywords and their expressions stay at the indentation of the comprehension.
The first filter can break before `and` and still keep each comparison together.

```py
y = [
    a
    for
        # comment
        a
    in
        # comment
        x
    if
        # asdasd
        "askldaklsdnmklasmdlkasmdlkasmdlkasmdasd"
        != "as,mdnaskldmlkasdmlaksdmlkasdlkasdm"
        and "zxcm,.nzxclm,zxnckmnzxckmnzxczxc" != "zxcasdasdlmnasdlknaslkdnmlaskdm"
    if
        # comment
        x
]
```

```py {data-mdtest="snapshot"}
y = [
    a
    for
    # comment
    a in
    # comment
    x
    if
    # asdasd
    "askldaklsdnmklasmdlkasmdlkasmdlkasmdasd" != "as,mdnaskldmlkasdmlaksdmlkasdlkasdm"
    and "zxcm,.nzxclm,zxnckmnzxckmnzxczxc" != "zxcasdasdlmnasdlknaslkdnmlaskdm"
    if
    # comment
    x
]
```
