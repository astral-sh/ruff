# `invalid-envvar-default` (`PLW1508`)

```toml
target-version = "py315"
lint.select = ["PLW1508"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Environment variable defaults

`os.getenv` defaults should be strings or `None`; Ruff reports a default with an incompatible inferred type.

```py
import os

# snapshot: invalid-envvar-default
tempVar = os.getenv("TEST", 12)  # [invalid-envvar-default]
```

```snapshot
error[PLW1508]: Invalid type for environment variable default; expected `str` or `None`
 --> src/mdtest_snippet.py:4:29
  |
4 | tempVar = os.getenv("TEST", 12)  # [invalid-envvar-default]
  |                             ^^
```

Set and boolean defaults are also reported.

```py
goodVar = os.getenv("TESTING", None)
# snapshot: invalid-envvar-default
dictVarBad = os.getenv("AAA", {"a", 7})  # [invalid-envvar-default]
# snapshot: invalid-envvar-default
print(os.getenv("TEST", False))  # [invalid-envvar-default]
```

```snapshot
error[PLW1508]: Invalid type for environment variable default; expected `str` or `None`
 --> src/mdtest_snippet.py:7:31
  |
7 | dictVarBad = os.getenv("AAA", {"a", 7})  # [invalid-envvar-default]
  |                               ^^^^^^^^


error[PLW1508]: Invalid type for environment variable default; expected `str` or `None`
 --> src/mdtest_snippet.py:9:25
  |
9 | print(os.getenv("TEST", False))  # [invalid-envvar-default]
  |                         ^^^^^
```

String literals, f-strings, and string expressions are accepted, while an incompatible addition is reported.

```py
os.getenv("AA", "GOOD")
os.getenv("AA", f"GOOD")
os.getenv("AA", "GOOD" + "BAR")
# snapshot: invalid-envvar-default
os.getenv("AA", "GOOD" + 1)
```

```snapshot
error[PLW1508]: Invalid type for environment variable default; expected `str` or `None`
  --> src/mdtest_snippet.py:14:17
   |
14 | os.getenv("AA", "GOOD" + 1)
   |                 ^^^^^^^^^^
```

A conditional default is reported when one branch has an incompatible type.

```py
os.getenv("AA", "GOOD %s" % "BAR")
os.getenv("B", Z)
os.getenv("AA", "GOOD" if Z else "BAR")
# snapshot: invalid-envvar-default
os.getenv("AA", 1 if Z else "BAR")  # [invalid-envvar-default]
```

```snapshot
error[PLW1508]: Invalid type for environment variable default; expected `str` or `None`
  --> src/mdtest_snippet.py:19:17
   |
19 | os.getenv("AA", 1 if Z else "BAR")  # [invalid-envvar-default]
   |                 ^^^^^^^^^^^^^^^^^
```

The same check applies to `os.environ.get`; string repetitions are accepted.

```py
# snapshot: invalid-envvar-default
os.environ.get("TEST", 12)  # [invalid-envvar-default]
os.environ.get("TEST", "AA" * 12)
os.environ.get("TEST", 13 * "AA")
```

```snapshot
error[PLW1508]: Invalid type for environment variable default; expected `str` or `None`
  --> src/mdtest_snippet.py:21:24
   |
21 | os.environ.get("TEST", 12)  # [invalid-envvar-default]
   |                        ^^
```
