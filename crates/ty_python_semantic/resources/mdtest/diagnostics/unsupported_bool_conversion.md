# Different ways that `unsupported-bool-conversion` can occur

## Has a `__bool__` method, but has incorrect parameters

```py
class NotBoolable:
    def __bool__(self, foo):
        return False

a = NotBoolable()

# snapshot: unsupported-bool-conversion
10 and a and True
```

```snapshot
error[unsupported-bool-conversion]: Boolean conversion is not supported for type `NotBoolable`
 --> src/mdtest_snippet.py:8:8
  |
8 | 10 and a and True
  |        ^
info: `__bool__` methods must only have a `self` parameter
 --> src/mdtest_snippet.py:2:17
  |
2 |     def __bool__(self, foo):
  |         --------^^^^^^^^^^^ Incorrect parameters
  |         |
  |         Method defined here
```

## Has a `__bool__` method, but has an incorrect return type

```py
class NotBoolable:
    def __bool__(self) -> str:
        return "wat"

a = NotBoolable()

# snapshot: unsupported-bool-conversion
10 and a and True
```

```snapshot
error[unsupported-bool-conversion]: Boolean conversion is not supported for type `NotBoolable`
 --> src/mdtest_snippet.py:8:8
  |
8 | 10 and a and True
  |        ^
info: `str` is not assignable to `bool`
 --> src/mdtest_snippet.py:2:27
  |
2 |     def __bool__(self) -> str:
  |         --------          ^^^ Incorrect return type
  |         |
  |         Method defined here
```

## Has a `__bool__` attribute, but it's not callable

```py
class NotBoolable:
    __bool__: int = 3

a = NotBoolable()

# snapshot: unsupported-bool-conversion
10 and a and True
```

```snapshot
error[unsupported-bool-conversion]: Boolean conversion is not supported for type `NotBoolable`
 --> src/mdtest_snippet.py:7:8
  |
7 | 10 and a and True
  |        ^
info: `__bool__` on `NotBoolable` must be callable
```

## Part of a union where at least one member has incorrect `__bool__` method

```py
class NotBoolable1:
    def __bool__(self) -> str:
        return "wat"

class NotBoolable2:
    pass

class NotBoolable3:
    __bool__: int = 3

def get() -> NotBoolable1 | NotBoolable2 | NotBoolable3:
    return NotBoolable2()

# snapshot: unsupported-bool-conversion
10 and get() and True
```

```snapshot
error[unsupported-bool-conversion]: Boolean conversion is not supported for union `NotBoolable1 | NotBoolable2 | NotBoolable3` because `NotBoolable1` doesn't implement `__bool__` correctly
  --> src/mdtest_snippet.py:15:8
   |
15 | 10 and get() and True
   |        ^^^^^
```
