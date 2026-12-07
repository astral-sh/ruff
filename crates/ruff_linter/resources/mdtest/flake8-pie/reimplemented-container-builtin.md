# `reimplemented-container-builtin` (`PIE807`)

```toml
target-version = "py315"
lint.select = ["PIE807"]
```

## Empty container factories

A zero-argument lambda returning an empty list or dictionary can be replaced with the
corresponding builtin.

```py
@dataclass
class Foo:
    foo: List[str] = field(default_factory=lambda: [])  # snapshot: reimplemented-container-builtin
    bar: Dict[str, int] = field(default_factory=lambda: {})  # snapshot: reimplemented-container-builtin
```

```snapshot
error[PIE807]: Prefer `list` over useless lambda
 --> src/mdtest_snippet.py:3:44
  |
3 |     foo: List[str] = field(default_factory=lambda: [])  # snapshot: reimplemented-container-builtin
  |                                            ^^^^^^^^^^
help: Replace with `lambda` with `list`
  |
2 | class Foo:
  -     foo: List[str] = field(default_factory=lambda: [])  # snapshot: reimplemented-container-builtin
3 +     foo: List[str] = field(default_factory=list)  # snapshot: reimplemented-container-builtin
4 |     bar: Dict[str, int] = field(default_factory=lambda: {})  # snapshot: reimplemented-container-builtin
  |


error[PIE807]: Prefer `dict` over useless lambda
 --> src/mdtest_snippet.py:4:49
  |
4 |     bar: Dict[str, int] = field(default_factory=lambda: {})  # snapshot: reimplemented-container-builtin
  |                                                 ^^^^^^^^^^
help: Replace with `lambda` with `dict`
  |
3 |     foo: List[str] = field(default_factory=lambda: [])  # snapshot: reimplemented-container-builtin
  -     bar: Dict[str, int] = field(default_factory=lambda: {})  # snapshot: reimplemented-container-builtin
4 +     bar: Dict[str, int] = field(default_factory=dict)  # snapshot: reimplemented-container-builtin
5 | class FooTable(BaseTable):
  |
```

The replacement preserves a qualified outer call and its keyword argument.

```py
class FooTable(BaseTable):
    foo = fields.ListField(default=lambda: [])  # snapshot: reimplemented-container-builtin
    bar = fields.ListField(default=lambda: {})  # error: [reimplemented-container-builtin] "Prefer `dict`"
```

```snapshot
error[PIE807]: Prefer `list` over useless lambda
 --> src/mdtest_snippet.py:6:36
  |
6 |     foo = fields.ListField(default=lambda: [])  # snapshot: reimplemented-container-builtin
  |                                    ^^^^^^^^^^
help: Replace with `lambda` with `list`
  |
5 | class FooTable(BaseTable):
  -     foo = fields.ListField(default=lambda: [])  # snapshot: reimplemented-container-builtin
6 +     foo = fields.ListField(default=list)  # snapshot: reimplemented-container-builtin
7 |     bar = fields.ListField(default=lambda: {})  # error: [reimplemented-container-builtin] "Prefer `dict`"
  |
```

Positional factory arguments are replaced in place as well.

```py
class FooTable(BaseTable):
    foo = fields.ListField(lambda: [])  # snapshot: reimplemented-container-builtin
    bar = fields.ListField(default=lambda: {})  # error: [reimplemented-container-builtin] "Prefer `dict`"
```

```snapshot
error[PIE807]: Prefer `list` over useless lambda
 --> src/mdtest_snippet.py:9:28
  |
9 |     foo = fields.ListField(lambda: [])  # snapshot: reimplemented-container-builtin
  |                            ^^^^^^^^^^
help: Replace with `lambda` with `list`
   |
8  | class FooTable(BaseTable):
   -     foo = fields.ListField(lambda: [])  # snapshot: reimplemented-container-builtin
9  +     foo = fields.ListField(list)  # snapshot: reimplemented-container-builtin
10 |     bar = fields.ListField(default=lambda: {})  # error: [reimplemented-container-builtin] "Prefer `dict`"
   |
```

Factories that already use the builtins are accepted.

```py
@dataclass
class Foo:  # ok
    foo: List[str] = field(default_factory=list)
    bar: Dict[str, int] = field(default_factory=dict)

class FooTable(BaseTable):  # ok
    foo = fields.ListField(list)
    bar = fields.ListField(dict)
```

Lambdas accepting arguments, or unpacking a dictionary, are not replaced.

```py
lambda *args, **kwargs: []
lambda *args, **kwargs: {}

lambda *args: []
lambda *args: {}

lambda **kwargs: []
lambda **kwargs: {}

lambda: {**unwrap}

```
