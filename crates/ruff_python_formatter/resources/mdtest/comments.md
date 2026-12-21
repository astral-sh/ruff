# Comment prefixes

Ruff normally inserts a space after the hash mark.

```py
#ordinary comment
```

```py {data-mdtest="snapshot"}
# ordinary comment
```

Tooling can depend on the character immediately following `#`. Ruff preserves these
prefixes verbatim.

```py
#! shebang-style comments are left as-is
#: Sphinx-style comments are left as-is
#' pweave-style comments are left as-is
#| Quarto cell options are left as-is
```

# Comment before a parenthesized assignment value

The comment on the first lambda parameter moves to the end of the line. When Ruff
wraps the value in parentheses, it must keep both the value and the next statement.

```py
x: (lambda a,  # This comment makes the flat assignment one character too long.
           b: []) = 42
after = 1
```

```py {data-mdtest="snapshot"}
x: lambda a, b: [] = (  # This comment makes the flat assignment one character too long.
    42
)
after = 1
```

# Format suppression inside brackets

In preview, an unmatched `# fmt: off` before the first item in a collection suppresses
formatting through the closing bracket. Formatting resumes for the next argument.

```py
process(
    [
        # fmt: off
        'a',  'b',
        'c',  'd',
    ],  # rows
    label = 'data',
)
```

```py {data-mdtest="snapshot"}
# --- stable
process(
    [
        # fmt: off
        "a",
        "b",
        "c",
        "d",
    ],  # rows
    label="data",
)

# --- preview
process(
    [
        # fmt: off
        'a',  'b',
        'c',  'd',
    ],  # rows
    label="data",
)
```

A `# fmt: on` inside a nested call does not end suppression in the outer call.

```py
result  =  outer(
    # fmt: off
    inner(
        # fmt: on
        'a',  'b'
    ),  'c'
)
```

```py {data-mdtest="snapshot"}
# --- stable
result = outer(
    # fmt: off
    inner(
        # fmt: on
        "a",
        "b",
    ),
    "c",
)

# --- preview
result = outer(
    # fmt: off
    inner(
        # fmt: on
        'a',  'b'
    ),  'c'
)
```

A matching `# fmt: on` in the same list leaves both items subject to formatting.

```py
values = [
    # fmt: off
    'a',
    # fmt: on
    'b',
]
```

```py {data-mdtest="snapshot"}
values = [
    # fmt: off
    "a",
    # fmt: on
    "b",
]
```

The same rule applies to imports and subscript indices.

```py
from pkg import (
    # fmt: off
    a,   b
)
x  =  data[
    # fmt: off
    'a'  +  'b'
]
```

```py {data-mdtest="snapshot"}
# --- stable
from pkg import (
    # fmt: off
    a,
    b,
)

x = data[
    # fmt: off
    "a" + "b"
]

# --- preview
from pkg import (
    # fmt: off
    a,   b
)

x = data[
    # fmt: off
    'a'  +  'b'
]
```

A generator passed to a call keeps its own parentheses when they delimit the
suppressed region.

```py
consume((
    # fmt: off
    x  for x in items
))
```

```py {data-mdtest="snapshot"}
# --- stable
consume(
    (
        # fmt: off
        x
        for x in items
    )
)

# --- preview
consume(
    (
    # fmt: off
    x  for x in items
)
)
```
