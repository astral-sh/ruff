# `call-date-fromtimestamp` (`DTZ012`)

```toml
target-version = "py315"
lint.select = ["DTZ012"]
```

## Constructing a date from a timestamp

`date.fromtimestamp()` uses the local timezone implicitly. The diagnostic recommends taking the date
from a datetime constructed with an explicit timezone instead.

Both module-qualified and directly imported calls are reported.

```py
import datetime

datetime.date.fromtimestamp(1234)  # snapshot: call-date-fromtimestamp
```

```snapshot
error[DTZ012]: `datetime.date.fromtimestamp()` used
 --> src/mdtest_snippet.py:3:1
  |
3 | datetime.date.fromtimestamp(1234)  # snapshot: call-date-fromtimestamp
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `datetime.datetime.fromtimestamp(ts, tz=...).date()` instead
```

```py
from datetime import date

date.fromtimestamp(1234)  # snapshot: call-date-fromtimestamp
```

```snapshot
error[DTZ012]: `datetime.date.fromtimestamp()` used
 --> src/mdtest_snippet.py:6:1
  |
6 | date.fromtimestamp(1234)  # snapshot: call-date-fromtimestamp
  | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `datetime.datetime.fromtimestamp(ts, tz=...).date()` instead
```
