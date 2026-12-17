# `str-format-missing-arguments` (`F524`)

```toml
target-version = "py315"
lint.select = ["F524"]
```

## Format strings

Missing automatic or explicitly numbered positional arguments are reported.

```py
# snapshot: str-format-missing-arguments
"{} {}".format(1)
# error: [str-format-missing-arguments] "`.format` call is missing argument(s) for placeholder(s): 2"
"{2}".format()
```

```snapshot
error[F524]: `.format` call is missing argument(s) for placeholder(s): 1
 --> src/mdtest_snippet.py:2:1
  |
2 | "{} {}".format(1)
  | ^^^^^^^^^^^^^^^^^
```

Missing named arguments are reported even when the positional argument is present.

```py
# snapshot: str-format-missing-arguments
"{bar}".format()
# error: [str-format-missing-arguments] "`.format` call is missing argument(s) for placeholder(s): bar"
"{0} {bar}".format(1)
```

```snapshot
error[F524]: `.format` call is missing argument(s) for placeholder(s): bar
 --> src/mdtest_snippet.py:6:1
  |
6 | "{bar}".format()
  | ^^^^^^^^^^^^^^^^
```

Ruff lists missing positional and named placeholders together, and detects an index beyond the
supplied arguments.

```py
# snapshot: str-format-missing-arguments
"{0} {bar}".format()
# error: [str-format-missing-arguments] "`.format` call is missing argument(s) for placeholder(s): 0, bar"
"{bar} {0}".format()
# error: [str-format-missing-arguments] "`.format` call is missing argument(s) for placeholder(s): 8"
"{1} {8}".format(0, 1)
```

```snapshot
error[F524]: `.format` call is missing argument(s) for placeholder(s): 0, bar
  --> src/mdtest_snippet.py:10:1
   |
10 | "{0} {bar}".format()
   | ^^^^^^^^^^^^^^^^^^^^
```
