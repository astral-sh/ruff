# `public-type-var-in-stub` (`PYI001`)

```toml
target-version = "py315"
lint.select = ["PYI001"]
```

## Private type parameters

Module-level `TypeVar`, `TypeVarTuple`, and `ParamSpec` declarations in a stub use private names.

```pyi
from typing import ParamSpec, TypeVar, TypeVarTuple
```

```pyi
# snapshot: public-type-var-in-stub
T = TypeVar("T")
```

```snapshot
error[PYI001]: Name of private `TypeVar` must start with `_`
 --> src/mdtest_snippet.pyi:3:5
  |
3 | T = TypeVar("T")
  |     ^^^^^^^^^^^^
```

```pyi
# snapshot: public-type-var-in-stub
TTuple = TypeVarTuple("TTuple")
```

```snapshot
error[PYI001]: Name of private `TypeVarTuple` must start with `_`
 --> src/mdtest_snippet.pyi:5:10
  |
5 | TTuple = TypeVarTuple("TTuple")
  |          ^^^^^^^^^^^^^^^^^^^^^^
```

```pyi
# snapshot: public-type-var-in-stub
P = ParamSpec("P")
```

```snapshot
error[PYI001]: Name of private `ParamSpec` must start with `_`
 --> src/mdtest_snippet.pyi:7:5
  |
7 | P = ParamSpec("P")
  |     ^^^^^^^^^^^^^^
```

Names beginning with `_` and local declarations are accepted.

```pyi
_T = TypeVar("_T")
_TTuple = TypeVarTuple("_TTuple")
_P = ParamSpec("_P")

def f():
    T = TypeVar("T")
```

## Python source

The private-name restriction does not apply to runtime modules.

```py
from typing import ParamSpec, TypeVar, TypeVarTuple

T = TypeVar("T")
TTuple = TypeVarTuple("TTuple")
P = ParamSpec("P")
_T = TypeVar("_T")
_TTuple = TypeVarTuple("_TTuple")
_P = ParamSpec("_P")


def f():
    T = TypeVar("T")
```
