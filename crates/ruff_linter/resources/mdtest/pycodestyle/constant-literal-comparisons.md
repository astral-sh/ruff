# Comparing constant and mutable literals

```toml
target-version = "py315"
lint.select = ["E711", "E712", "F632"]
```

These examples select the comparison rules together because one rewrite can produce a comparison that another rule deliberately leaves unchanged.

## Constants and singleton values

The safe identity fix changes `is` to `==`. When one operand is `None` or a boolean, the resulting equality comparison is accepted by E711 or E712 because the other operand is a constant.

```py
# snapshot: is-literal
if "abc" is "def":  # F632 (fix)
    pass
```

```snapshot
error[F632]: Use `==` to compare constant literals
 --> src/mdtest_snippet.py:2:4
  |
2 | if "abc" is "def":  # F632 (fix)
  |    ^^^^^^^^^^^^^^
help: Replace `is` with `==`
  |
1 | # snapshot: is-literal
  - if "abc" is "def":  # F632 (fix)
2 + if "abc" == "def":  # F632 (fix)
3 |     pass
  |
```

```py
# snapshot: is-literal
if "abc" is None:  # F632 (fix)
    pass
```

```snapshot
error[F632]: Use `==` to compare constant literals
 --> src/mdtest_snippet.py:5:4
  |
5 | if "abc" is None:  # F632 (fix)
  |    ^^^^^^^^^^^^^
help: Replace `is` with `==`
  |
4 | # snapshot: is-literal
  - if "abc" is None:  # F632 (fix)
5 + if "abc" == None:  # F632 (fix)
6 |     pass
  |
```

```py
# error: 4 [is-literal] "Use `==` to compare constant literals"
if None is "abc":  # F632 (fix)
    pass
```

```py
# snapshot: is-literal
if "abc" is False:  # F632 (fix)
    pass
```

```snapshot
error[F632]: Use `==` to compare constant literals
  --> src/mdtest_snippet.py:11:4
   |
11 | if "abc" is False:  # F632 (fix)
   |    ^^^^^^^^^^^^^^
help: Replace `is` with `==`
   |
10 | # snapshot: is-literal
   - if "abc" is False:  # F632 (fix)
11 + if "abc" == False:  # F632 (fix)
12 |     pass
   |
```

```py
# error: 4 [is-literal] "Use `==` to compare constant literals"
if False is "abc":  # F632 (fix)
    pass
```

```py
if "abc" == None:
    pass
if None == "abc":
    pass
if "abc" == False:
    pass
if False == "abc":
    pass
if "def" == "abc":
    pass
if False is None:
    pass
if None is False:
    pass
```

## Overlapping boolean and None diagnostics

Both comparison rules report `False == None` and its reverse. Their unsafe fixes agree on the same replacement.

```py
# snapshot: true-false-comparison
# snapshot: none-comparison
if False == None:  # E711, E712 (fix)
    pass
```

```snapshot
error[E712]: Avoid equality comparisons to `False`; use `not None:` for false checks
 --> src/mdtest_snippet.py:3:4
  |
3 | if False == None:  # E711, E712 (fix)
  |    ^^^^^^^^^^^^^
help: Replace with `not None`
  |
2 | # snapshot: none-comparison
  - if False == None:  # E711, E712 (fix)
3 + if not None:  # E711, E712 (fix)
4 |     pass
  |
note: This is an unsafe fix and may change runtime behavior


error[E711]: Comparison to `None` should be `cond is None`
 --> src/mdtest_snippet.py:3:13
  |
3 | if False == None:  # E711, E712 (fix)
  |             ^^^^
help: Replace with `cond is None`
  |
2 | # snapshot: none-comparison
  - if False == None:  # E711, E712 (fix)
3 + if not None:  # E711, E712 (fix)
4 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: none-comparison
# snapshot: true-false-comparison
if None == False:  # E711, E712 (fix)
    pass
```

```snapshot
error[E711]: Comparison to `None` should be `cond is None`
 --> src/mdtest_snippet.py:7:4
  |
7 | if None == False:  # E711, E712 (fix)
  |    ^^^^
help: Replace with `cond is None`
  |
6 | # snapshot: true-false-comparison
  - if None == False:  # E711, E712 (fix)
7 + if not None:  # E711, E712 (fix)
8 |     pass
  |
note: This is an unsafe fix and may change runtime behavior


error[E712]: Avoid equality comparisons to `False`; use `not None:` for false checks
 --> src/mdtest_snippet.py:7:4
  |
7 | if None == False:  # E711, E712 (fix)
  |    ^^^^^^^^^^^^^
help: Replace with `not None`
  |
6 | # snapshot: true-false-comparison
  - if None == False:  # E711, E712 (fix)
7 + if not None:  # E711, E712 (fix)
8 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

## List literals and comprehensions

Identity comparisons involving a list literal or comprehension are reported. Equality comparisons are accepted.

```py
named_var = []
```

```py
# snapshot: is-literal
if [] is []:  # F632 (fix)
    pass
