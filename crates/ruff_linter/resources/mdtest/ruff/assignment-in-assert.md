# `assignment-in-assert` (`RUF018`)

```toml
target-version = "py315"
lint.select = ["RUF018"]
```

## Assignment-expression references

Assignments inside an assertion are reported when their bindings are referenced outside assertions.

```py
# snapshot: assignment-in-assert
assert (x := 0) == 0
# snapshot: assignment-in-assert
assert x, (y := "error")
print(x, y)
```

```snapshot
error[RUF018]: Avoid assignment expressions in `assert` statements
 --> src/mdtest_snippet.py:2:9
  |
2 | assert (x := 0) == 0
  |         ^^^^^^


error[RUF018]: Avoid assignment expressions in `assert` statements
 --> src/mdtest_snippet.py:4:12
  |
4 | assert x, (y := "error")
  |            ^^^^^^^^^^^^
```

An assignment expression outside an assertion is accepted.

```py
if z := 0:
    pass
```

A binding used only by a later assertion is accepted.

```py
assert (t := cancel((F, G))) == (1, P, Q)
assert isinstance(t, tuple)
```

A reference in the same assertion is accepted too.

```py
assert (g := solve(groebner(eqs, s), dict=True)) == sol, g
```
