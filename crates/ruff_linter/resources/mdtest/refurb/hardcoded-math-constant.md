# `hardcoded-math-constant` (`FURB152`)

```toml
target-version = "py315"
lint.select = ["FURB152"]
lint.preview = true
```

## Approximate mathematical constants

Recognized approximations of π, τ, and e can use the corresponding `math` constant. Each replacement is unsafe because the numeric value can change.

```py
r = 3.1  # OK
```

<!-- fmt:off -->

```py
A = 3.14 * r ** 2  # snapshot: hardcoded-math-constant
```

```snapshot
error[FURB152]: Replace `3.14` with `math.pi`
 --> src/mdtest_snippet.py:2:5
  |
2 | A = 3.14 * r ** 2  # snapshot: hardcoded-math-constant
  |     ^^^^
help: Use `math.pi`
  |
1 + import math
2 | r = 3.1  # OK
  - A = 3.14 * r ** 2  # snapshot: hardcoded-math-constant
3 + A = math.pi * r ** 2  # snapshot: hardcoded-math-constant
4 | C = 6.28 * r  # snapshot: hardcoded-math-constant
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
C = 6.28 * r  # snapshot: hardcoded-math-constant
```

```snapshot
error[FURB152]: Replace `6.28` with `math.tau`
 --> src/mdtest_snippet.py:3:5
  |
3 | C = 6.28 * r  # snapshot: hardcoded-math-constant
  |     ^^^^
help: Use `math.tau`
  |
1 + import math
2 | r = 3.1  # OK
3 | A = 3.14 * r ** 2  # snapshot: hardcoded-math-constant
  - C = 6.28 * r  # snapshot: hardcoded-math-constant
4 + C = math.tau * r  # snapshot: hardcoded-math-constant
5 | e = 2.71  # snapshot: hardcoded-math-constant
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
e = 2.71  # snapshot: hardcoded-math-constant
```

```snapshot
error[FURB152]: Replace `2.71` with `math.e`
 --> src/mdtest_snippet.py:4:5
  |
4 | e = 2.71  # snapshot: hardcoded-math-constant
  |     ^^^^
help: Use `math.e`
  |
1 + import math
2 | r = 3.1  # OK
3 | A = 3.14 * r ** 2  # snapshot: hardcoded-math-constant
4 | C = 6.28 * r  # snapshot: hardcoded-math-constant
  - e = 2.71  # snapshot: hardcoded-math-constant
5 + e = math.e  # snapshot: hardcoded-math-constant
6 | r = 3.15  # OK
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
r = 3.15  # OK
r = 3.141  # error: 5 [hardcoded-math-constant] "Replace `3.141` with `math.pi`"
```

```py
r = 3.142  # error: 5 [hardcoded-math-constant] "Replace `3.142` with `math.pi`"
```

```py
r = 3.1415  # error: 5 [hardcoded-math-constant] "Replace `3.1415` with `math.pi`"
```

```py
r = 3.1416  # error: 5 [hardcoded-math-constant] "Replace `3.1416` with `math.pi`"
```

```py
r = 3.141592  # error: 5 [hardcoded-math-constant] "Replace `3.141592` with `math.pi`"
```

```py
r = 3.141593  # error: 5 [hardcoded-math-constant] "Replace `3.141593` with `math.pi`"
```

```py
r = 3.14159265  # error: 5 [hardcoded-math-constant] "Replace `3.14159265` with `math.pi`"
```

```py
r = 3.141592653589793238462643383279  # error: 5 [hardcoded-math-constant] "Replace `3.141592653589793238462643383279` with `math.pi`"
```

```py
r = 3.14159266  # OK
e = 2.7  # OK
e = 2.718  # error: 5 [hardcoded-math-constant] "Replace `2.718` with `math.e`"
```

```py
e = 2.7182  # error: 5 [hardcoded-math-constant] "Replace `2.7182` with `math.e`"
```

```py
e = 2.7183  # error: 5 [hardcoded-math-constant] "Replace `2.7183` with `math.e`"
```

```py
e = 2.719  # OK
e = 2.71824  # OK
e = 2.71820001  # OK
e = 2.718200000000001  # OK
e = 2.7182000000000001  # error: 5 [hardcoded-math-constant] "Replace `2.7182000000000001` with `math.e`"
```

```py
# Full-precision literals are still reported, with the same unsafe fix.
r = 3.141592653589793  # snapshot: hardcoded-math-constant
```

```snapshot
error[FURB152]: Replace `3.141592653589793` with `math.pi`
  --> src/mdtest_snippet.py:25:5
   |
25 | r = 3.141592653589793  # snapshot: hardcoded-math-constant
   |     ^^^^^^^^^^^^^^^^^
help: Use `math.pi`
   |
1  + import math
2  | r = 3.1  # OK
--------------------------------------------------------------------------------
25 | # Full-precision literals are still reported, with the same unsafe fix.
   - r = 3.141592653589793  # snapshot: hardcoded-math-constant
26 + r = math.pi  # snapshot: hardcoded-math-constant
27 | e = 2.718281828459045  # error: 5 [hardcoded-math-constant] "Replace `2.718281828459045` with `math.e`"
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
e = 2.718281828459045  # error: 5 [hardcoded-math-constant] "Replace `2.718281828459045` with `math.e`"
```

```py
t = 6.283185307179586  # error: 5 [hardcoded-math-constant] "Replace `6.283185307179586` with `math.tau`"
```
