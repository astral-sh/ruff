# Unpacking in comprehensions

```toml
target-version = "3.15"
```

Python 3.15 allows unpacking before the first `for` clause of a comprehension.

```py
[*x for x in y]

[
    *  # comment between * and x
    x
    for x in y
]
```

```py {data-mdtest="snapshot"}
# --- stable
[*x for x in y]

[
    # comment between * and x
    *x
    for x in y
]

# --- preview
[*x for x in y]

[
    # comment between * and x
    *x for x in y
]
```

Despite the long iterable name, the starred element and the loop fit together on one line. The
same syntax works inside a set comprehension.

```py
[
    *values
    for values in some_really_long_collection_name_that_should_force_wrapping
]

{*x for x in y}
```

```py {data-mdtest="snapshot"}
[*values for values in some_really_long_collection_name_that_should_force_wrapping]

{*x for x in y}
```

As in the list comprehension, we move the comment above the starred element so `*x` stays
together.

```py
{
    *  # comment between * and x
    x
    for x in y
}
```

```py {data-mdtest="snapshot"}
# --- stable
{
    # comment between * and x
    *x
    for x in y
}

# --- preview
{
    # comment between * and x
    *x for x in y
}
```

Unpacking a mapping takes two stars. Both spellings of the dictionary comprehension fit on a
single line.

```py
{**d for d in dicts}

{
    **d
    for d in dicts
}
```

```py {data-mdtest="snapshot"}
{**d for d in dicts}

{**d for d in dicts}
```

After a double star the comment stays beside `**`, leaving `d` on the next line.

```py
{
    **  # comment between ** and d
    d
    for d in dicts
}
```

Starred elements can also appear in generator expressions, including a generator passed directly
to a call.

```py
(*x for x in y)

f(*x for x in y)
```
