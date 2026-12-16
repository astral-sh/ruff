# `unnecessary-spread` (`PIE800`) fix whitespace

```toml
target-version = "py315"
lint.select = ["PIE800"]
```

<!-- fmt:off -->

## Preserving comments around a spread

Unpacking a literal dictionary can be simplified without discarding the surrounding comments. The deleted spread leaves its indentation on the first line.

```py
{ # PIE800
    "a": "b",
    # Preserve
    # snapshot: unnecessary-spread
    **{
        # all
        "bar": 10,  # the
        # comments
    },
}
```

```snapshot
error[PIE800]: Unnecessary spread `**`
 --> src/mdtest_snippet.py:5:7
  |
5 |       **{
  |  _______^
6 | |         # all
7 | |         "bar": 10,  # the
8 | |         # comments
9 | |     },
  | |_____^
help: Remove unnecessary dict
   |
4  |     # snapshot: unnecessary-spread
   -     **{
5  +     
6  |         # all
   -         "bar": 10,  # the
7  +         "bar": 10  # the
8  |         # comments
   -     },
9  +     ,
10 | }
   |
```

## A conditional dictionary value

A conditional expression containing another dictionary remains intact ([#15366](https://github.com/astral-sh/ruff/issues/15366)).

```py
{
    "data": [],
    # snapshot: unnecessary-spread
    **({"count": 1 if include_count else {}}),
}
```

```snapshot
error[PIE800]: Unnecessary spread `**`
 --> src/mdtest_snippet.py:4:8
  |
4 |     **({"count": 1 if include_count else {}}),
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary dict
  |
3 |     # snapshot: unnecessary-spread
  -     **({"count": 1 if include_count else {}}),
4 +     "count": 1 if include_count else {},
5 | }
  |
```

## Empty spreads

Empty spreads can appear at the end of a dictionary or before another item, with optional parentheses or comments ([#15997](https://github.com/astral-sh/ruff/issues/15997)).

```py
# snapshot: unnecessary-spread
{"a": [], **{},}
```

```snapshot
error[PIE800]: Unnecessary spread `**`
 --> src/mdtest_snippet.py:2:13
  |
2 | {"a": [], **{},}
  |             ^^
help: Remove unnecessary dict
  |
1 | # snapshot: unnecessary-spread
  - {"a": [], **{},}
2 + {"a": [], }
3 | # snapshot: unnecessary-spread
  |
```

```py
# snapshot: unnecessary-spread
{"a": [], **({}),}
```

```snapshot
error[PIE800]: Unnecessary spread `**`
 --> src/mdtest_snippet.py:4:14
  |
4 | {"a": [], **({}),}
  |              ^^
help: Remove unnecessary dict
  |
3 | # snapshot: unnecessary-spread
  - {"a": [], **({}),}
4 + {"a": [], }
5 | # snapshot: unnecessary-spread
  |
```

```py
# snapshot: unnecessary-spread
{"a": [], **{}, 6: 3}
```

```snapshot
error[PIE800]: Unnecessary spread `**`
 --> src/mdtest_snippet.py:6:13
  |
6 | {"a": [], **{}, 6: 3}
  |             ^^
help: Remove unnecessary dict
  |
5 | # snapshot: unnecessary-spread
  - {"a": [], **{}, 6: 3}
6 + {"a": [],  6: 3}
7 | # snapshot: unnecessary-spread
  |
```

```py
# snapshot: unnecessary-spread
{"a": [], **({}), 6: 3}
```

```snapshot
error[PIE800]: Unnecessary spread `**`
 --> src/mdtest_snippet.py:8:14
  |
8 | {"a": [], **({}), 6: 3}
  |              ^^
help: Remove unnecessary dict
  |
7 | # snapshot: unnecessary-spread
  - {"a": [], **({}), 6: 3}
8 + {"a": [],  6: 3}
9 | # snapshot: unnecessary-spread
  |
```

```py
# snapshot: unnecessary-spread
{"a": [], **{
    # Comment
}, 6: 3}
```

```snapshot
error[PIE800]: Unnecessary spread `**`
  --> src/mdtest_snippet.py:10:13
   |
10 |   {"a": [], **{
   |  _____________^
11 | |     # Comment
12 | | }, 6: 3}
   | |_^
help: Remove unnecessary dict
   |
9  | # snapshot: unnecessary-spread
   - {"a": [], **{
10 + {"a": [], 
11 |     # Comment
   - }, 6: 3}
12 +  6: 3}
13 | # snapshot: unnecessary-spread
   |
```

```py
# snapshot: unnecessary-spread
{"a": [], **({
    # Comment
}), 6: 3}
```

```snapshot
error[PIE800]: Unnecessary spread `**`
  --> src/mdtest_snippet.py:14:14
   |
14 |   {"a": [], **({
   |  ______________^
15 | |     # Comment
16 | | }), 6: 3}
   | |_^
help: Remove unnecessary dict
   |
13 | # snapshot: unnecessary-spread
   - {"a": [], **({
14 + {"a": [], 
15 |     # Comment
   - }), 6: 3}
16 +  6: 3}
   |
```

## Accepted dictionaries

Dynamic spreads, nested dictionaries, and keyword expansions with nonliteral keys are accepted.

```py
{**foo,    "bar": True  }  # OK

{"foo": 1, "buzz": {"bar": 1}}  # OK

{**foo,    "bar": True  }  # OK

Table.objects.filter(inst=inst, **{f"foo__{bar}__exists": True})  # OK

buzz = {**foo, "bar": { 1: 2 }}  # OK
```
