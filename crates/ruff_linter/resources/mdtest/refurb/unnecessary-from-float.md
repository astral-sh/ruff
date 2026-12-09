# `unnecessary-from-float` (`FURB164`)

```toml
target-version = "py315"
lint.select = ["FURB164"]
```

## Qualified numeric constructors

`Fraction.from_float` can be replaced by direct construction when the argument is a float. This replacement is safe.

```py
import decimal
import fractions

# snapshot: unnecessary-from-float
_ = fractions.Fraction.from_float(4.2)
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Fraction` construction
 --> src/mdtest_snippet.py:5:5
  |
5 | _ = fractions.Fraction.from_float(4.2)
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Fraction` constructor
  |
4 | # snapshot: unnecessary-from-float
  - _ = fractions.Fraction.from_float(4.2)
5 + _ = fractions.Fraction(4.2)
6 | # snapshot: unnecessary-from-float
  |
```

The qualified `Decimal` method is also redundant, but its replacement is unsafe because constructing from a float can trigger the decimal context’s `FloatOperation` trap.

```py
# snapshot: unnecessary-from-float
_ = decimal.Decimal.from_float(4.2)
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
 --> src/mdtest_snippet.py:7:5
  |
7 | _ = decimal.Decimal.from_float(4.2)
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
  |
6 | # snapshot: unnecessary-from-float
  - _ = decimal.Decimal.from_float(4.2)
7 + _ = decimal.Decimal(4.2)
8 | _ = fractions.Fraction(4.2)
  |
note: This is an unsafe fix and may change runtime behavior
```

The direct constructor calls are already in the preferred form.

```py
_ = fractions.Fraction(4.2)
_ = decimal.Decimal(4.2)
```

## Directly imported numeric constructors

The directly imported `Fraction` and `Decimal` constructors replace their verbose class methods.
Nested constructions are diagnosed independently.

```py
from decimal import Decimal
from fractions import Fraction
```

```py
# snapshot: unnecessary-from-float
_ = Fraction.from_float(0.1)
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Fraction` construction
 --> src/mdtest_snippet.py:4:5
  |
4 | _ = Fraction.from_float(0.1)
  |     ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Fraction` constructor
  |
3 | # snapshot: unnecessary-from-float
  - _ = Fraction.from_float(0.1)
4 + _ = Fraction(0.1)
5 | # snapshot: unnecessary-from-float
  |
```

```py
# snapshot: unnecessary-from-float
_ = Fraction.from_float(-0.5)
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Fraction` construction
 --> src/mdtest_snippet.py:6:5
  |
6 | _ = Fraction.from_float(-0.5)
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Fraction` constructor
  |
5 | # snapshot: unnecessary-from-float
  - _ = Fraction.from_float(-0.5)
6 + _ = Fraction(-0.5)
7 | # error: 5 [unnecessary-from-float] "Verbose method `from_float` in `Fraction` construction"
  |
```

```py
# error: 5 [unnecessary-from-float] "Verbose method `from_float` in `Fraction` construction"
_ = Fraction.from_float(5.0)
```

```py
# snapshot: unnecessary-from-float
_ = Fraction.from_decimal(Decimal("4.2"))
```

```snapshot
error[FURB164]: Verbose method `from_decimal` in `Fraction` construction
  --> src/mdtest_snippet.py:10:5
   |
10 | _ = Fraction.from_decimal(Decimal("4.2"))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Fraction` constructor
   |
9  | # snapshot: unnecessary-from-float
   - _ = Fraction.from_decimal(Decimal("4.2"))
10 + _ = Fraction(Decimal("4.2"))
11 | # error: 5 [unnecessary-from-float] "Verbose method `from_decimal` in `Fraction` construction"
   |
```

```py
# error: 5 [unnecessary-from-float] "Verbose method `from_decimal` in `Fraction` construction"
_ = Fraction.from_decimal(Decimal("-4.2"))
```

```py
# snapshot: unnecessary-from-float
# snapshot: unnecessary-from-float
_ = Fraction.from_decimal(Decimal.from_float(4.2))
```

```snapshot
error[FURB164]: Verbose method `from_decimal` in `Fraction` construction
  --> src/mdtest_snippet.py:15:5
   |