```

```snapshot
error[F632]: Use `==` to compare constant literals
 --> src/mdtest_snippet.py:3:4
  |
3 | if [] is []:  # F632 (fix)
  |    ^^^^^^^^
help: Replace `is` with `==`
  |
2 | # snapshot: is-literal
  - if [] is []:  # F632 (fix)
3 + if [] == []:  # F632 (fix)
4 |     pass
  |
```

```py
# error: 4 [is-literal] "Use `==` to compare constant literals"
if named_var is []:  # F632 (fix)
    pass
# error: 4 [is-literal] "Use `==` to compare constant literals"
if [] is named_var:  # F632 (fix)
    pass
# error: 4 [is-literal] "Use `==` to compare constant literals"
if named_var is [1]:  # F632 (fix)
    pass
# error: 4 [is-literal] "Use `==` to compare constant literals"
if [1] is named_var:  # F632 (fix)
    pass
```

```py
# snapshot: is-literal
if named_var is [i for i in [1]]:  # F632 (fix)
    pass
```

```snapshot
error[F632]: Use `==` to compare constant literals
  --> src/mdtest_snippet.py:18:4
   |
18 | if named_var is [i for i in [1]]:  # F632 (fix)
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `is` with `==`
   |
17 | # snapshot: is-literal
   - if named_var is [i for i in [1]]:  # F632 (fix)
18 + if named_var == [i for i in [1]]:  # F632 (fix)
19 |     pass
   |
```

```py
named_var = []
if [] == []:
    pass
if named_var == []:
    pass
if [] == named_var:
    pass
if named_var == [1]:
    pass
if [1] == named_var:
    pass
if named_var == [i for i in [1]]:
    pass
```

## Set literals and comprehensions

The same distinction applies to set displays and comprehensions.

```py
named_var = {}
```

```py
# error: 4 [is-literal] "Use `==` to compare constant literals"
if {} is {}:  # F632 (fix)
    pass
```

```py
# error: 4 [is-literal] "Use `==` to compare constant literals"
if named_var is {}:  # F632 (fix)
    pass
# error: 4 [is-literal] "Use `==` to compare constant literals"
if {} is named_var:  # F632 (fix)
    pass
```

```py
# error: 4 [is-literal] "Use `==` to compare constant literals"
if named_var is {1}:  # F632 (fix)
    pass
```

```py
# error: 4 [is-literal] "Use `==` to compare constant literals"
if {1} is named_var:  # F632 (fix)
    pass
```

```py
# error: 4 [is-literal] "Use `==` to compare constant literals"
if named_var is {i for i in [1]}:  # F632 (fix)
    pass
```

```py
named_var = {}
if {} == {}:
    pass
if named_var == {}:
    pass
if {} == named_var:
    pass
if named_var == {1}:
    pass
if {1} == named_var:
    pass
if named_var == {i for i in [1]}:
    pass
```

## Dictionary literals and comprehensions

Dictionary displays and comprehensions are also compared by equality rather than identity.

```py
named_var = {1: 1}
```

```py
# error: 4 [is-literal] "Use `==` to compare constant literals"
if {1: 1} is {1: 1}:  # F632 (fix)
    pass
```

```py
# error: 4 [is-literal] "Use `==` to compare constant literals"
if named_var is {1: 1}:  # F632 (fix)
    pass
# error: 4 [is-literal] "Use `==` to compare constant literals"
if {1: 1} is named_var:  # F632 (fix)
    pass
# error: 4 [is-literal] "Use `==` to compare constant literals"
if named_var is {1: 1}:  # F632 (fix)
    pass
# error: 4 [is-literal] "Use `==` to compare constant literals"
if {1: 1} is named_var:  # F632 (fix)
    pass
```

```py
# error: 4 [is-literal] "Use `==` to compare constant literals"
if named_var is {i: 1 for i in [1]}:  # F632 (fix)
    pass
```

```py
named_var = {1: 1}
if {1: 1} == {1: 1}:
    pass
if named_var == {1: 1}:
    pass
if {1: 1} == named_var:
    pass
if named_var == {1: 1}:
    pass
if {1: 1} == named_var:
    pass
if named_var == {i: 1 for i in [1]}:
    pass
```
