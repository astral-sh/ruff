# `invalid-all-object` (`PLE0604`)

```toml
target-version = "py315"
lint.select = ["PLE0604"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Non-string exports

`__all__` must contain strings. Ruff highlights the assignment target when a tuple or constructed list contains other objects.

```py
# snapshot: invalid-all-object
__all__ = (
    None,  # [invalid-all-object]
    Fruit,
    Worm,
)

# error: 1 [invalid-all-object] "Invalid object in `__all__`, must contain only strings"
__all__ = list([None, "Fruit", "Worm"])  # [invalid-all-object]


class Fruit:
    pass


class Worm:
    pass
```

```snapshot
error[PLE0604]: Invalid object in `__all__`, must contain only strings
 --> src/mdtest_snippet.py:2:1
  |
2 | __all__ = (
  | ^^^^^^^
```
