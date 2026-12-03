# `unary-prefix-increment-decrement` (`B002`)

```toml
target-version = "py315"
lint.select = ["B002"]
```

## Unary operations

Single unary signs and ordinary addition or subtraction do not imply an increment or decrement.

```py
def this_is_all_fine(n):
    x = n + 1
    y = 1 + n
    z = +x + y
    a = n - 1
    b = 1 - n
    c = -a - b
    return +z, -c
```

## Doubled unary signs

Python parses `++` and `--` as repeated unary operators, not as increment or decrement. Each
occurrence is reported, including two operators in one return statement.

```py
def this_is_buggy(n):
    # snapshot: unary-prefix-increment-decrement
    x = ++n
    # snapshot: unary-prefix-increment-decrement
    y = --n
    return x, y


def this_is_buggy_too(n):
    # snapshot: unary-prefix-increment-decrement
    # snapshot: unary-prefix-increment-decrement
    return ++n, --n
```

```snapshot
error[B002]: Python does not support the unary prefix increment operator (`++`)
 --> src/mdtest_snippet.py:3:9
  |
3 |     x = ++n
  |         ^^^


error[B002]: Python does not support the unary prefix decrement operator (`--`)
 --> src/mdtest_snippet.py:5:9
  |
5 |     y = --n
  |         ^^^


error[B002]: Python does not support the unary prefix increment operator (`++`)
  --> src/mdtest_snippet.py:12:12
   |
12 |     return ++n, --n
   |            ^^^


error[B002]: Python does not support the unary prefix decrement operator (`--`)
  --> src/mdtest_snippet.py:12:17
   |
12 |     return ++n, --n
   |                 ^^^
```
