# `call-datetime-utcfromtimestamp` (`DTZ004`)

```toml
target-version = "py315"
lint.select = ["DTZ004"]
```

## Constructing a naive UTC datetime from a timestamp

`utcfromtimestamp()` returns a naive datetime. The diagnostic recommends `fromtimestamp` with an
explicit `tz` argument instead.

Both module-qualified and directly imported calls are reported.

```py
import datetime

datetime.datetime.utcfromtimestamp(1234)  # snapshot: call-datetime-utcfromtimestamp
```

```snapshot
error[DTZ004]: `datetime.datetime.utcfromtimestamp()` used
 --> src/mdtest_snippet.py:3:1
  |
3 | datetime.datetime.utcfromtimestamp(1234)  # snapshot: call-datetime-utcfromtimestamp
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `datetime.datetime.fromtimestamp(ts, tz=...)` instead
```

```py
from datetime import datetime

datetime.utcfromtimestamp(1234)  # snapshot: call-datetime-utcfromtimestamp
```

```snapshot
error[DTZ004]: `datetime.datetime.utcfromtimestamp()` used
 --> src/mdtest_snippet.py:6:1
  |
6 | datetime.utcfromtimestamp(1234)  # snapshot: call-datetime-utcfromtimestamp
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `datetime.datetime.fromtimestamp(ts, tz=...)` instead
```

Converting the result with `astimezone` suppresses the diagnostic.

```py
datetime.utcfromtimestamp(1234).astimezone()
```
