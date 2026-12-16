# `call-datetime-today` (`DTZ002`)

```toml
target-version = "py315"
lint.select = ["DTZ002"]
```

## Constructing a naive local datetime

`datetime.today()` produces a naive datetime. The diagnostic recommends using `now` with an explicit
`tz` argument, whether the class is accessed through the module or imported directly.

```py
import datetime

datetime.datetime.today()  # snapshot: call-datetime-today
```

```snapshot
error[DTZ002]: `datetime.datetime.today()` used
 --> src/mdtest_snippet.py:3:1
  |
3 | datetime.datetime.today()  # snapshot: call-datetime-today
  | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `datetime.datetime.now(tz=...)` instead
```

```py
from datetime import datetime

datetime.today()  # snapshot: call-datetime-today
```

```snapshot
error[DTZ002]: `datetime.datetime.today()` used
 --> src/mdtest_snippet.py:6:1
  |
6 | datetime.today()  # snapshot: call-datetime-today
  | ^^^^^^^^^^^^^^^^
help: Use `datetime.datetime.now(tz=...)` instead
```

Converting the result to an aware datetime with `astimezone` suppresses the diagnostic.

```py
datetime.today().astimezone()
```
