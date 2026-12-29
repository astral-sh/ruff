# `invalid-bytes-return-type` (`PLE0308`)

```toml
target-version = "py315"
lint.select = ["PLE0308"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Bytes conversion methods

Ruff reports an incompatible literal returned by `__bytes__`.

```py
class Float:
    def __bytes__(self):
        # snapshot: invalid-bytes-return-type
        return 3.05  # [invalid-bytes-return]
```

```snapshot
error[PLE0308]: `__bytes__` does not return `bytes`
 --> src/mdtest_snippet.py:4:16
  |
4 |         return 3.05  # [invalid-bytes-return]
  |                ^^^^
```

An integer return is incompatible too.

```py
class Int:
    def __bytes__(self):
        # error: 16 [invalid-bytes-return-type] "`__bytes__` does not return `bytes`"
        return 0  # [invalid-bytes-return]
```

A `str` is not a `bytes` result.

```py
class Str:
    def __bytes__(self):
        # snapshot: invalid-bytes-return-type
        return "some bytes"  # [invalid-bytes-return]
```

```snapshot
error[PLE0308]: `__bytes__` does not return `bytes`
  --> src/mdtest_snippet.py:12:16
   |
12 |         return "some bytes"  # [invalid-bytes-return]
   |                ^^^^^^^^^^^^
```

When a non-placeholder method can return implicitly, Ruff highlights the method name.

```py
class BytesNoReturn:
    # snapshot: invalid-bytes-return-type
    def __bytes__(self):
        print("ruff")  # [invalid-bytes-return]
```

```snapshot
error[PLE0308]: `__bytes__` does not return `bytes`
  --> src/mdtest_snippet.py:15:9
   |
15 |     def __bytes__(self):
   |         ^^^^^^^^^
```

This check does not infer the result of a call to another function.

```py
def return_bytes():
    return "some string"


class ComplexReturn:
    def __bytes__(self):
        return return_bytes()
```

A bytes literal or local binding is accepted.

```py
class Bytes:
    def __bytes__(self):
        return b"some bytes"


class Bytes2:
    def __bytes__(self):
        x = b"some bytes"
        return x
```

Placeholder bodies and methods that always raise are exempt.

```py
class Bytes3:
    def __bytes__(self): ...


class Bytes4:
    def __bytes__(self):
        pass


class Bytes5:
    def __bytes__(self):
        raise NotImplementedError


class Bytes6:
    def __bytes__(self):
        print("raise some error")
        raise NotImplementedError
```
