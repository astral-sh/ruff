# Dictionary comprehensions

When the trailing comma forces `[1,]` to expand, we keep `i: i` together and put `for` on the
next line. A comment after the value also forces a break before `for`.

```py
{i: i for i in []}

{i: i for i in [1,]}

{
    a: a  # a
    for # for
    c  # c
    in  # in
    e  # e
}
```

```py {data-mdtest="snapshot"}
# --- stable
{i: i for i in []}

{
    i: i
    for i in [
        1,
    ]
}

{
    a: a  # a
    for c in e  # for  # c  # in  # e
}

# --- preview
{i: i for i in []}

{
    i: i
    for i in [
        1,
    ]
}

{
    a: a  # a
    for c in  # for  # c  # in
    e  # e
}
```

Each keyword can have an end-of-line comment as well as a comment immediately above it. We keep
the comments on the two `if` clauses distinct.

```py
{
    # above a
    a: a  # a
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
    a: a  # a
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

The key breaks before each `+` and the first filter before each `<`. The nested list gives us a
place to break the target. The iterable itself is one long name that still exceeds the limit.

```py
{
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb + [dddddddddddddddddd, eeeeeeeeeeeeeeeeeee]: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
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
    + [
        dddddddddddddddddd,
        eeeeeeeeeeeeeeeeeee,
    ]: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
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

The trailing comma belongs inside the nested list or tuple. We keep its closing delimiter
beside `in` without [adding a comma to the outer target](https://github.com/astral-sh/ruff/issues/5779#issuecomment-1637614763).

```py
{k: v for a, a, a, a, a, a, a, a, a, a, [a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a]  in this_is_a_very_long_variable_which_will_cause_a_trailing_comma_which_breaks_the_comprehension}
{k: v for a, a, a, a, a, a, a, a, a, a, (a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a, a,)  in this_is_a_very_long_variable_which_will_cause_a_trailing_comma_which_breaks_the_comprehension}
```

```py {data-mdtest="snapshot"}
{
    k: v
    for a, a, a, a, a, a, a, a, a, a, [
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
    ] in this_is_a_very_long_variable_which_will_cause_a_trailing_comma_which_breaks_the_comprehension
}
{
    k: v
    for a, a, a, a, a, a, a, a, a, a, (
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
    ) in this_is_a_very_long_variable_which_will_cause_a_trailing_comma_which_breaks_the_comprehension
}
```

Comments inside the nested tuple stay with its elements. The comment after the iterable stays
inside the braces, separate from the comments after the comprehension.

```py
# Leading
{  # Leading
    k: v  # Trailing
    for a, a, a, a, a, a, a, a, a, a, (  # Trailing
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,  # Trailing
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,
        a,  # Trailing
    ) in this_is_a_very_long_variable_which_will_cause_a_trailing_comma_which_breaks_the_comprehension  # Trailing
}  # Trailing
# Trailing
```

Regression test for [#5911](https://github.com/astral-sh/ruff/issues/5911).

```py
selected_choices = {
    k: str(v) for v in value if str(v) not in self.choices.field.empty_values
}

selected_choices = {
    k: str(v)
    for vvvvvvvvvvvvvvvvvvvvvvv in value if str(v) not in self.choices.field.empty_values
}
```

```py {data-mdtest="snapshot"}
selected_choices = {
    k: str(v) for v in value if str(v) not in self.choices.field.empty_values
}

selected_choices = {
    k: str(v)
    for vvvvvvvvvvvvvvvvvvvvvvv in value
    if str(v) not in self.choices.field.empty_values
}
```

The comment after the target's opening parenthesis keeps the pair in place. We put each name on
its own line and add a trailing comma before `) in z`.

```py
{
    k: v
    for (  # foo

    x, aaaayaaaayaaaayaaaayaaaayaaaayaaaayaaaayaaaayaaaayaaaayaaaayaaaayaaaay) in z
}
```

```py {data-mdtest="snapshot"}
{
    k: v
    for (  # foo
        x,
        aaaayaaaayaaaayaaaayaaaayaaaayaaaayaaaayaaaayaaaayaaaayaaaayaaaayaaaay,
    ) in z
}
```

The key and value fit together, but adding the loop and filter would exceed the line limit. We
give `for` and `if` a line each.

```py
a = {
    k: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    for f in bbbbbbbbbbbbbbb
    if f not in ccccccccccc
}
```

The trailing comma in the list forces the value to expand. The `for` clause starts below the
closing bracket.

```py
a = {
    k: [1, 2, 3,]
    for f in bbbbbbbbbbbbbbb
    if f not in ccccccccccc
}
```

```py {data-mdtest="snapshot"}
a = {
    k: [
        1,
        2,
        3,
    ]
    for f in bbbbbbbbbbbbbbb
    if f not in ccccccccccc
}
```

With a longer assignment target, breaking after the opening brace is enough. The key, value and
both clauses fit together on the indented line.

```py
aaaaaaaaaaaaaaaaaaaaa = {
    k: o for o in self.registry.values if o.__class__ is not ModelAdmin
}
```

A comment after the colon can separate the key from a list comprehension used as the value.

```py
query = {
    key:
    # queries => map(pluck("fragment")) => flatten()
    [
        clause
        for kf_pair in queries
        for clause in kf_pair["fragment"]
    ]
    for key, queries in self._filters.items()
}
```

```py {data-mdtest="snapshot"}
query = {
    key:
    # queries => map(pluck("fragment")) => flatten()
    [clause for kf_pair in queries for clause in kf_pair["fragment"]]
    for key, queries in self._filters.items()
}
```

A comment beside the colon leaves room for the inner list comprehension on one line. The outer
`for` clause follows on the next line.

```py
query = {
    key:  # queries => map(pluck("fragment")) => flatten()
    [
        clause
        for kf_pair in queries
        for clause in kf_pair["fragment"]
    ]
    for key, queries in self._filters.items()
}
```

```py {data-mdtest="snapshot"}
query = {
    key:  # queries => map(pluck("fragment")) => flatten()
    [clause for kf_pair in queries for clause in kf_pair["fragment"]]
    for key, queries in self._filters.items()
}
```

With parentheses around the value, we indent both the comment and the inner comprehension. The
outer loop lines up with the key.

```py
query = {
    key: (
    # queries => map(pluck("fragment")) => flatten()
    [
        clause
        for kf_pair in queries
        for clause in kf_pair["fragment"]
    ]
    )
    for key, queries in self._filters.items()
}
```

```py {data-mdtest="snapshot"}
query = {
    key: (
        # queries => map(pluck("fragment")) => flatten()
        [clause for kf_pair in queries for clause in kf_pair["fragment"]]
    )
    for key, queries in self._filters.items()
}
```

Moving the comment next to the opening parenthesis keeps it on the key's line, above the inner
comprehension.

```py
query = {
    key: (  # queries => map(pluck("fragment")) => flatten()
    [
        clause
        for kf_pair in queries
        for clause in kf_pair["fragment"]
    ]
    )
    for key, queries in self._filters.items()
}
```

```py {data-mdtest="snapshot"}
query = {
    key: (  # queries => map(pluck("fragment")) => flatten()
        [clause for kf_pair in queries for clause in kf_pair["fragment"]]
    )
    for key, queries in self._filters.items()
}
```

A comment inside the key's parentheses, whether on its own line or after `key`, leaves room for
the whole list comprehension beside the closing parenthesis.

```py
query = {
    (
        key
        # queries => map(pluck("fragment")) => flatten()
    ): [
        clause
        for kf_pair in queries
        for clause in kf_pair["fragment"]
    ]
    for key, queries in self._filters.items()
}

query = {
    (
        key # queries => map(pluck("fragment")) => flatten()
    ): [
        clause
        for kf_pair in queries
        for clause in kf_pair["fragment"]
    ]
    for key, queries in self._filters.items()
}
```

```py {data-mdtest="snapshot"}
query = {
    (
        key
        # queries => map(pluck("fragment")) => flatten()
    ): [clause for kf_pair in queries for clause in kf_pair["fragment"]]
    for key, queries in self._filters.items()
}

query = {
    (
        key  # queries => map(pluck("fragment")) => flatten()
    ): [clause for kf_pair in queries for clause in kf_pair["fragment"]]
    for key, queries in self._filters.items()
}
```
