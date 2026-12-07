# `raise-not-implemented` (`F901`)

```toml
target-version = "py315"
lint.select = ["F901"]
```

## Raising the sentinel

`NotImplemented` is a sentinel, not an exception. Ruff replaces it with `NotImplementedError`,
preserving whether the expression is called.

```py
def f() -> None:
    # snapshot: raise-not-implemented
    raise NotImplemented()
```

```snapshot
error[F901]: `raise NotImplemented` should be `raise NotImplementedError`
 --> src/mdtest_snippet.py:3:11
  |
3 |     raise NotImplemented()
  |           ^^^^^^^^^^^^^^
help: Use `raise NotImplementedError`
  |
2 |     # snapshot: raise-not-implemented
  -     raise NotImplemented()
3 +     raise NotImplementedError()
4 | def g() -> None:
  |
```

```py
def g() -> None:
    # snapshot: raise-not-implemented
    raise NotImplemented
```

```snapshot
error[F901]: `raise NotImplemented` should be `raise NotImplementedError`
 --> src/mdtest_snippet.py:6:11
  |
6 |     raise NotImplemented
  |           ^^^^^^^^^^^^^^
help: Use `raise NotImplementedError`
  |
5 |     # snapshot: raise-not-implemented
  -     raise NotImplemented
6 +     raise NotImplementedError
7 | def h() -> None:
  |
```

When `NotImplementedError` is shadowed, the fix imports `builtins` and qualifies the exception name.

```py
def h() -> None:
    NotImplementedError = "foo"
    # snapshot: raise-not-implemented
    raise NotImplemented
```

```snapshot
error[F901]: `raise NotImplemented` should be `raise NotImplementedError`
  --> src/mdtest_snippet.py:10:11
   |
10 |     raise NotImplemented
   |           ^^^^^^^^^^^^^^
help: Use `raise NotImplementedError`
   |
1  + import builtins
2  | def f() -> None:
--------------------------------------------------------------------------------
10 |     # snapshot: raise-not-implemented
   -     raise NotImplemented
11 +     raise builtins.NotImplementedError
   |
```
