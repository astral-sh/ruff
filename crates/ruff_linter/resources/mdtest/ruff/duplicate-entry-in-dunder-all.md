# `duplicate-entry-in-dunder-all` (`RUF068`)

```toml
target-version = "py315"
lint.select = ["RUF068"]
```

## Duplicate export names

Distinct string entries are accepted in list and tuple assignments, augmented assignments, and `extend` calls. Ruff also detects a repeated string when other entries are not strings.

```py
import typing


class A: ...


class B: ...


__all__ = "A" + "B"
__all__: list[str] = ["A", "B"]
__all__: typing.Any = ("A", "B")
__all__ = ["A", "B"]
# snapshot: duplicate-entry-in-dunder-all
__all__ = [A, "B", "B"]
__all__ += ["A", "B"]
__all__.extend(["A", "B"])
```

```snapshot
error[RUF068]: `__all__` contains duplicate entries
  --> src/mdtest_snippet.py:15:20
   |
15 | __all__ = [A, "B", "B"]
   |               ---  ^^^ `B` duplicated here
   |               |
   |               previous occurrence of `B` here
help: Remove duplicate entries from `__all__`
   |
14 | # snapshot: duplicate-entry-in-dunder-all
   - __all__ = [A, "B", "B"]
15 + __all__ = [A, "B"]
16 | __all__ += ["A", "B"]
   |
```

Repeated strings are removed from annotated and ordinary assignments. Each repeated entry is reported separately.

```py
# snapshot: duplicate-entry-in-dunder-all
__all__: list[str] = ["A", "B", "A"]
# snapshot: duplicate-entry-in-dunder-all
__all__: typing.Any = ("A", "B", "B")
# snapshot: duplicate-entry-in-dunder-all
__all__ = ["A", "B", "A"]
# snapshot: duplicate-entry-in-dunder-all
# snapshot: duplicate-entry-in-dunder-all
__all__ = ["A", "A", "B", "B"]
```

```snapshot
error[RUF068]: `__all__` contains duplicate entries
  --> src/mdtest_snippet.py:19:33
   |
19 | __all__: list[str] = ["A", "B", "A"]
   |                       ---       ^^^ `A` duplicated here
   |                       |
   |                       previous occurrence of `A` here
help: Remove duplicate entries from `__all__`
   |
18 | # snapshot: duplicate-entry-in-dunder-all
   - __all__: list[str] = ["A", "B", "A"]
19 + __all__: list[str] = ["A", "B"]
20 | # snapshot: duplicate-entry-in-dunder-all
   |


error[RUF068]: `__all__` contains duplicate entries
  --> src/mdtest_snippet.py:21:34
   |
21 | __all__: typing.Any = ("A", "B", "B")
   |                             ---  ^^^ `B` duplicated here
   |                             |
   |                             previous occurrence of `B` here
help: Remove duplicate entries from `__all__`
   |
20 | # snapshot: duplicate-entry-in-dunder-all
   - __all__: typing.Any = ("A", "B", "B")
21 + __all__: typing.Any = ("A", "B")
22 | # snapshot: duplicate-entry-in-dunder-all
   |


error[RUF068]: `__all__` contains duplicate entries
  --> src/mdtest_snippet.py:23:22
   |
23 | __all__ = ["A", "B", "A"]
   |            ---       ^^^ `A` duplicated here
   |            |
   |            previous occurrence of `A` here
help: Remove duplicate entries from `__all__`
   |
22 | # snapshot: duplicate-entry-in-dunder-all
   - __all__ = ["A", "B", "A"]
23 + __all__ = ["A", "B"]
24 | # snapshot: duplicate-entry-in-dunder-all
   |


error[RUF068]: `__all__` contains duplicate entries
  --> src/mdtest_snippet.py:26:17
   |
26 | __all__ = ["A", "A", "B", "B"]
   |            ---  ^^^ `A` duplicated here
   |            |
   |            previous occurrence of `A` here
help: Remove duplicate entries from `__all__`
   |
25 | # snapshot: duplicate-entry-in-dunder-all
   - __all__ = ["A", "A", "B", "B"]
26 + __all__ = ["A", "B", "B"]
27 | # snapshot: duplicate-entry-in-dunder-all
   |


error[RUF068]: `__all__` contains duplicate entries
  --> src/mdtest_snippet.py:26:27
   |
26 | __all__ = ["A", "A", "B", "B"]
   |                      ---  ^^^ `B` duplicated here
   |                      |
   |                      previous occurrence of `B` here
help: Remove duplicate entries from `__all__`
   |
25 | # snapshot: duplicate-entry-in-dunder-all
   - __all__ = ["A", "A", "B", "B"]
26 + __all__ = ["A", "A", "B"]
27 | # snapshot: duplicate-entry-in-dunder-all
   |
```

