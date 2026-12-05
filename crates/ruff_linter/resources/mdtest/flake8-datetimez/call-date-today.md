# `call-date-today` (`DTZ011`)

```toml
target-version = "py315"
lint.select = ["DTZ011"]
```

## Constructing a date from the local clock

`date.today()` uses the local date without an explicit timezone. The diagnostic recommends taking
the date from a timezone-aware datetime instead.

Both module-qualified and directly imported calls are reported.

```py
import datetime

datetime.date.today()  # snapshot: call-date-today
```

```snapshot
error[DTZ011]: `datetime.date.today()` used
 --> src/mdtest_snippet.py:3:1
  |
3 | datetime.date.today()  # snapshot: call-date-today
  | ^^^^^^^^^^^^^^^^^^^^^
help: Use `datetime.datetime.now(tz=...).date()` instead
```

```py
from datetime import date

date.today()  # snapshot: call-date-today
```

```snapshot
error[DTZ011]: `datetime.date.today()` used
 --> src/mdtest_snippet.py:6:1
  |
6 | date.today()  # snapshot: call-date-today
  | ^^^^^^^^^^^^
help: Use `datetime.datetime.now(tz=...).date()` instead
```
