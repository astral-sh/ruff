# `invalid-all-format` (`PLE0605`)

```toml
target-version = "py315"
lint.select = ["PLE0605"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Export sequence formats

Ruff reports an assignment to `__all__` whose value is not recognized as a list or tuple.

```py
# snapshot: invalid-all-format
__all__ = "CONST"
```

```snapshot
error[PLE0605]: Invalid format for `__all__`, must be `tuple` or `list`
 --> src/mdtest_snippet.py:2:1
  |
2 | __all__ = "CONST"
  | ^^^^^^^
```

A concatenation containing a set, or an augmented assignment from a set, is not a valid export
sequence.

```py
# error: 1 [invalid-all-format] "Invalid format for `__all__`, must be `tuple` or `list`"
__all__ = ["Hello"] + {"world"}

# error: 1 [invalid-all-format] "Invalid format for `__all__`, must be `tuple` or `list`"
__all__ += {"world"}

# error: 1 [invalid-all-format] "Invalid format for `__all__`, must be `tuple` or `list`"
__all__ = {"world"} + ["Hello"]

# error: 1 [invalid-all-format] "Invalid format for `__all__`, must be `tuple` or `list`"
__all__ = {"world"} + list(["Hello"])

# error: 1 [invalid-all-format] "Invalid format for `__all__`, must be `tuple` or `list`"
__all__ = list(["Hello"]) + {"world"}
```

Generator and set comprehensions are reported.

```py
# error: 1 [invalid-all-format] "Invalid format for `__all__`, must be `tuple` or `list`"
__all__ = (x for x in ["Hello", "world"])

# error: 1 [invalid-all-format] "Invalid format for `__all__`, must be `tuple` or `list`"
__all__ = {x for x in ["Hello", "world"]}
```

Unresolved names, attributes, subscripts, and assignment expressions are reported. A nested
assignment expression also reports its assigned name.

```py
# error: 1 [invalid-all-format] "Invalid format for `__all__`, must be `tuple` or `list`"
__all__ = foo

# error: 1 [invalid-all-format] "Invalid format for `__all__`, must be `tuple` or `list`"
__all__ = foo.bar

# error: 1 [invalid-all-format] "Invalid format for `__all__`, must be `tuple` or `list`"
__all__ = foo["bar"]

# error: 1 [invalid-all-format] "Invalid format for `__all__`, must be `tuple` or `list`"
# snapshot: invalid-all-format
__all__ = (foo := bar)
```

```snapshot
error[PLE0605]: Invalid format for `__all__`, must be `tuple` or `list`
  --> src/mdtest_snippet.py:33:12
   |
33 | __all__ = (foo := bar)
   |            ^^^
```

Lists, tuples, and concatenations of recognized export sequences are accepted.

```py
__all__ = ["Hello"]

__all__ = ("Hello",)

__all__ = ["Hello"] + ("world",)
```

List comprehensions and calls to `list` or `tuple` are accepted.

```py
__all__ = [x for x in ["Hello", "world"]]

__all__ = list(["Hello", "world"])

__all__ = list({"Hello", "world"})

__all__ = list(["Hello"]) + list(["world"])

__all__ = tuple(["Hello"]) + ("world",)
```

Existing export sequences, parameterized list constructors, and an assignment expression containing
a list are recognized too.

```py
__all__ = __all__ + ["Hello"]

__all__ = __all__ + multiprocessing.__all__

__all__ = list[str](["Hello", "world"])

__all__ = list[str](foo())

__all__ = (foo := ["Hello", "world"])
```
