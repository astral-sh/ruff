# `datetime-min-max` (`DTZ901`)

```toml
lint.select = ["DTZ901"]
```

## Naive limits and permitted uses

```toml
target-version = "py315"
lint.select = ["DTZ901"]
```

Both `min` and `max` are naive datetimes. The diagnostic highlights the attribute access and
recommends replacing its timezone, including when a different field is replaced afterward.

```py
import datetime

datetime.datetime.max  # snapshot: datetime-min-max
datetime.datetime.min  # snapshot: datetime-min-max
```

```snapshot
error[DTZ901]: Use of `datetime.datetime.max` without timezone information
 --> src/mdtest_snippet.py:3:1
  |
3 | datetime.datetime.max  # snapshot: datetime-min-max
  | ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `datetime.datetime.max.replace(tzinfo=...)`


error[DTZ901]: Use of `datetime.datetime.min` without timezone information
 --> src/mdtest_snippet.py:4:1
  |
4 | datetime.datetime.min  # snapshot: datetime-min-max
  | ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `datetime.datetime.min.replace(tzinfo=...)`
```

```py
datetime.datetime.max.replace(year=...)  # snapshot: datetime-min-max
datetime.datetime.min.replace(hour=...)  # error: [datetime-min-max] "datetime.datetime.min"
```

```snapshot
error[DTZ901]: Use of `datetime.datetime.max` without timezone information
 --> src/mdtest_snippet.py:5:1
  |
5 | datetime.datetime.max.replace(year=...)  # snapshot: datetime-min-max
  | ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `datetime.datetime.max.replace(tzinfo=...)`
```

Replacing `tzinfo` with a non-`None` value or retrieving the time is accepted. The latter remains
accepted even if the `time` call has an argument.

```py
datetime.datetime.max.replace(tzinfo=...)
datetime.datetime.min.replace(tzinfo=...)
datetime.datetime.max.time()
datetime.datetime.min.time()
datetime.datetime.max.time(foo=...)
datetime.datetime.min.time(foo=...)
```

Direct imports have shorter attribute ranges but otherwise follow the same rules.

```py
from datetime import datetime

datetime.max  # snapshot: datetime-min-max
datetime.min  # snapshot: datetime-min-max
```

```snapshot
error[DTZ901]: Use of `datetime.datetime.max` without timezone information
  --> src/mdtest_snippet.py:15:1
   |
15 | datetime.max  # snapshot: datetime-min-max
   | ^^^^^^^^^^^^
help: Replace with `datetime.datetime.max.replace(tzinfo=...)`


error[DTZ901]: Use of `datetime.datetime.min` without timezone information
  --> src/mdtest_snippet.py:16:1
   |
16 | datetime.min  # snapshot: datetime-min-max
   | ^^^^^^^^^^^^
help: Replace with `datetime.datetime.min.replace(tzinfo=...)`
```

```py
datetime.max.replace(year=...)  # error: [datetime-min-max] "datetime.datetime.max"
datetime.min.replace(hour=...)  # snapshot: datetime-min-max
```

```snapshot
error[DTZ901]: Use of `datetime.datetime.min` without timezone information
  --> src/mdtest_snippet.py:18:1
   |
18 | datetime.min.replace(hour=...)  # snapshot: datetime-min-max
   | ^^^^^^^^^^^^
help: Replace with `datetime.datetime.min.replace(tzinfo=...)`
```

```py
datetime.max.replace(tzinfo=...)
datetime.min.replace(tzinfo=...)
datetime.max.time()
datetime.min.time()
datetime.max.time(foo=...)
datetime.min.time(foo=...)
```

## Replacing the timezone with None

Passing `tzinfo=None` to `replace` leaves `datetime.min` and `datetime.max` naive.

```py
from datetime import datetime

datetime.min.replace(tzinfo=None)  # error: [datetime-min-max]
datetime.max.replace(tzinfo=None)  # error: [datetime-min-max]
```

## Replacing the timezone with a timezone object

Passing a timezone object produces an aware datetime.

```py
from datetime import datetime, timezone

datetime.min.replace(tzinfo=timezone.utc)
datetime.max.replace(tzinfo=timezone.utc)
```
