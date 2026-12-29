# `unnecessary-literal-within-tuple-call` (`C409`)

```toml
target-version = "py315"
lint.select = ["C409"]
```

## Tuple construction

A list literal passed to `tuple` can become a tuple literal; an existing tuple literal does not need
the outer call.

```py
# snapshot: unnecessary-literal-within-tuple-call
t1 = tuple([])
```

```snapshot
error[C409]: Unnecessary list literal passed to `tuple()` (rewrite as a tuple literal)
 --> src/mdtest_snippet.py:2:6
  |
2 | t1 = tuple([])
  |      ^^^^^^^^^
help: Rewrite as a tuple literal
  |
1 | # snapshot: unnecessary-literal-within-tuple-call
  - t1 = tuple([])
2 + t1 = ()
3 | # snapshot: unnecessary-literal-within-tuple-call
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-literal-within-tuple-call
t2 = tuple([1, 2])
```

```snapshot
error[C409]: Unnecessary list literal passed to `tuple()` (rewrite as a tuple literal)
 --> src/mdtest_snippet.py:4:6
  |
4 | t2 = tuple([1, 2])
  |      ^^^^^^^^^^^^^
help: Rewrite as a tuple literal
  |
3 | # snapshot: unnecessary-literal-within-tuple-call
  - t2 = tuple([1, 2])
4 + t2 = (1, 2)
5 | # snapshot: unnecessary-literal-within-tuple-call
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-literal-within-tuple-call
t3 = tuple((1, 2))
```

```snapshot
error[C409]: Unnecessary tuple literal passed to `tuple()` (remove the outer call to `tuple()`)
 --> src/mdtest_snippet.py:6:6
  |
6 | t3 = tuple((1, 2))
  |      ^^^^^^^^^^^^^
help: Remove the outer call to `tuple()`
  |
5 | # snapshot: unnecessary-literal-within-tuple-call
  - t3 = tuple((1, 2))
6 + t3 = (1, 2)
7 | # snapshot: unnecessary-literal-within-tuple-call
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-within-tuple-call
t4 = tuple([
    1,
    2
])
```

```snapshot
error[C409]: Unnecessary list literal passed to `tuple()` (rewrite as a tuple literal)
  --> src/mdtest_snippet.py:8:6
   |
 8 |   t4 = tuple([
   |  ______^
 9 | |     1,
10 | |     2
11 | | ])
   | |__^
help: Rewrite as a tuple literal
   |
7  | # snapshot: unnecessary-literal-within-tuple-call
   - t4 = tuple([
8  + t4 = (
9  |     1,
10 |     2
   - ])
11 + )
12 | # snapshot: unnecessary-literal-within-tuple-call
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-within-tuple-call
t5 = tuple(
    (1, 2)
)
```

<!-- fmt:on -->

```snapshot
error[C409]: Unnecessary tuple literal passed to `tuple()` (remove the outer call to `tuple()`)
  --> src/mdtest_snippet.py:13:6
   |
13 |   t5 = tuple(
   |  ______^
14 | |     (1, 2)
15 | | )
   | |_^
help: Remove the outer call to `tuple()`
   |
12 | # snapshot: unnecessary-literal-within-tuple-call
   - t5 = tuple(
   -     (1, 2)
   - )
13 + t5 = (1, 2)
14 | # snapshot: unnecessary-literal-within-tuple-call
   |
note: This is an unsafe fix and may change runtime behavior
```

The unsafe fix removes comments attached to the outer call while preserving comments inside the
literal.

```py
# snapshot: unnecessary-literal-within-tuple-call
tuple(  # comment
    [1, 2]
)
```

```snapshot
error[C409]: Unnecessary list literal passed to `tuple()` (rewrite as a tuple literal)
  --> src/mdtest_snippet.py:17:1
   |
17 | / tuple(  # comment
18 | |     [1, 2]
19 | | )
   | |_^
help: Rewrite as a tuple literal
   |
16 | # snapshot: unnecessary-literal-within-tuple-call
   - tuple(  # comment
   -     [1, 2]
   - )
17 + (1, 2)
18 | # snapshot: unnecessary-literal-within-tuple-call
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-within-tuple-call
tuple([  # comment
    1, 2
])
```

<!-- fmt:on -->

