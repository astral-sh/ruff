# `numeric-literal-too-long-in-stub` (`PYI054`)

```toml
target-version = "py315"
lint.select = ["PYI054"]
```

## Numeric spellings

Numeric literals longer than ten source characters are replaced with `...`. The limit applies to
hexadecimal, decimal, floating-point, and imaginary literals, and counts separators in the source.

```pyi
field01: int = 0xFFFFFFFF
# snapshot: numeric-literal-too-long-in-stub
field02: int = 0xFFFFFFFFF  # Error: PYI054
```

```snapshot
error[PYI054]: Numeric literals with a string representation longer than ten characters are not permitted
 --> src/mdtest_snippet.pyi:3:16
  |
3 | field02: int = 0xFFFFFFFFF  # Error: PYI054
  |                ^^^^^^^^^^^
help: Replace with `...`
  |
2 | # snapshot: numeric-literal-too-long-in-stub
  - field02: int = 0xFFFFFFFFF  # Error: PYI054
3 + field02: int = ...  # Error: PYI054
4 | field03: int = -0xFFFFFFFF
  |
```

```pyi
field03: int = -0xFFFFFFFF
# snapshot: numeric-literal-too-long-in-stub
field04: int = -0xFFFFFFFFF  # Error: PYI054
```

```snapshot
error[PYI054]: Numeric literals with a string representation longer than ten characters are not permitted
 --> src/mdtest_snippet.pyi:6:17
  |
6 | field04: int = -0xFFFFFFFFF  # Error: PYI054
  |                 ^^^^^^^^^^^
help: Replace with `...`
  |
5 | # snapshot: numeric-literal-too-long-in-stub
  - field04: int = -0xFFFFFFFFF  # Error: PYI054
6 + field04: int = -...  # Error: PYI054
7 | field05: int = 1234567890
  |
```

```pyi
field05: int = 1234567890
field06: int = 12_456_890
# error: [numeric-literal-too-long-in-stub]
field07: int = 12345678901  # Error: PYI054
field08: int = -1234567801
# snapshot: numeric-literal-too-long-in-stub
field09: int = -234_567_890  # Error: PYI054
```

```snapshot
error[PYI054]: Numeric literals with a string representation longer than ten characters are not permitted
  --> src/mdtest_snippet.pyi:13:17
   |
13 | field09: int = -234_567_890  # Error: PYI054
   |                 ^^^^^^^^^^^
help: Replace with `...`
   |
12 | # snapshot: numeric-literal-too-long-in-stub
   - field09: int = -234_567_890  # Error: PYI054
13 + field09: int = -...  # Error: PYI054
14 | field10: float = 123.456789
   |
```

```pyi
field10: float = 123.456789
# snapshot: numeric-literal-too-long-in-stub
field11: float = 123.4567890  # Error: PYI054
field12: float = -123.456789
# error: [numeric-literal-too-long-in-stub]
field13: float = -123.567_890  # Error: PYI054
```

```snapshot
error[PYI054]: Numeric literals with a string representation longer than ten characters are not permitted
  --> src/mdtest_snippet.pyi:16:18
   |
16 | field11: float = 123.4567890  # Error: PYI054
   |                  ^^^^^^^^^^^
help: Replace with `...`
   |
15 | # snapshot: numeric-literal-too-long-in-stub
   - field11: float = 123.4567890  # Error: PYI054
16 + field11: float = ...  # Error: PYI054
17 | field12: float = -123.456789
   |
```

```pyi
field14: complex = 1e1234567j
# snapshot: numeric-literal-too-long-in-stub
field15: complex = 1e12345678j  # Error: PYI054
field16: complex = -1e1234567j
# error: [numeric-literal-too-long-in-stub]
field17: complex = 1e123456789j  # Error: PYI054
```

```snapshot
error[PYI054]: Numeric literals with a string representation longer than ten characters are not permitted
  --> src/mdtest_snippet.pyi:22:20
   |
22 | field15: complex = 1e12345678j  # Error: PYI054
   |                    ^^^^^^^^^^^
help: Replace with `...`
   |
21 | # snapshot: numeric-literal-too-long-in-stub
   - field15: complex = 1e12345678j  # Error: PYI054
22 + field15: complex = ...  # Error: PYI054
23 | field16: complex = -1e1234567j
   |
```

## Python source

The length restriction does not apply to runtime values.

```py
field01: int = 0xFFFFFFFF
field02: int = 0xFFFFFFFFF
field03: int = -0xFFFFFFFF
field04: int = -0xFFFFFFFFF
field05: int = 1234567890
field06: int = 12_456_890
field07: int = 12345678901
field08: int = -1234567801
field09: int = -234_567_890
field10: float = 123.456789
field11: float = 123.4567890
field12: float = -123.456789
field13: float = -123.567_890
field14: complex = 1e1234567j
field15: complex = 1e12345678j
field16: complex = -1e1234567j
field17: complex = 1e123456789j
```
