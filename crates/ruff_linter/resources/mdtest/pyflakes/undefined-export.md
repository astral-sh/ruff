# `undefined-export` (`F822`)

```toml
target-version = "py315"
lint.select = ["F822"]
```

## Exported names

An export is reported when the named binding does not exist.

```py
a = 1

# snapshot: undefined-export
__all__ = ["a", "b"]
```

```snapshot
error[F822]: Undefined name `b` in `__all__`
 --> src/mdtest_snippet.py:4:17
  |
4 | __all__ = ["a", "b"]
  |                 ^^^
```

## Annotated stub binding

An annotation creates a binding in a stub. Only the missing `c` export is reported.

```pyi
a = 1
b: int  # Considered a binding in a `.pyi` stub file, not in a `.py` runtime file

# snapshot: undefined-export
__all__ = ["a", "b", "c"]  # c is flagged as missing; b is not
```

```snapshot
error[F822]: Undefined name `c` in `__all__`
 --> src/mdtest_snippet.pyi:5:22
  |
5 | __all__ = ["a", "b", "c"]  # c is flagged as missing; b is not
  |                      ^^^
```

## List constructor

The check recognizes `list(...)` when it constructs `__all__`.

```py
a = 1

# snapshot: undefined-export
__all__ = list(["a", "b"])
```

```snapshot
error[F822]: Undefined name `b` in `__all__`
 --> src/mdtest_snippet.py:4:22
  |
4 | __all__ = list(["a", "b"])
  |                      ^^^
```

## Qualified list constructor

A qualified `builtins.list(...)` constructor is recognized as well.

```py
import builtins

a = 1

# snapshot: undefined-export
__all__ = builtins.list(["a", "b"])
```

```snapshot
error[F822]: Undefined name `b` in `__all__`
 --> src/mdtest_snippet.py:6:31
  |
6 | __all__ = builtins.list(["a", "b"])
  |                               ^^^
```

## Later binding

A name defined later in the module satisfies its export.

```py
__all__ = ["foo"]

foo = 1


def bar():
    pass
```

## Suppressed exports

A `noqa` on an assignment suppresses its exports, and a `noqa` on an individual element
suppresses that element. An immediately following unsuppressed element is still reported.

```py
__all__ = [  # noqa: F822
    "Bernoulli",
    "Beta",
    "Binomial",
]


__all__ += [
    "ContinuousBernoulli",  # noqa: F822
    "ExponentialFamily",  # snapshot: undefined-export
]
```

```snapshot
error[F822]: Undefined name `ExponentialFamily` in `__all__`
  --> src/mdtest_snippet.py:10:5
   |
10 |     "ExponentialFamily",  # snapshot: undefined-export
   |     ^^^^^^^^^^^^^^^^^^^
```

## Incremental exports

```toml
target-version = "py315"
lint.select = ["F"]
```

Names added by `+=` are checked, including additions inside a conditional.

```py
import a
import c

__all__ = ["a"]
__all__ += ["b"]  # error: [undefined-export] "Undefined name `b` in `__all__`"
if 1 < 3:
    __all__ += ["c", "d"]  # error: [undefined-export] "Undefined name `d` in `__all__`"
```

## Missing binding with Pyflakes enabled

```toml
target-version = "py315"
lint.select = ["F"]
```

A missing export is also reported with the full Pyflakes family selected.

```py
__all__ = ["foo"]  # error: [undefined-export] "Undefined name `foo` in `__all__`"
```