```snapshot
error[C409]: Unnecessary list literal passed to `tuple()` (rewrite as a tuple literal)
  --> src/mdtest_snippet.py:21:1
   |
21 | / tuple([  # comment
22 | |     1, 2
23 | | ])
   | |__^
help: Rewrite as a tuple literal
   |
20 | # snapshot: unnecessary-literal-within-tuple-call
   - tuple([  # comment
21 + (  # comment
22 |     1, 2
   - ])
23 + )
24 | # snapshot: unnecessary-literal-within-tuple-call
   |
note: This is an unsafe fix and may change runtime behavior
```

Singleton literals preserve their required tuple comma.

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-within-tuple-call
tuple((
    1,
))
```

```snapshot
error[C409]: Unnecessary tuple literal passed to `tuple()` (remove the outer call to `tuple()`)
  --> src/mdtest_snippet.py:25:1
   |
25 | / tuple((
26 | |     1,
27 | | ))
   | |__^
help: Remove the outer call to `tuple()`
   |
24 | # snapshot: unnecessary-literal-within-tuple-call
   - tuple((
25 + (
26 |     1,
   - ))
27 + )
28 | # snapshot: unnecessary-literal-within-tuple-call
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: unnecessary-literal-within-tuple-call
t6 = tuple([1])
```

```snapshot
error[C409]: Unnecessary list literal passed to `tuple()` (rewrite as a tuple literal)
  --> src/mdtest_snippet.py:29:6
   |
29 | t6 = tuple([1])
   |      ^^^^^^^^^^
help: Rewrite as a tuple literal
   |
28 | # snapshot: unnecessary-literal-within-tuple-call
   - t6 = tuple([1])
29 + t6 = (1,)
30 | # snapshot: unnecessary-literal-within-tuple-call
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-literal-within-tuple-call
t7 = tuple((1,))
```

```snapshot
error[C409]: Unnecessary tuple literal passed to `tuple()` (remove the outer call to `tuple()`)
  --> src/mdtest_snippet.py:31:6
   |
31 | t7 = tuple((1,))
   |      ^^^^^^^^^^^
help: Remove the outer call to `tuple()`
   |
30 | # snapshot: unnecessary-literal-within-tuple-call
   - t7 = tuple((1,))
31 + t7 = (1,)
32 | # snapshot: unnecessary-literal-within-tuple-call
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-within-tuple-call
t8 = tuple([1,])
```

<!-- fmt:on -->

```snapshot
error[C409]: Unnecessary list literal passed to `tuple()` (rewrite as a tuple literal)
  --> src/mdtest_snippet.py:33:6
   |
33 | t8 = tuple([1,])
   |      ^^^^^^^^^^^
help: Rewrite as a tuple literal
   |
32 | # snapshot: unnecessary-literal-within-tuple-call
   - t8 = tuple([1,])
33 + t8 = (1,)
34 | tuple([x for x in range(5)])
   |
note: This is an unsafe fix and may change runtime behavior
```

Comprehensions and generators are accepted; this rule only rewrites literal arguments.

```py
tuple([x for x in range(5)])
tuple({x for x in range(10)})
tuple(x for x in range(5))
tuple([x for x in [1, 2, 3]])
tuple(  # comment
    [x for x in [1, 2, 3]]
)
tuple(
    [  # comment
        x for x in range(10)
    ]
)
tuple({x for x in [1, 2, 3]})
```

Trailing commas in the call are handled too.

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-within-tuple-call
t9 = tuple([1],)
```

```snapshot
error[C409]: Unnecessary list literal passed to `tuple()` (rewrite as a tuple literal)
  --> src/mdtest_snippet.py:48:6
   |
48 | t9 = tuple([1],)
   |      ^^^^^^^^^^^
help: Rewrite as a tuple literal
   |
47 | # snapshot: unnecessary-literal-within-tuple-call
   - t9 = tuple([1],)
48 + t9 = (1,)
49 | # snapshot: unnecessary-literal-within-tuple-call
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-within-tuple-call
t10 = tuple([1, 2],)
```

<!-- fmt:on -->

```snapshot
error[C409]: Unnecessary list literal passed to `tuple()` (rewrite as a tuple literal)
  --> src/mdtest_snippet.py:50:7
   |
50 | t10 = tuple([1, 2],)
   |       ^^^^^^^^^^^^^^
help: Rewrite as a tuple literal
   |
49 | # snapshot: unnecessary-literal-within-tuple-call
   - t10 = tuple([1, 2],)
50 + t10 = (1, 2)
   |
note: This is an unsafe fix and may change runtime behavior
```

## Unpacking comprehensions

A Python 3.15 unpacking list comprehension is accepted.

```py
xs = [[1], [2]]

tuple([*x for x in xs])
```
