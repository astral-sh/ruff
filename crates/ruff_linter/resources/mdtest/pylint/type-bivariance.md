# `type-bivariance` (`PLC0131`)

```toml
target-version = "py315"
lint.select = ["PLC0131"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Mutually exclusive variance flags

A `TypeVar` cannot be both covariant and contravariant.

```py
from typing import ParamSpec, TypeVar


# snapshot: type-bivariance
T = TypeVar("T", covariant=True, contravariant=True)
# snapshot: type-bivariance
T = TypeVar(name="T", covariant=True, contravariant=True)
```

```snapshot
error[PLC0131]: `TypeVar` "T" cannot be both covariant and contravariant
 --> src/mdtest_snippet.py:5:5
  |
5 | T = TypeVar("T", covariant=True, contravariant=True)
  |     ^^^^^^^


error[PLC0131]: `TypeVar` "T" cannot be both covariant and contravariant
 --> src/mdtest_snippet.py:7:5
  |
7 | T = TypeVar(name="T", covariant=True, contravariant=True)
  |     ^^^^^^^
```

Ruff reports the same conflicting flags on `ParamSpec`.

```py
# snapshot: type-bivariance
T = ParamSpec("T", covariant=True, contravariant=True)
# snapshot: type-bivariance
T = ParamSpec(name="T", covariant=True, contravariant=True)
```

```snapshot
error[PLC0131]: `ParamSpec` "T" cannot be both covariant and contravariant
 --> src/mdtest_snippet.py:9:5
  |
9 | T = ParamSpec("T", covariant=True, contravariant=True)
  |     ^^^^^^^^^


error[PLC0131]: `ParamSpec` "T" cannot be both covariant and contravariant
  --> src/mdtest_snippet.py:11:5
   |
11 | T = ParamSpec(name="T", covariant=True, contravariant=True)
   |     ^^^^^^^^^
```

A `TypeVar` with at most one enabled variance flag is accepted.

```py
T = TypeVar("T")
T = TypeVar("T", covariant=False)
T = TypeVar("T", contravariant=False)
T = TypeVar("T", covariant=False, contravariant=False)
T = TypeVar("T", covariant=True)
T = TypeVar("T", covariant=True, contravariant=False)
T = TypeVar(name="T", covariant=True, contravariant=False)
T = TypeVar(name="T", covariant=True)
T = TypeVar("T", contravariant=True)
T = TypeVar("T", covariant=False, contravariant=True)
T = TypeVar(name="T", covariant=False, contravariant=True)
T = TypeVar(name="T", contravariant=True)
```

The corresponding `ParamSpec` combinations are accepted too.

```py
T = ParamSpec("T")
T = ParamSpec("T", covariant=False)
T = ParamSpec("T", contravariant=False)
T = ParamSpec("T", covariant=False, contravariant=False)
T = ParamSpec("T", covariant=True)
T = ParamSpec("T", covariant=True, contravariant=False)
T = ParamSpec(name="T", covariant=True, contravariant=False)
T = ParamSpec(name="T", covariant=True)
T = ParamSpec("T", contravariant=True)
T = ParamSpec("T", covariant=False, contravariant=True)
T = ParamSpec(name="T", covariant=False, contravariant=True)
T = ParamSpec(name="T", contravariant=True)
```