15 | _ = Fraction.from_decimal(Decimal.from_float(4.2))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Fraction` constructor
   |
14 | # snapshot: unnecessary-from-float
   - _ = Fraction.from_decimal(Decimal.from_float(4.2))
15 + _ = Fraction(Decimal.from_float(4.2))
16 | # snapshot: unnecessary-from-float
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:15:27
   |
15 | _ = Fraction.from_decimal(Decimal.from_float(4.2))
   |                           ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
   |
14 | # snapshot: unnecessary-from-float
   - _ = Fraction.from_decimal(Decimal.from_float(4.2))
15 + _ = Fraction.from_decimal(Decimal(4.2))
16 | # snapshot: unnecessary-from-float
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(0.1)
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:17:5
   |
17 | _ = Decimal.from_float(0.1)
   |     ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
   |
16 | # snapshot: unnecessary-from-float
   - _ = Decimal.from_float(0.1)
17 + _ = Decimal(0.1)
18 | # snapshot: unnecessary-from-float
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(-0.5)
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:19:5
   |
19 | _ = Decimal.from_float(-0.5)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
   |
18 | # snapshot: unnecessary-from-float
   - _ = Decimal.from_float(-0.5)
19 + _ = Decimal(-0.5)
20 | # snapshot: unnecessary-from-float
   |
note: This is an unsafe fix and may change runtime behavior
```

The `FloatOperation` trap also applies to integral floating-point values.

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(5.0)
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:21:5
   |
21 | _ = Decimal.from_float(5.0)
   |     ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
   |
20 | # snapshot: unnecessary-from-float
   - _ = Decimal.from_float(5.0)
21 + _ = Decimal(5.0)
22 | # snapshot: unnecessary-from-float
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(float("inf"))
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:23:5
   |
23 | _ = Decimal.from_float(float("inf"))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
   |
22 | # snapshot: unnecessary-from-float
   - _ = Decimal.from_float(float("inf"))
23 + _ = Decimal("inf")
24 | # snapshot: unnecessary-from-float
   |
```

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(float("-inf"))
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:25:5
   |
25 | _ = Decimal.from_float(float("-inf"))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
   |
24 | # snapshot: unnecessary-from-float
   - _ = Decimal.from_float(float("-inf"))
25 + _ = Decimal("-inf")
26 | # snapshot: unnecessary-from-float
   |
```

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(float("Infinity"))
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:27:5
   |
27 | _ = Decimal.from_float(float("Infinity"))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
   |
26 | # snapshot: unnecessary-from-float
   - _ = Decimal.from_float(float("Infinity"))
27 + _ = Decimal("infinity")
28 | # snapshot: unnecessary-from-float
   |
```

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(float("-Infinity"))
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:29:5
   |
29 | _ = Decimal.from_float(float("-Infinity"))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
   |
28 | # snapshot: unnecessary-from-float
   - _ = Decimal.from_float(float("-Infinity"))
29 + _ = Decimal("-infinity")
30 | # snapshot: unnecessary-from-float
   |
```

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(float("nan"))
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:31:5
   |
31 | _ = Decimal.from_float(float("nan"))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
   |
30 | # snapshot: unnecessary-from-float
   - _ = Decimal.from_float(float("nan"))
31 + _ = Decimal("nan")
32 | # snapshot: unnecessary-from-float
   |
```

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(float("-NaN "))
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:33:5
   |
33 | _ = Decimal.from_float(float("-NaN "))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
   |
32 | # snapshot: unnecessary-from-float
   - _ = Decimal.from_float(float("-NaN "))
33 + _ = Decimal("nan")
34 | # snapshot: unnecessary-from-float
   |
```

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(float(" \n+nan   \t"))
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:35:5
   |
35 | _ = Decimal.from_float(float(" \n+nan   \t"))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
   |
34 | # snapshot: unnecessary-from-float
   - _ = Decimal.from_float(float(" \n+nan   \t"))
35 + _ = Decimal("+nan")
36 | # snapshot: unnecessary-from-float
   |
```

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(float("  iNf \n\t "))
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:37:5
   |
37 | _ = Decimal.from_float(float("  iNf \n\t "))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
   |
36 | # snapshot: unnecessary-from-float
   - _ = Decimal.from_float(float("  iNf \n\t "))
37 + _ = Decimal("inf")
38 | # snapshot: unnecessary-from-float
   |
```

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(float("   -inF\n \t"))
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:39:5
   |
39 | _ = Decimal.from_float(float("   -inF\n \t"))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
   |
38 | # snapshot: unnecessary-from-float
   - _ = Decimal.from_float(float("   -inF\n \t"))
39 + _ = Decimal("-inf")
40 | # snapshot: unnecessary-from-float
   |
