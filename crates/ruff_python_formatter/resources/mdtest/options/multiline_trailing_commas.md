# Multiline trailing commas

Ruff enables this internal option in preview when `skip-magic-trailing-comma` and COM812
are both enabled. The formatter adds a comma when the closing delimiter moves to its own
line, even if the items share a line.

```toml
magic-trailing-comma = "ignore"
multiline-trailing-commas = true
preview = "enabled"
line-width = 20
```

## Argument layout

The entire call fits in 98 columns. Its indented arguments need 68 columns without the
comma and 69 with it. Both inputs produce the same layout.

```toml
magic-trailing-comma = "ignore"
multiline-trailing-commas = true
preview = "enabled"

[[case]]
name = "98"
line-width = 98

[[case]]
name = "97"
line-width = 97

[[case]]
name = "88"
line-width = 88

[[case]]
name = "69"
line-width = 69

[[case]]
name = "68"
line-width = 68

[[case]]
name = "67"
line-width = 67
```

```py
result = some_long_function_name(first_argument, second_argument, third_argument, fourth_argument)
result = some_long_function_name(
    first_argument,
    second_argument,
    third_argument,
    fourth_argument,
)
```

```py {data-mdtest="snapshot"}
# --- 98
result = some_long_function_name(first_argument, second_argument, third_argument, fourth_argument)
result = some_long_function_name(first_argument, second_argument, third_argument, fourth_argument)

# --- 97, 88, 69
result = some_long_function_name(
    first_argument, second_argument, third_argument, fourth_argument,
)
result = some_long_function_name(
    first_argument, second_argument, third_argument, fourth_argument,
)

# --- 68, 67
result = some_long_function_name(
    first_argument,
    second_argument,
    third_argument,
    fourth_argument,
)
result = some_long_function_name(
    first_argument,
    second_argument,
    third_argument,
    fourth_argument,
)
```

## Keyword and unpacked arguments

```py
client.send(body=req.data)
client.send(*req.payloads)
client.send(**req.headers)
client.send(*args, **kwargs)
```

```py {data-mdtest="snapshot"}
client.send(
    body=req.data,
)
client.send(
    *req.payloads,
)
client.send(
    **req.headers,
)
client.send(
    *args, **kwargs,
)
```

## Nested calls

The outer comma takes up the last column at width 24. At width 23 it forces the inner
call to wrap too.

```toml
magic-trailing-comma = "ignore"
multiline-trailing-commas = true
preview = "enabled"

[[case]]
name = "24"
line-width = 24

[[case]]
name = "23"
line-width = 23
```

```py
send(fetch(user_id, key))
```

```py {data-mdtest="snapshot"}
# --- 24
send(
    fetch(user_id, key),
)

# --- 23
send(
    fetch(
        user_id, key,
    ),
)
```

## Adjacent closing delimiters

Hugging keeps the closing parenthesis next to the argument, even when the outer call breaks.

```py
outer(
    send([
        first,
        second,
        third,
    ]),
    other,
)
outer(
    send("""first
second"""),
    other,
)
```

## Comments

An opening comment prevents hugging. A trailing comment follows the comma.

```py
send(  # Batch
    [first, second, third]
)
send(
    data  # Raw
)
```

```py {data-mdtest="snapshot"}
send(  # Batch
    [
        first,
        second,
        third,
    ],
)
send(
    data,  # Raw
)
```

A comment can also separate the callable from the opening parenthesis.

```py
status = (
    send
    # Raw bytes
    (payload).status_code
)
```

```py {data-mdtest="snapshot"}
status = (
    send
    # Raw bytes
    (
        payload,
    ).status_code
)
```

## Parameters and return annotations

```py
def fetch(key) -> str:
    pass
```

```py {data-mdtest="snapshot"}
def fetch(
    key,
) -> str:
    pass
```

```py
def lookup(key, index) -> dict[Key, Value]:
    pass
```

```py {data-mdtest="snapshot"}
def lookup(
    key, index,
) -> dict[
    Key, Value,
]:
    pass
```

## Parameter separators

The comma after the last parameter fits exactly at 26 columns.

```toml
magic-trailing-comma = "ignore"
multiline-trailing-commas = true
preview = "enabled"

[[case]]
name = "26"
line-width = 26

[[case]]
name = "25"
line-width = 25
```

```py
def fetch_document(self, /, *, raw=False) -> Response:
    pass
```

```py {data-mdtest="snapshot"}
# --- 26
def fetch_document(
    self, /, *, raw=False,
) -> Response:
    pass

# --- 25
def fetch_document(
    self,
    /,
    *,
    raw=False,
) -> Response:
    pass
```

## Decorators and class bases

```toml
magic-trailing-comma = "ignore"
multiline-trailing-commas = true
preview = "enabled"
line-width = 32
```

