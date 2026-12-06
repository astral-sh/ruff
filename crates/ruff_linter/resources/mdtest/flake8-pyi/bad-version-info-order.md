# `bad-version-info-order` (`PYI066`)

```toml
target-version = "py315"
lint.select = ["PYI066"]
```

## Branch order

When a stub chooses between version-specific definitions with an `else`, put the newer Python
versions first. Ruff reports both an initial older-version comparison and older-version `elif`
branches.

```pyi
import sys
```

```pyi
# snapshot: bad-version-info-order
if sys.version_info < (3, 10):
    def foo(x): ...
else:
    def foo(x, *, bar=True): ...
```

```snapshot
error[PYI066]: Put branches for newer Python versions first when branching on `sys.version_info` comparisons
 --> src/mdtest_snippet.pyi:3:4
  |
3 | if sys.version_info < (3, 10):
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```pyi
# error: [bad-version-info-order]
if sys.version_info < (3, 8):
    def bar(x): ...
# snapshot: bad-version-info-order
elif sys.version_info < (3, 9):
    def bar(x, *, bar=True): ...
# error: [bad-version-info-order]
elif sys.version_info < (3, 11):
    def bar(x, *, bar=True, baz=False): ...
else:
    def bar(x, *, bar=True, baz=False, qux=1): ...
```

```snapshot
error[PYI066]: Put branches for newer Python versions first when branching on `sys.version_info` comparisons
  --> src/mdtest_snippet.pyi:11:6
   |
11 | elif sys.version_info < (3, 9):
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^
```

```pyi
if sys.version_info >= (3, 5): ...
# error: [bad-version-info-order]
elif sys.version_info < (3, 9): ...
else: ...
```

Comparisons without an `else`, other version-check shapes, and branches ordered from newer to older
are accepted.

```pyi
if sys.version_info[0] == 2: ...
if sys.version_info[:1] == (2,): ...
if sys.version_info[:1] == (True,): ...
if sys.version_info < ("3", "0"): ...
if sys.version_info >= (3, 4, 3): ...
if sys.version_info == (3, 4): ...
if sys.version_info < (3, 5): ...
if sys.version_info >= (3, 5): ...
if (2, 7) <= sys.version_info < (3, 5): ...

if sys.version_info >= (3, 5): ...
else: ...

if sys.version_info >= (3, 10):
    def foo1(x, *, bar=True, baz=False): ...
elif sys.version_info >= (3, 9):
    def foo1(x, *, bar=True): ...
else:
    def foo1(x): ...

if sys.version_info < (3, 9):
    def foo2(x): ...
elif sys.version_info < (3, 10):
    def foo2(x, *, bar=True): ...
```