The same check applies to extensions and parenthesized entries.

```py
# snapshot: duplicate-entry-in-dunder-all
__all__ += ["B", "B"]
# snapshot: duplicate-entry-in-dunder-all
__all__.extend(["B", "B"])
# snapshot: duplicate-entry-in-dunder-all
__all__ = ["A", ("B"), ("B")]
```

```snapshot
error[RUF068]: `__all__` contains duplicate entries
  --> src/mdtest_snippet.py:28:18
   |
28 | __all__ += ["B", "B"]
   |             ---  ^^^ `B` duplicated here
   |             |
   |             previous occurrence of `B` here
help: Remove duplicate entries from `__all__`
   |
27 | # snapshot: duplicate-entry-in-dunder-all
   - __all__ += ["B", "B"]
28 + __all__ += ["B"]
29 | # snapshot: duplicate-entry-in-dunder-all
   |


error[RUF068]: `__all__` contains duplicate entries
  --> src/mdtest_snippet.py:30:22
   |
30 | __all__.extend(["B", "B"])
   |                 ---  ^^^ `B` duplicated here
   |                 |
   |                 previous occurrence of `B` here
help: Remove duplicate entries from `__all__`
   |
29 | # snapshot: duplicate-entry-in-dunder-all
   - __all__.extend(["B", "B"])
30 + __all__.extend(["B"])
31 | # snapshot: duplicate-entry-in-dunder-all
   |


error[RUF068]: `__all__` contains duplicate entries
  --> src/mdtest_snippet.py:32:25
   |
32 | __all__ = ["A", ("B"), ("B")]
   |                  ---    ^^^ `B` duplicated here
   |                  |
   |                  previous occurrence of `B` here
help: Remove duplicate entries from `__all__`
   |
31 | # snapshot: duplicate-entry-in-dunder-all
   - __all__ = ["A", ("B"), ("B")]
32 + __all__ = ["A", ("B")]
   |
```

## Multiline duplicates and attached comments

The diagnostic points to the duplicate and its previous occurrence. Removing an ordinary duplicate is safe, including for the final entry.

<!-- fmt:off -->

```py
__all__ = [
    "A",
    # snapshot: duplicate-entry-in-dunder-all
    "A",
    "B",
    "B"  # snapshot: duplicate-entry-in-dunder-all
]
```

```snapshot
error[RUF068]: `__all__` contains duplicate entries
 --> src/mdtest_snippet.py:4:5
  |
2 |     "A",
  |     --- previous occurrence of `A` here
3 |     # snapshot: duplicate-entry-in-dunder-all
4 |     "A",
  |     ^^^ `A` duplicated here
help: Remove duplicate entries from `__all__`
  |
3 |     # snapshot: duplicate-entry-in-dunder-all
  -     "A",
4 |     "B",
  |


error[RUF068]: `__all__` contains duplicate entries
 --> src/mdtest_snippet.py:6:5
  |
5 |     "B",
  |     --- previous occurrence of `B` here
6 |     "B"  # snapshot: duplicate-entry-in-dunder-all
  |     ^^^ `B` duplicated here
help: Remove duplicate entries from `__all__`
  |
4 |     "A",
  -     "B",
5 |     "B"  # snapshot: duplicate-entry-in-dunder-all
  |
```

