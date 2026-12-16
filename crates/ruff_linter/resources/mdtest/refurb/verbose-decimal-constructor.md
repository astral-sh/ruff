# `verbose-decimal-constructor` (`FURB157`)

```toml
target-version = "py315"
lint.select = ["FURB157"]
```

## Qualified decimal constructor

A decimal constructed from an integer string can instead receive the integer directly. The fix is safe.

```py
import decimal

# snapshot: verbose-decimal-constructor
decimal.Decimal("0")
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
 --> src/mdtest_snippet.py:4:17
  |
4 | decimal.Decimal("0")
  |                 ^^^
help: Replace with `0`
  |
3 | # snapshot: verbose-decimal-constructor
  - decimal.Decimal("0")
4 + decimal.Decimal(0)
5 | decimal.Decimal(0)
  |
```

Passing the integer already needs no change.

```py
decimal.Decimal(0)
```

## Directly imported decimal constructor

The directly imported `Decimal` constructor also accepts integers without converting them from
strings, and non-finite values need no intervening `float` call.

```py
from decimal import Decimal
```

```py
# snapshot: verbose-decimal-constructor
Decimal("0")
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
 --> src/mdtest_snippet.py:3:9
  |
3 | Decimal("0")
  |         ^^^
help: Replace with `0`
  |
2 | # snapshot: verbose-decimal-constructor
  - Decimal("0")
3 + Decimal(0)
4 | # snapshot: verbose-decimal-constructor
  |
```

```py
# snapshot: verbose-decimal-constructor
Decimal("-42")
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
 --> src/mdtest_snippet.py:5:9
  |
5 | Decimal("-42")
  |         ^^^^^
help: Replace with `-42`
  |
4 | # snapshot: verbose-decimal-constructor
  - Decimal("-42")
5 + Decimal(-42)
6 | # snapshot: verbose-decimal-constructor
  |
```

```py
# snapshot: verbose-decimal-constructor
Decimal(float("Infinity"))
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
 --> src/mdtest_snippet.py:7:9
  |
7 | Decimal(float("Infinity"))
  |         ^^^^^^^^^^^^^^^^^
help: Replace with `"Infinity"`
  |
6 | # snapshot: verbose-decimal-constructor
  - Decimal(float("Infinity"))
7 + Decimal("Infinity")
8 | # snapshot: verbose-decimal-constructor
  |
```

```py
# snapshot: verbose-decimal-constructor
Decimal(float("-Infinity"))
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
 --> src/mdtest_snippet.py:9:9
  |
9 | Decimal(float("-Infinity"))
  |         ^^^^^^^^^^^^^^^^^^
help: Replace with `"-Infinity"`
   |
8  | # snapshot: verbose-decimal-constructor
   - Decimal(float("-Infinity"))
9  + Decimal("-Infinity")
10 | # snapshot: verbose-decimal-constructor
   |
```

```py
# snapshot: verbose-decimal-constructor
Decimal(float("inf"))
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:11:9
   |
11 | Decimal(float("inf"))
   |         ^^^^^^^^^^^^
help: Replace with `"inf"`
   |
10 | # snapshot: verbose-decimal-constructor
   - Decimal(float("inf"))
11 + Decimal("inf")
12 | # snapshot: verbose-decimal-constructor
   |
```

```py
# snapshot: verbose-decimal-constructor
Decimal(float("-inf"))
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:13:9
   |
13 | Decimal(float("-inf"))
   |         ^^^^^^^^^^^^^
help: Replace with `"-inf"`
   |
12 | # snapshot: verbose-decimal-constructor
   - Decimal(float("-inf"))
13 + Decimal("-inf")
14 | # snapshot: verbose-decimal-constructor
   |
```

```py
# snapshot: verbose-decimal-constructor
Decimal(float("nan"))
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:15:9
   |
15 | Decimal(float("nan"))
   |         ^^^^^^^^^^^^
help: Replace with `"nan"`
   |
14 | # snapshot: verbose-decimal-constructor
   - Decimal(float("nan"))
15 + Decimal("nan")
16 | Decimal(0)
   |
```

An integer argument and a non-finite string without a float conversion are already concise.

```py
Decimal(0)
Decimal("Infinity")
```

An integer string with separators can be replaced by an integer.

```py
# snapshot: verbose-decimal-constructor
Decimal("1_000")
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:19:9
   |
19 | Decimal("1_000")
   |         ^^^^^^^
help: Replace with `1_000`
   |
18 | # snapshot: verbose-decimal-constructor
   - Decimal("1_000")
19 + Decimal(1_000)
20 | Decimal("2e-4")
   |
```

