## What it does

Reports attempts to subscript `TypedDict` instances with a key of type `str`.

## Why is this bad?

A `TypedDict` declares a mapping type where a known set of keys may exist and each key may have a
distinct value type. Given an arbitrary `str`, ty cannot check for possible `KeyError`s, and cannot
infer a precise type for the subscript expression.

`TypedDict`s that explicitly set the `extra_items` keyword are excluded from this check.

## Example

```python
from typing import TypedDict


class Movie(TypedDict):
    title: str
    year: int


def get_field(movie: Movie, key: str) -> str | int:
    return movie[key]  # error: [non-literal-typed-dict-key]
```

Use instead:

```py
from typing import Literal, TypedDict


class Movie(TypedDict):
    title: str
    year: int


def get_known_field(movie: Movie, key: Literal["title", "year"]) -> str | int:
    return movie[key]  # OK
```

Or alternatively, declare that unknown keys should be accepted by explicitly setting the
`extra_items` keyword at the definition of the `TypedDict`:

```py
from typing_extensions import TypedDict


class Movie(TypedDict, extra_items=int):
    title: str
    year: int


def get_field(movie: Movie, key: str) -> str | int:
    return movie[key]  # OK
```

## See also

- `invalid-typed-dict-key` reports other invalid subscripts, such as a misspelled field name or an
    integer key.

## References

- [Python documentation: `TypedDict`](https://docs.python.org/3/library/typing.html#typing.TypedDict)
- [Typing specification: `TypedDict`](https://typing.python.org/en/latest/spec/typeddict.html)
