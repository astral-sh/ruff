# `str-format-unused-keyword-arguments` (`F522`)

```toml
target-version = "py315"
lint.select = ["F522"]
```

## Unused arguments

Ruff removes keyword arguments that are not referenced by the format string. The fix preserves a
trailing comment and any positional arguments.

```py
"{}".format(1, bar=2)  # snapshot: str-format-unused-keyword-arguments
```

```snapshot
error[F522]: `.format` call has unused keyword argument(s): bar
 --> src/mdtest_snippet.py:1:1
  |
1 | "{}".format(1, bar=2)  # snapshot: str-format-unused-keyword-arguments
  | ^^^^^^^^^^^^^^^^^^^^^
help: Remove unused keyword arguments: bar
  |
  - "{}".format(1, bar=2)  # snapshot: str-format-unused-keyword-arguments
1 + "{}".format(1, )  # snapshot: str-format-unused-keyword-arguments
2 | "{bar}{}".format(1, bar=2, spam=3)  # snapshot: str-format-unused-keyword-arguments
  |
```

Nested format specifications can use keywords too. Only unused names are removed, including multiple
unused names in one call.

```py
"{bar}{}".format(1, bar=2, spam=3)  # snapshot: str-format-unused-keyword-arguments
"{bar:{spam}}".format(bar=2, spam=3)  # No issues
```

```snapshot
error[F522]: `.format` call has unused keyword argument(s): spam
 --> src/mdtest_snippet.py:2:1
  |
2 | "{bar}{}".format(1, bar=2, spam=3)  # snapshot: str-format-unused-keyword-arguments
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unused keyword arguments: spam
  |
1 | "{}".format(1, bar=2)  # snapshot: str-format-unused-keyword-arguments
  - "{bar}{}".format(1, bar=2, spam=3)  # snapshot: str-format-unused-keyword-arguments
2 + "{bar}{}".format(1, bar=2, )  # snapshot: str-format-unused-keyword-arguments
3 | "{bar:{spam}}".format(bar=2, spam=3)  # No issues
  |
```

```py
# snapshot: str-format-unused-keyword-arguments
"{bar:{spam}}".format(bar=2, spam=3, eggs=4, ham=5)
```

```snapshot
error[F522]: `.format` call has unused keyword argument(s): eggs, ham
 --> src/mdtest_snippet.py:5:1
  |
5 | "{bar:{spam}}".format(bar=2, spam=3, eggs=4, ham=5)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unused keyword arguments: eggs, ham
  |
4 | # snapshot: str-format-unused-keyword-arguments
  - "{bar:{spam}}".format(bar=2, spam=3, eggs=4, ham=5)
5 + "{bar:{spam}}".format(bar=2, spam=3, )
6 | # snapshot: str-format-unused-keyword-arguments
  |
```

The fix also preserves the layout and trailing comment of a multiline call.

<!-- fmt:off -->

```py
# snapshot: str-format-unused-keyword-arguments
(''
 .format(x=2))  # F522
```

```snapshot
error[F522]: `.format` call has unused keyword argument(s): x
 --> src/mdtest_snippet.py:7:2
  |
7 |   (''
  |  __^
8 | |  .format(x=2))  # F522
  | |_____________^
help: Remove unused keyword arguments: x
  |
7 | (''
  -  .format(x=2))  # F522
8 +  .format())  # F522
  |
```

<!-- fmt:on -->

## Side effects

Removing an unused argument that has a side effect is unsafe ([#18806](https://github.com/astral-sh/ruff/issues/18806)).

```py
# snapshot: str-format-unused-keyword-arguments
"Hello, {name}".format(greeting=print(1), name="World")
```

```snapshot
error[F522]: `.format` call has unused keyword argument(s): greeting
 --> src/mdtest_snippet.py:2:1
  |
2 | "Hello, {name}".format(greeting=print(1), name="World")
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unused keyword arguments: greeting
  |
1 | # snapshot: str-format-unused-keyword-arguments
  - "Hello, {name}".format(greeting=print(1), name="World")
2 + "Hello, {name}".format(name="World")
3 | # snapshot: str-format-unused-keyword-arguments
  |
note: This is an unsafe fix and may change runtime behavior
```

The fix is safe when only a used argument has a side effect: that argument remains in the call.

```py
# snapshot: str-format-unused-keyword-arguments
"Hello, {name}".format(greeting="Pikachu", name=print(1))
```

```snapshot
error[F522]: `.format` call has unused keyword argument(s): greeting
 --> src/mdtest_snippet.py:4:1
  |
4 | "Hello, {name}".format(greeting="Pikachu", name=print(1))
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unused keyword arguments: greeting
  |
3 | # snapshot: str-format-unused-keyword-arguments
  - "Hello, {name}".format(greeting="Pikachu", name=print(1))
4 + "Hello, {name}".format(name=print(1))
  |
```
