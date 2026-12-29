# `map-int-version-parsing` (`RUF048`)

```toml
target-version = "py315"
lint.select = ["RUF048"]
```

## Locally defined version name

Mapping `int` over the dot-separated parts of `__version__` is reported: version components need not
be integers.

```py
__version__ = (0, 1, 0)


# snapshot: map-int-version-parsing
tuple(map(int, __version__.split(".")))
# error: 6 [map-int-version-parsing] "`__version__` may contain non-integral-like elements"
list(map(int, __version__.split(".")))
```

```snapshot
error[RUF048]: `__version__` may contain non-integral-like elements
 --> src/mdtest_snippet.py:5:7
  |
5 | tuple(map(int, __version__.split(".")))
  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

The dot separator can also be supplied by keyword.

```py
# snapshot: map-int-version-parsing
for part in map(int, __version__.split(sep=".")):
    print(part)
```

```snapshot
error[RUF048]: `__version__` may contain non-integral-like elements
 --> src/mdtest_snippet.py:9:13
  |
9 | for part in map(int, __version__.split(sep=".")):
  |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

A different separator is not reported.

```py
tuple(map(int, __version__.split(",")))
list(map(int, __version__.split(",")))
```

Supplying an additional split limit is outside this check.

```py
tuple(map(int, __version__.split(".", 1)))
list(map(int, __version__.split(".", maxsplit=2)))
```

## Imported version names

The check also recognizes an imported `__version__` and a module-qualified version attribute.

```py
from foo import __version__
import bar


# error: 7 [map-int-version-parsing] "`__version__` may contain non-integral-like elements"
tuple(map(int, __version__.split(".")))
# error: 6 [map-int-version-parsing] "`__version__` may contain non-integral-like elements"
list(map(int, __version__.split(".")))
# snapshot: map-int-version-parsing
tuple(map(int, bar.__version__.split(".")))
# error: 6 [map-int-version-parsing] "`__version__` may contain non-integral-like elements"
list(map(int, bar.__version__.split(".")))
```

```snapshot
error[RUF048]: `__version__` may contain non-integral-like elements
  --> src/mdtest_snippet.py:10:7
   |
10 | tuple(map(int, bar.__version__.split(".")))
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Keyword separators are checked for both forms.

```py
# snapshot: map-int-version-parsing
for part in map(int, bar.__version__.split(sep=".")):
    print(part)

# error: 13 [map-int-version-parsing] "`__version__` may contain non-integral-like elements"
for part in map(int, __version__.split(sep=".")):
    print(part)
```

```snapshot
error[RUF048]: `__version__` may contain non-integral-like elements
  --> src/mdtest_snippet.py:14:13
   |
14 | for part in map(int, bar.__version__.split(sep=".")):
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Comma-separated components are accepted.

```py
tuple(map(int, __version__.split(",")))
list(map(int, __version__.split(",")))
tuple(map(int, bar.__version__.split(",")))
list(map(int, bar.__version__.split(",")))
```

Calls with an additional split argument are accepted too.

```py
tuple(map(int, __version__.split(",", 1)))
list(map(int, __version__.split(",", maxsplit=2)))
tuple(map(int, bar.__version__.split(",", 1)))
list(map(int, bar.__version__.split(",", maxsplit=2)))
```
