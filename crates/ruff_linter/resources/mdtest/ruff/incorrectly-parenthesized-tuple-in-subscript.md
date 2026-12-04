# `incorrectly-parenthesized-tuple-in-subscript` (`RUF031`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["RUF031"]
lint.ruff.parenthesize-tuple-in-subscript = true
```

## Prefer parentheses

When configured to parenthesize tuple subscripts, Ruff preserves the tuple contents and adds the missing parentheses. Existing parentheses are accepted.

```py
d = {(1, 2): "a", (3, 4): "b", (5, 6, 7): "c", (8,): "d"}
```

<!-- fmt:off -->

```py
d[(1,2)]
d[(
    1,
    2
)]
d[
    # snapshot: incorrectly-parenthesized-tuple-in-subscript
    1,
    2
]
d[(2,4)]
d[(5,6,7)]
d[(8,)]
d[tuple(1,2)]
d[tuple(8)]
# snapshot: incorrectly-parenthesized-tuple-in-subscript
d[1,2]
# error: 3 [incorrectly-parenthesized-tuple-in-subscript] "Use parentheses for tuples in subscripts"
d[3,4]
# error: 3 [incorrectly-parenthesized-tuple-in-subscript] "Use parentheses for tuples in subscripts"
d[5,6,7]
```

```snapshot
error[RUF031]: Use parentheses for tuples in subscripts
  --> src/mdtest_snippet.py:9:5
   |
 9 | /     1,
10 | |     2
   | |_____^
help: Parenthesize tuple
   |
8  |     # snapshot: incorrectly-parenthesized-tuple-in-subscript
   -     1,
   -     2
9  +     (1,
10 +     2)
11 | ]
   |


error[RUF031]: Use parentheses for tuples in subscripts
  --> src/mdtest_snippet.py:18:3
   |
18 | d[1,2]
   |   ^^^
help: Parenthesize tuple
   |
17 | # snapshot: incorrectly-parenthesized-tuple-in-subscript
   - d[1,2]
18 + d[(1,2)]
19 | # error: 3 [incorrectly-parenthesized-tuple-in-subscript] "Use parentheses for tuples in subscripts"
   |
```

<!-- fmt:on -->

Nested tuples keep their own parentheses.

```py
e = {((1, 2), (3, 4)): "a"}
```

<!-- fmt:off -->

```py
e[((1,2),(3,4))]
# snapshot: incorrectly-parenthesized-tuple-in-subscript
e[(1,2),(3,4)]
```

```snapshot
error[RUF031]: Use parentheses for tuples in subscripts
  --> src/mdtest_snippet.py:26:3
   |
26 | e[(1,2),(3,4)]
   |   ^^^^^^^^^^^
help: Parenthesize tuple
   |
25 | # snapshot: incorrectly-parenthesized-tuple-in-subscript
   - e[(1,2),(3,4)]
26 + e[((1,2),(3,4))]
27 | token_features[
   |
```

<!-- fmt:on -->

A trailing comma still forms a tuple, while an empty tuple is already parenthesized. Parenthesized assignment targets are accepted too.

<!-- fmt:off -->

```py
token_features[
    (window_position, feature_name)
] = self._extract_raw_features_from_token
# snapshot: incorrectly-parenthesized-tuple-in-subscript
d[1,]
d[(1,)]
d[()] # empty tuples should be ignored
```

```snapshot
error[RUF031]: Use parentheses for tuples in subscripts
  --> src/mdtest_snippet.py:31:3
   |
31 | d[1,]
   |   ^^
help: Parenthesize tuple
   |
30 | # snapshot: incorrectly-parenthesized-tuple-in-subscript
   - d[1,]
31 | d[(1,)]
32 + d[(1,)]
33 | d[()] # empty tuples should be ignored
   |
```

<!-- fmt:on -->

Slices and starred expressions are accepted where adding parentheses would make the expression invalid. Type annotations and class bases are also left alone.

<!-- fmt:off -->

```py
d[:,] # slices in the subscript lead to syntax error if parens are added
d[1,2,:]

# Should keep these parentheses in
# Python <=3.10 to avoid syntax error.
# https://github.com/astral-sh/ruff/issues/12776
d[(*foo,bar)]
```

<!-- fmt:on -->

```py
x: dict[str, int]  # tuples inside type annotations should never be altered

import typing

type Y = typing.Literal[1, 2]
Z: typing.TypeAlias = dict[int, int]


class Foo(dict[str, int]):
    pass


# Skip tuples of length one that are single-starred expressions
# https://github.com/astral-sh/ruff/issues/16077
d[*x]
```
