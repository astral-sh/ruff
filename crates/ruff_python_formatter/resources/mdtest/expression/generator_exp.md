# Generator expressions

A generator expression can share the parentheses of a call when it’s the only argument.
Passing `start=0` to `sum` means the generator needs its own pair.

```py
(a for b in c)

len(a for b in c)

sum((a for b in c), start=0)
```

We [preserve the extra pair](https://github.com/psf/black/issues/2943) around the generator
in the first call. In the second call, the parentheses belong to the element and the iterable.

```py
f((1 for _ in a))

f((1) for _ in (a))
```

```py {data-mdtest="snapshot"}
# --- preview
f((1 for _ in a))

f((1) for _ in a)
```

Both kinds can appear in the same call. In the call to `tuple`, only the conditional expression
has its own parentheses.

```py
f(((1) for _ in (a)))

bases = tuple(
     (base._meta.label_lower if hasattr(base, "_meta") else base)
     for base in flattened_bases
)
```

```py {data-mdtest="snapshot"}
# --- stable
f(((1) for _ in (a)))

bases = tuple(
    (base._meta.label_lower if hasattr(base, "_meta") else base)
    for base in flattened_bases
)

# --- preview
f(((1) for _ in a))

bases = tuple(
    (base._meta.label_lower if hasattr(base, "_meta") else base)
    for base in flattened_bases
)
```

The generator's own parentheses hold the leading and trailing comments. We retain them even
though the generator is the only argument to `len`.

```py
len(
    ( # leading
    a for b in c
     # trailing
    )
)
```

```py {data-mdtest="snapshot"}
len(
    (  # leading
        a
        for b in c
        # trailing
    )
)
```

Without the inner pair, the comments and the generator share the call's indentation. We can
split before `for` without adding parentheses.

```py
len(
    # leading
    a for b in c
    # trailing
)
```

```py {data-mdtest="snapshot"}
len(
    # leading
    a
    for b in c
    # trailing
)
```

The element, loop and filter together exceed the available width, so we break before both `for`
and `if`.

```py
a = (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    for f in bbbbbbbbbbbbbbb
    if f not in ccccccccccc
)
```

A trailing comma in the list forces the generator's element to expand. The `for` clause follows
the closing bracket.

```py
a = (
    [1, 2, 3,]
    for f in bbbbbbbbbbbbbbb
    if f not in ccccccccccc
)
```

```py {data-mdtest="snapshot"}
a = (
    [
        1,
        2,
        3,
    ]
    for f in bbbbbbbbbbbbbbb
    if f not in ccccccccccc
)
```

The long assignment target leaves too little room beside `=`. On the indented line the entire
generator fits without a break before either keyword.

```py
aaaaaaaaaaaaaaaaaaaaa = (
    o for o in self.registry.values if o.__class__ is not ModelAdmin
)
```

Regression test for [#7623](https://github.com/astral-sh/ruff/issues/7623).

```py
tuple(
    0  # comment
    for x in y
)
```

With an extra pair of parentheses we can distinguish a comment on the first element from one on
the opening parenthesis of the generator.

```py
tuple(
    (0  # comment
    for x in y)
)

tuple(
    (  # comment
        0 for x in y
    )
)
```

```py {data-mdtest="snapshot"}
tuple(
    (
        0  # comment
        for x in y
    )
)

tuple(
    (  # comment
        0 for x in y
    )
)
```
