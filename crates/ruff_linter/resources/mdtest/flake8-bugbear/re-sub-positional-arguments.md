# `re-sub-positional-arguments` (`B034`)

```toml
target-version = "py315"
lint.select = ["B034"]
```

## Optional regular-expression arguments

The optional `count` and `flags` parameters of `re.sub` and `re.subn` are easy to confuse when
passed positionally. Ruff reports a call that passes either or both optional arguments positionally.

```py
import re
from re import sub

# snapshot: re-sub-positional-arguments
re.sub("a", "b", "aaa", re.IGNORECASE)
# snapshot: re-sub-positional-arguments
re.sub("a", "b", "aaa", 5)
# snapshot: re-sub-positional-arguments
re.sub("a", "b", "aaa", 5, re.IGNORECASE)
# snapshot: re-sub-positional-arguments
re.subn("a", "b", "aaa", re.IGNORECASE)
# error: [re-sub-positional-arguments] "`re.subn` should pass `count` and `flags` as keyword arguments to avoid confusion due to unintuitive argument positions"
re.subn("a", "b", "aaa", 5)
# snapshot: re-sub-positional-arguments
re.subn("a", "b", "aaa", 5, re.IGNORECASE)
```

```snapshot
error[B034]: `re.sub` should pass `count` and `flags` as keyword arguments to avoid confusion due to unintuitive argument positions
 --> src/mdtest_snippet.py:5:1
  |
5 | re.sub("a", "b", "aaa", re.IGNORECASE)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[B034]: `re.sub` should pass `count` and `flags` as keyword arguments to avoid confusion due to unintuitive argument positions
 --> src/mdtest_snippet.py:7:1
  |
7 | re.sub("a", "b", "aaa", 5)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^


error[B034]: `re.sub` should pass `count` and `flags` as keyword arguments to avoid confusion due to unintuitive argument positions
 --> src/mdtest_snippet.py:9:1
  |
9 | re.sub("a", "b", "aaa", 5, re.IGNORECASE)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[B034]: `re.subn` should pass `count` and `flags` as keyword arguments to avoid confusion due to unintuitive argument positions
  --> src/mdtest_snippet.py:11:1
   |
11 | re.subn("a", "b", "aaa", re.IGNORECASE)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[B034]: `re.subn` should pass `count` and `flags` as keyword arguments to avoid confusion due to unintuitive argument positions
  --> src/mdtest_snippet.py:15:1
   |
15 | re.subn("a", "b", "aaa", 5, re.IGNORECASE)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

`re.split` similarly requires `maxsplit` and `flags` by keyword. A directly imported `sub` is
recognized too.

```py
# snapshot: re-sub-positional-arguments
re.split(" ", "a a a a", re.I)
# error: [re-sub-positional-arguments] "`re.split` should pass `maxsplit` and `flags` as keyword arguments to avoid confusion due to unintuitive argument positions"
re.split(" ", "a a a a", 2)
# snapshot: re-sub-positional-arguments
re.split(" ", "a a a a", 2, re.I)
# snapshot: re-sub-positional-arguments
sub("a", "b", "aaa", re.IGNORECASE)
```

```snapshot
error[B034]: `re.split` should pass `maxsplit` and `flags` as keyword arguments to avoid confusion due to unintuitive argument positions
  --> src/mdtest_snippet.py:17:1
   |
17 | re.split(" ", "a a a a", re.I)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[B034]: `re.split` should pass `maxsplit` and `flags` as keyword arguments to avoid confusion due to unintuitive argument positions
  --> src/mdtest_snippet.py:21:1
   |
21 | re.split(" ", "a a a a", 2, re.I)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[B034]: `re.sub` should pass `count` and `flags` as keyword arguments to avoid confusion due to unintuitive argument positions
  --> src/mdtest_snippet.py:23:1
   |
23 | sub("a", "b", "aaa", re.IGNORECASE)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Calls that omit those optional arguments or spell them as keywords are not reported.

```py
re.sub("a", "b", "aaa")
re.sub("a", "b", "aaa", flags=re.IGNORECASE)
re.sub("a", "b", "aaa", count=5)
re.sub("a", "b", "aaa", count=5, flags=re.IGNORECASE)
re.subn("a", "b", "aaa")
re.subn("a", "b", "aaa", flags=re.IGNORECASE)
re.subn("a", "b", "aaa", count=5)
re.subn("a", "b", "aaa", count=5, flags=re.IGNORECASE)
re.split(" ", "a a a a", flags=re.I)
re.split(" ", "a a a a", maxsplit=2)
re.split(" ", "a a a a", maxsplit=2, flags=re.I)
```
