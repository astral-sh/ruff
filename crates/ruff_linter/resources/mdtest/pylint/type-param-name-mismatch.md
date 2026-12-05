# `type-param-name-mismatch` (`PLC0132`)

```toml
target-version = "py315"
lint.select = ["PLC0132"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Names assigned to typing factories

The string passed to `TypeVar` should match the assignment target, whether positional or named.

```py
from typing import TypeVar, ParamSpec, NewType, TypeVarTuple


# snapshot: type-param-name-mismatch
X = TypeVar("T")
# snapshot: type-param-name-mismatch
X = TypeVar(name="T")
```

```snapshot
error[PLC0132]: `TypeVar` name `T` does not match assigned variable name `X`
 --> src/mdtest_snippet.py:5:5
  |
5 | X = TypeVar("T")
  |     ^^^^^^^^^^^^


error[PLC0132]: `TypeVar` name `T` does not match assigned variable name `X`
 --> src/mdtest_snippet.py:7:5
  |
7 | X = TypeVar(name="T")
  |     ^^^^^^^^^^^^^^^^^
```

The same rule applies to `ParamSpec`.

```py
# snapshot: type-param-name-mismatch
Y = ParamSpec("T")
# snapshot: type-param-name-mismatch
Y = ParamSpec(name="T")
```

```snapshot
error[PLC0132]: `ParamSpec` name `T` does not match assigned variable name `Y`
 --> src/mdtest_snippet.py:9:5
  |
9 | Y = ParamSpec("T")
  |     ^^^^^^^^^^^^^^


error[PLC0132]: `ParamSpec` name `T` does not match assigned variable name `Y`
  --> src/mdtest_snippet.py:11:5
   |
11 | Y = ParamSpec(name="T")
   |     ^^^^^^^^^^^^^^^^^^^
```

`NewType` names are checked too.

```py
# snapshot: type-param-name-mismatch
Z = NewType("T", int)
# snapshot: type-param-name-mismatch
Z = NewType(name="T", tp=int)
```

```snapshot
error[PLC0132]: `NewType` name `T` does not match assigned variable name `Z`
  --> src/mdtest_snippet.py:13:5
   |
13 | Z = NewType("T", int)
   |     ^^^^^^^^^^^^^^^^^


error[PLC0132]: `NewType` name `T` does not match assigned variable name `Z`
  --> src/mdtest_snippet.py:15:5
   |
15 | Z = NewType(name="T", tp=int)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^
```

The name passed to `TypeVarTuple` should match its target.

```py
# snapshot: type-param-name-mismatch
Ws = TypeVarTuple("Ts")
# snapshot: type-param-name-mismatch
Ws = TypeVarTuple(name="Ts")
```

```snapshot
error[PLC0132]: `TypeVarTuple` name `Ts` does not match assigned variable name `Ws`
  --> src/mdtest_snippet.py:17:6
   |
17 | Ws = TypeVarTuple("Ts")
   |      ^^^^^^^^^^^^^^^^^^


error[PLC0132]: `TypeVarTuple` name `Ts` does not match assigned variable name `Ws`
  --> src/mdtest_snippet.py:19:6
   |
19 | Ws = TypeVarTuple(name="Ts")
   |      ^^^^^^^^^^^^^^^^^^^^^^^
```

Matching names are accepted for all four factories.

```py
T = TypeVar("T")
T = TypeVar(name="T")

T = ParamSpec("T")
T = ParamSpec(name="T")

T = NewType("T", int)
T = NewType(name="T", tp=int)

Ts = TypeVarTuple("Ts")
Ts = TypeVarTuple(name="Ts")
```

This rule does not report non-string or non-literal name arguments.

```py
T = TypeVar(some_str)
T = TypeVar(name=some_str)
T = TypeVar(1)
T = TypeVar(name=1)
T = ParamSpec(some_str)
T = ParamSpec(name=some_str)
T = ParamSpec(1)
T = ParamSpec(name=1)
T = NewType(some_str, int)
T = NewType(name=some_str, tp=int)
T = NewType(1, int)
T = NewType(name=1, tp=int)
Ts = TypeVarTuple(some_str)
Ts = TypeVarTuple(name=some_str)
Ts = TypeVarTuple(1)
Ts = TypeVarTuple(name=1)
```

Calls without name arguments are also outside this check.

```py
T = TypeVar()
T = ParamSpec()
T = NewType()
T = NewType(tp=int)
Ts = TypeVarTuple()
```
