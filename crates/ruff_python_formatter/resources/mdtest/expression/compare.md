# Comparisons

We separate the two parts of `not in` and `is not` with a space. A comparison can also have
comments on either side of the operator.

## Comparison operators

```py
a == b
a != b
a < b
a <= b
a > b
a >= b
a is b
a is not b
a in b
a not in b
```

A comment on its own line stays between `==` and `b`. An end-of-line comment after `==` moves up
beside `a`, leaving `== b` together.

```py
(a ==
  # comment
    b
)

(a == # comment
 b
 )
```

```py {data-mdtest="snapshot"}
# --- stable
(
    a
    ==
    # comment
    b
)

(
    a  # comment
    == b
)

# --- preview
(
    a ==
    # comment
    b
)

(
    a  # comment
    == b
)
```

A chain of comparisons can exceed the line limit when all the operands are names. A list in the
middle lets us break inside its brackets and keep the comparison operators beside them.

```py
a < b > c == d

aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa < bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb > ccccccccccccccccccccccccccccc == ddddddddddddddddddddd

aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa < [
    bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
    ff,
] < [ccccccccccccccccccccccccccccc, dddd] < ddddddddddddddddddddddddddddddddddddddddddd
```

A comparison of long tuples can break inside both tuples, keeping `) == (` on one line.

```py
return 1 == 2 and (
    name,
    description,
    self_default,
    self_selected,
    self_auto_generated,
    self_parameters,
    self_meta_data,
    self_schedule,
) == (
    name,
    description,
    othr_default,
    othr_selected,
    othr_auto_generated,
    othr_parameters,
    othr_meta_data,
    othr_schedule,
)
```

Parentheses around the whole comparison allow `==` to start a new line. Without them, the two
tuples have to meet on the same line.

```py
(name, description, self_default, self_selected, self_auto_generated, self_parameters, self_meta_data, self_schedule) == (name, description, other_default, othr_selected, othr_auto_generated, othr_parameters, othr_meta_data, othr_schedule)
((name, description, self_default, self_selected, self_auto_generated, self_parameters, self_meta_data, self_schedule) == (name, description, other_default, othr_selected, othr_auto_generated, othr_parameters, othr_meta_data, othr_schedule))
```

```py {data-mdtest="snapshot"}
(
    name,
    description,
    self_default,
    self_selected,
    self_auto_generated,
    self_parameters,
    self_meta_data,
    self_schedule,
) == (
    name,
    description,
    other_default,
    othr_selected,
    othr_auto_generated,
    othr_parameters,
    othr_meta_data,
    othr_schedule,
)
(
    (
        name,
        description,
        self_default,
        self_selected,
        self_auto_generated,
        self_parameters,
        self_meta_data,
        self_schedule,
    )
    == (
        name,
        description,
        other_default,
        othr_selected,
        othr_auto_generated,
        othr_parameters,
        othr_meta_data,
        othr_schedule,
    )
)
```

The parentheses enclose both the addition and the comparison. We break before `+` and `>=` at
the same indentation.

```py
[
    (
        a
        + [
            bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
        ]
        >= c
    )
]
```

Each call chain fits on its own line. We break before `==` inside the parentheses of the return
value.

```py
def f():
    return (
        unicodedata.normalize("NFKC", s1).casefold()
        == unicodedata.normalize("NFKC", s2).casefold()
    )
```

## Attribute access after a call

With a bare name on the left and `.id` after the call, we wrap the comparison. It takes 87
columns on the indented line.

```py
ct_match = (
    aaaaaaaaaaact_id == self.get_content_type(obj=rel_obj, using=instance._state.db).id
)
```

A set literal or a parenthesized name on the left lets us break inside the call on the right.
The `.id` stays with its closing parenthesis.

```py
ct_match = (
    {aaaaaaaaaaaaaaaa} == self.get_content_type(obj=rel_obj, using=instance._state.db).id
)

ct_match = (
    (aaaaaaaaaaaaaaaa) == self.get_content_type(obj=rel_obj, using=instance._state.db).id
)
```

```py {data-mdtest="snapshot"}
ct_match = {aaaaaaaaaaaaaaaa} == self.get_content_type(
    obj=rel_obj, using=instance._state.db
).id

ct_match = (aaaaaaaaaaaaaaaa) == self.get_content_type(
    obj=rel_obj, using=instance._state.db
).id
```

With no `.id` after the call we can split the arguments even when the left operand is a bare
name.

```py
ct_match = aaaaaaaaaaact_id == self.get_content_type(
    obj=rel_obj, using=instance._state.db
)
```

## Subscripts after a call

Replacing `.id` with `[id]` takes the indented line to exactly 88 columns. The comparison still
fits.

```py
ct_match = (
    aaaaaaaaaaact_id == self.get_content_type(obj=rel_obj, using=instance._state.db)[id]
)
```

The same layout works with a subscript. We keep `[id]` immediately after the call.

```py
ct_match = (
    {aaaaaaaaaaaaaaaa} == self.get_content_type(obj=rel_obj, using=instance._state.db)[id]
)

ct_match = (
    (aaaaaaaaaaaaaaaa) == self.get_content_type(obj=rel_obj, using=instance._state.db)[id]
)
```

```py {data-mdtest="snapshot"}
ct_match = {aaaaaaaaaaaaaaaa} == self.get_content_type(
    obj=rel_obj, using=instance._state.db
)[id]

ct_match = (aaaaaaaaaaaaaaaa) == self.get_content_type(
    obj=rel_obj, using=instance._state.db
)[id]
```

## Attribute access after a subscript

The comparison with a subscript followed by `.id` takes 89 columns on the indented line. We
break before `==` and keep `.id` beside the closing bracket.

