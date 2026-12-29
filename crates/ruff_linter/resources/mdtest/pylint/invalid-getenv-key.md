# `invalid-getenv-key` (`PLE1507`)

```toml
target-version = "py315"
lint.select = ["PLE1507"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Environment variable keys

The key passed to `os.getenv` must be a string, whether supplied positionally or by keyword.

```py
import os

# snapshot: invalid-getenv-key
os.getenv(1)  # [invalid-envvar-value]
```

```snapshot
error[PLE1507]: Invalid type for initial `os.getenv` argument; expected `str`
 --> src/mdtest_snippet.py:4:11
  |
4 | os.getenv(1)  # [invalid-envvar-value]
  |           ^
```

```py
os.getenv("a")
os.getenv("test")
os.getenv(key="testingAgain")
# snapshot: invalid-getenv-key
os.getenv(key=11)  # [invalid-envvar-value]
```

```snapshot
error[PLE1507]: Invalid type for initial `os.getenv` argument; expected `str`
 --> src/mdtest_snippet.py:9:15
  |
9 | os.getenv(key=11)  # [invalid-envvar-value]
  |               ^^
```

A collection is not a valid key.

```py
# snapshot: invalid-getenv-key
os.getenv(["hello"])  # [invalid-envvar-value]
```

```snapshot
error[PLE1507]: Invalid type for initial `os.getenv` argument; expected `str`
  --> src/mdtest_snippet.py:11:11
   |
11 | os.getenv(["hello"])  # [invalid-envvar-value]
   |           ^^^^^^^^^
```

Ruff also reports an expression it can infer will not produce a valid string key.

```py
os.getenv(key="foo", default="bar")
os.getenv(key=f"foo", default="bar")
os.getenv(key="foo" + "bar", default=1)
# snapshot: invalid-getenv-key
os.getenv(key=1 + "bar", default=1)  # [invalid-envvar-value]
```

```snapshot
error[PLE1507]: Invalid type for initial `os.getenv` argument; expected `str`
  --> src/mdtest_snippet.py:16:15
   |
16 | os.getenv(key=1 + "bar", default=1)  # [invalid-envvar-value]
   |               ^^^^^^^^^
```

A conditional key is reported when one branch is invalid.

```py
os.getenv("PATH_TEST" if using_clear_path else "PATH_ORIG")
# snapshot: invalid-getenv-key
os.getenv(1 if using_clear_path else "PATH_ORIG")
```

```snapshot
error[PLE1507]: Invalid type for initial `os.getenv` argument; expected `str`
  --> src/mdtest_snippet.py:19:11
   |
19 | os.getenv(1 if using_clear_path else "PATH_ORIG")
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

A previously assigned string is accepted.

```py
AA = "aa"
os.getenv(AA)
```
