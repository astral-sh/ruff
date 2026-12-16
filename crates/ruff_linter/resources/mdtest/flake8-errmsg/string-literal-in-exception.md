# `string-literal-in-exception` (`EM101`)

```toml
target-version = "py315"
lint.select = ["EM101"]
```

## Byte-string exception arguments

A byte string passed directly to an exception in a `raise` statement is reported, including an empty
byte string. The unsafe fix assigns the literal to `msg` before raising the exception.

```py
def f_byte():
    # snapshot: string-literal-in-exception
    raise RuntimeError(b"This is an example exception")
```

```snapshot
error[EM101]: Exception must not use a string literal, assign to variable first
 --> src/mdtest_snippet.py:3:24
  |
3 |     raise RuntimeError(b"This is an example exception")
  |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Assign to variable; remove string literal
  |
2 |     # snapshot: string-literal-in-exception
  -     raise RuntimeError(b"This is an example exception")
3 +     msg = b"This is an example exception"
4 +     raise RuntimeError(msg)
5 | def f_byte_empty():
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
def f_byte_empty():
    # snapshot: string-literal-in-exception
    raise RuntimeError(b"")
```

```snapshot
error[EM101]: Exception must not use a string literal, assign to variable first
 --> src/mdtest_snippet.py:6:24
  |
6 |     raise RuntimeError(b"")
  |                        ^^^
help: Assign to variable; remove string literal
  |
5 |     # snapshot: string-literal-in-exception
  -     raise RuntimeError(b"")
6 +     msg = b""
7 +     raise RuntimeError(msg)
  |
note: This is an unsafe fix and may change runtime behavior
```