Exponent notation and strings whose decimal precision is meaningful remain unchanged.

```py
Decimal("2e-4")
Decimal("2E-4")
Decimal("_1.234__")
Decimal("2e4")
Decimal("2e+4")
Decimal("2E4")
```

Negative zero, invalid decimal strings, and an extremely long integer string remain unchanged.

```py
Decimal("-0")  # Ok
Decimal("_")  # Ok
Decimal(" ")  # Ok
Decimal(
    "10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000"
)  # Ok
```

When simplifying non-finite floats, the replacement preserves the original string except that
negative NaN is normalized to `"nan"`.

```py
# snapshot: verbose-decimal-constructor
Decimal(float(" +nan "))  # Decimal(" +nan ")
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:33:9
   |
33 | Decimal(float(" +nan "))  # Decimal(" +nan ")
   |         ^^^^^^^^^^^^^^^
help: Replace with `" +nan "`
   |
32 | # snapshot: verbose-decimal-constructor
   - Decimal(float(" +nan "))  # Decimal(" +nan ")
33 + Decimal(" +nan ")  # Decimal(" +nan ")
34 | # snapshot: verbose-decimal-constructor
   |
```

```py
# snapshot: verbose-decimal-constructor
Decimal(float(" -nan "))  # Decimal("nan")
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:35:9
   |
35 | Decimal(float(" -nan "))  # Decimal("nan")
   |         ^^^^^^^^^^^^^^^
help: Replace with `"nan"`
   |
34 | # snapshot: verbose-decimal-constructor
   - Decimal(float(" -nan "))  # Decimal("nan")
35 + Decimal("nan")  # Decimal("nan")
36 | # snapshot: verbose-decimal-constructor
   |
```

```py
# snapshot: verbose-decimal-constructor
Decimal(float(" inf "))  # Decimal(" inf ")
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:37:9
   |
37 | Decimal(float(" inf "))  # Decimal(" inf ")
   |         ^^^^^^^^^^^^^^
help: Replace with `" inf "`
   |
36 | # snapshot: verbose-decimal-constructor
   - Decimal(float(" inf "))  # Decimal(" inf ")
37 + Decimal(" inf ")  # Decimal(" inf ")
38 | # snapshot: verbose-decimal-constructor
   |
```

```py
# snapshot: verbose-decimal-constructor
Decimal(float(" +inf "))  # Decimal(" +inf ")
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:39:9
   |
39 | Decimal(float(" +inf "))  # Decimal(" +inf ")
   |         ^^^^^^^^^^^^^^^
help: Replace with `" +inf "`
   |
38 | # snapshot: verbose-decimal-constructor
   - Decimal(float(" +inf "))  # Decimal(" +inf ")
39 + Decimal(" +inf ")  # Decimal(" +inf ")
40 | # snapshot: verbose-decimal-constructor
   |
```

```py
# snapshot: verbose-decimal-constructor
Decimal(float(" -inf "))  # Decimal(" -inf ")
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:41:9
   |
41 | Decimal(float(" -inf "))  # Decimal(" -inf ")
   |         ^^^^^^^^^^^^^^^
help: Replace with `" -inf "`
   |
40 | # snapshot: verbose-decimal-constructor
   - Decimal(float(" -inf "))  # Decimal(" -inf ")
41 + Decimal(" -inf ")  # Decimal(" -inf ")
42 | # snapshot: verbose-decimal-constructor
   |
```

```py
# snapshot: verbose-decimal-constructor
Decimal(float(" infinity "))  # Decimal(" infinity ")
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:43:9
   |
43 | Decimal(float(" infinity "))  # Decimal(" infinity ")
   |         ^^^^^^^^^^^^^^^^^^^
help: Replace with `" infinity "`
   |
42 | # snapshot: verbose-decimal-constructor
   - Decimal(float(" infinity "))  # Decimal(" infinity ")
43 + Decimal(" infinity ")  # Decimal(" infinity ")
44 | # snapshot: verbose-decimal-constructor
   |
```

```py
# snapshot: verbose-decimal-constructor
Decimal(float(" +infinity "))  # Decimal(" +infinity ")
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:45:9
   |
45 | Decimal(float(" +infinity "))  # Decimal(" +infinity ")
   |         ^^^^^^^^^^^^^^^^^^^^
help: Replace with `" +infinity "`
   |
44 | # snapshot: verbose-decimal-constructor
   - Decimal(float(" +infinity "))  # Decimal(" +infinity ")
45 + Decimal(" +infinity ")  # Decimal(" +infinity ")
46 | # snapshot: verbose-decimal-constructor
   |
```