```py
@register("invoice", cached=True)
class Handler(Base, metaclass=Meta):
    def read(self, /, *, raw=False) -> bytes:
        pass

    def info(self, /) -> Metadata:
        pass
```

```py {data-mdtest="snapshot"}
@register(
    "invoice", cached=True,
)
class Handler(
    Base, metaclass=Meta,
):
    def read(
        self, /, *, raw=False,
    ) -> bytes:
        pass

    def info(
        self, /,
    ) -> Metadata:
        pass
```

## Single-element collections and type parameters

```py
names = [user.username]
send([user.full_name])
emails = {user.email}
data = {"id": user.id}
type Table[Column] = list[Column]
```

```py {data-mdtest="snapshot"}
names = [
    user.username,
]
send([
    user.full_name,
])
emails = {
    user.email,
}
data = {
    "id": user.id,
}
type Table[
    Column,
] = list[Column]
```

## Patterns

```py
match value:
    case Point(x, y=y):
        pass
    case Point(x_coord):
        pass
    case [coordinate]:
        pass
    case {"x": x_coord}:
        pass
    case (only,):
        pass
```

```py {data-mdtest="snapshot"}
match value:
    case Point(
        x, y=y,
    ):
        pass
    case Point(
        x_coord,
    ):
        pass
    case [
        coordinate,
    ]:
        pass
    case {
        "x": x_coord,
    }:
        pass
    case (only,):
        pass
```

## Subscripts

A comma can turn a scalar key into a tuple, even when the subscript follows a literal.

```py
item = rows[
    column_id
]
item = rows[
    column_id,
]
item = rows[
    *columns
]
item = rows[
    column:stop
]
item = rows[
    (row, col)
]
item = 1234[
    column_id
]
```

## Multiple indices

```toml
magic-trailing-comma = "ignore"
multiline-trailing-commas = true
preview = "enabled"

[[case]]
name = "33"
line-width = 33

[[case]]
name = "32"
line-width = 32
```

```py
current = documents[row_index:stop, column_index]
```

```py {data-mdtest="snapshot"}
# --- 33
current = documents[
    row_index:stop, column_index,
]

# --- 32
current = documents[
    row_index:stop,
    column_index,
]
```

## Generators and comprehensions

Only the parenthesized generator can take a trailing comma.

```py
total = sum((n for n in xs))
total = sum(
    n for n in xs
)
```

```py {data-mdtest="snapshot"}
total = sum(
    (n for n in xs),
)
total = sum(
    n for n in xs
)
```

```py
total = sum(
    n
    for n in numbers
)
items = [
    row
    for row in rows
    if row.active
]
ids = {
    row.id
    for row in rows
    if row.active
}
by_id = {
    row.id: row
    for row in rows
    if row.active
}
```

## Parenthesized yield expressions

When the parentheses around `yield` break, a bare tuple needs a trailing comma. The comma
fits exactly after `*y` at 20 columns. After `*ys` it forces the tuple to wrap.

```py
def batches():
    (
        # First batch
        yield x, *y
    )
    return (yield x, *ys)
```

```py {data-mdtest="snapshot"}
def batches():
    (
        # First batch
        yield x, *y,
    )
    return (
        yield (
            x,
            *ys,
        )
    )
```

The tuple can also have its own parentheses, either added for a comment or present in
the source. A comma after `yield (x, y)` would turn the pair into a nested tuple.

```py
def points():
    yield x, y
    (yield x, y,)
    (yield  # Origin
        0, 0)
    return (yield (x, y))
```

```py {data-mdtest="snapshot"}
def points():
    yield x, y
    (yield x, y)
    (
        yield (  # Origin
            0,
            0,
        )
    )
    return (
        yield (x, y)
    )
```

## Other expressions

```toml
magic-trailing-comma = "ignore"
multiline-trailing-commas = true
preview = "enabled"
line-width = 40
```

### Indivisible argument

The comma can exceed the line width when the last argument has no break point.

```py
wrapped = fetch(very_long_identifier_that_fills_line)
```

```py {data-mdtest="snapshot"}
wrapped = fetch(
    very_long_identifier_that_fills_line,
)
```

### Interpolations

The comma goes after the string. Expressions inside f-strings and t-strings keep their
usual formatting.

```py
message = f"{
    get_document(  # Inside
        document_id
    )
}"
render(
    t"{
        get_document(  # Inside
            document_id
        )
    }",
)
```

### Empty calls, context managers, deletion targets and lambdas

```py
send(
    # No arguments.
)
with (
    database_session as current_session
):
    pass
with (  # Only one manager.
    file_manager as file
):
    pass
del (  # Only one target.
    something
)
transform = lambda x,: x
```
