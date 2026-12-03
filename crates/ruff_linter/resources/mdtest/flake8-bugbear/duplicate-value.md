# `duplicate-value` (`B033`)

```toml
target-version = "py315"
lint.select = ["B033"]
```

## Duplicate set values

Ruff reports repeated values in set literals and points to their previous occurrence. For these
single-line sets, the fix safely removes the duplicate and adjusts surrounding punctuation.

<!-- fmt:off -->

```py
# snapshot: duplicate-value
incorrect_set = {"value1", 23, 5, "value1"}
# snapshot: duplicate-value
incorrect_set = {1, 1, 2}
# snapshot: duplicate-value
incorrect_set = {1, 1}
# snapshot: duplicate-value
incorrect_set = {1, 1,}
# snapshot: duplicate-value
incorrect_set = {0, 1, 1,}
# snapshot: duplicate-value
incorrect_set = {0, 1, 1}

```

```snapshot
error[B033]: Sets should not contain duplicate item `"value1"`
 --> src/mdtest_snippet.py:2:35
  |
2 | incorrect_set = {"value1", 23, 5, "value1"}
  |                  --------         ^^^^^^^^
  |                  |
  |                  Previous occurrence here
help: Remove duplicate item
  |
1 | # snapshot: duplicate-value
  - incorrect_set = {"value1", 23, 5, "value1"}
2 + incorrect_set = {"value1", 23, 5}
3 | # snapshot: duplicate-value
  |


error[B033]: Sets should not contain duplicate item `1`
 --> src/mdtest_snippet.py:4:21
  |
4 | incorrect_set = {1, 1, 2}
  |                  -  ^
  |                  |
  |                  Previous occurrence here
help: Remove duplicate item
  |
3 | # snapshot: duplicate-value
  - incorrect_set = {1, 1, 2}
4 + incorrect_set = {1, 2}
5 | # snapshot: duplicate-value
  |


error[B033]: Sets should not contain duplicate item `1`
 --> src/mdtest_snippet.py:6:21
  |
6 | incorrect_set = {1, 1}
  |                  -  ^
  |                  |
  |                  Previous occurrence here
help: Remove duplicate item
  |
5 | # snapshot: duplicate-value
  - incorrect_set = {1, 1}
6 + incorrect_set = {1}
7 | # snapshot: duplicate-value
  |


error[B033]: Sets should not contain duplicate item `1`
 --> src/mdtest_snippet.py:8:21
  |
8 | incorrect_set = {1, 1,}
  |                  -  ^
  |                  |
  |                  Previous occurrence here
help: Remove duplicate item
  |
7 | # snapshot: duplicate-value
  - incorrect_set = {1, 1,}
8 + incorrect_set = {1,}
9 | # snapshot: duplicate-value
  |


error[B033]: Sets should not contain duplicate item `1`
  --> src/mdtest_snippet.py:10:24
   |
10 | incorrect_set = {0, 1, 1,}
   |                     -  ^
   |                     |
   |                     Previous occurrence here
help: Remove duplicate item
   |
9  | # snapshot: duplicate-value
   - incorrect_set = {0, 1, 1,}
10 + incorrect_set = {0, 1,}
11 | # snapshot: duplicate-value
   |


error[B033]: Sets should not contain duplicate item `1`
  --> src/mdtest_snippet.py:12:24
   |
12 | incorrect_set = {0, 1, 1}
   |                     -  ^
   |                     |
   |                     Previous occurrence here
help: Remove duplicate item
   |
11 | # snapshot: duplicate-value
   - incorrect_set = {0, 1, 1}
12 + incorrect_set = {0, 1}
13 |
   |
```

<!-- fmt:on -->

Python considers `False` and `0` equal, so the numeric value repeats the earlier boolean even
though their spellings differ.

```py
# snapshot: duplicate-value
incorrect_set = {False, 1, 0}
```

```snapshot
error[B033]: Sets should not contain duplicate items, but `False` and `0` has the same value
  --> src/mdtest_snippet.py:15:28
   |
15 | incorrect_set = {False, 1, 0}
   |                  -----     ^
   |                  |
   |                  Previous occurrence here
help: Remove duplicate item
   |
14 | # snapshot: duplicate-value
   - incorrect_set = {False, 1, 0}
15 + incorrect_set = {False, 1}
16 | # snapshot: duplicate-value
   |
```

Parenthesizing the repeated element does not make it distinct.

<!-- fmt:off -->

```py
# snapshot: duplicate-value
incorrect_set = {1, (1)}
# snapshot: duplicate-value
incorrect_set = {1, ((1)), 2}

```

```snapshot
error[B033]: Sets should not contain duplicate item `1`
  --> src/mdtest_snippet.py:17:22
   |
17 | incorrect_set = {1, (1)}
   |                  -   ^
   |                  |
   |                  Previous occurrence here
help: Remove duplicate item
   |
16 | # snapshot: duplicate-value
   - incorrect_set = {1, (1)}
17 + incorrect_set = {1}
18 | # snapshot: duplicate-value
   |


error[B033]: Sets should not contain duplicate item `1`
  --> src/mdtest_snippet.py:19:23
   |
19 | incorrect_set = {1, ((1)), 2}
   |                  -    ^
   |                  |
   |                  Previous occurrence here
help: Remove duplicate item
   |
18 | # snapshot: duplicate-value
   - incorrect_set = {1, ((1)), 2}
19 + incorrect_set = {1, 2}
20 |
   |
```

<!-- fmt:on -->

Distinct values, a string and number with different types, a singleton set and an empty dictionary
are not reported.

```py
correct_set = {"value1", 23, 5}
correct_set = {5, "5"}
correct_set = {5}
correct_set = {}
```

## Comments before duplicates

Removing a comment immediately before a duplicate makes the fix unsafe.

```py
incorrect_set_multiline_with_comment = {
    "value1",
    23,
    # snapshot: duplicate-value # B033
    "value1",
}
```

```snapshot
error[B033]: Sets should not contain duplicate item `"value1"`
 --> src/mdtest_snippet.py:5:5
  |
2 |     "value1",
  |     -------- Previous occurrence here
3 |     23,
4 |     # snapshot: duplicate-value # B033
5 |     "value1",
  |     ^^^^^^^^
help: Remove duplicate item
  |
3 |     23,
  -     # snapshot: duplicate-value # B033
  -     "value1",
4 | }
  |
note: This is an unsafe fix and may change runtime behavior
```