```

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(float("  InfinIty \n\t "))
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:41:5
   |
41 | _ = Decimal.from_float(float("  InfinIty \n\t "))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
   |
40 | # snapshot: unnecessary-from-float
   - _ = Decimal.from_float(float("  InfinIty \n\t "))
41 + _ = Decimal("infinity")
42 | # snapshot: unnecessary-from-float
   |
```

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(float("   -InfinIty\n \t"))
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:43:5
   |
43 | _ = Decimal.from_float(float("   -InfinIty\n \t"))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
   |
42 | # snapshot: unnecessary-from-float
   - _ = Decimal.from_float(float("   -InfinIty\n \t"))
43 + _ = Decimal("-infinity")
44 | # snapshot: unnecessary-from-float
   |
```

The reported keyword arguments can be rewritten, but those fixes are unsafe because the constructor
parameter names differ.

```py
# snapshot: unnecessary-from-float
_ = Fraction.from_decimal(dec=Decimal("4.2"))
```

```snapshot
error[FURB164]: Verbose method `from_decimal` in `Fraction` construction
  --> src/mdtest_snippet.py:45:5
   |
45 | _ = Fraction.from_decimal(dec=Decimal("4.2"))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Fraction` constructor
   |
44 | # snapshot: unnecessary-from-float
   - _ = Fraction.from_decimal(dec=Decimal("4.2"))
45 + _ = Fraction(Decimal("4.2"))
46 | # snapshot: unnecessary-from-float
   |
```

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(f=4.2)
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:47:5
   |
47 | _ = Decimal.from_float(f=4.2)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
```

Incorrect argument counts or keyword names are reported without a fix.

```py
# snapshot: unnecessary-from-float
_ = Fraction.from_decimal(Decimal("4.2"), 1)
```

```snapshot
error[FURB164]: Verbose method `from_decimal` in `Fraction` construction
  --> src/mdtest_snippet.py:49:5
   |
49 | _ = Fraction.from_decimal(Decimal("4.2"), 1)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Fraction` constructor
```

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(4.2, None)
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:51:5
   |
51 | _ = Decimal.from_float(4.2, None)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
```

```py
# snapshot: unnecessary-from-float
_ = Fraction.from_decimal(numerator=Decimal("4.2"))
```

```snapshot
error[FURB164]: Verbose method `from_decimal` in `Fraction` construction
  --> src/mdtest_snippet.py:53:5
   |
53 | _ = Fraction.from_decimal(numerator=Decimal("4.2"))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Fraction` constructor
```

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(value=4.2)
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:55:5
   |
55 | _ = Decimal.from_float(value=4.2)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
```

Arguments that may violate the original method’s type restrictions receive unsafe fixes.

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float("4.2")  # Invalid type for from_float
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:57:5
   |
57 | _ = Decimal.from_float("4.2")  # Invalid type for from_float
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
   |
56 | # snapshot: unnecessary-from-float
   - _ = Decimal.from_float("4.2")  # Invalid type for from_float
57 + _ = Decimal("4.2")  # Invalid type for from_float
58 | # snapshot: unnecessary-from-float
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-from-float
_ = Fraction.from_decimal(4.2)  # Invalid type for from_decimal
```

```snapshot
error[FURB164]: Verbose method `from_decimal` in `Fraction` construction
  --> src/mdtest_snippet.py:59:5
   |
59 | _ = Fraction.from_decimal(4.2)  # Invalid type for from_decimal
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Fraction` constructor
   |
58 | # snapshot: unnecessary-from-float
   - _ = Fraction.from_decimal(4.2)  # Invalid type for from_decimal
59 + _ = Fraction(4.2)  # Invalid type for from_decimal
60 | # snapshot: unnecessary-from-float
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-from-float
_ = Fraction.from_float("4.2")  # Invalid type for from_float
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Fraction` construction
  --> src/mdtest_snippet.py:61:5
   |
61 | _ = Fraction.from_float("4.2")  # Invalid type for from_float
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Fraction` constructor
   |
60 | # snapshot: unnecessary-from-float
   - _ = Fraction.from_float("4.2")  # Invalid type for from_float
61 + _ = Fraction("4.2")  # Invalid type for from_float
62 | _ = Fraction(0.1)
   |
