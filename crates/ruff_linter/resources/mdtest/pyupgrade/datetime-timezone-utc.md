# `datetime-timezone-utc` (`UP017`)

```toml
target-version = "py311"
lint.select = ["UP017"]
```

## UTC timezone aliases

Python 3.11 provides `datetime.UTC` as an alias for `datetime.timezone.utc`. Other timezone
constructions are unaffected.

```py
def func():
    import datetime

    print(datetime.timezone(-1))
```

The fix updates a directly imported `timezone` and imports `UTC`.

```py
def func():
    from datetime import timezone

    # snapshot: datetime-timezone-utc
    print(timezone.utc)
```

```snapshot
error[UP017]: Use `datetime.UTC` alias
 --> src/mdtest_snippet.py:9:11
  |
9 |     print(timezone.utc)
  |           ^^^^^^^^^^^^
help: Convert to `datetime.UTC` alias
   |
1  + from datetime import UTC
2  | def func():
--------------------------------------------------------------------------------
9  |     # snapshot: datetime-timezone-utc
   -     print(timezone.utc)
10 +     print(UTC)
11 | def func():
   |
```

An alias for the imported `timezone` is resolved too.

```py
def func():
    from datetime import timezone as tz

    # snapshot: datetime-timezone-utc
    print(tz.utc)
```

```snapshot
error[UP017]: Use `datetime.UTC` alias
  --> src/mdtest_snippet.py:14:11
   |
14 |     print(tz.utc)
   |           ^^^^^^
help: Convert to `datetime.UTC` alias
   |
1  + from datetime import UTC
2  | def func():
--------------------------------------------------------------------------------
14 |     # snapshot: datetime-timezone-utc
   -     print(tz.utc)
15 +     print(UTC)
16 | def func():
   |
```

A module-qualified access becomes `datetime.UTC`.

```py
def func():
    import datetime

    # snapshot: datetime-timezone-utc
    print(datetime.timezone.utc)
```

```snapshot
error[UP017]: Use `datetime.UTC` alias
  --> src/mdtest_snippet.py:19:11
   |
19 |     print(datetime.timezone.utc)
   |           ^^^^^^^^^^^^^^^^^^^^^
help: Convert to `datetime.UTC` alias
   |
18 |     # snapshot: datetime-timezone-utc
   -     print(datetime.timezone.utc)
19 +     print(datetime.UTC)
20 | def func():
   |
```

The module alias remains in the replacement.

```py
def func():
    import datetime as dt

    # snapshot: datetime-timezone-utc
    print(dt.timezone.utc)
```

```snapshot
error[UP017]: Use `datetime.UTC` alias
  --> src/mdtest_snippet.py:24:11
   |
24 |     print(dt.timezone.utc)
   |           ^^^^^^^^^^^^^^^
help: Convert to `datetime.UTC` alias
   |
23 |     # snapshot: datetime-timezone-utc
   -     print(dt.timezone.utc)
24 +     print(dt.UTC)
25 | def func():
   |
```

An access containing a comment has an unsafe fix because the rewrite removes that comment.

<!-- fmt:off -->

```py
def func():
    import datetime

    print((
        # snapshot: datetime-timezone-utc
        datetime
        .timezone  # text
        .utc
    ))


```

```snapshot
error[UP017]: Use `datetime.UTC` alias
  --> src/mdtest_snippet.py:30:9
   |
30 | /         datetime
31 | |         .timezone  # text
32 | |         .utc
   | |____________^
help: Convert to `datetime.UTC` alias
   |
29 |         # snapshot: datetime-timezone-utc
   -         datetime
   -         .timezone  # text
   -         .utc
30 +         datetime.UTC
31 |     ))
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
