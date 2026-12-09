# `yield-in-init` (`PLE0100`)

```toml
target-version = "py315"
lint.select = ["PLE0100"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Generator constructors

Ordinary generator functions, including a module-level function named `__init__`, are accepted.

```py
def a():
    yield


def __init__():
    yield
```

A class constructor cannot return a generator, so `yield` is reported in its body.

```py
class A:
    def __init__(self):
        # snapshot: yield-in-init
        yield
```

```snapshot
error[PLE0100]: `__init__` method is a generator
  --> src/mdtest_snippet.py:10:9
   |
10 |         yield
   |         ^^^^^
```

`yield from` is also reported, while a separate generator method is accepted.

```py
class B:
    def __init__(self):
        # snapshot: yield-in-init
        yield from self.gen()

    def gen(self):
        yield 5
```

```snapshot
error[PLE0100]: `__init__` method is a generator
  --> src/mdtest_snippet.py:14:9
   |
14 |         yield from self.gen()
   |         ^^^^^^^^^^^^^^^^^^^^^
```
