# `invalid-str-return-type` (`PLE0307`)

```toml
target-version = "py315"
lint.select = ["PLE0307"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## String conversion methods

Ruff reports a non-string result from `__str__`.

```py
class Float:
    def __str__(self):
        # snapshot: invalid-str-return-type
        return 3.05
```

```snapshot
error[PLE0307]: `__str__` does not return `str`
 --> src/mdtest_snippet.py:4:16
  |
4 |         return 3.05
  |                ^^^^
```

Integer and boolean literals are incompatible too.

```py
class Int:
    def __str__(self):
        # snapshot: invalid-str-return-type
        return 1


class Int2:
    def __str__(self):
        # error: 16 [invalid-str-return-type] "`__str__` does not return `str`"
        return 0


class Bool:
    def __str__(self):
        # snapshot: invalid-str-return-type
        return False
```

```snapshot
error[PLE0307]: `__str__` does not return `str`
 --> src/mdtest_snippet.py:8:16
  |
8 |         return 1
  |                ^


error[PLE0307]: `__str__` does not return `str`
  --> src/mdtest_snippet.py:20:16
   |
20 |         return False
   |                ^^^^^
```

This check does not infer the result of a separate function call.

```py
def return_int():
    return 3


class ComplexReturn:
    def __str__(self):
        return return_int()
```

A string literal or local binding is accepted.

```py
class Str:
    def __str__(self):
        return "ruff"


class Str2:
    def __str__(self):
        x = "ruff"
        return x
```

A placeholder body and a method that always raises are exempt.

```py
class Str3:
    def __str__(self): ...


class Str4:
    def __str__(self):
        raise RuntimeError("__str__ not allowed")
```

A method with a branch that can fall through is reported at its name.

```py
class Str5:
    # snapshot: invalid-str-return-type
    def __str__(self):  # PLE0307 (returns None if x <= 0)
        if x > 0:
            raise RuntimeError("__str__ not allowed")
```

```snapshot
error[PLE0307]: `__str__` does not return `str`
  --> src/mdtest_snippet.py:46:9
   |
46 |     def __str__(self):  # PLE0307 (returns None if x <= 0)
   |         ^^^^^^^
```