<!-- fmt:on -->

A comment associated with the removed entry makes the fix unsafe.

```py
__all__ = [
    "A",
    # error: [duplicate-entry-in-dunder-all]
    "A",
    "B",
    # Comment
    "B",  # snapshot: duplicate-entry-in-dunder-all # 2
    # 3
]
```

```snapshot
error[RUF068]: `__all__` contains duplicate entries
  --> src/mdtest_snippet.py:14:5
   |
12 |     "B",
   |     --- previous occurrence of `B` here
13 |     # Comment
14 |     "B",  # snapshot: duplicate-entry-in-dunder-all # 2
   |     ^^^ `B` duplicated here
help: Remove duplicate entries from `__all__`
   |
11 |     "A",
   -     "B",
   -     # Comment
12 |     "B",  # snapshot: duplicate-entry-in-dunder-all # 2
   |
note: This is an unsafe fix and may change runtime behavior
```

## Tuple duplicates

When removing one entry from a tuple of two entries without a trailing comma, the fix adds a trailing comma so the remaining entry is still a tuple rather than a parenthesized expression.

```py
# snapshot: duplicate-entry-in-dunder-all
# snapshot: duplicate-entry-in-dunder-all
__all__ = ("A", "A", "A")
# snapshot: duplicate-entry-in-dunder-all
__all__ = ("A", "A",)
# snapshot: duplicate-entry-in-dunder-all
__all__ = ("A", "A")
# snapshot: duplicate-entry-in-dunder-all
__all__ = "A", "A",
# snapshot: duplicate-entry-in-dunder-all
__all__ = "A", "A"
__all__ = (
    "A",
    # snapshot: duplicate-entry-in-dunder-all
    "A",
)
__all__ = (
    "A",
    # snapshot: duplicate-entry-in-dunder-all
    "A"
)
__all__ = (
    "A",
    # snapshot: duplicate-entry-in-dunder-all
    "A"  # unsafe
)
# snapshot: duplicate-entry-in-dunder-all
__all__ = ("A", ("A"),)
# snapshot: duplicate-entry-in-dunder-all
__all__ = ("A", ("A"))
```