```py
# snapshot: verbose-decimal-constructor
Decimal(float(" -infinity "))  # Decimal(" -infinity ")
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:47:9
   |
47 | Decimal(float(" -infinity "))  # Decimal(" -infinity ")
   |         ^^^^^^^^^^^^^^^^^^^^
help: Replace with `" -infinity "`
   |
46 | # snapshot: verbose-decimal-constructor
   - Decimal(float(" -infinity "))  # Decimal(" -infinity ")
47 + Decimal(" -infinity ")  # Decimal(" -infinity ")
48 | # snapshot: verbose-decimal-constructor
   |
```

Named Unicode escapes and mixed-case NaN spellings also normalize negative NaN.

<!-- fmt:off -->

```py
# snapshot: verbose-decimal-constructor
Decimal(float("\N{space}\N{hyPHen-MINus}nan"))

```

<!-- fmt:on -->

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:49:9
   |
49 | Decimal(float("\N{space}\N{hyPHen-MINus}nan"))
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `"nan"`
   |
48 | # snapshot: verbose-decimal-constructor
   - Decimal(float("\N{space}\N{hyPHen-MINus}nan"))
49 + Decimal("nan")
50 |
   |
```

```py
# snapshot: verbose-decimal-constructor
Decimal(float("-nAn"))
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:52:9
   |
52 | Decimal(float("-nAn"))
   |         ^^^^^^^^^^^^^
help: Replace with `"nan"`
   |
51 | # snapshot: verbose-decimal-constructor
   - Decimal(float("-nAn"))
52 + Decimal("nan")
53 | # snapshot: verbose-decimal-constructor
   |
```

The safe integer fixes retain digit separators, including non-thousands grouping, and normalize
leading zeros.

```py
# snapshot: verbose-decimal-constructor
Decimal("15_000_000")  # Safe fix: normalizes separators, becomes Decimal(15_000_000)
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:54:9
   |
54 | Decimal("15_000_000")  # Safe fix: normalizes separators, becomes Decimal(15_000_000)
   |         ^^^^^^^^^^^^
help: Replace with `15_000_000`
   |
53 | # snapshot: verbose-decimal-constructor
   - Decimal("15_000_000")  # Safe fix: normalizes separators, becomes Decimal(15_000_000)
54 + Decimal(15_000_000)  # Safe fix: normalizes separators, becomes Decimal(15_000_000)
55 | # error: 9 [verbose-decimal-constructor] "Verbose expression in `Decimal` constructor"
   |
```

```py
# error: 9 [verbose-decimal-constructor] "Verbose expression in `Decimal` constructor"
Decimal("1_234_567")  # Safe fix: normalizes separators, becomes Decimal(1_234_567)
```

```py
# snapshot: verbose-decimal-constructor
Decimal("-5_000")  # Safe fix: normalizes separators, becomes Decimal(-5_000)
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:58:9
   |
58 | Decimal("-5_000")  # Safe fix: normalizes separators, becomes Decimal(-5_000)
   |         ^^^^^^^^
help: Replace with `-5_000`
   |
57 | # snapshot: verbose-decimal-constructor
   - Decimal("-5_000")  # Safe fix: normalizes separators, becomes Decimal(-5_000)
58 + Decimal(-5_000)  # Safe fix: normalizes separators, becomes Decimal(-5_000)
59 | # snapshot: verbose-decimal-constructor
   |
```

```py
# snapshot: verbose-decimal-constructor
Decimal("+9_999")  # Safe fix: normalizes separators, becomes Decimal(+9_999)
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:60:9
   |
60 | Decimal("+9_999")  # Safe fix: normalizes separators, becomes Decimal(+9_999)
   |         ^^^^^^^^
help: Replace with `+9_999`
   |
59 | # snapshot: verbose-decimal-constructor
   - Decimal("+9_999")  # Safe fix: normalizes separators, becomes Decimal(+9_999)
60 + Decimal(+9_999)  # Safe fix: normalizes separators, becomes Decimal(+9_999)
61 | # snapshot: verbose-decimal-constructor
   |
```

```py
# snapshot: verbose-decimal-constructor
Decimal("12_34_56_78")  # Safe fix: preserves non-thousands separators
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:62:9
   |
62 | Decimal("12_34_56_78")  # Safe fix: preserves non-thousands separators
   |         ^^^^^^^^^^^^^
help: Replace with `12_34_56_78`
   |
61 | # snapshot: verbose-decimal-constructor
   - Decimal("12_34_56_78")  # Safe fix: preserves non-thousands separators
