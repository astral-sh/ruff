# `float-equality-comparison` (`RUF069`)

```toml
target-version = "py315"
lint.select = ["RUF069"]
lint.preview = true
```

## Floating-point equality

Ordinary identity, integer equality, and ordering tests are accepted.

```py
a = 1.0
b = 2.0
x = 99

if a is None:
    ...
if a == 1:
    ...
if a != b:
    ...
if a > 1.0:
    ...
```

Equality or inequality involving a floating-point value is reported. The diagnostic normalizes
spacing in its message.

<!-- fmt:off -->

```py
# snapshot: float-equality-comparison
assert x == 0.0
# snapshot: float-equality-comparison
print(3.14 != a)
# error: 4 [float-equality-comparison] "Unreliable floating point equality comparison `x == 0.3`"
if x == 0.3: ...
# snapshot: float-equality-comparison
if x ==       0.42: ...
```

```snapshot
error[RUF069]: Unreliable floating point equality comparison `x == 0.0`
  --> src/mdtest_snippet.py:14:8
   |
14 | assert x == 0.0
   |        ^^^^^^^^


error[RUF069]: Unreliable floating point equality comparison `3.14 != a`
  --> src/mdtest_snippet.py:16:7
   |
16 | print(3.14 != a)
   |       ^^^^^^^^^


error[RUF069]: Unreliable floating point equality comparison `x == 0.42`
  --> src/mdtest_snippet.py:20:4
   |
20 | if x ==       0.42: ...
   |    ^^^^^^^^^^^^^^^
```

<!-- fmt:on -->

A floating-point arithmetic expression can establish the comparison’s type.

```py
def foo(a, b):
    # snapshot: float-equality-comparison
    return a == b - 0.1
```

```snapshot
error[RUF069]: Unreliable floating point equality comparison `a == b - 0.1`
  --> src/mdtest_snippet.py:23:12
   |
23 |     return a == b - 0.1
   |            ^^^^^^^^^^^^
```

Chained comparisons are checked pair by pair; two neighboring reported pairs can overlap.

```py
# snapshot: float-equality-comparison
# snapshot: float-equality-comparison
print(x == 3.0 == 3.0)
# error: 7 [float-equality-comparison] "Unreliable floating point equality comparison `1.0 == x`"
print(1.0 == x == 2)
```

```snapshot
error[RUF069]: Unreliable floating point equality comparison `x == 3.0`
  --> src/mdtest_snippet.py:26:7
   |
26 | print(x == 3.0 == 3.0)
   |       ^^^^^^^^


error[RUF069]: Unreliable floating point equality comparison `3.0 == 3.0`
  --> src/mdtest_snippet.py:26:12
   |
26 | print(x == 3.0 == 3.0)
   |            ^^^^^^^^^^
```

Recognized float calls, arithmetic, unary operators, and assignment expressions are checked too.

```py
# snapshot: float-equality-comparison
assert x == float(1)
# snapshot: float-equality-comparison
assert (a + b) == 1.0
# error: 8 [float-equality-comparison] "Unreliable floating point equality comparison `-x == 1.0`"
assert -x == 1.0
# snapshot: float-equality-comparison
assert -x == -1.0
# error: 8 [float-equality-comparison] "Unreliable floating point equality comparison `x**2 == 4.0`"
assert x**2 == 4.0
# error: 8 [float-equality-comparison] "Unreliable floating point equality comparison `x / 2 == 1.5`"
assert x / 2 == 1.5
# snapshot: float-equality-comparison
assert (y := x + 1.0) == 2.0
```

```snapshot
error[RUF069]: Unreliable floating point equality comparison `x == float(1)`
  --> src/mdtest_snippet.py:30:8
   |
30 | assert x == float(1)
   |        ^^^^^^^^^^^^^


error[RUF069]: Unreliable floating point equality comparison `a + b == 1.0`
  --> src/mdtest_snippet.py:32:9
   |
32 | assert (a + b) == 1.0
   |         ^^^^^^^^^^^^^


error[RUF069]: Unreliable floating point equality comparison `-x == -1.0`
  --> src/mdtest_snippet.py:36:8
   |
36 | assert -x == -1.0
   |        ^^^^^^^^^^


error[RUF069]: Unreliable floating point equality comparison `y := x + 1.0 == 2.0`
  --> src/mdtest_snippet.py:42:9
   |
42 | assert (y := x + 1.0) == 2.0
   |         ^^^^^^^^^^^^^^^^^^^^
```

