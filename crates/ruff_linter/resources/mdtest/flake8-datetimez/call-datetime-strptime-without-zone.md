# `call-datetime-strptime-without-zone` (`DTZ007`)

```toml
lint.select = ["DTZ007"]
```

## Formats and timezone conversion

```toml
target-version = "py315"
lint.select = ["DTZ007"]
```

A format with `%Z` does not provide the UTC offset required for an aware datetime. Formats without
an offset are reported as well.

```py
import datetime

datetime.datetime.strptime("something", "%H:%M:%S%Z")  # snapshot: call-datetime-strptime-without-zone
datetime.datetime.strptime("something", "something")  # error: 1 [call-datetime-strptime-without-zone] "Naive datetime constructed using `datetime.datetime.strptime()` without %z"
```

```snapshot
error[DTZ007]: Naive datetime constructed using `datetime.datetime.strptime()` without %z
 --> src/mdtest_snippet.py:3:1
  |
3 | datetime.datetime.strptime("something", "%H:%M:%S%Z")  # snapshot: call-datetime-strptime-without-zone
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Call `.replace(tzinfo=<timezone>)` or `.astimezone()` to convert to an aware datetime
```

Replacing a field other than `tzinfo` leaves the parsed datetime naive. Passing `tzinfo=None`
produces a distinct diagnostic and help text; in either case, the highlighted expression is the
`strptime` call.

```py
datetime.datetime.strptime("something", "something").replace(hour=1)  # snapshot: call-datetime-strptime-without-zone
```

```snapshot
error[DTZ007]: Naive datetime constructed using `datetime.datetime.strptime()` without %z
 --> src/mdtest_snippet.py:5:1
  |
5 | datetime.datetime.strptime("something", "something").replace(hour=1)  # snapshot: call-datetime-strptime-without-zone
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Call `.replace(tzinfo=<timezone>)` or `.astimezone()` to convert to an aware datetime
```

```py
datetime.datetime.strptime("something", "something").replace(tzinfo=None)  # snapshot: call-datetime-strptime-without-zone
```

```snapshot
error[DTZ007]: `datetime.datetime.strptime(...).replace(tz=None)` used
 --> src/mdtest_snippet.py:6:1
  |
6 | datetime.datetime.strptime("something", "something").replace(tzinfo=None)  # snapshot: call-datetime-strptime-without-zone
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Pass a `datetime.timezone` object to the `tzinfo` parameter
```

Providing a timezone, converting with `astimezone`, or including `%z` in the format avoids the
diagnostic. The conversion also works when the format is not statically known.

```py
datetime.datetime.strptime("something", "something").replace(
    tzinfo=datetime.timezone.utc
)
datetime.datetime.strptime("something", "something").astimezone()
datetime.datetime.strptime("something", "%H:%M:%S%z")
datetime.datetime.strptime("something", something).astimezone()
datetime.datetime.strptime("something", something).replace(tzinfo=datetime.timezone.utc)
```

The directly imported form is checked as well. `%z` in an f-string literal part or an implicitly
concatenated string is recognized.

```py
from datetime import datetime

datetime.strptime("something", "something")  # snapshot: call-datetime-strptime-without-zone
```

```snapshot
error[DTZ007]: Naive datetime constructed using `datetime.datetime.strptime()` without %z
  --> src/mdtest_snippet.py:16:1
   |
16 | datetime.strptime("something", "something")  # snapshot: call-datetime-strptime-without-zone
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Call `.replace(tzinfo=<timezone>)` or `.astimezone()` to convert to an aware datetime
```

```py
datetime.strptime("something", f"%Y-%m-%dT%H:%M:%S{('.%f' if millis else '')}%z")
datetime.strptime("something", f"%Y-%m-%d %H:%M:%S%z")
datetime.strptime("something", f"%Y-%m-%dT%H:%M:%S{('.%f' if millis else '')}" "%z")
```

## Replacing fields before converting the timezone

Calling `astimezone` produces an aware datetime even when one or more `replace` calls precede it.

```py
from datetime import datetime, timezone

datetime.strptime("2026", "%Y").replace(microsecond=0).astimezone()
datetime.strptime("2026", "%Y").replace(hour=12).replace(minute=30).astimezone(timezone.utc)
datetime.strptime("2026", "%Y").replace(tzinfo=None).astimezone()
```

## Replacements that leave a naive datetime

A replacement without a timezone conversion still produces a naive datetime.

```py
from datetime import datetime

datetime.strptime("2026", "%Y").replace(microsecond=0)  # error: [call-datetime-strptime-without-zone]
datetime.strptime("2026", "%Y").replace(tzinfo=None)  # error: [call-datetime-strptime-without-zone]
```

## Passing a method to another call

Passing the `replace` method to another object's method does not convert the parsed datetime.

```py
from datetime import datetime

def convert(converter):
    converter.replace(datetime.strptime("2026", "%Y").replace).astimezone()  # error: [call-datetime-strptime-without-zone]
```
