# Dictionary displays

A comment can belong to a key, to its value or to the colon between them.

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

```snapshot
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

```snapshot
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

```py
{
    **a # comment before preceding node's comma
 ,
    # before
    ** # between
    b,
}
```

```snapshot
{
    **a,  # comment before preceding node's comma
    # before
    # between
    **b,
}
```

```py
{}

{1:2,}

{1:2,
 3:4,}
```

```snapshot
{}

{
    1: 2,
}

{
    1: 2,
    3: 4,
}
```

```py
{asdfsadfalsdkjfhalsdkjfhalskdjfhlaksjdfhlaskjdfhlaskjdfhlaksdjfh: 1, adsfadsflasdflasdfasdfasdasdf: 2}

mapping = {
    A: 0.25 * (10.0 / 12),
    B: 0.1 * (10.0 / 12),
    C: 0.1 * (10.0 / 12),
    D: 0.1 * (10.0 / 12),
}
```

```snapshot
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

```py
# Regression test for formatter panic with comment after parenthesized dict value
# Originally found in https://github.com/bolucat/Firefox/blob/636a717ef025c16434997dc89e42351ef740ee6b/testing/marionette/client/marionette_driver/geckoinstance.py#L109
a = {
    1: (2),
    # comment
    3: True,
}
```

```py
x={  # dangling end of line comment
}
```

```snapshot
x = {  # dangling end of line comment
}
```

```py
# Comments between keys and values.
query = {
    "must":
    # queries => map(pluck("fragment")) => flatten()
    [
        clause
        for kf_pair in queries
        for clause in kf_pair["fragment"]
    ],
}
```

```snapshot
# Comments between keys and values.
query = {
    "must":
    # queries => map(pluck("fragment")) => flatten()
    [clause for kf_pair in queries for clause in kf_pair["fragment"]],
}
```

```py
query = {
    "must":  # queries => map(pluck("fragment")) => flatten()
    [
        clause
        for kf_pair in queries
        for clause in kf_pair["fragment"]
    ],
}
```

```snapshot
query = {
    "must":  # queries => map(pluck("fragment")) => flatten()
    [clause for kf_pair in queries for clause in kf_pair["fragment"]],
}
```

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

```snapshot
query = {
    "must": (
        # queries => map(pluck("fragment")) => flatten()
        [clause for kf_pair in queries for clause in kf_pair["fragment"]]
    )
}
```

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

```snapshot
query = {
    "must": (  # queries => map(pluck("fragment")) => flatten()
        [clause for kf_pair in queries for clause in kf_pair["fragment"]]
    )
}
```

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
```

```snapshot
query = {
    (
        "must"  # queries => map(pluck("fragment")) => flatten()
    ): [clause for kf_pair in queries for clause in kf_pair["fragment"]]
}
```

```py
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

```snapshot
query = {
    (
        "must"
        # queries => map(pluck("fragment")) => flatten()
    ): [clause for kf_pair in queries for clause in kf_pair["fragment"]]
}
```
