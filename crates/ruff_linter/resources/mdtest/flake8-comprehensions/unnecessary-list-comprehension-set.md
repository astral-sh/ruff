# `unnecessary-list-comprehension-set` (`C403`)

```toml
target-version = "py315"
lint.select = ["C403"]
```

## List comprehensions passed to set

A list comprehension passed to `set` can be rewritten as a set comprehension.

```py
# snapshot: unnecessary-list-comprehension-set
s = set([x for x in range(3)])
```

```snapshot
error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
 --> src/mdtest_snippet.py:2:5
  |
2 | s = set([x for x in range(3)])
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
  |
1 | # snapshot: unnecessary-list-comprehension-set
  - s = set([x for x in range(3)])
2 + s = {x for x in range(3)}
3 | # snapshot: unnecessary-list-comprehension-set
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-list-comprehension-set
s = set(
    [x for x in range(3)]
)
```

<!-- fmt:on -->

```snapshot
error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
 --> src/mdtest_snippet.py:4:5
  |
4 |   s = set(
  |  _____^
5 | |     [x for x in range(3)]
6 | | )
  | |_^
help: Rewrite as a set comprehension
  |
3 | # snapshot: unnecessary-list-comprehension-set
  - s = set(
  -     [x for x in range(3)]
  - )
4 + s = {
5 +     x for x in range(3)
6 + }
7 | # snapshot: unnecessary-list-comprehension-set
  |
note: This is an unsafe fix and may change runtime behavior
```

Comments attached to the outer call and inside the comprehension receive distinct unsafe edits.

```py
# snapshot: unnecessary-list-comprehension-set
s = set(  # comment
    [x for x in range(3)]
)
```

```snapshot
error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
  --> src/mdtest_snippet.py:8:5
   |
 8 |   s = set(  # comment
   |  _____^
 9 | |     [x for x in range(3)]
10 | | )
   | |_^
help: Rewrite as a set comprehension
   |
7  | # snapshot: unnecessary-list-comprehension-set
   - s = set(  # comment
   -     [x for x in range(3)]
   - )
8  + s = {  # comment
9  +     x for x in range(3)
10 + }
11 | # snapshot: unnecessary-list-comprehension-set
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-list-comprehension-set
s = set([  # comment
    x for x in range(3)
])
```

<!-- fmt:on -->

```snapshot
error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
  --> src/mdtest_snippet.py:12:5
   |
12 |   s = set([  # comment
   |  _____^
13 | |     x for x in range(3)
14 | | ])
   | |__^
help: Rewrite as a set comprehension
   |
11 | # snapshot: unnecessary-list-comprehension-set
   - s = set([  # comment
12 + s = {  # comment
13 |     x for x in range(3)
   - ])
14 + }
15 | # snapshot: unnecessary-list-comprehension-set
   |
note: This is an unsafe fix and may change runtime behavior
```

Redundant surrounding parentheses are removed.

```py
# snapshot: unnecessary-list-comprehension-set
s = set(([x for x in range(3)]))
```

```snapshot
error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
  --> src/mdtest_snippet.py:16:5
   |
16 | s = set(([x for x in range(3)]))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
   |
15 | # snapshot: unnecessary-list-comprehension-set
   - s = set(([x for x in range(3)]))
16 + s = {x for x in range(3)}
17 | # snapshot: unnecessary-list-comprehension-set
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-list-comprehension-set
s = set(((([x for x in range(3)]))))
```

<!-- fmt:on -->

```snapshot
error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
  --> src/mdtest_snippet.py:18:5
   |
18 | s = set(((([x for x in range(3)]))))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
   |
17 | # snapshot: unnecessary-list-comprehension-set
   - s = set(((([x for x in range(3)]))))
18 + s = {x for x in range(3)}
19 | # snapshot: unnecessary-list-comprehension-set
   |
note: This is an unsafe fix and may change runtime behavior
```

Comments attached to discarded parentheses are removed while comprehension comments are preserved.

<!-- fmt:off -->

```py
# snapshot: unnecessary-list-comprehension-set
s = set( # outer set comment
( # inner paren comment - not preserved
((
[ # comprehension comment
 x for x in range(3)]
 ))))
```

<!-- fmt:on -->

```snapshot
error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
  --> src/mdtest_snippet.py:20:5
   |
20 |   s = set( # outer set comment
   |  _____^
21 | | ( # inner paren comment - not preserved
22 | | ((
23 | | [ # comprehension comment
24 | |  x for x in range(3)]
25 | |  ))))
   | |_____^
help: Rewrite as a set comprehension
   |
19 | # snapshot: unnecessary-list-comprehension-set
   - s = set( # outer set comment
   - ( # inner paren comment - not preserved
   - ((
   - [ # comprehension comment
   -  x for x in range(3)]
   -  ))))
20 + s = { # outer set comment
21 +  # comprehension comment
22 +  x for x in range(3)}
23 | # snapshot: unnecessary-list-comprehension-set
   |
note: This is an unsafe fix and may change runtime behavior
```

