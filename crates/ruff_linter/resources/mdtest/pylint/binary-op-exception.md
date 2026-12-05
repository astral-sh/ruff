# `binary-op-exception` (`PLW0711`)

```toml
target-version = "py315"
lint.select = ["PLW0711"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Boolean operations in exception handlers

An `or` expression selects one exception at runtime instead of catching both.

```py
try:
    1 / 0
# snapshot: binary-op-exception
except ZeroDivisionError or ValueError as e:  # [binary-op-exception]
    pass
```

```snapshot
error[PLW0711]: Exception to catch is the result of a binary `or` operation
 --> src/mdtest_snippet.py:4:8
  |
4 | except ZeroDivisionError or ValueError as e:  # [binary-op-exception]
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

An `and` expression has the same problem, with a distinct diagnostic message.

```py
try:
    raise ValueError
# snapshot: binary-op-exception
except ZeroDivisionError and ValueError as e:  # [binary-op-exception]
    print(e)
```

```snapshot
error[PLW0711]: Exception to catch is the result of a binary `and` operation
 --> src/mdtest_snippet.py:9:8
  |
9 | except ZeroDivisionError and ValueError as e:  # [binary-op-exception]
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

A tuple is the supported way to catch multiple exceptions.

```py
try:
    pass
except (ValueError, Exception, IOError):
    pass
```