```py
ct_match = (
    aaaaaaaaaaact_id == self.get_content_type[obj, rel_obj, using, instance._state.db].id
)
```

```py {data-mdtest="snapshot"}
ct_match = (
    aaaaaaaaaaact_id
    == self.get_content_type[obj, rel_obj, using, instance._state.db].id
)
```

As with a call, enclosing the left operand lets us break inside the subscript on the right. The
`.id` stays beside the closing bracket.

```py
ct_match = (
    {aaaaaaaaaaaaaaaa} == self.get_content_type[obj, rel_obj, using, instance._state.db].id
)

ct_match = (
    (aaaaaaaaaaaaaaaa) == self.get_content_type[obj, rel_obj, using, instance._state.db].id
)
```

```py {data-mdtest="snapshot"}
ct_match = {aaaaaaaaaaaaaaaa} == self.get_content_type[
    obj, rel_obj, using, instance._state.db
].id

ct_match = (aaaaaaaaaaaaaaaa) == self.get_content_type[
    obj, rel_obj, using, instance._state.db
].id
```

## Keeping a comparison operator with its left operand

In preview, a single comparison can break inside the right operand even when the left
operand contains arithmetic or the right operand ends in an empty call.

```py
check(x + 1 in [1, 2,])
check(x in data[1, 2,])
check(x in f(1, 2,).keys())
```

```py {data-mdtest="snapshot"}
# --- stable
check(
    x + 1
    in [
        1,
        2,
    ]
)
check(
    x
    in data[
        1,
        2,
    ]
)
check(
    x
    in f(
        1,
        2,
    ).keys()
)

# --- preview
check(
    x + 1 in [
        1,
        2,
    ]
)
check(
    x in data[
        1,
        2,
    ]
)
check(
    x in f(
        1,
        2,
    ).keys()
)
```

In preview, `context().status` stays beside `in`. If the call expands, we break before `in`.

```py
check(context().status in {"new", "open",})
check(context(user,).status in {"new", "open",})
```

```py {data-mdtest="snapshot"}
# --- stable
check(
    context().status
    in {
        "new",
        "open",
    }
)
check(
    context(
        user,
    ).status
    in {
        "new",
        "open",
    }
)

# --- preview
check(
    context().status in {
        "new",
        "open",
    }
)
check(
    context(
        user,
    ).status
    in {
        "new",
        "open",
    }
)
```

We break before both operators in a chain, even when adjacent string literals at either
end of the chain get their own group.

```py
check(lo < f(1, 2,) < "a" "b")
check("a" "b" < x + y < f(1, 2,))
```

```py {data-mdtest="snapshot"}
check(
    lo
    < f(
        1,
        2,
    )
    < "a"
    "b"
)
check(
    "a"
    "b"
    < x + y
    < f(
        1,
        2,
    )
)
```

## Comments

Comments after `>` move back to the preceding operand. The comment above `3` leaves the first
`>` on its own line, while the second can share a line with `5`.

```py
c = (
    1 > # 1
    # 2
    3 # 3
    > # 4
    5 # 5
    # 6
)
```

```py {data-mdtest="snapshot"}
c = (
    1  # 1
    >
    # 2
    3  # 3  # 4
    > 5  # 5
    # 6
)
```

## Implicit concatenation and comments

The two strings are too long to join. The membership test still fits beside the second literal.

```py
assert (
    "One or more packages has an associated PGP signature; these will "
    "be silently ignored by the index"
    in caplog.messages
)
```

```py {data-mdtest="snapshot"}
assert (
    "One or more packages has an associated PGP signature; these will "
    "be silently ignored by the index" in caplog.messages
)
```

Here the adjacent strings form part of the middle operand of a chained comparison. We split
between the strings and keep the comparisons on the first and last lines.

```py
(
    b < c > d <
    f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
    "cccccccccccccccccccccccccc"
    % aaaaaaaaaaaa
    > x
)
```

```py {data-mdtest="snapshot"}
(
    b < c > d < f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
    "cccccccccccccccccccccccccc" % aaaaaaaaaaaa > x
)
```

A comment can introduce the whole product or just the strings being multiplied. We leave it
after the operator that precedes those strings.

```py
c = (a >
     # test leading binary comment
     "a" "b" * b
     )

c = (a *
     # test leading comment
     "a" "b" > b
     )
```

```py {data-mdtest="snapshot"}
c = (
    a >
    # test leading binary comment
    "a"
    "b" * b
)

c = (
    a *
    # test leading comment
    "a"
    "b" > b
)
```

A comment after `>` moves up next to `a`. A comment after the last string stays there and forces
the multiplication onto the next line.

```py
c = (a
     > # test trailing comment
     "a" "b" * b
     )

c = (a
     >
     "a" "b" # test trailing comment
     * b
     )
```

```py {data-mdtest="snapshot"}
c = (
    a  # test trailing comment
    > "a"
    "b" * b
)

c = (
    a > "a"
    "b"  # test trailing comment
     * b
)
```

Replacing `*` with `+` still leaves the comment with the last string. We break before the
addition.

```py
c = (a
     >
     "a" "b" # test trailing binary comment
     + b
     )
```

```py {data-mdtest="snapshot"}
c = (
    a > "a"
    "b"  # test trailing binary comment
     + b
)
```

The comment immediately precedes the adjacent strings. We keep it below `>` or `*` and split
between the literals, leaving the rest of the expression beside the second one.

```py
c = (a >
     # test leading binary comment
     "a" "b" * b
     )

c = (a *
     # test leading comment
     "a" "b" > b
     )

```

```py {data-mdtest="snapshot"}
c = (
    a >
    # test leading binary comment
    "a"
    "b" * b
)

c = (
    a *
    # test leading comment
    "a"
    "b" > b
)
```
