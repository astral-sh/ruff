# Generic builtins

## Unbound inherited methods

In typeshed, `list` inherits `clear` from `MutableSequence`, and `dict` inherits it from
`MutableMapping`. We can call these methods through `list` and `dict` without supplying type
arguments.

```py
def clear_containers(items: list[int], mapping: dict[str, int]) -> None:
    list.clear(items)
    dict.clear(mapping)
```

## Variadic keyword arguments with a custom `dict`

When we define `dict` in a custom typeshed, we must take care to define it as a generic class in the
same way as in the real typeshed.

```toml
[environment]
typeshed = "/typeshed"
```

`/typeshed/stdlib/builtins.pyi`:

```pyi
class object: ...
class int: ...
class tuple: ...
class dict[K, V, Extra]: ...
```

`/typeshed/stdlib/typing_extensions.pyi`:

```pyi
def reveal_type(obj, /): ...
```

If we don't, then we may get "surprising" results when inferring the types of variadic keyword
arguments.

```py
def f(**kwargs):
    reveal_type(kwargs)  # revealed: dict[Unknown, Unknown, Unknown]

def g(**kwargs: int):
    reveal_type(kwargs)  # revealed: dict[Unknown, Unknown, Unknown]
```

## Narrowing a union of dictionaries with contravariant values

In this custom typeshed, `dict` only consumes values, so `V` is contravariant. Both `K` and the
element type of `list` are invariant.

```toml
[environment]
typeshed = "/typeshed"
```

`/typeshed/stdlib/builtins.pyi`:

```pyi
class object: ...
class int: ...
class str: ...

class list[T]:
    def append(self, value: T) -> None: ...
    def pop(self) -> T: ...

class dict[K, V]:
    def __setitem__(self, key: K, value: V) -> None: ...
    def keys(self) -> list[K]: ...
```

`/typeshed/stdlib/typing_extensions.pyi`:

```pyi
def reveal_type(obj, /): ...
```

Even though `[1]` doesn't fit `list[str]`, a dictionary that accepts either `list[str]` or
`list[int]` can still serve as a `dict[object, list[str]]`. We retain both alternatives.

```py
d: dict[object, list[str]] | dict[str, list[int]] = {"a": [1]}
reveal_type(d)  # revealed: dict[object, list[str] | list[int]] | dict[str, list[int]]
```
