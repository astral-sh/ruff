# `str-format-invalid-syntax` (`F521`)

```toml
target-version = "py315"
lint.select = ["F521"]
```

## Format strings

Unmatched braces and an unterminated placeholder are reported with the specific format-parser error.

```py
# snapshot: str-format-invalid-syntax
"{".format(1)
# snapshot: str-format-invalid-syntax
"}".format(1)
# snapshot: str-format-invalid-syntax
"{foo[}".format(foo=1)
```

```snapshot
error[F521]: `.format` call has invalid format string: Single '{' encountered in format string
 --> src/mdtest_snippet.py:2:1
  |
2 | "{".format(1)
  | ^^^^^^^^^^^^^


error[F521]: `.format` call has invalid format string: Single '}' encountered in format string
 --> src/mdtest_snippet.py:4:1
  |
4 | "}".format(1)
  | ^^^^^^^^^^^^^


error[F521]: `.format` call has invalid format string: Expected '}' before end of string
 --> src/mdtest_snippet.py:6:1
  |
6 | "{foo[}".format(foo=1)
  | ^^^^^^^^^^^^^^^^^^^^^^
```

Excessive nesting in a format specification is reported.

```py
# snapshot: str-format-invalid-syntax
"{:{:{}}}".format(1, 2, 3)
```

```snapshot
error[F521]: `.format` call has invalid format string: Max format placeholder recursion exceeded
 --> src/mdtest_snippet.py:8:1
  |
8 | "{:{:{}}}".format(1, 2, 3)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Empty attributes or subscripts are reported as invalid format strings.

```py
# ruff picks these issues up, but flake8 doesn't
# snapshot: str-format-invalid-syntax
"{foo[]}".format(foo={"": 1})
# error: [str-format-invalid-syntax] "`.format` call has invalid format string: Empty attribute in format string"
"{foo..}".format(foo=1)
# error: [str-format-invalid-syntax] "`.format` call has invalid format string: Empty attribute in format string"
"{foo..bar}".format(foo=1)
```

```snapshot
error[F521]: `.format` call has invalid format string: Empty attribute in format string
  --> src/mdtest_snippet.py:11:1
   |
11 | "{foo[]}".format(foo={"": 1})
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Valid attribute access, subscripts, nested specifications, positional and keyword arguments, and
unpacked arguments are accepted.

```py
"{.__class__}".format("")
"{foo[bar]}".format(foo={"bar": "barv"})
"{[bar]}".format({"bar": "barv"})
"{:{}} {}".format(1, 15, 2)
"{:2}".format(1)
"{foo}-{}".format(1, foo=2)
a = ()
"{}".format(*a)
k = {}
"{foo}".format(**k)
```
