# `bad-string-format-type` (`PLE1307`)

```toml
target-version = "py315"
lint.select = ["PLE1307"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Percent-format argument types

Ruff reports a mismatch between a percent-format conversion and the inferred argument type,
including mappings and tuples.

```py
# snapshot: bad-string-format-type
print("foo %(foo)d bar %(bar)d" % {"foo": "1", "bar": "2"})

# snapshot: bad-string-format-type
"foo %e bar %s" % ("1", 2)
```

```snapshot
error[PLE1307]: Format type does not match argument type
 --> src/mdtest_snippet.py:2:7
  |
2 | print("foo %(foo)d bar %(bar)d" % {"foo": "1", "bar": "2"})
  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[PLE1307]: Format type does not match argument type
 --> src/mdtest_snippet.py:5:1
  |
5 | "foo %e bar %s" % ("1", 2)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
```

String arguments do not satisfy integer conversions, whether positional or supplied by a mapping.

```py
# snapshot: bad-string-format-type
"%d" % "1"
# error: 1 [bad-string-format-type] "Format type does not match argument type"
"%o" % "1"
# snapshot: bad-string-format-type
"%(key)d" % {"key": "1"}
```

```snapshot
error[PLE1307]: Format type does not match argument type
 --> src/mdtest_snippet.py:7:1
  |
7 | "%d" % "1"
  | ^^^^^^^^^^


error[PLE1307]: Format type does not match argument type
  --> src/mdtest_snippet.py:11:1
   |
11 | "%(key)d" % {"key": "1"}
   | ^^^^^^^^^^^^^^^^^^^^^^^^
```

A hexadecimal conversion does not accept a float.

```py
# snapshot: bad-string-format-type
"%x" % 1.1
# error: 1 [bad-string-format-type] "Format type does not match argument type"
"%(key)x" % {"key": 1.1}
```

```snapshot
error[PLE1307]: Format type does not match argument type
  --> src/mdtest_snippet.py:13:1
   |
13 | "%x" % 1.1
   | ^^^^^^^^^^
```

List values do not satisfy an integer conversion, including when nested in a tuple or mapping.

```py
# snapshot: bad-string-format-type
"%d" % []
# snapshot: bad-string-format-type
"%d" % ([],)
# error: 1 [bad-string-format-type] "Format type does not match argument type"
"%(key)d" % {"key": []}
```

```snapshot
error[PLE1307]: Format type does not match argument type
  --> src/mdtest_snippet.py:17:1
   |
17 | "%d" % []
   | ^^^^^^^^^


error[PLE1307]: Format type does not match argument type
  --> src/mdtest_snippet.py:19:1
   |
19 | "%d" % ([],)
   | ^^^^^^^^^^^^
```

Nested formatting, tuple values, and conditional expressions are checked when their types can be
inferred.

```py
# snapshot: bad-string-format-type
print("%d" % ("%s" % ("nested",),))
# snapshot: bad-string-format-type
"%d" % ((1, 2, 3),)
# snapshot: bad-string-format-type
"%d" % (1 if x > 0 else [])
```

```snapshot
error[PLE1307]: Format type does not match argument type
  --> src/mdtest_snippet.py:23:7
   |
23 | print("%d" % ("%s" % ("nested",),))
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[PLE1307]: Format type does not match argument type
  --> src/mdtest_snippet.py:25:1
   |
25 | "%d" % ((1, 2, 3),)
   | ^^^^^^^^^^^^^^^^^^^


error[PLE1307]: Format type does not match argument type
  --> src/mdtest_snippet.py:27:1
   |
27 | "%d" % (1 if x > 0 else [])
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

This check does not infer the types of these previously assigned names.

```py
WORD = "abc"
"%d" % WORD
"%d %s" % (WORD, WORD)
VALUES_TO_FORMAT = (1, "2", 3.0)
"%d %d %f" % VALUES_TO_FORMAT
```

Matching strings and numeric arguments are accepted, as are nested format expressions with
compatible results.

```py
"%d %s %f" % VALUES_TO_FORMAT
"%s" % "1"
"%s %s %s" % ("1", 2, 3.5)
print("%d %d" % (1, 1.1))
"%s" % 1
"%d" % 1
"%f" % 1
"%s" % 1
"%(key)s" % {"key": 1}
"%d" % 1
"%(key)d" % {"key": 1}
"%f" % 1
"%(key)f" % {"key": 1}
"%d" % 1.1
"%(key)d" % {"key": 1.1}
"%s" % []
"%(key)s" % {"key": []}
"%s" % None
"%(key)s" % {"key": None}
print("%s" % ("%s" % ("nested",),))
print("%s" % ("%d" % (5,),))
```

These additional formatting expressions are not reported, including uses of unresolved calls and names.

```py
"%d %d" % "1"
"%d" "%d" % "1"
"-%f" % time.time()
"%r" % (object["dn"],)
r"\%03o" % (ord(c),)
("%02X" % int(_) for _ in o)
"%s;range=%d-*" % (attr, upper + 1)
"%d" % (len(foo),)
"(%r, %r, %r, %r)" % (hostname, address, username, "$PASSWORD")
"%r" % (
    {
        "server_school_roles": server_school_roles,
        "is_school_multiserver_domain": is_school_multiserver_domain,
    },
)
"%d" % (1 if x > 0 else 2)
```

A single-character string is accepted by `%c`, including a non-ASCII character
([#8406](https://github.com/astral-sh/ruff/issues/8406)).

```py
"%c" % ("x",)
"%c" % "x"
"%c" % "œ"
```

An unsupported conversion character is handled by a separate rule.

```py
"%b" % b"xx"
```

Booleans are accepted for integer, character, and floating-point conversions.

```py
"%d %c %f" % (True, True, True)
```