A trailing comma in the call is handled too.

<!-- fmt:off -->

```py
# snapshot: unnecessary-list-comprehension-set
s = set([x for x in range(3)],)
```

<!-- fmt:on -->

```snapshot
error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
  --> src/mdtest_snippet.py:27:5
   |
27 | s = set([x for x in range(3)],)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
   |
26 | # snapshot: unnecessary-list-comprehension-set
   - s = set([x for x in range(3)],)
27 + s = {x for x in range(3)}
   |
note: This is an unsafe fix and may change runtime behavior
```

## Unpacking comprehensions

Python 3.15 unpacking list comprehensions are recognized too.

```py
xs = [[1], [2]]

# snapshot: unnecessary-list-comprehension-set
set([*x for x in xs])
```

```snapshot
error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
 --> src/mdtest_snippet.py:4:1
  |
4 | set([*x for x in xs])
  | ^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
  |
3 | # snapshot: unnecessary-list-comprehension-set
  - set([*x for x in xs])
4 + {*x for x in xs}
  |
note: This is an unsafe fix and may change runtime behavior
```

## List comprehensions in f-strings

The replacement preserves quote style and pads set-comprehension braces at each interpolation boundary.

```py
# snapshot: unnecessary-list-comprehension-set
s = f"{set([x for x in 'ab'])}"
```

```snapshot
error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
 --> src/mdtest_snippet.py:2:8
  |
2 | s = f"{set([x for x in 'ab'])}"
  |        ^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
  |
1 | # snapshot: unnecessary-list-comprehension-set
  - s = f"{set([x for x in 'ab'])}"
2 + s = f"{ {x for x in 'ab'} }"
3 | # snapshot: unnecessary-list-comprehension-set
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-list-comprehension-set
s = f'{set([x for x in "ab"])}'
```

```snapshot
error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
 --> src/mdtest_snippet.py:4:8
  |
4 | s = f'{set([x for x in "ab"])}'
  |        ^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
  |
3 | # snapshot: unnecessary-list-comprehension-set
  - s = f'{set([x for x in "ab"])}'
4 + s = f'{ {x for x in "ab"} }'
5 | def f(x):
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
def f(x):
    return x
```

```py
# snapshot: unnecessary-list-comprehension-set
s = f"{set([f(x) for x in 'ab'])}"
```

```snapshot
error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
 --> src/mdtest_snippet.py:8:8
  |
8 | s = f"{set([f(x) for x in 'ab'])}"
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
  |
7 | # snapshot: unnecessary-list-comprehension-set
  - s = f"{set([f(x) for x in 'ab'])}"
8 + s = f"{ {f(x) for x in 'ab'} }"
9 | # snapshot: unnecessary-list-comprehension-set
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-list-comprehension-set
# snapshot: unnecessary-list-comprehension-set
s = f"{ set([x for x in 'ab']) | set([x for x in 'ab']) }"
```

```snapshot
error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
  --> src/mdtest_snippet.py:11:9
   |
11 | s = f"{ set([x for x in 'ab']) | set([x for x in 'ab']) }"
   |         ^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
   |
10 | # snapshot: unnecessary-list-comprehension-set
   - s = f"{ set([x for x in 'ab']) | set([x for x in 'ab']) }"
11 + s = f"{ {x for x in 'ab'} | set([x for x in 'ab']) }"
12 | # snapshot: unnecessary-list-comprehension-set
   |
note: This is an unsafe fix and may change runtime behavior


error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
  --> src/mdtest_snippet.py:11:34
   |
11 | s = f"{ set([x for x in 'ab']) | set([x for x in 'ab']) }"
   |                                  ^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
   |
10 | # snapshot: unnecessary-list-comprehension-set
   - s = f"{ set([x for x in 'ab']) | set([x for x in 'ab']) }"
11 + s = f"{ set([x for x in 'ab']) | {x for x in 'ab'} }"
12 | # snapshot: unnecessary-list-comprehension-set
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: unnecessary-list-comprehension-set
# snapshot: unnecessary-list-comprehension-set
s = f"{set([x for x in 'ab']) | set([x for x in 'ab'])}"
```

