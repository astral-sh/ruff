# Repeated variable dictionary keys (`F602`)

```toml
target-version = "py315"
lint.select = ["F602"]
```

## Repeated bindings

Ruff reports repeated uses of the same variable as a dictionary key. A conflicting value has no fix; an identical value can be removed with an unsafe fix.

Different bindings are not duplicates.

```py
a = 1
b = 2
x = {
    a: 1,
    # snapshot: multi-value-repeated-key-variable
    a: 2,
    b: 3,
}
```

```snapshot
error[F602]: Dictionary key `a` repeated
 --> src/mdtest_snippet.py:6:5
  |
6 |     a: 2,
  |     ^
help: Remove repeated key `a`
```

An identical value can be removed from a multiline dictionary.

```py
x = {
    a: 1,
    # error: 5 [multi-value-repeated-key-variable]
    a: 2,
    # error: 5 [multi-value-repeated-key-variable]
    a: 3,
    a: 3,  # snapshot: multi-value-repeated-key-variable
}
```

```snapshot
error[F602]: Dictionary key `a` repeated
  --> src/mdtest_snippet.py:15:5
   |
15 |     a: 3,  # snapshot: multi-value-repeated-key-variable
   |     ^
help: Remove repeated key `a`
   |
13 |     # error: 5 [multi-value-repeated-key-variable]
   -     a: 3,
14 |     a: 3,  # snapshot: multi-value-repeated-key-variable
   |
note: This is an unsafe fix and may change runtime behavior
```

Later conflicting values do not prevent removal of the identical entry.

```py
x = {
    a: 1,
    # error: 5 [multi-value-repeated-key-variable]
    a: 2,
    # error: 5 [multi-value-repeated-key-variable]
    a: 3,
    # error: 5 [multi-value-repeated-key-variable]
    a: 3,
    # error: 5 [multi-value-repeated-key-variable]
    a: 4,
}
```

The identical entry can precede later conflicting values.

```py
x = {
    a: 1,
    # error: 5 [multi-value-repeated-key-variable]
    a: 1,
    # error: 5 [multi-value-repeated-key-variable]
    a: 2,
    # error: 5 [multi-value-repeated-key-variable]
    a: 3,
    # error: 5 [multi-value-repeated-key-variable]
    a: 4,
}
```

Literal keys do not collide with the variable binding.

```py
x = {
    a: 1,
    "a": 1,
    a: 1,  # snapshot: multi-value-repeated-key-variable
    "a": 2,
    # error: 5 [multi-value-repeated-key-variable]
    a: 2,
    "a": 3,
    # error: 5 [multi-value-repeated-key-variable]
    a: 3,
    "a": 3,
    # error: 5 [multi-value-repeated-key-variable]
    a: 4,
}
```

```snapshot
error[F602]: Dictionary key `a` repeated
  --> src/mdtest_snippet.py:42:5
   |
42 |     a: 1,  # snapshot: multi-value-repeated-key-variable
   |     ^
help: Remove repeated key `a`
   |
40 |     a: 1,
   -     "a": 1,
   -     a: 1,  # snapshot: multi-value-repeated-key-variable
41 +     "a": 1,  # snapshot: multi-value-repeated-key-variable
42 |     "a": 2,
   |
note: This is an unsafe fix and may change runtime behavior
```

The fix also removes redundant entries from one-line dictionaries, with or without intervening keys.

```py
# snapshot: multi-value-repeated-key-variable
x = {a: 1, a: 1}
# snapshot: multi-value-repeated-key-variable
x = {a: 1, b: 2, a: 1}
```

```snapshot
error[F602]: Dictionary key `a` repeated
  --> src/mdtest_snippet.py:54:12
   |
54 | x = {a: 1, a: 1}
   |            ^
help: Remove repeated key `a`
   |
53 | # snapshot: multi-value-repeated-key-variable
   - x = {a: 1, a: 1}
54 + x = {a: 1}
55 | # snapshot: multi-value-repeated-key-variable
   |
note: This is an unsafe fix and may change runtime behavior


error[F602]: Dictionary key `a` repeated
  --> src/mdtest_snippet.py:56:18
   |
56 | x = {a: 1, b: 2, a: 1}
   |                  ^
help: Remove repeated key `a`
   |
55 | # snapshot: multi-value-repeated-key-variable
   - x = {a: 1, b: 2, a: 1}
56 + x = {a: 1, b: 2}
   |
note: This is an unsafe fix and may change runtime behavior
```
