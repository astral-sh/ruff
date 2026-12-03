# `invalid-hash-return-type` (`PLE0309`)

```toml
target-version = "py315"
lint.select = ["PLE0309"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Hash methods

Ruff requires an integer result from `__hash__` and rejects a boolean literal.

```py
class Bool:
    def __hash__(self):
        # snapshot: invalid-hash-return-type
        return True  # [invalid-hash-return]
```

```snapshot
error[PLE0309]: `__hash__` does not return an integer
 --> src/mdtest_snippet.py:4:16
  |
4 |         return True  # [invalid-hash-return]
  |                ^^^^
```

Float and string literals are incompatible results.

```py
class Float:
    def __hash__(self):
        # snapshot: invalid-hash-return-type
        return 3.05  # [invalid-hash-return]


class Str:
    def __hash__(self):
        # snapshot: invalid-hash-return-type
        return "ruff"  # [invalid-hash-return]
```

```snapshot
error[PLE0309]: `__hash__` does not return an integer
 --> src/mdtest_snippet.py:8:16
  |
8 |         return 3.05  # [invalid-hash-return]
  |                ^^^^


error[PLE0309]: `__hash__` does not return an integer
  --> src/mdtest_snippet.py:14:16
   |
14 |         return "ruff"  # [invalid-hash-return]
   |                ^^^^^^
```

A method that can return implicitly is reported at its name.

```py
class HashNoReturn:
    # snapshot: invalid-hash-return-type
    def __hash__(self):
        print("ruff")  # [invalid-hash-return]
```

```snapshot
error[PLE0309]: `__hash__` does not return an integer
  --> src/mdtest_snippet.py:17:9
   |
17 |     def __hash__(self):
   |         ^^^^^^^^
```

The result of a separate function call is not inferred by this check.

```py
def return_int():
    return "3"


class ComplexReturn:
    def __hash__(self):
        return return_int()
```

Integer literals and local bindings are accepted.

```py
class Hash:
    def __hash__(self):
        return 7741


class Hash2:
    def __hash__(self):
        x = 7741
        return x
```

Placeholder methods and methods that always raise are exempt.

```py
class Hash3:
    def __hash__(self): ...


class Has4:
    def __hash__(self):
        pass


class Hash5:
    def __hash__(self):
        raise NotImplementedError


class HashWrong6:
    def __hash__(self):
        print("raise some error")
        raise NotImplementedError
```
