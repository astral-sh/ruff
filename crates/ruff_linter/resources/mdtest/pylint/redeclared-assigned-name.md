# `redeclared-assigned-name` (`PLW0128`)

```toml
target-version = "py315"
lint.select = ["PLW0128"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Repeated assignment targets

Ruff reports a name that appears more than once in the targets of one assignment, including inside a
nested tuple.

```py
# snapshot: redeclared-assigned-name
FIRST, FIRST = (1, 2)
# error: 9 [redeclared-assigned-name] "Redeclared variable `FIRST` in assignment"
FIRST, (FIRST, SECOND) = (1, (1, 2))
```

```snapshot
error[PLW0128]: Redeclared variable `FIRST` in assignment
 --> src/mdtest_snippet.py:2:8
  |
2 | FIRST, FIRST = (1, 2)
  |        ^^^^^
```

Each later occurrence is reported separately, including different names repeated in one assignment.

```py
# error: 9 [redeclared-assigned-name] "Redeclared variable `FIRST` in assignment"
# snapshot: redeclared-assigned-name
FIRST, (FIRST, SECOND, (THIRD, FIRST)) = (1, (1, 2))
# error: 23 [redeclared-assigned-name] "Redeclared variable `FIRST` in assignment"
# snapshot: redeclared-assigned-name
FIRST, SECOND, THIRD, FIRST, SECOND = (1, 2, 3, 4)
```

```snapshot
error[PLW0128]: Redeclared variable `FIRST` in assignment
 --> src/mdtest_snippet.py:7:32
  |
7 | FIRST, (FIRST, SECOND, (THIRD, FIRST)) = (1, (1, 2))
  |                                ^^^^^


error[PLW0128]: Redeclared variable `SECOND` in assignment
  --> src/mdtest_snippet.py:10:30
   |
10 | FIRST, SECOND, THIRD, FIRST, SECOND = (1, 2, 3, 4)
   |                              ^^^^^^
```

Nested lists and starred targets are checked too.

```py
# error: 9 [redeclared-assigned-name] "Redeclared variable `FIRST` in assignment"
FIRST, [FIRST, SECOND] = (1, (1, 2))
# error: 9 [redeclared-assigned-name] "Redeclared variable `FIRST` in assignment"
# error: 32 [redeclared-assigned-name] "Redeclared variable `FIRST` in assignment"
FIRST, [FIRST, SECOND, [THIRD, FIRST]] = (1, (1, 2))
# snapshot: redeclared-assigned-name
FIRST, *FIRST = (1, 2)
```

```snapshot
error[PLW0128]: Redeclared variable `FIRST` in assignment
  --> src/mdtest_snippet.py:17:9
   |
17 | FIRST, *FIRST = (1, 2)
   |         ^^^^^
```

Repeated dummy names are accepted.

```py
FIRST, SECOND, _, _, _ignored = (1, 2, 3, 4, 5)  # OK
```

Chained assignments are also checked, while repeated dummy targets remain accepted.

```py
# snapshot: redeclared-assigned-name
FIRST = SECOND = FIRST = 1
_ = _ = 1  # OK
```

```snapshot
error[PLW0128]: Redeclared variable `FIRST` in assignment
  --> src/mdtest_snippet.py:20:18
   |
20 | FIRST = SECOND = FIRST = 1
   |                  ^^^^^
```