62 + Decimal(12_34_56_78)  # Safe fix: preserves non-thousands separators
63 | # snapshot: verbose-decimal-constructor
   |
```

```py
# snapshot: verbose-decimal-constructor
Decimal("1234_5678")  # Safe fix: preserves non-thousands separators
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:64:9
   |
64 | Decimal("1234_5678")  # Safe fix: preserves non-thousands separators
   |         ^^^^^^^^^^^
help: Replace with `1234_5678`
   |
63 | # snapshot: verbose-decimal-constructor
   - Decimal("1234_5678")  # Safe fix: preserves non-thousands separators
64 + Decimal(1234_5678)  # Safe fix: preserves non-thousands separators
65 | # snapshot: verbose-decimal-constructor
   |
```

```py
# snapshot: verbose-decimal-constructor
Decimal("0001_2345")
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:66:9
   |
66 | Decimal("0001_2345")
   |         ^^^^^^^^^^^
help: Replace with `1_2345`
   |
65 | # snapshot: verbose-decimal-constructor
   - Decimal("0001_2345")
66 + Decimal(1_2345)
67 | # snapshot: verbose-decimal-constructor
   |
```

```py
# snapshot: verbose-decimal-constructor
Decimal("000_1_2345")
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:68:9
   |
68 | Decimal("000_1_2345")
   |         ^^^^^^^^^^^^
help: Replace with `1_2345`
   |
67 | # snapshot: verbose-decimal-constructor
   - Decimal("000_1_2345")
68 + Decimal(1_2345)
69 | # snapshot: verbose-decimal-constructor
   |
```

```py
# snapshot: verbose-decimal-constructor
Decimal("000_000")
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:70:9
   |
70 | Decimal("000_000")
   |         ^^^^^^^^^
help: Replace with `0`
   |
69 | # snapshot: verbose-decimal-constructor
   - Decimal("000_000")
70 + Decimal(0)
71 | # snapshot: verbose-decimal-constructor
   |
```

Underscores preceding a sign are removed when the integer is reconstructed.

```py
# snapshot: verbose-decimal-constructor
Decimal("_-1")  # Should flag as verbose
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:72:9
   |
72 | Decimal("_-1")  # Should flag as verbose
   |         ^^^^^
help: Replace with `-1`
   |
71 | # snapshot: verbose-decimal-constructor
   - Decimal("_-1")  # Should flag as verbose
72 + Decimal(-1)  # Should flag as verbose
73 | # snapshot: verbose-decimal-constructor
   |
```

```py
# snapshot: verbose-decimal-constructor
Decimal("_+1")  # Should flag as verbose
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:74:9
   |
74 | Decimal("_+1")  # Should flag as verbose
   |         ^^^^^
help: Replace with `+1`
   |
73 | # snapshot: verbose-decimal-constructor
   - Decimal("_+1")  # Should flag as verbose
74 + Decimal(+1)  # Should flag as verbose
75 | # snapshot: verbose-decimal-constructor
   |
```

```py
# snapshot: verbose-decimal-constructor
Decimal("_-1_000")  # Should flag as verbose
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:76:9
   |
76 | Decimal("_-1_000")  # Should flag as verbose
   |         ^^^^^^^^^
help: Replace with `-1_000`
   |
75 | # snapshot: verbose-decimal-constructor
   - Decimal("_-1_000")  # Should flag as verbose
