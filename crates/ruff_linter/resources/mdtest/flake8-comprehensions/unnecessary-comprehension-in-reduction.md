# `unnecessary-comprehension-in-reduction`

```toml
target-version = "py315"
lint.select = ["unnecessary-comprehension-in-reduction"]
lint.preview = true
```

## Comprehensions passed to `min` and `max`

Both list and set comprehensions can be replaced with generator expressions.

```py
# snapshot: unnecessary-comprehension-in-reduction
min([x.val for x in bar])
# snapshot: unnecessary-comprehension-in-reduction
max([x.val for x in bar])
min({x.id for x in bar})  # error: [unnecessary-comprehension-in-reduction]
max({x.id for x in bar})  # error: [unnecessary-comprehension-in-reduction]
```

```snapshot
error[unnecessary-comprehension-in-reduction]: Unnecessary list comprehension
 --> src/mdtest_snippet.py:2:5
  |
2 | min([x.val for x in bar])
  |     ^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary comprehension
  |
1 | # snapshot: unnecessary-comprehension-in-reduction
  - min([x.val for x in bar])
2 + min(x.val for x in bar)
3 | # snapshot: unnecessary-comprehension-in-reduction
  |
note: This is an unsafe fix and may change runtime behavior


error[unnecessary-comprehension-in-reduction]: Unnecessary list comprehension
 --> src/mdtest_snippet.py:4:5
  |
4 | max([x.val for x in bar])
  |     ^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary comprehension
  |
3 | # snapshot: unnecessary-comprehension-in-reduction
  - max([x.val for x in bar])
4 + max(x.val for x in bar)
5 | min({x.id for x in bar})  # error: [unnecessary-comprehension-in-reduction]
  |
note: This is an unsafe fix and may change runtime behavior
```

## Comprehensions passed to `sum`

The fix keeps the generator parenthesized when a start value follows.

```py
# snapshot: unnecessary-comprehension-in-reduction
sum([x.val for x in bar])
# snapshot: unnecessary-comprehension-in-reduction
sum([x.val for x in bar], 0)
```

```snapshot
error[unnecessary-comprehension-in-reduction]: Unnecessary list comprehension
 --> src/mdtest_snippet.py:2:5
  |
2 | sum([x.val for x in bar])
  |     ^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary comprehension
  |
1 | # snapshot: unnecessary-comprehension-in-reduction
  - sum([x.val for x in bar])
2 + sum(x.val for x in bar)
3 | # snapshot: unnecessary-comprehension-in-reduction
  |
note: This is an unsafe fix and may change runtime behavior


error[unnecessary-comprehension-in-reduction]: Unnecessary list comprehension
 --> src/mdtest_snippet.py:4:5
  |
4 | sum([x.val for x in bar], 0)
  |     ^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary comprehension
  |
3 | # snapshot: unnecessary-comprehension-in-reduction
  - sum([x.val for x in bar], 0)
4 + sum((x.val for x in bar), 0)
5 | sum({x.id for x in bar})
  |
note: This is an unsafe fix and may change runtime behavior
```

A set comprehension removes duplicate values before `sum` receives them, so replacing it with a
generator can change the result.

```py
sum({x.id for x in bar})
```

Existing generator expressions are accepted.

```py
sum(x.val for x in bar)
min(x.val for x in bar)
max(x.val for x in bar)
sum((x.val for x in bar), 0)
```

## Multiline sum with a start value

The generator is parenthesized when a second argument follows the multiline comprehension.

<!-- fmt:off -->

```py
sum(
    # snapshot: unnecessary-comprehension-in-reduction
    [
        delta
        for delta in timedelta_list
        if delta
    ],
    dt.timedelta(),
)
```

```snapshot
error[unnecessary-comprehension-in-reduction]: Unnecessary list comprehension
 --> src/mdtest_snippet.py:3:5
  |
3 | /     [
4 | |         delta
5 | |         for delta in timedelta_list
6 | |         if delta
7 | |     ],
  | |_____^
help: Remove unnecessary comprehension
  |
2 |     # snapshot: unnecessary-comprehension-in-reduction
  -     [
3 +     (
4 |         delta
5 |         for delta in timedelta_list
6 |         if delta
  -     ],
7 +     ),
8 |     dt.timedelta(),
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
