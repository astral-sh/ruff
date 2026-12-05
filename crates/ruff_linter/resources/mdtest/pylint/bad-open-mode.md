# `bad-open-mode` (`PLW1501`)

```toml
target-version = "py315"
lint.select = ["PLW1501"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## File opening modes

Ruff accepts valid mode combinations for `open`, including binary and update forms.

```py
import pathlib

NAME = "foo.bar"
open(NAME, "wb")
open(NAME, "w", encoding="utf-8")
open(NAME, "rb")
open(NAME, "x", encoding="utf-8")
open(NAME, "br")
open(NAME, "+r", encoding="utf-8")
open(NAME, "xb")
```

A mode containing incompatible operations is reported.

```py
# snapshot: bad-open-mode
open(NAME, "rwx")
```

```snapshot
error[PLW1501]: `rwx` is not a valid mode for `open`
  --> src/mdtest_snippet.py:12:12
   |
12 | open(NAME, "rwx")
   |            ^^^^^
```

The mode can also be supplied by keyword.

```py
# snapshot: bad-open-mode
open(NAME, mode="rwx")
```

```snapshot
error[PLW1501]: `rwx` is not a valid mode for `open`
  --> src/mdtest_snippet.py:14:17
   |
14 | open(NAME, mode="rwx")
   |                 ^^^^^
```

An unrelated encoding keyword does not affect the check.

```py
# error: 12 [bad-open-mode] "`rwx` is not a valid mode for `open`"
open(NAME, "rwx", encoding="utf-8")
```

Repeated operations are invalid.

```py
# snapshot: bad-open-mode
open(NAME, "rr", encoding="utf-8")
```

```snapshot
error[PLW1501]: `rr` is not a valid mode for `open`
  --> src/mdtest_snippet.py:18:12
   |
18 | open(NAME, "rr", encoding="utf-8")
   |            ^^^^
```

An update marker without an operation is invalid.

```py
# snapshot: bad-open-mode
open(NAME, "+", encoding="utf-8")
```

```snapshot
error[PLW1501]: `+` is not a valid mode for `open`
  --> src/mdtest_snippet.py:20:12
   |
20 | open(NAME, "+", encoding="utf-8")
   |            ^^^
```

Opening exclusively and writing are incompatible; valid append and update combinations are accepted.

```py
# snapshot: bad-open-mode
open(NAME, "xw", encoding="utf-8")
open(NAME, "ab+")
open(NAME, "a+b")
open(NAME, "+ab")
open(NAME, "+rUb")
open(NAME, "x+b")
```

```snapshot
error[PLW1501]: `xw` is not a valid mode for `open`
  --> src/mdtest_snippet.py:22:12
   |
22 | open(NAME, "xw", encoding="utf-8")
   |            ^^^^
```

Universal-newline mode cannot be combined with append.

```py
# snapshot: bad-open-mode
open(NAME, "Ua", encoding="utf-8")
```

```snapshot
error[PLW1501]: `Ua` is not a valid mode for `open`
  --> src/mdtest_snippet.py:29:12
   |
29 | open(NAME, "Ua", encoding="utf-8")
   |            ^^^^
```

Repeated update markers are also invalid. Other universal-newline combinations are accepted by this
check.

```py
# snapshot: bad-open-mode
open(NAME, "Ur++", encoding="utf-8")
open(NAME, "Ut", encoding="utf-8")
open(NAME, "Ubr")
```

```snapshot
error[PLW1501]: `Ur++` is not a valid mode for `open`
  --> src/mdtest_snippet.py:31:12
   |
31 | open(NAME, "Ur++", encoding="utf-8")
   |            ^^^^^^
```

Ruff does not infer the value of a mode held in a variable; valid path-opening modes are accepted.

```py
mode = "rw"
open(NAME, mode)

pathlib.Path(NAME).open("wb")
pathlib.Path(NAME).open(mode)
```

`pathlib.Path.open` is checked too.

```py
# snapshot: bad-open-mode
pathlib.Path(NAME).open("rwx")
```

```snapshot
error[PLW1501]: `rwx` is not a valid mode for `open`
  --> src/mdtest_snippet.py:40:25
   |
40 | pathlib.Path(NAME).open("rwx")
   |                         ^^^^^
```

Its mode may also be supplied by keyword.

```py
# snapshot: bad-open-mode
pathlib.Path(NAME).open(mode="rwx")
```

```snapshot
error[PLW1501]: `rwx` is not a valid mode for `open`
  --> src/mdtest_snippet.py:42:30
   |
42 | pathlib.Path(NAME).open(mode="rwx")
   |                              ^^^^^
```

Additional encoding arguments do not change that result.

```py
# error: 25 [bad-open-mode] "`rwx` is not a valid mode for `open`"
pathlib.Path(NAME).open("rwx", encoding="utf-8")
```

An explicitly qualified `builtins.open` call is recognized.

```py
import builtins

# snapshot: bad-open-mode
builtins.open(NAME, "Ua", encoding="utf-8")
```

```snapshot
error[PLW1501]: `Ua` is not a valid mode for `open`
  --> src/mdtest_snippet.py:48:21
   |
48 | builtins.open(NAME, "Ua", encoding="utf-8")
   |                     ^^^^
```
