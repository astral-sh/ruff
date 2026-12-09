# `in-empty-collection` (`RUF060`)

```toml
target-version = "py315"
lint.select = ["RUF060"]
```

## Membership in empty collections

Membership and non-membership tests on empty collection literals or constructors are reported.

```py
# snapshot: in-empty-collection
1 in []
# snapshot: in-empty-collection
1 not in []
# snapshot: in-empty-collection
2 in list()
# error: 1 [in-empty-collection] "Unnecessary membership test on empty collection"
2 not in list()
```

```snapshot
error[RUF060]: Unnecessary membership test on empty collection
 --> src/mdtest_snippet.py:2:1
  |
2 | 1 in []
  | ^^^^^^^


error[RUF060]: Unnecessary membership test on empty collection
 --> src/mdtest_snippet.py:4:1
  |
4 | 1 not in []
  | ^^^^^^^^^^^


error[RUF060]: Unnecessary membership test on empty collection
 --> src/mdtest_snippet.py:6:1
  |
6 | 2 in list()
  | ^^^^^^^^^^^
```

Empty tuples, sets, and dictionaries are checked the same way.

```py
# error: 1 [in-empty-collection] "Unnecessary membership test on empty collection"
_ in ()
# error: 1 [in-empty-collection] "Unnecessary membership test on empty collection"
_ not in ()
# error: 1 [in-empty-collection] "Unnecessary membership test on empty collection"
"x" in tuple()
# error: 1 [in-empty-collection] "Unnecessary membership test on empty collection"
"y" not in tuple()
# error: 1 [in-empty-collection] "Unnecessary membership test on empty collection"
"a" in set()
# error: 1 [in-empty-collection] "Unnecessary membership test on empty collection"
"a" not in set()
# error: 1 [in-empty-collection] "Unnecessary membership test on empty collection"
"b" in {}
# error: 1 [in-empty-collection] "Unnecessary membership test on empty collection"
"b" not in {}
# error: 1 [in-empty-collection] "Unnecessary membership test on empty collection"
1 in dict()
# error: 1 [in-empty-collection] "Unnecessary membership test on empty collection"
2 not in dict()
```

The check also recognizes empty strings, bytes, and byte-oriented constructors.

```py
# snapshot: in-empty-collection
"a" in ""
# error: 1 [in-empty-collection] "Unnecessary membership test on empty collection"
b"c" in b""
# error: 1 [in-empty-collection] "Unnecessary membership test on empty collection"
"b" in f""
# error: 1 [in-empty-collection] "Unnecessary membership test on empty collection"
b"a" in bytearray()
# error: 1 [in-empty-collection] "Unnecessary membership test on empty collection"
b"a" in bytes()
```

```snapshot
error[RUF060]: Unnecessary membership test on empty collection
  --> src/mdtest_snippet.py:30:1
   |
30 | "a" in ""
   | ^^^^^^^^^
```

Nested empty constructors still describe empty collections.

```py
# error: 1 [in-empty-collection] "Unnecessary membership test on empty collection"
1 in frozenset()
# error: 1 [in-empty-collection] "Unnecessary membership test on empty collection"
1 in set(set())
# error: 1 [in-empty-collection] "Unnecessary membership test on empty collection"
2 in frozenset([])
# error: 1 [in-empty-collection] "Unnecessary membership test on empty collection"
"" in set("")
```

Membership in non-empty collection expressions is accepted.

```py
1 in [2]
1 in [1, 2, 3]
_ in ("a")
_ not in ("a")
"a" in set("a", "b")
"a" not in set("b", "c")
"b" in {1: 2}
"b" not in {3: 4}
```

Non-empty string and constructor arguments are accepted too.

```py
"a" in "x"
b"c" in b"x"
"b" in f"x"
b"a" in bytearray([2])
b"a" in bytes("a", "utf-8")
1 in frozenset("c")
1 in set(set((1, 2)))
1 in set(set([1]))
"" in {""}
frozenset() in {frozenset()}
```

Implicit string concatenation is checked as a whole
([#20238](https://github.com/astral-sh/ruff/issues/20238)).

```py
# snapshot: in-empty-collection
"b" in f"" ""  # Error
"b" in f"" "x"  # OK
```

```snapshot
error[RUF060]: Unnecessary membership test on empty collection
  --> src/mdtest_snippet.py:66:1
   |
66 | "b" in f"" ""  # Error
   | ^^^^^^^^^^^^^
```
