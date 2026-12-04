# `literal-membership` (`PLR6201`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["PLR6201"]
```

## Literal collections

Membership tests against a list or tuple of hashable literals can use a set.

```py
# snapshot: literal-membership
1 in [1, 2, 3]
# snapshot: literal-membership
1 in (1, 2, 3)
```

```snapshot
error[PLR6201]: Use a set literal when testing for membership
 --> src/mdtest_snippet.py:2:6
  |
2 | 1 in [1, 2, 3]
  |      ^^^^^^^^^
help: Convert to `set`
  |
1 | # snapshot: literal-membership
  - 1 in [1, 2, 3]
2 + 1 in {1, 2, 3}
3 | # snapshot: literal-membership
  |
note: This is an unsafe fix and may change runtime behavior


error[PLR6201]: Use a set literal when testing for membership
 --> src/mdtest_snippet.py:4:6
  |
4 | 1 in (1, 2, 3)
  |      ^^^^^^^^^
help: Convert to `set`
  |
3 | # snapshot: literal-membership
  - 1 in (1, 2, 3)
4 + 1 in {1, 2, 3}
5 | # snapshot: literal-membership
  |
note: This is an unsafe fix and may change runtime behavior
```

The rewrite preserves a multiline tuple’s layout.

<!-- fmt:off -->

```py
# snapshot: literal-membership
1 in (
    1, 2, 3
)
```

```snapshot
error[PLR6201]: Use a set literal when testing for membership
 --> src/mdtest_snippet.py:6:6
  |
6 |   1 in (
  |  ______^
7 | |     1, 2, 3
8 | | )
  | |_^
help: Convert to `set`
  |
5 | # snapshot: literal-membership
  - 1 in (
6 + 1 in {
7 |     1, 2, 3
  - )
8 + }
9 | fruits = ["cherry", "grapes"]
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

An existing collection variable is left alone. A literal collection inside a comprehension is
still reported.

```py
fruits = ["cherry", "grapes"]
"cherry" in fruits
# snapshot: literal-membership
_ = {key: value for key, value in {"a": 1, "b": 2}.items() if key in ("a", "b")}
```

```snapshot
error[PLR6201]: Use a set literal when testing for membership
  --> src/mdtest_snippet.py:12:70
   |
12 | _ = {key: value for key, value in {"a": 1, "b": 2}.items() if key in ("a", "b")}
   |                                                                      ^^^^^^^^^^
help: Convert to `set`
   |
11 | # snapshot: literal-membership
   - _ = {key: value for key, value in {"a": 1, "b": 2}.items() if key in ("a", "b")}
12 + _ = {key: value for key, value in {"a": 1, "b": 2}.items() if key in {"a", "b"}}
13 | fruits in [[1, 2, 3], [4, 5, 6]]
   |
note: This is an unsafe fix and may change runtime behavior
```

Empty collections and membership tests with an operand known to be unhashable are accepted.

```py
fruits in [[1, 2, 3], [4, 5, 6]]
fruits in [1, 2, 3]
1 in [[1, 2, 3], [4, 5, 6]]
_ = {
    key: value
    for key, value in {"a": 1, "b": 2}.items()
    if key in (["a", "b"], ["c", "d"])
}
1 in []
1 in ()
```
