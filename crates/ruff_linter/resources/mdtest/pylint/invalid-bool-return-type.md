# `invalid-bool-return-type` (`PLE0304`)

```toml
target-version = "py315"
lint.select = ["PLE0304"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Inferrable boolean return types

A `__bool__` method must return a boolean; float and integer literals are reported.

```py
class Float:
    def __bool__(self):
        # snapshot: invalid-bool-return-type
        return 3.05  # [invalid-bool-return]


class Int:
    def __bool__(self):
        # snapshot: invalid-bool-return-type
        return 0  # [invalid-bool-return]
```

```snapshot
error[PLE0304]: `__bool__` does not return `bool`
 --> src/mdtest_snippet.py:4:16
  |
4 |         return 3.05  # [invalid-bool-return]
  |                ^^^^


error[PLE0304]: `__bool__` does not return `bool`
  --> src/mdtest_snippet.py:10:16
   |
10 |         return 0  # [invalid-bool-return]
   |                ^
```

These indirect returns are not reported because this check does not infer their return types.

```py
class Str:
    def __bool__(self):
        x = "ruff"
        return x


# TODO: Once Ruff has better type checking
def return_int():
    return 3


class ComplexReturn:
    def __bool__(self):
        return return_int()
```

A boolean literal or a local assigned a boolean is accepted.

```py
class Bool:
    def __bool__(self):
        return True


class Bool2:
    def __bool__(self):
        x = True
        return x
```
