# `call-datetime-without-tzinfo` (`DTZ001`)

```toml
target-version = "py315"
lint.select = ["DTZ001"]
```

## Constructing a naive datetime

The constructor reports an omitted `tzinfo` argument separately from an explicit `None` value.

```py
import datetime

datetime.datetime(2000, 1, 1, 0, 0, 0)  # snapshot: call-datetime-without-tzinfo
```

```snapshot
error[DTZ001]: `datetime.datetime()` called without a `tzinfo` argument
 --> src/mdtest_snippet.py:3:1
  |
3 | datetime.datetime(2000, 1, 1, 0, 0, 0)  # snapshot: call-datetime-without-tzinfo
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Pass a `datetime.timezone` object to the `tzinfo` parameter
```

```py
datetime.datetime(2000, 1, 1, 0, 0, 0, 0, None)  # snapshot: call-datetime-without-tzinfo
```

```snapshot
error[DTZ001]: `tzinfo=None` passed to `datetime.datetime()`
 --> src/mdtest_snippet.py:4:1
  |
4 | datetime.datetime(2000, 1, 1, 0, 0, 0, 0, None)  # snapshot: call-datetime-without-tzinfo
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Pass a `datetime.timezone` object to the `tzinfo` parameter
```

A timezone object avoids the diagnostic. An unrelated keyword does not provide a timezone, and
passing `tzinfo=None` by keyword is still reported.

```py
datetime.datetime(2000, 1, 1, 0, 0, 0, 0, datetime.timezone.utc)
datetime.datetime(2000, 1, 1, fold=1)  # error: [call-datetime-without-tzinfo] "without a `tzinfo` argument"
datetime.datetime(2000, 1, 1, tzinfo=None)  # error: [call-datetime-without-tzinfo] "`tzinfo=None`"
```

The same check applies to a directly imported constructor. Following the call with `astimezone`
converts the result and suppresses the diagnostic.

```py
from datetime import datetime

datetime(2000, 1, 1, 0, 0, 0)  # snapshot: call-datetime-without-tzinfo
```

```snapshot
error[DTZ001]: `datetime.datetime()` called without a `tzinfo` argument
  --> src/mdtest_snippet.py:10:1
   |
10 | datetime(2000, 1, 1, 0, 0, 0)  # snapshot: call-datetime-without-tzinfo
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Pass a `datetime.timezone` object to the `tzinfo` parameter
```

```py
datetime(2000, 1, 1, 0, 0, 0).astimezone()
```
