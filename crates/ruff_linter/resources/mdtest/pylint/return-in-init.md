# `return-in-init` (`PLE0101`)

```toml
target-version = "py315"
lint.select = ["PLE0101"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Initializer return values

Ordinary functions and an initializer with a bare `return` are accepted.

```py
def a():
    return


def __init__():
    return


class A:
    def __init__(self):
        return
```

A class initializer cannot explicitly return a non-`None` value. Other methods may return values normally.

```py
class B:
    def __init__(self):
        # snapshot: return-in-init
        return 3

    def gen(self):
        return 5


class MyClass:
    def __init__(self):
        # error: 9 [return-in-init] "Explicit return in `__init__`"
        return 1
```

```snapshot
error[PLE0101]: Explicit return in `__init__`
  --> src/mdtest_snippet.py:15:9
   |
15 |         return 3
   |         ^^^^^^^^
```

Bare returns, `return None`, and a `yield` inside a nested lambda are accepted.

```py
class MyClass2:
    """dummy class"""

    def __init__(self):
        return


class MyClass3:
    """dummy class"""

    def __init__(self):
        return None


class MyClass5:
    """dummy class"""

    def __init__(self):
        self.callable = lambda: (yield None)
```
