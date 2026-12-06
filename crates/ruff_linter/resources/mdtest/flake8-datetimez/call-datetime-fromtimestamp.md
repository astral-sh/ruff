# `call-datetime-fromtimestamp` (`DTZ006`)

```toml
target-version = "py315"
lint.select = ["DTZ006"]
```

## Constructing a datetime from a timestamp

`fromtimestamp` needs an explicit timezone. An unrelated keyword does not count as `tz`.

```py
import datetime

datetime.datetime.fromtimestamp(1234)  # snapshot: call-datetime-fromtimestamp
datetime.datetime.fromtimestamp(1234, bad=datetime.timezone.utc)  # error: [call-datetime-fromtimestamp] "without a `tz` argument"
```

```snapshot
error[DTZ006]: `datetime.datetime.fromtimestamp()` called without a `tz` argument
 --> src/mdtest_snippet.py:3:1
  |
3 | datetime.datetime.fromtimestamp(1234)  # snapshot: call-datetime-fromtimestamp
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Pass a `datetime.timezone` object to the `tz` parameter
```

An explicit `None` timezone, positional or by keyword, has a different diagnostic message.

```py
datetime.datetime.fromtimestamp(1234, None)  # snapshot: call-datetime-fromtimestamp
datetime.datetime.fromtimestamp(1234, tz=None)  # error: [call-datetime-fromtimestamp] "`tz=None`"
```

```snapshot
error[DTZ006]: `tz=None` passed to `datetime.datetime.fromtimestamp()`
 --> src/mdtest_snippet.py:5:1
  |
5 | datetime.datetime.fromtimestamp(1234, None)  # snapshot: call-datetime-fromtimestamp
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Pass a `datetime.timezone` object to the `tz` parameter
```

The directly imported form is also reported unless the result is converted with `astimezone`.

```py
from datetime import datetime

datetime.fromtimestamp(1234)  # snapshot: call-datetime-fromtimestamp
```

```snapshot
error[DTZ006]: `datetime.datetime.fromtimestamp()` called without a `tz` argument
 --> src/mdtest_snippet.py:9:1
  |
9 | datetime.fromtimestamp(1234)  # snapshot: call-datetime-fromtimestamp
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Pass a `datetime.timezone` object to the `tz` parameter
```

```py
datetime.fromtimestamp(1234).astimezone()
```
