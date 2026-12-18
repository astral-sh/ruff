# `decimal-from-float-literal` (`RUF032`)

```toml
target-version = "py315"
lint.select = ["RUF032"]
```

## Qualified Decimal calls

A `Decimal` created from a float literal can preserve the binary approximation instead of the
intended decimal value. Ruff offers an unsafe replacement with a string literal.

```py
import decimal
```

Integer and string inputs are accepted; a zero float literal is reported.

```py
decimal.Decimal(0)

# snapshot: decimal-from-float-literal
decimal.Decimal(0.0)  # Should error

decimal.Decimal("0.0")
```

```snapshot
error[RUF032]: `Decimal()` called with float literal argument
 --> src/mdtest_snippet.py:5:17
  |
5 | decimal.Decimal(0.0)  # Should error
  |                 ^^^
help: Replace with string literal
  |
4 | # snapshot: decimal-from-float-literal
  - decimal.Decimal(0.0)  # Should error
5 + decimal.Decimal("0.0")  # Should error
6 |
  |
note: This is an unsafe fix and may change runtime behavior
```

The same check applies to a nonzero float.

```py
decimal.Decimal(10)

# snapshot: decimal-from-float-literal
decimal.Decimal(10.0)  # Should error

decimal.Decimal("10.0")
```

```snapshot
error[RUF032]: `Decimal()` called with float literal argument
  --> src/mdtest_snippet.py:11:17
   |
11 | decimal.Decimal(10.0)  # Should error
   |                 ^^^^
help: Replace with string literal
   |
10 | # snapshot: decimal-from-float-literal
   - decimal.Decimal(10.0)  # Should error
11 + decimal.Decimal("10.0")  # Should error
12 |
   |
note: This is an unsafe fix and may change runtime behavior
```

A negated float literal retains its sign in the replacement string.

```py
decimal.Decimal(-10)

# snapshot: decimal-from-float-literal
decimal.Decimal(-10.0)  # Should error

decimal.Decimal("-10.0")
```

```snapshot
error[RUF032]: `Decimal()` called with float literal argument
  --> src/mdtest_snippet.py:17:17
   |
17 | decimal.Decimal(-10.0)  # Should error
   |                 ^^^^^
help: Replace with string literal
   |
16 | # snapshot: decimal-from-float-literal
   - decimal.Decimal(-10.0)  # Should error
17 + decimal.Decimal("-10.0")  # Should error
18 |
   |
note: This is an unsafe fix and may change runtime behavior
```

A variable containing a float is not reported by this literal check.

```py
a = 10.0

decimal.Decimal(a)
```

## Imported and shadowed constructors

Ruff replaces floating-point literals passed to the imported `Decimal` constructor with strings. The rewrite is unsafe because it can change the represented value. Integer literals, strings, other expressions, and a shadowing class are accepted.

```py
import decimal


# Tests with relative import
from decimal import Decimal


val = Decimal(0)

# snapshot: decimal-from-float-literal
val = Decimal(0.0)  # Should error

val = Decimal("0.0")

val = Decimal(10)

# error: [decimal-from-float-literal]
val = Decimal(10.0)  # Should error

val = Decimal("10.0")

val = Decimal(-10)

# snapshot: decimal-from-float-literal
val = Decimal(-10.0)  # Should error

val = Decimal("-10.0")

a = 10.0

val = Decimal(a)

# See https://github.com/astral-sh/ruff/issues/13258
val = Decimal(~4.0)  # Skip
```

```snapshot
error[RUF032]: `Decimal()` called with float literal argument
  --> src/mdtest_snippet.py:11:15
   |
11 | val = Decimal(0.0)  # Should error
   |               ^^^
help: Replace with string literal
   |
10 | # snapshot: decimal-from-float-literal
   - val = Decimal(0.0)  # Should error
11 + val = Decimal("0.0")  # Should error
12 |
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF032]: `Decimal()` called with float literal argument
  --> src/mdtest_snippet.py:25:15
   |
25 | val = Decimal(-10.0)  # Should error
   |               ^^^^^
help: Replace with string literal
   |
24 | # snapshot: decimal-from-float-literal
   - val = Decimal(-10.0)  # Should error
25 + val = Decimal("-10.0")  # Should error
26 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Repeated unary signs are evaluated when constructing the replacement.

<!-- fmt:off -->

```py
# snapshot: decimal-from-float-literal
val = Decimal(++4.0) # Suggest `Decimal("4.0")`

# snapshot: decimal-from-float-literal
val = Decimal(-+--++--4.0) # Suggest `Decimal("-4.0")`
```

```snapshot
error[RUF032]: `Decimal()` called with float literal argument
  --> src/mdtest_snippet.py:36:15
   |
36 | val = Decimal(++4.0) # Suggest `Decimal("4.0")`
   |               ^^^^^
help: Replace with string literal
   |
35 | # snapshot: decimal-from-float-literal
   - val = Decimal(++4.0) # Suggest `Decimal("4.0")`
36 + val = Decimal("4.0") # Suggest `Decimal("4.0")`
37 |
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF032]: `Decimal()` called with float literal argument
  --> src/mdtest_snippet.py:39:15
   |
39 | val = Decimal(-+--++--4.0) # Suggest `Decimal("-4.0")`
   |               ^^^^^^^^^^^
help: Replace with string literal
   |
38 | # snapshot: decimal-from-float-literal
   - val = Decimal(-+--++--4.0) # Suggest `Decimal("-4.0")`
39 + val = Decimal("-4.0") # Suggest `Decimal("-4.0")`
40 | # Tests with shadowed name
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A local class with the same name shadows the import.

```py
# Tests with shadowed name
class Decimal:
    value: float | int | str

    def __init__(self, value: float | int | str) -> None:
        self.value = value


val = Decimal(0.0)

val = Decimal("0.0")

val = Decimal(10.0)

val = Decimal("10.0")

val = Decimal(-10.0)

val = Decimal("-10.0")

a = 10.0

val = Decimal(a)
```

## Qualified and shadowed imports

The qualified constructor is recognized until the module name is shadowed.

```py
import decimal

# Retest with fully qualified import

# snapshot: decimal-from-float-literal
val = decimal.Decimal(0.0)  # Should error

val = decimal.Decimal("0.0")

# error: [decimal-from-float-literal]
val = decimal.Decimal(10.0)  # Should error

val = decimal.Decimal("10.0")

# error: [decimal-from-float-literal]
val = decimal.Decimal(-10.0)  # Should error

val = decimal.Decimal("-10.0")

a = 10.0

val = decimal.Decimal(a)
```

```snapshot
error[RUF032]: `Decimal()` called with float literal argument
 --> src/mdtest_snippet.py:6:23
  |
6 | val = decimal.Decimal(0.0)  # Should error
  |                       ^^^
help: Replace with string literal
  |
5 | # snapshot: decimal-from-float-literal
  - val = decimal.Decimal(0.0)  # Should error
6 + val = decimal.Decimal("0.0")  # Should error
7 |
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
class decimal:
    class Decimal:
        value: float | int | str

        def __init__(self, value: float | int | str) -> None:
            self.value = value


val = decimal.Decimal(0.0)

val = decimal.Decimal("0.0")

val = decimal.Decimal(10.0)

val = decimal.Decimal("10.0")

val = decimal.Decimal(-10.0)

val = decimal.Decimal("-10.0")

a = 10.0

val = decimal.Decimal(a)
```
