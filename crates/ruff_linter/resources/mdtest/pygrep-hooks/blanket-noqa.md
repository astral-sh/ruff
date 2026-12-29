# `blanket-noqa` (`PGH004`)

```toml
target-version = "py315"
lint.select = ["PGH004"]
```

## Line-level directives

A blanket `noqa` on a statement is reported, while a directive naming codes is accepted.

```py
# snapshot: blanket-noqa
x = 1  # noqa
x = 1  # NOQA:F401,W203
```

```snapshot
error[PGH004]: Use specific rule codes when using `noqa`
 --> src/mdtest_snippet.py:2:8
  |
2 | x = 1  # noqa
  |        ^^^^^^
```

A standalone blanket directive is also reported, regardless of case. Standalone directives naming codes are accepted.

```py
# snapshot: blanket-noqa
# noqa
# error: 1 [blanket-noqa] "Use specific rule codes when using `noqa`"
# NOQA
# noqa:F401
# noqa:F401,W203
```

```snapshot
error[PGH004]: Use specific rule codes when using `noqa`
 --> src/mdtest_snippet.py:5:1
  |
5 | # noqa
  | ^^^^^^
```

Ordinary statements and directives with specific codes are accepted, with or without spaces after the colon.

```py
x = 1
x = 1  # noqa: F401, W203
# noqa: F401
# noqa: F401, W203

x = 2  # noqa: X100
x = 2  # noqa:X100
```

A missing colon before a rule code has an unsafe fix that inserts the colon.

```py
# snapshot: blanket-noqa
x = 2  # noqa X100
```

```snapshot
error[PGH004]: Use a colon when specifying `noqa` rule codes
  --> src/mdtest_snippet.py:18:8
   |
18 | x = 2  # noqa X100
   |        ^^^^^^^
help: Add missing colon
   |
17 | # snapshot: blanket-noqa
   - x = 2  # noqa X100
18 + x = 2  # noqa: X100
19 | # snapshot: blanket-noqa
   |
note: This is an unsafe fix and may change runtime behavior
```

The same fix applies when the directive lists multiple codes.

```py
# snapshot: blanket-noqa
x = 2  # noqa X100, X200
```

```snapshot
error[PGH004]: Use a colon when specifying `noqa` rule codes
  --> src/mdtest_snippet.py:20:8
   |
20 | x = 2  # noqa X100, X200
   |        ^^^^^^^
help: Add missing colon
   |
19 | # snapshot: blanket-noqa
   - x = 2  # noqa X100, X200
20 + x = 2  # noqa: X100, X200
21 | x = 2  # noqa : X300
   |
note: This is an unsafe fix and may change runtime behavior
```

Whitespace before a colon does not produce a missing-colon diagnostic in these forms.

```py
x = 2  # noqa : X300

x = 2  # noqa  : X400

x = 2  # noqa :X500

```

## File-level directives

A plain blanket `noqa` and a blanket `ruff: noqa` are reported. A file directive naming a specific code is accepted.

```py
# error: 1 [blanket-noqa] "Use specific rule codes when using `noqa`"
# noqa
# snapshot: blanket-noqa
# ruff : noqa
# ruff: noqa: F401
```

```snapshot
error[PGH004]: Use specific rule codes when using `ruff: noqa`
 --> src/mdtest_snippet.py:4:1
  |
4 | # ruff : noqa
  | ^^^^^^^^^^^^^
```

A blanket `flake8: noqa` uses the file-exemption message too.

```py
# snapshot: blanket-noqa
# flake8: noqa
import math as m

```

```snapshot
error[PGH004]: Use specific rule codes when using `ruff: noqa`
 --> src/mdtest_snippet.py:7:1
  |
7 | # flake8: noqa
  | ^^^^^^^^^^^^^^
```

## File-level suppression

A file-level suppression for `PGH004` suppresses all of these diagnostics.

```py
# noqa
# ruff : noqa
# ruff: noqa: F401
# ruff: noqa: PGH004

# flake8: noqa
import math as m

```

## Final directive without a newline

A blanket directive on the last line is reported even when the file has no final newline
([#11108](https://github.com/astral-sh/ruff/pull/11108)).

<!-- fmt:off -->

```py {data-mdtest-trailing-newline="false"}
# snapshot: blanket-noqa
#noqa
```

```snapshot
error[PGH004]: Use specific rule codes when using `noqa`
 --> src/mdtest_snippet.py:2:1
  |
2 | #noqa
  | ^^^^^
```

<!-- fmt:on -->
