# `bad-string-format-character` (`PLE1300`)

```toml
target-version = "py315"
lint.select = ["PLE1300"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Unsupported format characters

Ruff reports an unsupported conversion character in a percent-formatted string.

```py
# snapshot: bad-string-format-character
"%s %z" % ("hello", "world")
```

```snapshot
error[PLE1300]: Unsupported format character 'z'
 --> src/mdtest_snippet.py:2:1
  |
2 | "%s %z" % ("hello", "world")
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

The format string can be implicitly concatenated.

```py
# snapshot: bad-string-format-character
"%s" "%z" % ("hello", "world")
```

```snapshot
error[PLE1300]: Unsupported format character 'z'
 --> src/mdtest_snippet.py:4:1
  |
4 | "%s" "%z" % ("hello", "world")
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Triple-quoted format strings are checked too.

```py
# snapshot: bad-string-format-character
"""%s %z""" % ("hello", "world")
```

```snapshot
error[PLE1300]: Unsupported format character 'z'
 --> src/mdtest_snippet.py:6:1
  |
6 | """%s %z""" % ("hello", "world")
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

The same applies to concatenated triple-quoted strings.

```py
# snapshot: bad-string-format-character
"""%s""" """%z""" % ("hello", "world")
```

```snapshot
error[PLE1300]: Unsupported format character 'z'
 --> src/mdtest_snippet.py:8:1
  |
8 | """%s""" """%z""" % ("hello", "world")
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

A `str.format` format specifier is checked as well.

```py
# snapshot: bad-string-format-character
"{:s} {:y}".format("hello", "world")
```

```snapshot
error[PLE1300]: Unsupported format character 'y'
  --> src/mdtest_snippet.py:10:1
   |
10 | "{:s} {:y}".format("hello", "world")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

A nested format specifier is checked, but placeholder values and specifiers that depend on
unresolved nested placeholders are not validated here.

```py
"{:*^30s}".format("centered")  # OK
"{:{s}}".format("hello", s="s")  # OK (nested placeholder value not checked)
# snapshot: bad-string-format-character
"{:{s:y}}".format("hello", s="s")
"{0:.{prec}g}".format(1.23, prec=15)  # OK (cannot validate after nested placeholder)
"{0:.{foo}{bar}{foobar}y}".format(...)  # OK (cannot validate after nested placeholders)
"{0:.{foo}x{bar}y{foobar}g}".format(
    ...
)  # OK (all nested placeholders are consumed without considering in between chars)
```

```snapshot
error[PLE1300]: Unsupported format character 'y'
  --> src/mdtest_snippet.py:14:1
   |
14 | "{:{s:y}}".format("hello", s="s")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

This rule does not report unsupported specifiers in f-strings.

```py
H, W = "hello", "world"
f"{H} {W}"
f"{H:s} {W:z}"

f"{1:z}"
```

An unsupported character is also detected when the percent sign and conversion character occur in
separate literal segments.

<!-- fmt:off -->

```py

# snapshot: bad-string-format-character
print(("%" "z") % 1)

```

```snapshot
error[PLE1300]: Unsupported format character 'z'
  --> src/mdtest_snippet.py:27:7
   |
27 | print(("%" "z") % 1)
   |       ^^^^^^^^^^^^^
```

<!-- fmt:on -->

The `%b` conversion is accepted for bytes formatting, but not for string formatting.

```py
# snapshot: bad-string-format-character
"%b" % b"25"
b"%b" % b"25"
```

```snapshot
error[PLE1300]: Unsupported format character 'b'
  --> src/mdtest_snippet.py:30:1
   |
30 | "%b" % b"25"
   | ^^^^^^^^^^^^
```
