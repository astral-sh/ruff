# `unassigned-special-variable-in-stub` (`PYI035`)

```toml
target-version = "py315"
lint.select = ["PYI035"]
```

## Special variables

`__all__` at module scope, and `__match_args__` and `__slots__` in a class, need assigned values in a
stub. A class annotation for `__all__` is accepted.

```pyi
# snapshot: unassigned-special-variable-in-stub
__all__: list[str]
```

```snapshot
error[PYI035]: `__all__` in a stub file must have a value, as it has the same semantics as `__all__` at runtime
 --> src/mdtest_snippet.pyi:2:1
  |
2 | __all__: list[str]
  | ^^^^^^^^^^^^^^^^^^
```

```pyi
__all__: list[str] = ["foo"]

class Foo:
    __all__: list[str]
    # snapshot: unassigned-special-variable-in-stub
    __match_args__: tuple[str, ...]
    # error: [unassigned-special-variable-in-stub] "`__slots__` in a stub file must have a value, as it has the same semantics as `__slots__` at runtime"
    __slots__: tuple[str, ...]
```

```snapshot
error[PYI035]: `__match_args__` in a stub file must have a value, as it has the same semantics as `__match_args__` at runtime
 --> src/mdtest_snippet.pyi:8:5
  |
8 |     __match_args__: tuple[str, ...]
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```pyi
class Bar:
    __all__: list[str] = ["foo"]
    __match_args__: tuple[str, ...] = (1,)
    __slots__: tuple[str, ...] = "foo"
```

## Python source

Runtime modules may declare those variables without providing an assignment.

```py
__all__: list[str]
__all__: list[str] = ["foo"]


class Foo:
    __all__: list[str]
    __match_args__: tuple[str, ...]
    __slots__: tuple[str, ...]


class Bar:
    __all__: list[str] = ["foo"]
    __match_args__: tuple[str, ...] = (1,)
    __slots__: tuple[str, ...] = "foo"
```
