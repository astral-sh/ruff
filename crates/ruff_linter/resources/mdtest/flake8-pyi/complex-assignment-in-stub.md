# `complex-assignment-in-stub` (`PYI017`)

```toml
target-version = "py315"
lint.select = ["PYI017"]
```

## Assignment targets

A stub assignment uses a single name. Chained assignments, attribute targets, and unpacking targets
are reported.

```pyi
var: int
a = var

# snapshot: complex-assignment-in-stub
b = c = int
```

```snapshot
error[PYI017]: Stubs should not contain assignments to attributes or multiple targets
 --> src/mdtest_snippet.pyi:5:1
  |
5 | b = c = int
  | ^^^^^^^^^^^
```

```pyi
# snapshot: complex-assignment-in-stub
a.b = int
```

```snapshot
error[PYI017]: Stubs should not contain assignments to attributes or multiple targets
 --> src/mdtest_snippet.pyi:7:1
  |
7 | a.b = int
  | ^^^^^^^^^
```

```pyi
# snapshot: complex-assignment-in-stub
d, e = int, str
```

```snapshot
error[PYI017]: Stubs should not contain assignments to attributes or multiple targets
 --> src/mdtest_snippet.pyi:9:1
  |
9 | d, e = int, str
  | ^^^^^^^^^^^^^^^
```

```pyi
# error: [complex-assignment-in-stub]
f, g, h = int, str, TypeVar("T")

i: TypeAlias = int | str
j: TypeAlias = int
```

## Python source

The same assignment forms are accepted in runtime modules.

```py
var: int
a = var
b = c = int
a.b = int
d, e = int, str
f, g, h = int, str, TypeVar("T")
i: TypeAlias = int | str
j: TypeAlias = int
```