note: This is an unsafe fix and may change runtime behavior
```

Using the constructors directly needs no change.

```py
_ = Fraction(0.1)
_ = Fraction(-0.5)
_ = Fraction(5.0)
_ = Fraction(Decimal("4.2"))
_ = Fraction(Decimal("-4.2"))
_ = Decimal(0.1)
_ = Decimal(-0.5)
_ = Decimal(5.0)
```

Integer and boolean arguments receive safe fixes. A nested `float("-nan")` call safely simplifies to
`Decimal("nan")`.

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(1)
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:71:5
   |
71 | _ = Decimal.from_float(1)
   |     ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
   |
70 | # snapshot: unnecessary-from-float
   - _ = Decimal.from_float(1)
71 + _ = Decimal(1)
72 | # snapshot: unnecessary-from-float
   |
```

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(True)
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:73:5
   |
73 | _ = Decimal.from_float(True)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
   |
72 | # snapshot: unnecessary-from-float
   - _ = Decimal.from_float(True)
73 + _ = Decimal(True)
74 | # snapshot: unnecessary-from-float
   |
```

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(float("-nan"))
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:75:5
   |
75 | _ = Decimal.from_float(float("-nan"))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
   |
74 | # snapshot: unnecessary-from-float
   - _ = Decimal.from_float(float("-nan"))
75 + _ = Decimal("nan")
76 | # snapshot: unnecessary-from-float
   |
```

The recognized keyword forms on `Fraction` receive safe fixes.

```py
# snapshot: unnecessary-from-float
_ = Fraction.from_float(f=4.2)
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Fraction` construction
  --> src/mdtest_snippet.py:77:5
   |
77 | _ = Fraction.from_float(f=4.2)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Fraction` constructor
   |
76 | # snapshot: unnecessary-from-float
   - _ = Fraction.from_float(f=4.2)
77 + _ = Fraction(4.2)
78 | # snapshot: unnecessary-from-float
   |
```

```py
# snapshot: unnecessary-from-float
_ = Fraction.from_decimal(dec=4)
```

```snapshot
error[FURB164]: Verbose method `from_decimal` in `Fraction` construction
  --> src/mdtest_snippet.py:79:5
   |
79 | _ = Fraction.from_decimal(dec=4)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Fraction` constructor
   |
78 | # snapshot: unnecessary-from-float
   - _ = Fraction.from_decimal(dec=4)
79 + _ = Fraction(4)
80 | _ = (
   |
```

Comments removed between the receiver and method make the fix unsafe.

```py
_ = (
    # snapshot: unnecessary-from-float
    Fraction
    # text
    .from_float(4.2)
)
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Fraction` construction
  --> src/mdtest_snippet.py:82:5
   |
82 | /     Fraction
83 | |     # text
84 | |     .from_float(4.2)
   | |____________________^
help: Replace with `Fraction` constructor
   |
81 |     # snapshot: unnecessary-from-float
   -     Fraction
   -     # text
   -     .from_float(4.2)
82 +     Fraction(4.2)
83 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

A comment removed from the method arguments also makes the fix unsafe.

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(
    # keep this comment
    float("inf")
)
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
  --> src/mdtest_snippet.py:87:5
   |
87 |   _ = Decimal.from_float(
   |  _____^
88 | |     # keep this comment
89 | |     float("inf")
90 | | )
   | |_^
help: Replace with `Decimal` constructor
   |
86 | # snapshot: unnecessary-from-float
   - _ = Decimal.from_float(
   -     # keep this comment
   -     float("inf")
   - )
87 + _ = Decimal("inf")
   |
note: This is an unsafe fix and may change runtime behavior
```

## Named escape in negative NaN

A named Unicode escape can spell the minus sign in a negative NaN value.

```py
from decimal import Decimal
```

```py
# snapshot: unnecessary-from-float
_ = Decimal.from_float(float("\N{HYPHEN-MINUS}nan"))
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
 --> src/mdtest_snippet.py:3:5
  |
3 | _ = Decimal.from_float(float("\N{HYPHEN-MINUS}nan"))
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
  |
2 | # snapshot: unnecessary-from-float
  - _ = Decimal.from_float(float("\N{HYPHEN-MINUS}nan"))
3 + _ = Decimal("nan")
  |
```

## Escaped NaN sign

An escaped minus sign is decoded before Ruff replaces the verbose NaN constructor.

```py
from decimal import Decimal

# snapshot: unnecessary-from-float
_ = Decimal.from_float(float("\x2dnan"))
```

```snapshot
error[FURB164]: Verbose method `from_float` in `Decimal` construction
 --> src/mdtest_snippet.py:4:5
  |
4 | _ = Decimal.from_float(float("\x2dnan"))
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Decimal` constructor
  |
3 | # snapshot: unnecessary-from-float
  - _ = Decimal.from_float(float("\x2dnan"))
4 + _ = Decimal("nan")
  |
```
