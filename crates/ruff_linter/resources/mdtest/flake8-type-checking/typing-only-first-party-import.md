# First-party imports with future annotations (`TC001`)

```toml
target-version = "py315"
lint.select = ["TC001"]
lint.future-annotations = true
lint.flake8-type-checking.quote-annotations = true
```

With future annotations enabled, a first-party import used only for annotations can be deferred.

## Existing future import

An existing future import remains in place while the relative member import becomes lazy.

`flake8_type_checking/TC001_future_present.py`:

```py
from __future__ import annotations

# snapshot: typing-only-first-party-import
from . import first_party


def f(x: first_party.foo): ...
```

```snapshot
error[TC001]: Make application import `.first_party` lazy
 --> src/flake8_type_checking/TC001_future_present.py:4:15
  |
4 | from . import first_party
  |               ^^^^^^^^^^^
help: Convert to a lazy import (or move into a type-checking block)
  |
3 | # snapshot: typing-only-first-party-import
  - from . import first_party
4 + lazy from . import first_party
5 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Evaluated type expressions and union annotations

Type parameter bounds and defaults and type alias values can be evaluated at runtime, so their imports remain available.

```py
def g():
    from . import foo

    class C[T: foo.Ty]: ...


def h():
    from . import foo

    def f[T: foo.Ty](x: T): ...


def i():
    from . import foo

    type Alias[T: foo.Ty] = list[T]
```

```py
def j():
    from . import foo

    class C[T = foo.Ty]: ...


def k():
    from . import foo

    def f[T = foo.Ty](x: T): ...


def l():
    from . import foo

    type Alias[T = foo.Ty] = list[T]


def m():
    from . import foo

    type Alias = foo.Ty
```

An import used only by union annotations can move into a type-checking block. The fix adds `TYPE_CHECKING` to the existing `typing` import.

```py
from typing import Union


def n():
    # snapshot: typing-only-first-party-import
    from . import foo

    def f(x: Union[foo.Ty, int]): ...
    def g(x: foo.Ty | int): ...
```

```snapshot
error[TC001]: Move application import `.foo` into a type-checking block
  --> src/mdtest_snippet.py:44:19
   |
44 |     from . import foo
   |                   ^^^
help: Move into type-checking block
   |
38 |     type Alias = foo.Ty
   - from typing import Union
39 + from typing import Union, TYPE_CHECKING
40 +
41 + if TYPE_CHECKING:
42 +     from . import foo
43 |
44 |
45 | def n():
46 |     # snapshot: typing-only-first-party-import
   -     from . import foo
47 |
   |
note: This is an unsafe fix and may change runtime behavior
```

An import also used by the function body remains at runtime.

```py
def o():
    from . import foo

    def f(x: foo.Ty):
        return foo.Ty()
```

## Import categories

With future annotations and annotation quoting both enabled, Ruff prefers a lazy import for each import category.

```toml
target-version = "py315"
src = []
lint.select = ["TC001", "TC002", "TC003"]
lint.future-annotations = true
lint.flake8-type-checking.quote-annotations = true
```

```py
# snapshot: typing-only-standard-library-import
from collections import Counter

# snapshot: typing-only-third-party-import
from elsewhere import third_party

# snapshot: typing-only-first-party-import
from . import first_party


def f(x: first_party.foo): ...
def g(x: third_party.bar): ...
def h(x: Counter): ...
```

```snapshot
error[TC003]: Make standard library import `collections.Counter` lazy
 --> src/mdtest_snippet.py:2:25
  |
2 | from collections import Counter
  |                         ^^^^^^^
help: Convert to a lazy import (or move into a type-checking block)
  |
1 | # snapshot: typing-only-standard-library-import
  - from collections import Counter
2 + lazy from collections import Counter
3 |
  |
note: This is an unsafe fix and may change runtime behavior


error[TC002]: Make third-party import `elsewhere.third_party` lazy
 --> src/mdtest_snippet.py:5:23
  |
5 | from elsewhere import third_party
  |                       ^^^^^^^^^^^
help: Convert to a lazy import (or move into a type-checking block)
  |
4 | # snapshot: typing-only-third-party-import
  - from elsewhere import third_party
5 + lazy from elsewhere import third_party
6 |
  |
note: This is an unsafe fix and may change runtime behavior


error[TC001]: Make application import `.first_party` lazy
 --> src/mdtest_snippet.py:8:15
  |
8 | from . import first_party
  |               ^^^^^^^^^^^
help: Convert to a lazy import (or move into a type-checking block)
  |
7 | # snapshot: typing-only-first-party-import
  - from . import first_party
8 + lazy from . import first_party
9 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Nested import without an existing typing import

A nested import moves into a new type-checking block. The fix also adds the `TYPE_CHECKING` import.

```py
def f():
    # snapshot: typing-only-first-party-import
    from . import first_party

    def f(x: first_party.foo): ...
```

```snapshot
error[TC001]: Move application import `.first_party` into a type-checking block
 --> src/mdtest_snippet.py:3:19
  |
3 |     from . import first_party
  |                   ^^^^^^^^^^^
help: Move into type-checking block
  |
1 + from typing import TYPE_CHECKING
2 +
3 + if TYPE_CHECKING:
4 +     from . import first_party
5 | def f():
6 |     # snapshot: typing-only-first-party-import
  -     from . import first_party
7 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Runtime imports from the same module

In non-strict mode, an import remains available at runtime when a sibling import implicitly loads the same module. This also applies to a runtime-used submodule ([#23185](https://github.com/astral-sh/ruff/issues/23185)).

```toml
target-version = "py315"
src = []
lint.select = ["TC001", "TC002", "TC003"]
lint.future-annotations = true
lint.flake8-type-checking.strict = false
```

```py
def from_collections_abc():
    # `Set` is used at runtime, so `Iterable` is implicitly available at runtime.
    from collections.abc import Iterable, Set

    def f(x: Iterable[int]) -> Set[int]:
        return Set(x)


def from_pkg():
    # `pkg` is used at runtime, `A` is typing-only but implicitly runtime-available
    # via `pkg`.
    import pkg
    from pkg import A

    def test(value: A):
        return pkg.B()


def submodule_implicit():
    # `pkg.bar` is used at runtime, which implicitly makes `pkg` available.
    import pkg
    import pkg.bar

    def test(value: pkg.A):
        return pkg.bar.B()
```
