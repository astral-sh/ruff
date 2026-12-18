# `unused-private-type-var` (`PYI018`)

```toml
target-version = "py315"
lint.select = ["PYI018"]
```

## Unused type parameters

An unused private `TypeVar`, `TypeVarTuple`, or `ParamSpec` can be removed with an unsafe fix.

```pyi
import typing
import typing_extensions
from typing import TypeVar
from typing_extensions import ParamSpec, TypeVarTuple

# snapshot: unused-private-type-var
_T = typing.TypeVar("_T")
```

```snapshot
error[PYI018]: Private TypeVar `_T` is never used
 --> src/mdtest_snippet.pyi:7:1
  |
7 | _T = typing.TypeVar("_T")
  | ^^
help: Remove unused private TypeVar `_T`
  |
6 | # snapshot: unused-private-type-var
  - _T = typing.TypeVar("_T")
7 | # snapshot: unused-private-type-var
  |
note: This is an unsafe fix and may change runtime behavior
```

```pyi
# snapshot: unused-private-type-var
_Ts = typing_extensions.TypeVarTuple("_Ts")
```

```snapshot
error[PYI018]: Private TypeVarTuple `_Ts` is never used
 --> src/mdtest_snippet.pyi:9:1
  |
9 | _Ts = typing_extensions.TypeVarTuple("_Ts")
  | ^^^
help: Remove unused private TypeVarTuple `_Ts`
  |
8 | # snapshot: unused-private-type-var
  - _Ts = typing_extensions.TypeVarTuple("_Ts")
9 | # snapshot: unused-private-type-var
  |
note: This is an unsafe fix and may change runtime behavior
```

```pyi
# snapshot: unused-private-type-var
_P = ParamSpec("_P")
```

```snapshot
error[PYI018]: Private ParamSpec `_P` is never used
  --> src/mdtest_snippet.pyi:11:1
   |
11 | _P = ParamSpec("_P")
   | ^^
help: Remove unused private ParamSpec `_P`
   |
10 | # snapshot: unused-private-type-var
   - _P = ParamSpec("_P")
11 | # error: [unused-private-type-var] "Private ParamSpec `_P2` is never used"
   |
note: This is an unsafe fix and may change runtime behavior
```

```pyi
# error: [unused-private-type-var] "Private ParamSpec `_P2` is never used"
_P2 = typing.ParamSpec("_P2")
# error: [unused-private-type-var] "Private TypeVarTuple `_Ts2` is never used"
_Ts2 = TypeVarTuple("_Ts2")
```

Used type parameters and declarations with multiple assignment targets are accepted.

```pyi
_UsedTypeVar = TypeVar("_UsedTypeVar")

def func(arg: _UsedTypeVar) -> _UsedTypeVar: ...

_A, _B = TypeVar("_A"), TypeVar("_B")
_C = _D = TypeVar("_C")
```

## Private type parameters in Python source

Ruff also reports unused private type parameters in Python modules. Removing their assignments is
unsafe; parameters used in an annotation and assignments with several targets are accepted.

```py
import typing
import typing_extensions
from typing import TypeVar
from typing_extensions import ParamSpec, TypeVarTuple

# snapshot: unused-private-type-var
_T = typing.TypeVar("_T")
# snapshot: unused-private-type-var
_Ts = typing_extensions.TypeVarTuple("_Ts")
# snapshot: unused-private-type-var
_P = ParamSpec("_P")
# error: 1 [unused-private-type-var] "Private ParamSpec `_P2` is never used"
_P2 = typing.ParamSpec("_P2")
# error: 1 [unused-private-type-var] "Private TypeVarTuple `_Ts2` is never used"
_Ts2 = TypeVarTuple("_Ts2")

# OK
_UsedTypeVar = TypeVar("_UsedTypeVar")


def func(arg: _UsedTypeVar) -> _UsedTypeVar: ...


_A, _B = TypeVar("_A"), TypeVar("_B")
_C = _D = TypeVar("_C")
```

```snapshot
error[PYI018]: Private TypeVar `_T` is never used
 --> src/mdtest_snippet.py:7:1
  |
7 | _T = typing.TypeVar("_T")
  | ^^
help: Remove unused private TypeVar `_T`
  |
6 | # snapshot: unused-private-type-var
  - _T = typing.TypeVar("_T")
7 | # snapshot: unused-private-type-var
  |
note: This is an unsafe fix and may change runtime behavior


error[PYI018]: Private TypeVarTuple `_Ts` is never used
 --> src/mdtest_snippet.py:9:1
  |
9 | _Ts = typing_extensions.TypeVarTuple("_Ts")
  | ^^^
help: Remove unused private TypeVarTuple `_Ts`
  |
8 | # snapshot: unused-private-type-var
  - _Ts = typing_extensions.TypeVarTuple("_Ts")
9 | # snapshot: unused-private-type-var
  |
note: This is an unsafe fix and may change runtime behavior


error[PYI018]: Private ParamSpec `_P` is never used
  --> src/mdtest_snippet.py:11:1
   |
11 | _P = ParamSpec("_P")
   | ^^
help: Remove unused private ParamSpec `_P`
   |
10 | # snapshot: unused-private-type-var
   - _P = ParamSpec("_P")
11 | # error: 1 [unused-private-type-var] "Private ParamSpec `_P2` is never used"
   |
note: This is an unsafe fix and may change runtime behavior
```
