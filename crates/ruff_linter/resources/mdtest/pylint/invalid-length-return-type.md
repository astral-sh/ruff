# `invalid-length-return-type` (`PLE0303`)

```toml
target-version = "py315"
lint.select = ["PLE0303"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Length methods

Ruff reports a boolean literal returned by `__len__` even though `bool` is a subclass of `int`.

```py
class Bool:
    def __len__(self):
        # snapshot: invalid-length-return-type
        return True  # [invalid-length-return]
```

```snapshot
error[PLE0303]: `__len__` does not return a non-negative integer
 --> src/mdtest_snippet.py:4:16
  |
4 |         return True  # [invalid-length-return]
  |                ^^^^
```

Float and string results are incompatible.

```py
class Float:
    def __len__(self):
        # snapshot: invalid-length-return-type
        return 3.05  # [invalid-length-return]


class Str:
    def __len__(self):
        # snapshot: invalid-length-return-type
        return "ruff"  # [invalid-length-return]
```

```snapshot
error[PLE0303]: `__len__` does not return a non-negative integer
 --> src/mdtest_snippet.py:8:16
  |
8 |         return 3.05  # [invalid-length-return]
  |                ^^^^


error[PLE0303]: `__len__` does not return a non-negative integer
  --> src/mdtest_snippet.py:14:16
   |
14 |         return "ruff"  # [invalid-length-return]
   |                ^^^^^^
```

A non-placeholder method that can return implicitly is reported at its name.

```py
class LengthNoReturn:
    # snapshot: invalid-length-return-type
    def __len__(self):
        print("ruff")  # [invalid-length-return]
```

```snapshot
error[PLE0303]: `__len__` does not return a non-negative integer
  --> src/mdtest_snippet.py:17:9
   |
17 |     def __len__(self):
   |         ^^^^^^^
```

A negative integer is reported even though its type is `int`.

```py
class LengthNegative:
    def __len__(self):
        # snapshot: invalid-length-return-type
        return -42  # [invalid-length-return]
```

```snapshot
error[PLE0303]: `__len__` does not return a non-negative integer
  --> src/mdtest_snippet.py:22:16
   |
22 |         return -42  # [invalid-length-return]
   |                ^^^
```

The result of another function call is not inferred by this check.

```py
def return_int():
    return "3"


class ComplexReturn:
    def __len__(self):
        return return_int()
```

A non-negative integer literal or local binding is accepted.

```py
class Length:
    def __len__(self):
        return 42


class Length2:
    def __len__(self):
        x = 42
        return x
```

Placeholder methods and methods that always raise are exempt.

```py
class Length3:
    def __len__(self): ...


class Length4:
    def __len__(self):
        pass


class Length5:
    def __len__(self):
        raise NotImplementedError


class Length6:
    def __len__(self):
        print("raise some error")
        raise NotImplementedError
```
