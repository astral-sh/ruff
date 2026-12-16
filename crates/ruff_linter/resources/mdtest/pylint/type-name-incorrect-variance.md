# `type-name-incorrect-variance` (`PLC0105`)

```toml
target-version = "py315"
lint.select = ["PLC0105"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Variance reflected in names

A covariant type variable conventionally ends in `_co`, and a contravariant one ends in `_contra`.

```py
from typing import ParamSpec, TypeVar


# snapshot: type-name-incorrect-variance
T = TypeVar("T", covariant=True)
# error: 5 [type-name-incorrect-variance] "`TypeVar` name "T" does not reflect its covariance; consider renaming it to "T_co""
T = TypeVar("T", covariant=True, contravariant=False)
# snapshot: type-name-incorrect-variance
T = TypeVar("T", contravariant=True)
# error: 5 [type-name-incorrect-variance] "`TypeVar` name "T" does not reflect its contravariance; consider renaming it to "T_contra""
T = TypeVar("T", covariant=False, contravariant=True)
```

```snapshot
error[PLC0105]: `TypeVar` name "T" does not reflect its covariance; consider renaming it to "T_co"
 --> src/mdtest_snippet.py:5:5
  |
5 | T = TypeVar("T", covariant=True)
  |     ^^^^^^^


error[PLC0105]: `TypeVar` name "T" does not reflect its contravariance; consider renaming it to "T_contra"
 --> src/mdtest_snippet.py:9:5
  |
9 | T = TypeVar("T", contravariant=True)
  |     ^^^^^^^
```

The same naming check applies to parameter specifications.

```py
# snapshot: type-name-incorrect-variance
P = ParamSpec("P", covariant=True)
# error: 5 [type-name-incorrect-variance] "`ParamSpec` name "P" does not reflect its covariance; consider renaming it to "P_co""
P = ParamSpec("P", covariant=True, contravariant=False)
# snapshot: type-name-incorrect-variance
P = ParamSpec("P", contravariant=True)
# error: 5 [type-name-incorrect-variance] "`ParamSpec` name "P" does not reflect its contravariance; consider renaming it to "P_contra""
P = ParamSpec("P", covariant=False, contravariant=True)
```

```snapshot
error[PLC0105]: `ParamSpec` name "P" does not reflect its covariance; consider renaming it to "P_co"
  --> src/mdtest_snippet.py:13:5
   |
13 | P = ParamSpec("P", covariant=True)
   |     ^^^^^^^^^


error[PLC0105]: `ParamSpec` name "P" does not reflect its contravariance; consider renaming it to "P_contra"
  --> src/mdtest_snippet.py:17:5
   |
17 | P = ParamSpec("P", contravariant=True)
   |     ^^^^^^^^^
```

A `_co` suffix is misleading when a type variable is invariant or contravariant.

```py
# snapshot: type-name-incorrect-variance
T_co = TypeVar("T_co")
# error: 8 [type-name-incorrect-variance] "`TypeVar` name "T_co" does not reflect its invariance; consider renaming it to "T""
T_co = TypeVar("T_co", covariant=False)
# error: 8 [type-name-incorrect-variance] "`TypeVar` name "T_co" does not reflect its invariance; consider renaming it to "T""
T_co = TypeVar("T_co", contravariant=False)
# error: 8 [type-name-incorrect-variance] "`TypeVar` name "T_co" does not reflect its invariance; consider renaming it to "T""
T_co = TypeVar("T_co", covariant=False, contravariant=False)
# snapshot: type-name-incorrect-variance
T_co = TypeVar("T_co", contravariant=True)
# error: 8 [type-name-incorrect-variance] "`TypeVar` name "T_co" does not reflect its contravariance; consider renaming it to "T_contra""
T_co = TypeVar("T_co", covariant=False, contravariant=True)
```

```snapshot
error[PLC0105]: `TypeVar` name "T_co" does not reflect its invariance; consider renaming it to "T"
  --> src/mdtest_snippet.py:21:8
   |
21 | T_co = TypeVar("T_co")
   |        ^^^^^^^


error[PLC0105]: `TypeVar` name "T_co" does not reflect its contravariance; consider renaming it to "T_contra"
  --> src/mdtest_snippet.py:29:8
   |
29 | T_co = TypeVar("T_co", contravariant=True)
   |        ^^^^^^^
```

Parameter specifications with a misleading `_co` suffix are reported too.

```py
# snapshot: type-name-incorrect-variance
P_co = ParamSpec("P_co")
# error: 8 [type-name-incorrect-variance] "`ParamSpec` name "P_co" does not reflect its invariance; consider renaming it to "P""
P_co = ParamSpec("P_co", covariant=False)
# error: 8 [type-name-incorrect-variance] "`ParamSpec` name "P_co" does not reflect its invariance; consider renaming it to "P""
P_co = ParamSpec("P_co", contravariant=False)
# error: 8 [type-name-incorrect-variance] "`ParamSpec` name "P_co" does not reflect its invariance; consider renaming it to "P""
P_co = ParamSpec("P_co", covariant=False, contravariant=False)
# snapshot: type-name-incorrect-variance
P_co = ParamSpec("P_co", contravariant=True)
# error: 8 [type-name-incorrect-variance] "`ParamSpec` name "P_co" does not reflect its contravariance; consider renaming it to "P_contra""
P_co = ParamSpec("P_co", covariant=False, contravariant=True)
```

```snapshot
error[PLC0105]: `ParamSpec` name "P_co" does not reflect its invariance; consider renaming it to "P"
  --> src/mdtest_snippet.py:33:8
   |
