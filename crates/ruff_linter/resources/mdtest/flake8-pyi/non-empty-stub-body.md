# `non-empty-stub-body` (`PYI010`)

```toml
target-version = "py315"
lint.select = ["PYI010"]
```

## Function bodies

A stub function body contains only `...`. Calls, literals, and assignments are replaced with an
ellipsis. Docstrings and `pass` are handled by other rules.

```pyi
def bar(): ...
def foo():
    """foo"""

def buzz():
    # snapshot: non-empty-stub-body
    print("buzz")  # ERROR PYI010
```

```snapshot
error[PYI010]: Function body must contain only `...`
 --> src/mdtest_snippet.pyi:7:5
  |
7 |     print("buzz")  # ERROR PYI010
  |     ^^^^^^^^^^^^^
help: Replace function body with `...`
  |
6 |     # snapshot: non-empty-stub-body
  -     print("buzz")  # ERROR PYI010
7 +     ...  # ERROR PYI010
8 | def foo2():
  |
```

```pyi
def foo2():
    # snapshot: non-empty-stub-body
    123  # ERROR PYI010
```

```snapshot
error[PYI010]: Function body must contain only `...`
  --> src/mdtest_snippet.pyi:10:5
   |
10 |     123  # ERROR PYI010
   |     ^^^
help: Replace function body with `...`
   |
9  |     # snapshot: non-empty-stub-body
   -     123  # ERROR PYI010
10 +     ...  # ERROR PYI010
11 | def bizz():
   |
```

```pyi
def bizz():
    # snapshot: non-empty-stub-body
    x = 123  # ERROR PYI010
```

```snapshot
error[PYI010]: Function body must contain only `...`
  --> src/mdtest_snippet.pyi:13:5
   |
13 |     x = 123  # ERROR PYI010
   |     ^^^^^^^
help: Replace function body with `...`
   |
12 |     # snapshot: non-empty-stub-body
   -     x = 123  # ERROR PYI010
13 +     ...  # ERROR PYI010
14 | def foo3():
   |
```

```pyi
def foo3():
    pass
```

## Python source

Runtime function bodies can contain executable statements.

```py
def bar(): ...


def foo():
    """foo"""


def buzz():
    print("buzz")


def foo2():
    123


def bizz():
    x = 123


def foo3():
    pass
```