```snapshot
error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
  --> src/mdtest_snippet.py:14:8
   |
14 | s = f"{set([x for x in 'ab']) | set([x for x in 'ab'])}"
   |        ^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
   |
13 | # snapshot: unnecessary-list-comprehension-set
   - s = f"{set([x for x in 'ab']) | set([x for x in 'ab'])}"
14 + s = f"{ {x for x in 'ab'} | set([x for x in 'ab'])}"
   |
note: This is an unsafe fix and may change runtime behavior


error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
  --> src/mdtest_snippet.py:14:33
   |
14 | s = f"{set([x for x in 'ab']) | set([x for x in 'ab'])}"
   |                                 ^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
   |
13 | # snapshot: unnecessary-list-comprehension-set
   - s = f"{set([x for x in 'ab']) | set([x for x in 'ab'])}"
14 + s = f"{set([x for x in 'ab']) | {x for x in 'ab'} }"
   |
note: This is an unsafe fix and may change runtime behavior
```

## List comprehensions in template strings

Template strings use the same padding rules.

```py
# snapshot: unnecessary-list-comprehension-set
s = t"{set([x for x in 'ab'])}"
```

```snapshot
error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
 --> src/mdtest_snippet.py:2:8
  |
2 | s = t"{set([x for x in 'ab'])}"
  |        ^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
  |
1 | # snapshot: unnecessary-list-comprehension-set
  - s = t"{set([x for x in 'ab'])}"
2 + s = t"{ {x for x in 'ab'} }"
3 | # snapshot: unnecessary-list-comprehension-set
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-list-comprehension-set
s = t'{set([x for x in "ab"])}'
```

```snapshot
error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
 --> src/mdtest_snippet.py:4:8
  |
4 | s = t'{set([x for x in "ab"])}'
  |        ^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
  |
3 | # snapshot: unnecessary-list-comprehension-set
  - s = t'{set([x for x in "ab"])}'
4 + s = t'{ {x for x in "ab"} }'
5 | def f(x):
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
def f(x):
    return x
```

```py
# snapshot: unnecessary-list-comprehension-set
s = t"{set([f(x) for x in 'ab'])}"
```

```snapshot
error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
 --> src/mdtest_snippet.py:8:8
  |
8 | s = t"{set([f(x) for x in 'ab'])}"
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
  |
7 | # snapshot: unnecessary-list-comprehension-set
  - s = t"{set([f(x) for x in 'ab'])}"
8 + s = t"{ {f(x) for x in 'ab'} }"
9 | # snapshot: unnecessary-list-comprehension-set
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-list-comprehension-set
# snapshot: unnecessary-list-comprehension-set
s = t"{ set([x for x in 'ab']) | set([x for x in 'ab']) }"
```

```snapshot
error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
  --> src/mdtest_snippet.py:11:9
   |
11 | s = t"{ set([x for x in 'ab']) | set([x for x in 'ab']) }"
   |         ^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
   |
10 | # snapshot: unnecessary-list-comprehension-set
   - s = t"{ set([x for x in 'ab']) | set([x for x in 'ab']) }"
11 + s = t"{ {x for x in 'ab'} | set([x for x in 'ab']) }"
12 | # snapshot: unnecessary-list-comprehension-set
   |
note: This is an unsafe fix and may change runtime behavior


error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
  --> src/mdtest_snippet.py:11:34
   |
11 | s = t"{ set([x for x in 'ab']) | set([x for x in 'ab']) }"
   |                                  ^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
   |
10 | # snapshot: unnecessary-list-comprehension-set
   - s = t"{ set([x for x in 'ab']) | set([x for x in 'ab']) }"
11 + s = t"{ set([x for x in 'ab']) | {x for x in 'ab'} }"
12 | # snapshot: unnecessary-list-comprehension-set
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: unnecessary-list-comprehension-set
# snapshot: unnecessary-list-comprehension-set
s = t"{set([x for x in 'ab']) | set([x for x in 'ab'])}"
```

```snapshot
error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
  --> src/mdtest_snippet.py:14:8
   |
14 | s = t"{set([x for x in 'ab']) | set([x for x in 'ab'])}"
   |        ^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
   |
13 | # snapshot: unnecessary-list-comprehension-set
   - s = t"{set([x for x in 'ab']) | set([x for x in 'ab'])}"
14 + s = t"{ {x for x in 'ab'} | set([x for x in 'ab'])}"
   |
note: This is an unsafe fix and may change runtime behavior


error[C403]: Unnecessary list comprehension (rewrite as a set comprehension)
  --> src/mdtest_snippet.py:14:33
   |
14 | s = t"{set([x for x in 'ab']) | set([x for x in 'ab'])}"
   |                                 ^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
   |
13 | # snapshot: unnecessary-list-comprehension-set
   - s = t"{set([x for x in 'ab']) | set([x for x in 'ab'])}"
14 + s = t"{set([x for x in 'ab']) | {x for x in 'ab'} }"
   |
note: This is an unsafe fix and may change runtime behavior
```
