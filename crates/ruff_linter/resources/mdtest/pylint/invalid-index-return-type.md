# `invalid-index-return-type` (`PLE0305`)

```toml
target-version = "py315"
lint.select = ["PLE0305"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Integer index methods

Ruff rejects a boolean result from `__index__` even though `bool` is a subclass of `int`.

```py
class Bool:
    """pylint would not raise, but ruff does - see explanation in the docs"""

    def __index__(self):
        # snapshot: invalid-index-return-type
        return True  # [invalid-index-return]
```

```snapshot
error[PLE0305]: `__index__` does not return an integer
 --> src/mdtest_snippet.py:6:16
  |
6 |         return True  # [invalid-index-return]
  |                ^^^^
```

A float is not an integer index.

```py
class Float:
    def __index__(self):
        # snapshot: invalid-index-return-type
        return 3.05  # [invalid-index-return]
```

```snapshot
error[PLE0305]: `__index__` does not return an integer
  --> src/mdtest_snippet.py:10:16
   |
10 |         return 3.05  # [invalid-index-return]
   |                ^^^^
```

Dictionary and string literals are incompatible too.

```py
class Dict:
    def __index__(self):
        # snapshot: invalid-index-return-type
        return {"1": "1"}  # [invalid-index-return]


class Str:
    def __index__(self):
        # snapshot: invalid-index-return-type
        return "ruff"  # [invalid-index-return]
```

```snapshot
error[PLE0305]: `__index__` does not return an integer
  --> src/mdtest_snippet.py:14:16
   |
14 |         return {"1": "1"}  # [invalid-index-return]
   |                ^^^^^^^^^^


error[PLE0305]: `__index__` does not return an integer
  --> src/mdtest_snippet.py:20:16
   |
20 |         return "ruff"  # [invalid-index-return]
   |                ^^^^^^
```

A method that can return implicitly is reported at its name.

```py
class IndexNoReturn:
    # snapshot: invalid-index-return-type
    def __index__(self):
        print("ruff")  # [invalid-index-return]
```

```snapshot
error[PLE0305]: `__index__` does not return an integer
  --> src/mdtest_snippet.py:23:9
   |
23 |     def __index__(self):
   |         ^^^^^^^^^
```

The result of a separate function call is not inferred by this check.

```py
def return_index():
    return "3"


class ComplexReturn:
    def __index__(self):
        return return_index()
```

An integer literal or local binding is accepted.

```py
class Index:
    def __index__(self):
        return 0


class Index2:
    def __index__(self):
        x = 1
        return x
```

Placeholder bodies and methods that always raise are exempt.

```py
class Index3:
    def __index__(self): ...


class Index4:
    def __index__(self):
        pass


class Index5:
    def __index__(self):
        raise NotImplementedError


class Index6:
    def __index__(self):
        print("raise some error")
        raise NotImplementedError
```
