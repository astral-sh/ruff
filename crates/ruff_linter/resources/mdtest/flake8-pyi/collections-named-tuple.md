# `collections-named-tuple` (`PYI024`)

```toml
target-version = "py315"
lint.select = ["PYI024"]
```

## Named tuples

Use `typing.NamedTuple` instead of `collections.namedtuple` in annotations and calls.

```pyi
import collections

person: collections.namedtuple  # snapshot: collections-named-tuple
```

```snapshot
error[PYI024]: Use `typing.NamedTuple` instead of `collections.namedtuple`
 --> src/mdtest_snippet.pyi:3:9
  |
3 | person: collections.namedtuple  # snapshot: collections-named-tuple
  |         ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `typing.NamedTuple`
```

```pyi
from collections import namedtuple

person: namedtuple  # error: [collections-named-tuple]
```

<!-- fmt:off -->

```pyi
# snapshot: collections-named-tuple
person = namedtuple(
    "Person", ["name", "age"]
)
```

```snapshot
error[PYI024]: Use `typing.NamedTuple` instead of `collections.namedtuple`
 --> src/mdtest_snippet.pyi:8:10
  |
8 | person = namedtuple(
  |          ^^^^^^^^^^
help: Replace with `typing.NamedTuple`
```

<!-- fmt:on -->

## Named tuples in Python source

Ruff also reports references to `collections.namedtuple` in Python annotations and calls, whether
accessed through the module or imported directly. The diagnostic offers advice without an edit.

```py
import collections

# snapshot: collections-named-tuple
person: collections.namedtuple

from collections import namedtuple

# snapshot: collections-named-tuple
person: namedtuple

# snapshot: collections-named-tuple
person = namedtuple("Person", ["name", "age"])
```

```snapshot
error[PYI024]: Use `typing.NamedTuple` instead of `collections.namedtuple`
 --> src/mdtest_snippet.py:4:9
  |
4 | person: collections.namedtuple
  |         ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `typing.NamedTuple`


error[PYI024]: Use `typing.NamedTuple` instead of `collections.namedtuple`
 --> src/mdtest_snippet.py:9:9
  |
9 | person: namedtuple
  |         ^^^^^^^^^^
help: Replace with `typing.NamedTuple`


error[PYI024]: Use `typing.NamedTuple` instead of `collections.namedtuple`
  --> src/mdtest_snippet.py:12:10
   |
12 | person = namedtuple("Person", ["name", "age"])
   |          ^^^^^^^^^^
help: Replace with `typing.NamedTuple`
```
