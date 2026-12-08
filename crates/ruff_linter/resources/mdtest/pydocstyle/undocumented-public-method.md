# `undocumented-public-method` (`D102`)

```toml
target-version = "py315"
lint.select = ["D102"]
lint.pydocstyle.ignore-decorators = ["functools.wraps"]
lint.pydocstyle.property-decorators = ["gi.repository.GObject.Property"]
```

## Property setters and deleters

A documented property does not require separate docstrings on its setter or deleter. Decorating a
method directly with the resulting property does not make it a setter or deleter, so Ruff reports
its missing docstring.

```py
class PropertyWithSetter:
    @property
    def foo(self) -> str:
        """Docstring for foo."""
        return "foo"

    @foo.setter
    def foo(self, value: str) -> None:
        pass

    @foo.deleter
    def foo(self):
        pass

    @foo
    # snapshot: undocumented-public-method
    def foo(self, value: str) -> None:
        pass
```

```snapshot
error[D102]: Missing docstring in public method
  --> src/mdtest_snippet.py:17:9
   |
17 |     def foo(self, value: str) -> None:
   |         ^^^
```
