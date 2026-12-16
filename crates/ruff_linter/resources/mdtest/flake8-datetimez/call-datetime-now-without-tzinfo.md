# `call-datetime-now-without-tzinfo` (`DTZ005`)

```toml
target-version = "py315"
lint.select = ["DTZ005"]
```

## Timezone arguments and conversion chains

`now` reports a missing `tz` argument even if an unrelated keyword is supplied.

```py
import datetime

datetime.datetime.now()  # snapshot: call-datetime-now-without-tzinfo
datetime.datetime.now(bad=datetime.timezone.utc)  # error: [call-datetime-now-without-tzinfo] "without a `tz` argument"
```

```snapshot
error[DTZ005]: `datetime.datetime.now()` called without a `tz` argument
 --> src/mdtest_snippet.py:3:1
  |
3 | datetime.datetime.now()  # snapshot: call-datetime-now-without-tzinfo
  | ^^^^^^^^^^^^^^^^^^^^^^^
help: Pass a `datetime.timezone` object to the `tz` parameter
```

Passing `None`, either positionally or by keyword, produces a separate message.

```py
datetime.datetime.now(None)  # snapshot: call-datetime-now-without-tzinfo
datetime.datetime.now(tz=None)  # error: [call-datetime-now-without-tzinfo] "`tz=None`"
```

```snapshot
error[DTZ005]: `tz=None` passed to `datetime.datetime.now()`
 --> src/mdtest_snippet.py:5:1
  |
5 | datetime.datetime.now(None)  # snapshot: call-datetime-now-without-tzinfo
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Pass a `datetime.timezone` object to the `tz` parameter
```

The directly imported form is also checked. Accessing or calling its `astimezone` method suppresses
the diagnostic.

```py
from datetime import datetime

datetime.now()  # snapshot: call-datetime-now-without-tzinfo
```

```snapshot
error[DTZ005]: `datetime.datetime.now()` called without a `tz` argument
 --> src/mdtest_snippet.py:9:1
  |
9 | datetime.now()  # snapshot: call-datetime-now-without-tzinfo
  | ^^^^^^^^^^^^^^
help: Pass a `datetime.timezone` object to the `tz` parameter
```

```py
datetime.now().astimezone()
datetime.now().astimezone
```

When a `replace` appears in the conversion chain, it must be called. Accessing the method,
subscripting it, or calling the datetime itself breaks that chain.
See [#15998](https://github.com/astral-sh/ruff/issues/15998).

```py
datetime.now().replace.astimezone()  # snapshot: call-datetime-now-without-tzinfo
datetime.now().replace[0].astimezone()  # snapshot: call-datetime-now-without-tzinfo
datetime.now()().astimezone()  # snapshot: call-datetime-now-without-tzinfo
```

```snapshot
error[DTZ005]: `datetime.datetime.now()` called without a `tz` argument
  --> src/mdtest_snippet.py:12:1
   |
12 | datetime.now().replace.astimezone()  # snapshot: call-datetime-now-without-tzinfo
   | ^^^^^^^^^^^^^^
help: Pass a `datetime.timezone` object to the `tz` parameter


error[DTZ005]: `datetime.datetime.now()` called without a `tz` argument
  --> src/mdtest_snippet.py:13:1
   |
13 | datetime.now().replace[0].astimezone()  # snapshot: call-datetime-now-without-tzinfo
   | ^^^^^^^^^^^^^^
help: Pass a `datetime.timezone` object to the `tz` parameter


error[DTZ005]: `datetime.datetime.now()` called without a `tz` argument
  --> src/mdtest_snippet.py:14:1
   |
14 | datetime.now()().astimezone()  # snapshot: call-datetime-now-without-tzinfo
   | ^^^^^^^^^^^^^^
help: Pass a `datetime.timezone` object to the `tz` parameter
```

A `now` call nested inside an argument is not converted by the outer call's chain. The diagnostic
highlights only the nested call.

```py
datetime.now().replace(datetime.now()).astimezone()  # snapshot: call-datetime-now-without-tzinfo
foo.replace(datetime.now().replace).astimezone()  # snapshot: call-datetime-now-without-tzinfo
```

```snapshot
error[DTZ005]: `datetime.datetime.now()` called without a `tz` argument
  --> src/mdtest_snippet.py:15:24
   |
15 | datetime.now().replace(datetime.now()).astimezone()  # snapshot: call-datetime-now-without-tzinfo
   |                        ^^^^^^^^^^^^^^
help: Pass a `datetime.timezone` object to the `tz` parameter


error[DTZ005]: `datetime.datetime.now()` called without a `tz` argument
  --> src/mdtest_snippet.py:16:13
   |
16 | foo.replace(datetime.now().replace).astimezone()  # snapshot: call-datetime-now-without-tzinfo
   |             ^^^^^^^^^^^^^^
help: Pass a `datetime.timezone` object to the `tz` parameter
```

Actual `replace` chains followed by an `astimezone` method access or call are accepted.

```py
datetime.now().replace(microsecond=0).astimezone()
datetime.now().replace(0).astimezone()
datetime.now().replace(0).astimezone
datetime.now().replace(0).replace(1).astimezone
```