76 + Decimal(-1_000)  # Should flag as verbose
77 | Decimal(
   |
```

Removing a comment inside a nested `float` makes the fix unsafe.

```py
Decimal(
    # snapshot: verbose-decimal-constructor
    float(
        # text
        "Infinity"
    )
)
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:79:5
   |
79 | /     float(
80 | |         # text
81 | |         "Infinity"
82 | |     )
   | |_____^
help: Replace with `"Infinity"`
   |
78 |     # snapshot: verbose-decimal-constructor
   -     float(
   -         # text
   -         "Infinity"
   -     )
79 +     "Infinity"
80 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

## Fractional and non-ASCII digit strings

Fractional strings and non-ASCII digit strings remain unchanged.

```py
from decimal import Decimal

Decimal("1.2")
# Ok: even though this is equal to `Decimal(123)`,
# we assume that a developer would
# only write it this way if they meant to.
Decimal("١٢٣")
```

## Decimal parsing regressions

The constructor recognizes implicitly concatenated non-finite values, underscores in Decimal strings, and surrounding whitespace in non-finite values.

```py
from decimal import Decimal
```

<!-- fmt:off -->

```py
# snapshot: verbose-decimal-constructor
Decimal(float("   -" "nan"))
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
 --> src/mdtest_snippet.py:3:9
  |
3 | Decimal(float("   -" "nan"))
  |         ^^^^^^^^^^^^^^^^^^^
help: Replace with `"nan"`
  |
2 | # snapshot: verbose-decimal-constructor
  - Decimal(float("   -" "nan"))
3 + Decimal("nan")
4 | # Handle Python's Decimal parsing
  |
```

<!-- fmt:on -->

```py
# Handle Python's Decimal parsing
# snapshot: verbose-decimal-constructor # See https://github.com/astral-sh/ruff/issues/13807
Decimal("__1____000")
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
 --> src/mdtest_snippet.py:6:9
  |
6 | Decimal("__1____000")
  |         ^^^^^^^^^^^^
help: Replace with `1_000`
  |
5 | # snapshot: verbose-decimal-constructor # See https://github.com/astral-sh/ruff/issues/13807
  - Decimal("__1____000")
6 + Decimal(1_000)
7 | # Non-finite variants
  |
```

<!-- fmt:off -->

```py
# Non-finite variants
# snapshot: verbose-decimal-constructor # https://github.com/astral-sh/ruff/issues/14587
Decimal(float(" nan "))          # Decimal(" nan ")
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
 --> src/mdtest_snippet.py:9:9
  |
9 | Decimal(float(" nan "))          # Decimal(" nan ")
  |         ^^^^^^^^^^^^^^
help: Replace with `" nan "`
  |
8 | # snapshot: verbose-decimal-constructor # https://github.com/astral-sh/ruff/issues/14587
  - Decimal(float(" nan "))          # Decimal(" nan ")
9 + Decimal(" nan ")          # Decimal(" nan ")
  |
```

<!-- fmt:on -->

## Escaped signs in NaN literals

Escapes and leading whitespace are decoded before Ruff simplifies a decimal NaN constructor ([#16771](https://github.com/astral-sh/ruff/issues/16771)).

<!-- fmt:off -->

```py
from decimal import Decimal

# snapshot: verbose-decimal-constructor
Decimal(float("\x2dnan"))
# snapshot: verbose-decimal-constructor
Decimal(float("\x20\x2dnan"))
# snapshot: verbose-decimal-constructor
Decimal(float("\x20\u002dnan"))
# snapshot: verbose-decimal-constructor
Decimal(float("\x20\U0000002dnan"))
# snapshot: verbose-decimal-constructor
Decimal(float("\x20\N{character tabulation}\N{hyphen-minus}nan"))
```

```snapshot
error[FURB157]: Verbose expression in `Decimal` constructor
 --> src/mdtest_snippet.py:4:9
  |
4 | Decimal(float("\x2dnan"))
  |         ^^^^^^^^^^^^^^^^
help: Replace with `"nan"`
  |
3 | # snapshot: verbose-decimal-constructor
  - Decimal(float("\x2dnan"))
4 + Decimal("nan")
5 | # snapshot: verbose-decimal-constructor
  |


error[FURB157]: Verbose expression in `Decimal` constructor
 --> src/mdtest_snippet.py:6:9
  |
6 | Decimal(float("\x20\x2dnan"))
  |         ^^^^^^^^^^^^^^^^^^^^
help: Replace with `"nan"`
  |
5 | # snapshot: verbose-decimal-constructor
  - Decimal(float("\x20\x2dnan"))
6 + Decimal("nan")
7 | # snapshot: verbose-decimal-constructor
  |


error[FURB157]: Verbose expression in `Decimal` constructor
 --> src/mdtest_snippet.py:8:9
  |
8 | Decimal(float("\x20\u002dnan"))
  |         ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `"nan"`
  |
7 | # snapshot: verbose-decimal-constructor
  - Decimal(float("\x20\u002dnan"))
8 + Decimal("nan")
9 | # snapshot: verbose-decimal-constructor
  |


error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:10:9
   |
10 | Decimal(float("\x20\U0000002dnan"))
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `"nan"`
   |
9  | # snapshot: verbose-decimal-constructor
   - Decimal(float("\x20\U0000002dnan"))
10 + Decimal("nan")
11 | # snapshot: verbose-decimal-constructor
   |


error[FURB157]: Verbose expression in `Decimal` constructor
  --> src/mdtest_snippet.py:12:9
   |
12 | Decimal(float("\x20\N{character tabulation}\N{hyphen-minus}nan"))
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `"nan"`
   |
11 | # snapshot: verbose-decimal-constructor
   - Decimal(float("\x20\N{character tabulation}\N{hyphen-minus}nan"))
12 + Decimal("nan")
   |
```

<!-- fmt:on -->
