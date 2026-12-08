# `call-datetime-utcnow` (`DTZ003`)

```toml
target-version = "py315"
lint.select = ["DTZ003"]
```

## Constructing a naive UTC datetime

`utcnow()` returns a naive datetime even though its value represents UTC. Use `now` with an explicit
`tz` argument instead.

Both module-qualified and directly imported calls are reported.

```py
import datetime

datetime.datetime.utcnow()  # snapshot: call-datetime-utcnow
```

```snapshot
error[DTZ003]: `datetime.datetime.utcnow()` used
 --> src/mdtest_snippet.py:3:1
  |
3 | datetime.datetime.utcnow()  # snapshot: call-datetime-utcnow
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `datetime.datetime.now(tz=...)` instead
```

```py
from datetime import datetime

datetime.utcnow()  # snapshot: call-datetime-utcnow
```

```snapshot
error[DTZ003]: `datetime.datetime.utcnow()` used
 --> src/mdtest_snippet.py:6:1
  |
6 | datetime.utcnow()  # snapshot: call-datetime-utcnow
  | ^^^^^^^^^^^^^^^^^
help: Use `datetime.datetime.now(tz=...)` instead
```

Converting the result with `astimezone` suppresses the diagnostic.

```py
datetime.utcnow().astimezone()
```