Comprehension filters are checked, while comparisons without a known floating-point operand are
accepted.

```py
# error: 26 [float-equality-comparison] "Unreliable floating point equality comparison `i == 1.0`"
[i for i in range(10) if i == 1.0]
# error: 26 [float-equality-comparison] "Unreliable floating point equality comparison `i != 2.0`"
{i for i in range(10) if i != 2.0}

assert x / 2 == 1  # ok
assert (x / 2) == (y / 3)  # ok
```

Path comparisons are unrelated; multiplying by a `float` result still produces a floating-point
comparison.

```py
assert Path(__file__).parent / ".txt" == 1


def foo(a, b):
    # snapshot: float-equality-comparison
    return a == b * float("2")
```

```snapshot
error[RUF069]: Unreliable floating point equality comparison `a == b * float("2")`
  --> src/mdtest_snippet.py:55:12
   |
55 |     return a == b * float("2")
   |            ^^^^^^^^^^^^^^^^^^^
```

Complex values and conditional expressions are recognized. An assignment expression alone does not
establish a floating-point result.

```py
# snapshot: float-equality-comparison
assert complex(0.3, 0.2) == complex(0.1 + 0.2, 0.1 + 0.1)

assert (y := x / 2) == 1  # ok

# snapshot: float-equality-comparison
assert (0.3 if x > 0 else 1) == 0.1 + 0.2
```

```snapshot
error[RUF069]: Unreliable floating point equality comparison `complex(0.3, 0.2) == complex(0.1 + 0.2, 0.1 + 0.1)`
  --> src/mdtest_snippet.py:57:8
   |
57 | assert complex(0.3, 0.2) == complex(0.1 + 0.2, 0.1 + 0.1)
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[RUF069]: Unreliable floating point equality comparison `0.3 if x > 0 else 1 == 0.1 + 0.2`
  --> src/mdtest_snippet.py:62:9
   |
62 | assert (0.3 if x > 0 else 1) == 0.1 + 0.2
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Comparisons involving known infinite values are accepted.

```py
def _():
    import math

    inf = float("inf")

    assert inf == float("inf")  # ok

    assert float("-inf") == float("-infinity")  # ok

    assert float("infinity") == float("inf")  # ok

    assert math.inf == 1e300 * 1e300  # ok

    assert complex("inf") == inf  # ok
```

`pytest.approx` is accepted as an explicit approximate comparison.

```py
def _pytest():
    import pytest

    assert pytest.approx(1 / 3, rel=1e-6) == 0.333333  # ok
```

Known infinity constants from NumPy, Torch, and `cmath` are accepted as well.

```py
def _numpy_torch():
    from numpy import inf as numpy_inf
    from torch import inf as torch_inf

    assert numpy_inf == 1e300 * 1e300  # ok

    assert torch_inf == 1e300 * 1e300  # ok


def _cmath():
    import cmath

    assert cmath.inf == 1e300 * 1e300  # ok

    assert cmath.infj == complex(0, 1e300 * 1e300)  # ok
```

A floating-point divisor also makes the comparison reportable.

```py
# snapshot: float-equality-comparison
assert x / 2.0 == 1
```

```snapshot
error[RUF069]: Unreliable floating point equality comparison `x / 2.0 == 1`
  --> src/mdtest_snippet.py:97:8
   |
97 | assert x / 2.0 == 1
   |        ^^^^^^^^^^^^
```

Division involving `Decimal` is not inferred to produce a float.

```py
def _decimal_division():
    from decimal import Decimal

    a = Decimal("2")
    b = Decimal("1")

    assert a / 2 == b  # ok
    assert 2 / a == b  # ok
```
