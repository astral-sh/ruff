# Dictionary displays

We put the colon next to the key. The comment on the key follows the colon, and the comment on
the colon moves above the value. In `**b`, we move `# middle` above the unpacking so that `**`
stays next to `b`.

```py
# before
{  # open
 key# key
 : # colon
 value# value
} # close
# after


{**d}

{**a, #  leading
** # middle
b # trailing
}
```

```py {data-mdtest="snapshot"}
# before
{  # open
    key:  # key
    # colon
    value  # value
}  # close
# after


{**d}

{
    **a,  #  leading
    # middle
    **b,  # trailing
}
```

When `**b` is the only entry, we still move the intervening comment above it. An existing
leading comment stays first.

```py
{
** # middle with single item
b
}

{
    # before
    ** # between
    b,
}
```

```py {data-mdtest="snapshot"}
{
    # middle with single item
    **b
}

{
    # before
    # between
    **b,
}
```

We move the first comma before the comment on `**a`. The next two comments both introduce `**b`.

```py
{
    **a # comment before preceding node's comma
 ,
    # before
    ** # between
    b,
}
```

```py {data-mdtest="snapshot"}
{
    **a,  # comment before preceding node's comma
    # before
    # between
    **b,
}
```

A trailing comma makes even a single key-value pair expand. Empty braces stay together.

```py
{}

{1:2,}

{1:2,
 3:4,}
```

```py {data-mdtest="snapshot"}
{}

{
    1: 2,
}

{
    1: 2,
    3: 4,
}
```

Long keys force the first dictionary to expand. In `mapping` each arithmetic expression fits
beside its key, including the parentheses around the division.

```py
{asdfsadfalsdkjfhalsdkjfhalskdjfhlaksjdfhlaskjdfhlaskjdfhlaksdjfh: 1, adsfadsflasdflasdfasdfasdasdf: 2}

mapping = {
    A: 0.25 * (10.0 / 12),
    B: 0.1 * (10.0 / 12),
    C: 0.1 * (10.0 / 12),
    D: 0.1 * (10.0 / 12),
}
```

```py {data-mdtest="snapshot"}
{
    asdfsadfalsdkjfhalsdkjfhalskdjfhlaksjdfhlaskjdfhlaskjdfhlaksdjfh: 1,
    adsfadsflasdflasdfasdfasdasdf: 2,
}

mapping = {
    A: 0.25 * (10.0 / 12),
    B: 0.1 * (10.0 / 12),
    C: 0.1 * (10.0 / 12),
    D: 0.1 * (10.0 / 12),
}
```

The closing parenthesis belongs to the first value. The comment after the comma stays above
the next key, outside those parentheses. This
[example from Firefox](https://github.com/bolucat/Firefox/blob/636a717ef025c16434997dc89e42351ef740ee6b/testing/marionette/client/marionette_driver/geckoinstance.py#L109)
used to cause a panic.

```py
a = {
    1: (2),
    # comment
    3: True,
}
```

An empty dictionary has no key or value to attach the comment to. We keep it on the line with
the opening brace.

```py
x={  # dangling end of line comment
}
```

```py {data-mdtest="snapshot"}
x = {  # dangling end of line comment
}
```

A comment after the colon can share the key's line or occupy its own. Either way, we put the
entire list comprehension on the line below the comment.

```py
query = {
    "must":
    # queries => map(pluck("fragment")) => flatten()
    [
        clause
        for kf_pair in queries
        for clause in kf_pair["fragment"]
    ],
}

query = {
    "must":  # queries => map(pluck("fragment")) => flatten()
    [
        clause
        for kf_pair in queries
        for clause in kf_pair["fragment"]
    ],
}
```

```py {data-mdtest="snapshot"}
query = {
    "must":
    # queries => map(pluck("fragment")) => flatten()
    [clause for kf_pair in queries for clause in kf_pair["fragment"]],
}

query = {
    "must":  # queries => map(pluck("fragment")) => flatten()
    [clause for kf_pair in queries for clause in kf_pair["fragment"]],
}
```

Parenthesizing the value puts the comment and the list comprehension one indentation level
deeper than the key.

```py
query = {
    "must": (
    # queries => map(pluck("fragment")) => flatten()
    [
        clause
        for kf_pair in queries
        for clause in kf_pair["fragment"]
    ]
    )
}
```

```py {data-mdtest="snapshot"}
query = {
    "must": (
        # queries => map(pluck("fragment")) => flatten()
        [clause for kf_pair in queries for clause in kf_pair["fragment"]]
    )
}
```

An end-of-line comment inside the value's parentheses stays beside the opening parenthesis.

```py
query = {
    "must": ( # queries => map(pluck("fragment")) => flatten()
    [
        clause
        for kf_pair in queries
        for clause in kf_pair["fragment"]
    ]
    )
}
```

```py {data-mdtest="snapshot"}
query = {
    "must": (  # queries => map(pluck("fragment")) => flatten()
        [clause for kf_pair in queries for clause in kf_pair["fragment"]]
    )
}
```

A comment inside the key's parentheses can follow the key or sit on its own line. We keep the
colon and the entire value on the line with the closing parenthesis.

```py
query = {
    (
        "must"  # queries => map(pluck("fragment")) => flatten()
    ) : [
        clause
        for kf_pair in queries
        for clause in kf_pair["fragment"]
    ]
}

query = {
    (
        "must"
        # queries => map(pluck("fragment")) => flatten()
    ) : [
        clause
        for kf_pair in queries
        for clause in kf_pair["fragment"]
    ]
}
```

```py {data-mdtest="snapshot"}
query = {
    (
        "must"  # queries => map(pluck("fragment")) => flatten()
    ): [clause for kf_pair in queries for clause in kf_pair["fragment"]]
}

query = {
    (
        "must"
        # queries => map(pluck("fragment")) => flatten()
    ): [clause for kf_pair in queries for clause in kf_pair["fragment"]]
}
```
