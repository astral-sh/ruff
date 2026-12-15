# `type-of-primitive` (`UP003`)

```toml
target-version = "py315"
lint.select = ["UP003"]
```

## Primitive types

For a primitive literal, the builtin `type` call can be replaced with the corresponding builtin type.

```py
# snapshot: type-of-primitive
type("")
```

```snapshot
error[UP003]: Use `str` instead of `type(...)`
 --> src/mdtest_snippet.py:2:1
  |
2 | type("")
  | ^^^^^^^^
help: Replace `type(...)` with `str`
  |
1 | # snapshot: type-of-primitive
  - type("")
2 + str
3 | # snapshot: type-of-primitive
  |
```

```py
# snapshot: type-of-primitive
type(b"")
```

```snapshot
error[UP003]: Use `bytes` instead of `type(...)`
 --> src/mdtest_snippet.py:4:1
  |
4 | type(b"")
  | ^^^^^^^^^
help: Replace `type(...)` with `bytes`
  |
3 | # snapshot: type-of-primitive
  - type(b"")
4 + bytes
5 | # snapshot: type-of-primitive
  |
```

```py
# snapshot: type-of-primitive
type(0)
```

```snapshot
error[UP003]: Use `int` instead of `type(...)`
 --> src/mdtest_snippet.py:6:1
  |
6 | type(0)
  | ^^^^^^^
help: Replace `type(...)` with `int`
  |
5 | # snapshot: type-of-primitive
  - type(0)
6 + int
7 | # snapshot: type-of-primitive
  |
```

```py
# snapshot: type-of-primitive
type(0.0)
```

```snapshot
error[UP003]: Use `float` instead of `type(...)`
 --> src/mdtest_snippet.py:8:1
  |
8 | type(0.0)
  | ^^^^^^^^^
help: Replace `type(...)` with `float`
  |
7 | # snapshot: type-of-primitive
  - type(0.0)
8 + float
9 | # snapshot: type-of-primitive
  |
```

```py
# snapshot: type-of-primitive
type(0j)
```

```snapshot
error[UP003]: Use `complex` instead of `type(...)`
  --> src/mdtest_snippet.py:10:1
   |
10 | type(0j)
   | ^^^^^^^^
help: Replace `type(...)` with `complex`
   |
9  | # snapshot: type-of-primitive
   - type(0j)
10 + complex
11 | # OK
   |
```

A nonliteral argument and an attribute named `type` are not reported.

```py
# OK
type(arg)(" ")

# OK
y = x.dtype.type(0.0)
```

The replacement preserves an adjacent comparison operator.

<!-- fmt:off -->

```py
# Regression test for: https://github.com/astral-sh/ruff/issues/7455#issuecomment-1722459841
# snapshot: type-of-primitive
assert isinstance(fullname, type("")is not True)
```

```snapshot
error[UP003]: Use `str` instead of `type(...)`
  --> src/mdtest_snippet.py:18:29
   |
18 | assert isinstance(fullname, type("")is not True)
   |                             ^^^^^^^^
help: Replace `type(...)` with `str`
   |
17 | # snapshot: type-of-primitive
   - assert isinstance(fullname, type("")is not True)
18 + assert isinstance(fullname, str is not True)
   |
```

<!-- fmt:on -->
