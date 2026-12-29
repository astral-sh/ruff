# Giving a reason for `fmt: skip`

Separate the explanation from `fmt: skip` with another `#`.

```py
x =    1  # fmt: skip
x =    1  # fmt: skip # reason
x =    1  # reason # fmt: skip
```

Without a separate `#`, the rest of the comment becomes part of the directive and we don’t
recognize it.

```py
x =    1  # fmt: skip reason
x =    1  # fmt: skip - reason
x =    1  # fmt: skip; noqa
```

```py {data-mdtest="snapshot"}
x = 1  # fmt: skip reason
x = 1  # fmt: skip - reason
x = 1  # fmt: skip; noqa
```
