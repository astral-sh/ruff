# `unsupported-method-call-on-all` (`PYI056`)

```toml
target-version = "py315"
lint.select = ["PYI056"]
```

## Modifying exports

Type checkers may not recognize method calls that mutate `__all__`. Use augmented assignment
instead.

```pyi
__all__ = ["A", "B", "C"]
__all__.append("D")  # snapshot: unsupported-method-call-on-all
```

```snapshot
error[PYI056]: Calling `.append()` on `__all__` may not be supported by all type checkers (use `+=` instead)
 --> src/mdtest_snippet.pyi:2:1
  |
2 | __all__.append("D")  # snapshot: unsupported-method-call-on-all
  | ^^^^^^^^^^^^^^
```

```pyi
# error: [unsupported-method-call-on-all] "Calling `.extend()` on `__all__` may not be supported"
__all__.extend(["E", "Foo"])
# error: [unsupported-method-call-on-all] "Calling `.remove()` on `__all__` may not be supported"
__all__.remove("A")
```

Augmented assignment and method calls on other lists or attributes are accepted.

```pyi
__all__ += ["D"]
foo = ["Hello"]
foo.append("World")
foo.bar.append("World")
```
