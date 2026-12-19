# Subscripts

We can break inside the brackets or inside the expression being indexed.

Regression test for [#7370](https://github.com/astral-sh/ruff/issues/7370).

```py
result = (
    f(111111111111111111111111111111111111111111111111111111111111111111111111111111111)
    + 1
)[0]
```

Regression test for [#10355](https://github.com/astral-sh/ruff/issues/10355).

```py
repro(
    "some long string that takes up some space"
)[  # some long comment also taking up space
    0
]
```

```py
repro(
    "some long string that takes up some space"
)[0  # some long comment also taking up space
]

repro(
    "some long string that takes up some space"
)[0]  # some long comment also taking up space
```

```snapshot
repro("some long string that takes up some space")[
    0  # some long comment also taking up space
]

repro("some long string that takes up some space")[
    0
]  # some long comment also taking up space
```

```py
repro("some long string that takes up some space")[0]  # some long comment also taking up space

repro(
    "some long string that takes up some space"
)[  # some long comment also taking up space
0:-1
]
```

```snapshot
repro("some long string that takes up some space")[
    0
]  # some long comment also taking up space

repro(
    "some long string that takes up some space"
)[  # some long comment also taking up space
    0:-1
]
```

```py
(
    repro
)[  # some long comment also taking up space
    0
]
```

```snapshot
(repro)[  # some long comment also taking up space
    0
]
```

```py
(
    repro  # some long comment also taking up space
)[
    0
]
```

```snapshot
(
    repro  # some long comment also taking up space
)[0]
```
