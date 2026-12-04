# `int-on-sliced-str` (`FURB166`)

```toml
target-version = "py315"
lint.select = ["FURB166"]
```

## Preserve the integer prefix

Instead of stripping a binary, octal, or hexadecimal prefix and specifying that base, a call to
`int` can retain the prefix and use base zero. These fixes are unsafe.

```py
# snapshot: int-on-sliced-str
_ = int("0b1010"[2:], 2)
# snapshot: int-on-sliced-str
_ = int("0o777"[2:], 8)
# snapshot: int-on-sliced-str
_ = int("0xFFFF"[2:], 16)
```

```snapshot
error[FURB166]: Use of `int` with explicit `base=2` after removing prefix
 --> src/mdtest_snippet.py:2:5
  |
2 | _ = int("0b1010"[2:], 2)
  |     ^^^^^^^^^^^^^^^^^^^^
help: Replace with `base=0`
  |
1 | # snapshot: int-on-sliced-str
  - _ = int("0b1010"[2:], 2)
2 + _ = int("0b1010", 0)
3 | # snapshot: int-on-sliced-str
  |
note: This is an unsafe fix and may change runtime behavior


error[FURB166]: Use of `int` with explicit `base=8` after removing prefix
 --> src/mdtest_snippet.py:4:5
  |
4 | _ = int("0o777"[2:], 8)
  |     ^^^^^^^^^^^^^^^^^^^
help: Replace with `base=0`
  |
3 | # snapshot: int-on-sliced-str
  - _ = int("0o777"[2:], 8)
4 + _ = int("0o777", 0)
5 | # snapshot: int-on-sliced-str
  |
note: This is an unsafe fix and may change runtime behavior


error[FURB166]: Use of `int` with explicit `base=16` after removing prefix
 --> src/mdtest_snippet.py:6:5
  |
6 | _ = int("0xFFFF"[2:], 16)
  |     ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `base=0`
  |
5 | # snapshot: int-on-sliced-str
  - _ = int("0xFFFF"[2:], 16)
6 + _ = int("0xFFFF", 0)
7 | b = "0b11"
  |
note: This is an unsafe fix and may change runtime behavior
```

The source can be a variable or a bytes literal, and the base can be passed by keyword.

```py
b = "0b11"
# snapshot: int-on-sliced-str
_ = int(b[2:], 2)

# snapshot: int-on-sliced-str
_ = int("0xFFFF"[2:], base=16)

# snapshot: int-on-sliced-str
_ = int(b"0xFFFF"[2:], 16)
```

```snapshot
error[FURB166]: Use of `int` with explicit `base=2` after removing prefix
 --> src/mdtest_snippet.py:9:5
  |
9 | _ = int(b[2:], 2)
  |     ^^^^^^^^^^^^^
help: Replace with `base=0`
   |
8  | # snapshot: int-on-sliced-str
   - _ = int(b[2:], 2)
9  + _ = int(b, 0)
10 |
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB166]: Use of `int` with explicit `base=16` after removing prefix
  --> src/mdtest_snippet.py:12:5
   |
12 | _ = int("0xFFFF"[2:], base=16)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `base=0`
   |
11 | # snapshot: int-on-sliced-str
   - _ = int("0xFFFF"[2:], base=16)
12 + _ = int("0xFFFF", base=0)
13 |
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB166]: Use of `int` with explicit `base=16` after removing prefix
  --> src/mdtest_snippet.py:15:5
   |
15 | _ = int(b"0xFFFF"[2:], 16)
   |     ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `base=0`
   |
14 | # snapshot: int-on-sliced-str
   - _ = int(b"0xFFFF"[2:], 16)
15 + _ = int(b"0xFFFF", 0)
16 | def get_str():
   |
note: This is an unsafe fix and may change runtime behavior
```

A call returning the prefixed string is also matched.

```py
def get_str():
    return "0xFFF"


# snapshot: int-on-sliced-str
_ = int(get_str()[2:], 16)
```

```snapshot
error[FURB166]: Use of `int` with explicit `base=16` after removing prefix
  --> src/mdtest_snippet.py:21:5
   |
21 | _ = int(get_str()[2:], 16)
   |     ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `base=0`
   |
20 | # snapshot: int-on-sliced-str
   - _ = int(get_str()[2:], 16)
21 + _ = int(get_str(), 0)
22 | _ = int("0b1100", 0)
   |
note: This is an unsafe fix and may change runtime behavior
```

Other bases, slices, or argument forms are not rewritten.

```py
_ = int("0b1100", 0)
_ = int("123", 3)
_ = int("123", 10)
_ = int("0b1010"[3:], 2)
_ = int("0b1010"[:2], 2)
_ = int("12345"[2:])
_ = int("12345"[2:], xyz=1)  # type: ignore
```
