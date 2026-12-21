# Redundant parentheses

## Comparisons

Parentheses around names do not change a comparison. Parentheses around
another comparison prevent Python from treating it as part of a chain.

```py
assert (x) == (y) == (z)
assert (x == y) == (z)
assert (x) == (y == z)
assert (x) == ("a" "b")
assert ({1}) == ({2})
assert (x) == "a" "b"
assert x == (
    # expected
    (y)
)
```

```py {data-mdtest="snapshot"}
# --- stable
assert (x) == (y) == (z)
assert (x == y) == (z)
assert (x) == (y == z)
assert (x) == ("ab")
assert ({1}) == ({2})
assert (x) == "ab"
assert (
    x
    ==
    # expected
    (y)
)

# --- preview
assert x == y == z
assert (x == y) == z
assert x == (y == z)
assert x == "ab"
assert {1} == {2}
assert x == "ab"
assert x == (
    # expected
    y
)
```

## Line breaks in comparisons

In preview we break before `==` when the comparison is too long. The set can expand inside
its braces, so `value not in {` stays together.

```toml
line-width = 36
```

```py
if (lookup(key)) == (expected_value_for_key):
    pass
if (value) not in ({
    key,
    fallback,
}):
    pass
```

```py {data-mdtest="snapshot"}
# --- stable
if (lookup(key)) == (
    expected_value_for_key
):
    pass
if (value) not in (
    {
        key,
        fallback,
    }
):
    pass

# --- preview
if (
    lookup(key)
    == expected_value_for_key
):
    pass
if value not in {
    key,
    fallback,
}:
    pass
```

## Unpacking

Remove parentheses around individual targets while preserving the structure
of nested tuples. A parenthesized annotation target has different semantics
from a bare name.

```py
(record.x), ((y), [*(rest), (z)]) = data
((only),) = data
(annotated): int = 1
```

```py {data-mdtest="snapshot"}
# --- preview
record.x, (y, [*rest, z]) = data
(only,) = data
(annotated): int = 1
```

## Subscripts

The brackets can replace the outer parentheses in a tuple index. A nested
tuple still needs its own parentheses, as does a `yield` expression.

```py
def lookup(data):
    return data[((1, 2), 3)], data[(yield 1)]
```

```py {data-mdtest="snapshot"}
# --- preview
def lookup(data):
    return data[(1, 2), 3], data[(yield 1)]
```

## Generators

Only a call can use a generator without its own parentheses. The base list
of a class requires them even for a single base.

```py
f((base for base in bases))


class C((base for base in bases)):
    pass
```

```py {data-mdtest="snapshot"}
# --- preview
f(base for base in bases)


class C((base for base in bases)):
    pass
```

Keep both opening parentheses when each has its own comment.

```py
f(  # call
    (  # generator
        x for x in items
    )
)
```

## Comments between nested parentheses

Keep the outer parentheses around a binary operand when they contain a comment.

```py
items = default or (
    ((f(x,) for x in values))  # Fallback
)
(
    # First choice
    ([1])
) or other
assert x == (
    # Expected
    ([y])
)
```

```py {data-mdtest="snapshot"}
# --- stable
items = (
    default
    or (
        (
            f(
                x,
            )
            for x in values
        )
    )  # Fallback
)
# First choice
([1]) or other
assert (
    x
    ==
    # Expected
    ([y])
)

# --- preview
items = default or (
    (
        f(
            x,
        )
        for x in values
    )  # Fallback
)
(
    # First choice
    [1]
) or other
assert x == (
    # Expected
    [y]
)
```

## Lists

A list or list comprehension already has brackets. Keep the parentheses when a
comment needs them.

```py
f(([item for item in items]))
with ([context,]  # Keep inside the parentheses.
) as first, lock as second:
    pass
f((
    # Keep this comment inside the argument.
    [1, 2]
))
(
    # Keep this comment with the list.
    [1, 2]
).append(3)
```

```py {data-mdtest="snapshot"}
# --- stable
f(([item for item in items]))
with (
    (
        [
            context,
        ]  # Keep inside the parentheses.
    ) as first,
    lock as second,
):
    pass
f(
    (
        # Keep this comment inside the argument.
        [1, 2]
    )
)
(
    # Keep this comment with the list.
    [1, 2]
).append(3)

# --- preview
f([item for item in items])
with (
    (
        [
            context,
        ]  # Keep inside the parentheses.
    ) as first,
    lock as second,
):
    pass
f(
    (
        # Keep this comment inside the argument.
        [1, 2]
    )
)
(
    # Keep this comment with the list.
    [1, 2]
).append(3)
```
