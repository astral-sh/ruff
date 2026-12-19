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

```py
(a ==
  # comment
    b
)

(a == # comment
 b
 )
```

```snapshot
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
```

```py
a < b > c == d

aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa < bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb > ccccccccccccccccccccccccccccc == ddddddddddddddddddddd

aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa < [
    bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
    ff,
] < [ccccccccccccccccccccccccccccc, dddd] < ddddddddddddddddddddddddddddddddddddddddddd
```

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

```py
(name, description, self_default, self_selected, self_auto_generated, self_parameters, self_meta_data, self_schedule) == (name, description, other_default, othr_selected, othr_auto_generated, othr_parameters, othr_meta_data, othr_schedule)
((name, description, self_default, self_selected, self_auto_generated, self_parameters, self_meta_data, self_schedule) == (name, description, other_default, othr_selected, othr_auto_generated, othr_parameters, othr_meta_data, othr_schedule))
```

```snapshot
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

```py
def f():
    return (
        unicodedata.normalize("NFKC", s1).casefold()
        == unicodedata.normalize("NFKC", s2).casefold()
    )
```

## Attribute access after a call

```py
ct_match = (
    aaaaaaaaaaact_id == self.get_content_type(obj=rel_obj, using=instance._state.db).id
)
```

```py
ct_match = (
    {aaaaaaaaaaaaaaaa} == self.get_content_type(obj=rel_obj, using=instance._state.db).id
)

ct_match = (
    (aaaaaaaaaaaaaaaa) == self.get_content_type(obj=rel_obj, using=instance._state.db).id
)
```

```snapshot
ct_match = {aaaaaaaaaaaaaaaa} == self.get_content_type(
    obj=rel_obj, using=instance._state.db
).id

ct_match = (aaaaaaaaaaaaaaaa) == self.get_content_type(
    obj=rel_obj, using=instance._state.db
).id
```

```py
ct_match = aaaaaaaaaaact_id == self.get_content_type(
    obj=rel_obj, using=instance._state.db
)
```

## Subscripts after a call

```py
ct_match = (
    aaaaaaaaaaact_id == self.get_content_type(obj=rel_obj, using=instance._state.db)[id]
)
```

```py
ct_match = (
    {aaaaaaaaaaaaaaaa} == self.get_content_type(obj=rel_obj, using=instance._state.db)[id]
)

ct_match = (
    (aaaaaaaaaaaaaaaa) == self.get_content_type(obj=rel_obj, using=instance._state.db)[id]
)
```

```snapshot
ct_match = {aaaaaaaaaaaaaaaa} == self.get_content_type(
    obj=rel_obj, using=instance._state.db
)[id]

ct_match = (aaaaaaaaaaaaaaaa) == self.get_content_type(
    obj=rel_obj, using=instance._state.db
)[id]
```

## Attribute access after a subscript

```py
ct_match = (
    aaaaaaaaaaact_id == self.get_content_type[obj, rel_obj, using, instance._state.db].id
)
```

```snapshot
ct_match = (
    aaaaaaaaaaact_id
    == self.get_content_type[obj, rel_obj, using, instance._state.db].id
)
```

```py
ct_match = (
    {aaaaaaaaaaaaaaaa} == self.get_content_type[obj, rel_obj, using, instance._state.db].id
)

ct_match = (
    (aaaaaaaaaaaaaaaa) == self.get_content_type[obj, rel_obj, using, instance._state.db].id
)
```

```snapshot
ct_match = {aaaaaaaaaaaaaaaa} == self.get_content_type[
    obj, rel_obj, using, instance._state.db
].id

ct_match = (aaaaaaaaaaaaaaaa) == self.get_content_type[
    obj, rel_obj, using, instance._state.db
].id
```

## Comments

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

```snapshot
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

```py
assert (
    "One or more packages has an associated PGP signature; these will "
    "be silently ignored by the index"
    in caplog.messages
)
```

```snapshot
assert (
    "One or more packages has an associated PGP signature; these will "
    "be silently ignored by the index" in caplog.messages
)
```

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

```snapshot
(
    b < c > d < f"aaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
    "cccccccccccccccccccccccccc" % aaaaaaaaaaaa > x
)
```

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

```snapshot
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

```snapshot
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

```py
c = (a
     >
     "a" "b" # test trailing binary comment
     + b
     )
```

```snapshot
c = (
    a > "a"
    "b"  # test trailing binary comment
     + b
)
```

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

```snapshot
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
