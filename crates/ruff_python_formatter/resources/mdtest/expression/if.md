# Conditional expressions

A conditional expression can break before `if` and `else` when the surrounding syntax permits
it.

```py
a1 = 1 if True else 2

a2 = "this is a very long text that will make the group break to check that parentheses are added" if True else 2
```

```py {data-mdtest="snapshot"}
a1 = 1 if True else 2

a2 = (
    "this is a very long text that will make the group break to check that parentheses are added"
    if True
    else 2
)
```

Each branch and the condition have both a leading and a trailing comment. We normalize the
spacing before the trailing comments without moving them.

```py
b1 = (
    # We return "a" ...
    "a" # that's our True value
    # ... if this condition matches ...
    if True # that's our test
    # ... otherwise we return "b"
    else "b" # that's our False value
)
```

```py {data-mdtest="snapshot"}
b1 = (
    # We return "a" ...
    "a"  # that's our True value
    # ... if this condition matches ...
    if True  # that's our test
    # ... otherwise we return "b"
    else "b"  # that's our False value
)
```

Comments immediately after `if` and `else` move above those keywords so each keyword can share a
line with its expression.

```py
c1 = (
    "a" # 1
    if # 2
    True # 3
    else # 4
    "b" # 5
)
```

```py {data-mdtest="snapshot"}
c1 = (
    "a"  # 1
    # 2
    if True  # 3
    # 4
    else "b"  # 5
)
```

When comments surround the keywords, we collect them above the corresponding clause in source
order. The comments after `True` and `"b"` stay on their lines.

```py
c2 = (
    "a" # 1
    # 2
    if # 3
    # 4
    True # 5
    # 6
    else # 7
    # 8
    "b" # 9
)
```

```py {data-mdtest="snapshot"}
c2 = (
    "a"  # 1
    # 2
    # 3
    # 4
    if True  # 5
    # 6
    # 7
    # 8
    else "b"  # 9
)
```

Each operand has its own parentheses. We still move the comments before `if` and `else`, outside
those parentheses.

```py
d1 = [
    ("a") if # 1
    ("b") else # 2
    ("c")
]
```

```py {data-mdtest="snapshot"}
d1 = [
    ("a")
    # 1
    if ("b")
    # 2
    else ("c")
]
```

In a chain of conditional expressions, each comment stays beside the condition it describes.

```py
e1 = (
    a
    if True # 1
    else b
    if False # 2
    else c
)
```

```py {data-mdtest="snapshot"}
e1 = (
    a
    if True  # 1
    else b
    if False  # 2
    else c
)
```

The second conditional supplies the first one's `else` branch. Without explicit parentheses,
both `if` clauses line up at the same indentation.

```py
def something():
    clone._iterable_class = (
        NamedValuesListIterable
        if named
        else FlatValuesListIterable
        if flat
        else ValuesListIterable
    )
```

Here the nested conditional supplies the value for `if flat`. It fits on one line, but we still
need the inner parentheses to preserve the grouping.

```py
def something():
    clone._iterable_class = (
        (NamedValuesListIterable
        if named
        else FlatValuesListIterable)
        if flat
        else ValuesListIterable
    )
```

```py {data-mdtest="snapshot"}
def something():
    clone._iterable_class = (
        (NamedValuesListIterable if named else FlatValuesListIterable)
        if flat
        else ValuesListIterable
    )
```

Explicit parentheses around the `else` branch let the inner conditional fit on one line even
though the outer conditional expands.

```py
def something():
    clone._iterable_class = (
        NamedValuesListIterable
        if named
        else (FlatValuesListIterable
        if flat
        else ValuesListIterable)
    )
```

```py {data-mdtest="snapshot"}
def something():
    clone._iterable_class = (
        NamedValuesListIterable
        if named
        else (FlatValuesListIterable if flat else ValuesListIterable)
    )
```

A trailing comma expands the call to `FlatValuesListIterable`. The following `if flat` still
lines up with `if named`.

```py
def something():
    clone._iterable_class = (
        NamedValuesListIterable
        if named
        else FlatValuesListIterable(1,)
        if flat
        else ValuesListIterable
    )
```

```py {data-mdtest="snapshot"}
def something():
    clone._iterable_class = (
        NamedValuesListIterable
        if named
        else FlatValuesListIterable(
            1,
        )
        if flat
        else ValuesListIterable
    )
```

The sum needs a line per term. The parentheses around the entire conditional already allow those
breaks, so each `+` lines up with `else`.

```py
def something():
    clone._iterable_class = (
        NamedValuesListIterable
        if named
        else FlatValuesListIterable + FlatValuesListIterable + FlatValuesListIterable + FlatValuesListIterable
        if flat
        else ValuesListIterable
    )
```

```py {data-mdtest="snapshot"}
def something():
    clone._iterable_class = (
        NamedValuesListIterable
        if named
        else FlatValuesListIterable
        + FlatValuesListIterable
        + FlatValuesListIterable
        + FlatValuesListIterable
        if flat
        else ValuesListIterable
    )
```

With parentheses around the nested conditional, the sum and `if flat` both move one level deeper
than `if named`.

```py
def something():
    clone._iterable_class = (
        NamedValuesListIterable
        if named
        else (FlatValuesListIterable + FlatValuesListIterable + FlatValuesListIterable + FlatValuesListIterable
        if flat
        else ValuesListIterable)
    )
```

```py {data-mdtest="snapshot"}
def something():
    clone._iterable_class = (
        NamedValuesListIterable
        if named
        else (
            FlatValuesListIterable
            + FlatValuesListIterable
            + FlatValuesListIterable
            + FlatValuesListIterable
            if flat
            else ValuesListIterable
        )
    )
```
