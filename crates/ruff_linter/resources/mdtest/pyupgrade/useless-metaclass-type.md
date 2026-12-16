# `useless-metaclass-type` (`UP001`)

```toml
target-version = "py315"
lint.select = ["UP001"]
```

## Python 2-style metaclass assignments

The `__metaclass__ = type` assignment is unnecessary. When it is the class’s only statement, the
fix replaces it with `pass`.

```py
class A:
    # snapshot: useless-metaclass-type
    __metaclass__ = type
```

```snapshot
error[UP001]: `__metaclass__ = type` is implied
 --> src/mdtest_snippet.py:3:5
  |
3 |     __metaclass__ = type
  |     ^^^^^^^^^^^^^^^^^^^^
help: Remove `__metaclass__ = type`
  |
2 |     # snapshot: useless-metaclass-type
  -     __metaclass__ = type
3 +     pass
4 | class B:
  |
```

When another statement remains in the class, the fix removes the assignment.

```py
class B:
    # snapshot: useless-metaclass-type
    __metaclass__ = type

    def __init__(self) -> None:
        pass
```

```snapshot
error[UP001]: `__metaclass__ = type` is implied
 --> src/mdtest_snippet.py:6:5
  |
6 |     __metaclass__ = type
  |     ^^^^^^^^^^^^^^^^^^^^
help: Remove `__metaclass__ = type`
  |
5 |     # snapshot: useless-metaclass-type
  -     __metaclass__ = type
6 |
  |
```

An explicit `metaclass=type` keyword is not reported by this rule.

```py
class C(metaclass=type):
    pass
```