```snapshot
error[RUF068]: `__all__` contains duplicate entries
 --> src/mdtest_snippet.py:3:17
  |
3 | __all__ = ("A", "A", "A")
  |            ---  ^^^ `A` duplicated here
  |            |
  |            previous occurrence of `A` here
help: Remove duplicate entries from `__all__`
  |
2 | # snapshot: duplicate-entry-in-dunder-all
  - __all__ = ("A", "A", "A")
3 + __all__ = ("A", "A")
4 | # snapshot: duplicate-entry-in-dunder-all
  |


error[RUF068]: `__all__` contains duplicate entries
 --> src/mdtest_snippet.py:3:22
  |
3 | __all__ = ("A", "A", "A")
  |                 ---  ^^^ `A` duplicated here
  |                 |
  |                 previous occurrence of `A` here
help: Remove duplicate entries from `__all__`
  |
2 | # snapshot: duplicate-entry-in-dunder-all
  - __all__ = ("A", "A", "A")
3 + __all__ = ("A", "A")
4 | # snapshot: duplicate-entry-in-dunder-all
  |


error[RUF068]: `__all__` contains duplicate entries
 --> src/mdtest_snippet.py:5:17
  |
5 | __all__ = ("A", "A",)
  |            ---  ^^^ `A` duplicated here
  |            |
  |            previous occurrence of `A` here
help: Remove duplicate entries from `__all__`
  |
4 | # snapshot: duplicate-entry-in-dunder-all
  - __all__ = ("A", "A",)
5 + __all__ = ("A",)
6 | # snapshot: duplicate-entry-in-dunder-all
  |


error[RUF068]: `__all__` contains duplicate entries
 --> src/mdtest_snippet.py:7:17
  |
7 | __all__ = ("A", "A")
  |            ---  ^^^ `A` duplicated here
  |            |
  |            previous occurrence of `A` here
help: Remove duplicate entries from `__all__`
  |
6 | # snapshot: duplicate-entry-in-dunder-all
  - __all__ = ("A", "A")
7 + __all__ = ("A",)
8 | # snapshot: duplicate-entry-in-dunder-all
  |


error[RUF068]: `__all__` contains duplicate entries
 --> src/mdtest_snippet.py:9:16
  |
9 | __all__ = "A", "A",
  |           ---  ^^^ `A` duplicated here
  |           |
  |           previous occurrence of `A` here
help: Remove duplicate entries from `__all__`
   |
8  | # snapshot: duplicate-entry-in-dunder-all
   - __all__ = "A", "A",
9  + __all__ = ("A",)
10 | # snapshot: duplicate-entry-in-dunder-all
   |


error[RUF068]: `__all__` contains duplicate entries
  --> src/mdtest_snippet.py:11:16
   |
11 | __all__ = "A", "A"
   |           ---  ^^^ `A` duplicated here
   |           |
   |           previous occurrence of `A` here
help: Remove duplicate entries from `__all__`
   |
10 | # snapshot: duplicate-entry-in-dunder-all
   - __all__ = "A", "A"
11 + __all__ = ("A",)
12 | __all__ = (
   |


error[RUF068]: `__all__` contains duplicate entries
  --> src/mdtest_snippet.py:15:5
   |
13 |     "A",
   |     --- previous occurrence of `A` here
14 |     # snapshot: duplicate-entry-in-dunder-all
15 |     "A",
   |     ^^^ `A` duplicated here
help: Remove duplicate entries from `__all__`
   |
11 | __all__ = "A", "A"
   - __all__ = (
   -     "A",
   -     # snapshot: duplicate-entry-in-dunder-all
   -     "A",
   - )
12 + __all__ = ("A",)
13 | __all__ = (
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF068]: `__all__` contains duplicate entries
  --> src/mdtest_snippet.py:20:5
   |
18 |     "A",
   |     --- previous occurrence of `A` here
19 |     # snapshot: duplicate-entry-in-dunder-all
20 |     "A"
   |     ^^^ `A` duplicated here
help: Remove duplicate entries from `__all__`
   |
16 | )
   - __all__ = (
   -     "A",
   -     # snapshot: duplicate-entry-in-dunder-all
   -     "A"
   - )
17 + __all__ = ("A",)
18 | __all__ = (
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF068]: `__all__` contains duplicate entries
  --> src/mdtest_snippet.py:25:5
   |
23 |     "A",
   |     --- previous occurrence of `A` here
24 |     # snapshot: duplicate-entry-in-dunder-all
25 |     "A"  # unsafe
   |     ^^^ `A` duplicated here
help: Remove duplicate entries from `__all__`
   |
21 | )
   - __all__ = (
   -     "A",
   -     # snapshot: duplicate-entry-in-dunder-all
   -     "A"  # unsafe
   - )
22 + __all__ = ("A",)
23 | # snapshot: duplicate-entry-in-dunder-all
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF068]: `__all__` contains duplicate entries
  --> src/mdtest_snippet.py:28:18
   |
28 | __all__ = ("A", ("A"),)
   |            ---   ^^^ `A` duplicated here
   |            |
   |            previous occurrence of `A` here
help: Remove duplicate entries from `__all__`
   |
27 | # snapshot: duplicate-entry-in-dunder-all
   - __all__ = ("A", ("A"),)
28 + __all__ = ("A",)
29 | # snapshot: duplicate-entry-in-dunder-all
   |


error[RUF068]: `__all__` contains duplicate entries
  --> src/mdtest_snippet.py:30:18
   |
30 | __all__ = ("A", ("A"))
   |            ---   ^^^ `A` duplicated here
   |            |
   |            previous occurrence of `A` here
help: Remove duplicate entries from `__all__`
   |
29 | # snapshot: duplicate-entry-in-dunder-all
   - __all__ = ("A", ("A"))
30 + __all__ = ("A",)
   |
```