33 | P_co = ParamSpec("P_co")
   |        ^^^^^^^^^


error[PLC0105]: `ParamSpec` name "P_co" does not reflect its contravariance; consider renaming it to "P_contra"
  --> src/mdtest_snippet.py:41:8
   |
41 | P_co = ParamSpec("P_co", contravariant=True)
   |        ^^^^^^^^^
```

A `_contra` suffix is misleading on an invariant or covariant type variable.

```py
# snapshot: type-name-incorrect-variance
T_contra = TypeVar("T_contra")
# error: 12 [type-name-incorrect-variance] "`TypeVar` name "T_contra" does not reflect its invariance; consider renaming it to "T""
T_contra = TypeVar("T_contra", covariant=False)
# error: 12 [type-name-incorrect-variance] "`TypeVar` name "T_contra" does not reflect its invariance; consider renaming it to "T""
T_contra = TypeVar("T_contra", contravariant=False)
# error: 12 [type-name-incorrect-variance] "`TypeVar` name "T_contra" does not reflect its invariance; consider renaming it to "T""
T_contra = TypeVar("T_contra", covariant=False, contravariant=False)
# snapshot: type-name-incorrect-variance
T_contra = TypeVar("T_contra", covariant=True)
# error: 12 [type-name-incorrect-variance] "`TypeVar` name "T_contra" does not reflect its covariance; consider renaming it to "T_co""
T_contra = TypeVar("T_contra", covariant=True, contravariant=False)
```

```snapshot
error[PLC0105]: `TypeVar` name "T_contra" does not reflect its invariance; consider renaming it to "T"
  --> src/mdtest_snippet.py:45:12
   |
45 | T_contra = TypeVar("T_contra")
   |            ^^^^^^^


error[PLC0105]: `TypeVar` name "T_contra" does not reflect its covariance; consider renaming it to "T_co"
  --> src/mdtest_snippet.py:53:12
   |
53 | T_contra = TypeVar("T_contra", covariant=True)
   |            ^^^^^^^
```

The corresponding parameter-specification names are checked as well.

```py
# snapshot: type-name-incorrect-variance
P_contra = ParamSpec("P_contra")
# error: 12 [type-name-incorrect-variance] "`ParamSpec` name "P_contra" does not reflect its invariance; consider renaming it to "P""
P_contra = ParamSpec("P_contra", covariant=False)
# error: 12 [type-name-incorrect-variance] "`ParamSpec` name "P_contra" does not reflect its invariance; consider renaming it to "P""
P_contra = ParamSpec("P_contra", contravariant=False)
# error: 12 [type-name-incorrect-variance] "`ParamSpec` name "P_contra" does not reflect its invariance; consider renaming it to "P""
P_contra = ParamSpec("P_contra", covariant=False, contravariant=False)
# snapshot: type-name-incorrect-variance
P_contra = ParamSpec("P_contra", covariant=True)
# error: 12 [type-name-incorrect-variance] "`ParamSpec` name "P_contra" does not reflect its covariance; consider renaming it to "P_co""
P_contra = ParamSpec("P_contra", covariant=True, contravariant=False)
```

```snapshot
error[PLC0105]: `ParamSpec` name "P_contra" does not reflect its invariance; consider renaming it to "P"
  --> src/mdtest_snippet.py:57:12
   |
57 | P_contra = ParamSpec("P_contra")
   |            ^^^^^^^^^


error[PLC0105]: `ParamSpec` name "P_contra" does not reflect its covariance; consider renaming it to "P_co"
  --> src/mdtest_snippet.py:65:12
   |
65 | P_contra = ParamSpec("P_contra", covariant=True)
   |            ^^^^^^^^^
```

An invariant variable or parameter specification without a variance suffix is accepted.

```py
T = TypeVar("T")
T = TypeVar("T", covariant=False)
T = TypeVar("T", contravariant=False)
T = TypeVar("T", covariant=False, contravariant=False)
P = ParamSpec("P")
P = ParamSpec("P", covariant=False)
P = ParamSpec("P", contravariant=False)
P = ParamSpec("P", covariant=False, contravariant=False)
```

A `_co` suffix agrees with covariance.

```py
T_co = TypeVar("T_co", covariant=True)
T_co = TypeVar("T_co", covariant=True, contravariant=False)
P_co = ParamSpec("P_co", covariant=True)
P_co = ParamSpec("P_co", covariant=True, contravariant=False)
```

A `_contra` suffix agrees with contravariance.

```py
T_contra = TypeVar("T_contra", contravariant=True)
T_contra = TypeVar("T_contra", covariant=False, contravariant=True)
P_contra = ParamSpec("P_contra", contravariant=True)
P_contra = ParamSpec("P_contra", covariant=False, contravariant=True)
```

Enabling both variance flags is handled by a separate rule, so this check reports no naming
mismatch.

```py
T = TypeVar("T", covariant=True, contravariant=True)
P = ParamSpec("P", covariant=True, contravariant=True)
T_co = TypeVar("T_co", covariant=True, contravariant=True)
P_co = ParamSpec("P_co", covariant=True, contravariant=True)
T_contra = TypeVar("T_contra", covariant=True, contravariant=True)
P_contra = ParamSpec("P_contra", covariant=True, contravariant=True)
```
