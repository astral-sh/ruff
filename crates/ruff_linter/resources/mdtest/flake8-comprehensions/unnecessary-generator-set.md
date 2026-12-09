# `unnecessary-generator-set` (`C401`)

```toml
target-version = "py315"
lint.select = ["C401"]
```

## Generators passed to set

A transforming generator passed to `set` can be rewritten as a set comprehension.

```py
# snapshot: unnecessary-generator-set
even_nums = set(2 * x for x in range(3))
```

```snapshot
error[C401]: Unnecessary generator (rewrite as a set comprehension)
 --> src/mdtest_snippet.py:2:13
  |
2 | even_nums = set(2 * x for x in range(3))
  |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
  |
1 | # snapshot: unnecessary-generator-set
  - even_nums = set(2 * x for x in range(3))
2 + even_nums = {2 * x for x in range(3)}
3 | # snapshot: unnecessary-generator-set
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-set
odd_nums = set(
    2 * x + 1 for x in range(3)
)
```

<!-- fmt:on -->

```snapshot
error[C401]: Unnecessary generator (rewrite as a set comprehension)
 --> src/mdtest_snippet.py:4:12
  |
4 |   odd_nums = set(
  |  ____________^
5 | |     2 * x + 1 for x in range(3)
6 | | )
  | |_^
help: Rewrite as a set comprehension
  |
3 | # snapshot: unnecessary-generator-set
  - odd_nums = set(
4 + odd_nums = {
5 |     2 * x + 1 for x in range(3)
  - )
6 + }
7 | # snapshot: unnecessary-generator-set
  |
note: This is an unsafe fix and may change runtime behavior
```

An identity generator can be replaced with a direct `set` call on the iterable.

```py
# snapshot: unnecessary-generator-set
x = set(x for x in range(3))
```

```snapshot
error[C401]: Unnecessary generator (rewrite using `set()`)
 --> src/mdtest_snippet.py:8:5
  |
8 | x = set(x for x in range(3))
  |     ^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite using `set()`
  |
7 | # snapshot: unnecessary-generator-set
  - x = set(x for x in range(3))
8 + x = set(range(3))
9 | # snapshot: unnecessary-generator-set
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-set
x = set(
    x for x in range(3)
)
```

<!-- fmt:on -->

```snapshot
error[C401]: Unnecessary generator (rewrite using `set()`)
  --> src/mdtest_snippet.py:10:5
   |
10 |   x = set(
   |  _____^
11 | |     x for x in range(3)
12 | | )
   | |_^
help: Rewrite using `set()`
   |
9  | # snapshot: unnecessary-generator-set
   - x = set(
   -     x for x in range(3)
   - )
10 + x = set(range(3))
11 | # snapshot: unnecessary-generator-set
   |
note: This is an unsafe fix and may change runtime behavior
```

Extra parentheses around the generator are removed.

```py
# snapshot: unnecessary-generator-set
set((2 * x for x in range(3)))
```

```snapshot
error[C401]: Unnecessary generator (rewrite as a set comprehension)
  --> src/mdtest_snippet.py:14:1
   |
14 | set((2 * x for x in range(3)))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
   |
13 | # snapshot: unnecessary-generator-set
   - set((2 * x for x in range(3)))
14 + {2 * x for x in range(3)}
15 | # snapshot: unnecessary-generator-set
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-set
set(((2 * x for x in range(3))))
```

```snapshot
error[C401]: Unnecessary generator (rewrite as a set comprehension)
  --> src/mdtest_snippet.py:16:1
   |
16 | set(((2 * x for x in range(3))))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
   |
15 | # snapshot: unnecessary-generator-set
   - set(((2 * x for x in range(3))))
16 + {2 * x for x in range(3)}
17 | # snapshot: unnecessary-generator-set
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-set
set((((2 * x for x in range(3)))))
```

<!-- fmt:on -->

```snapshot
error[C401]: Unnecessary generator (rewrite as a set comprehension)
  --> src/mdtest_snippet.py:18:1
   |
18 | set((((2 * x for x in range(3)))))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
   |
17 | # snapshot: unnecessary-generator-set
   - set((((2 * x for x in range(3)))))
18 + {2 * x for x in range(3)}
19 | # snapshot: unnecessary-generator-set
   |
note: This is an unsafe fix and may change runtime behavior
```

A trailing comma and intervening comments are handled by the unsafe fix.

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-set
set((0 for _ in []),)
```

```snapshot
error[C401]: Unnecessary generator (rewrite as a set comprehension)
  --> src/mdtest_snippet.py:20:1
   |
20 | set((0 for _ in []),)
   | ^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
   |
19 | # snapshot: unnecessary-generator-set
   - set((0 for _ in []),)
20 + {0 for _ in []}
21 | # snapshot: unnecessary-generator-set
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-set
set(
    (0 for _ in [])
    # some comments
    ,
    # some more
)
```

<!-- fmt:on -->

```snapshot
error[C401]: Unnecessary generator (rewrite as a set comprehension)
  --> src/mdtest_snippet.py:22:1
   |
22 | / set(
23 | |     (0 for _ in [])
24 | |     # some comments
25 | |     ,
26 | |     # some more
27 | | )
   | |_^
help: Rewrite as a set comprehension
   |
21 | # snapshot: unnecessary-generator-set
   - set(
   -     (0 for _ in [])
22 + {
23 +     0 for _ in []
24 |     # some comments
   -     ,
   -     # some more
   - )
25 +     }
   |
note: This is an unsafe fix and may change runtime behavior
```

## Unpacking generators

Python 3.15 unpacking generators are recognized too.

```py
xs = [[1], [2]]

# snapshot: unnecessary-generator-set
set(*x for x in xs)
```

```snapshot
error[C401]: Unnecessary generator (rewrite as a set comprehension)
 --> src/mdtest_snippet.py:4:1
  |
4 | set(*x for x in xs)
  | ^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
  |
3 | # snapshot: unnecessary-generator-set
  - set(*x for x in xs)
4 + {*x for x in xs}
  |
note: This is an unsafe fix and may change runtime behavior
```

## Set generators in f-strings

The fix pads a set comprehension with spaces so its braces cannot be mistaken for escaped f-string braces. A generator that only returns its input instead simplifies to a `set` call.

```py
# snapshot: unnecessary-generator-set
small_nums = f"{set(a if a < 6 else 0 for a in range(3))}"
```

```snapshot
error[C401]: Unnecessary generator (rewrite as a set comprehension)
 --> src/mdtest_snippet.py:2:17
  |
2 | small_nums = f"{set(a if a < 6 else 0 for a in range(3))}"
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
  |
1 | # snapshot: unnecessary-generator-set
  - small_nums = f"{set(a if a < 6 else 0 for a in range(3))}"
2 + small_nums = f"{ {a if a < 6 else 0 for a in range(3)} }"
3 | def f(x):
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
def f(x):
    return x
```

```py
# snapshot: unnecessary-generator-set
print(f"Hello {set(f(a) for a in 'abc')} World")
```

```snapshot
error[C401]: Unnecessary generator (rewrite as a set comprehension)
 --> src/mdtest_snippet.py:6:16
  |
6 | print(f"Hello {set(f(a) for a in 'abc')} World")
  |                ^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
  |
5 | # snapshot: unnecessary-generator-set
  - print(f"Hello {set(f(a) for a in 'abc')} World")
6 + print(f"Hello { {f(a) for a in 'abc'} } World")
7 | # snapshot: unnecessary-generator-set
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-set
print(f"Hello { set(f(a) for a in 'abc') } World")
```

```snapshot
error[C401]: Unnecessary generator (rewrite as a set comprehension)
 --> src/mdtest_snippet.py:8:17
  |
8 | print(f"Hello { set(f(a) for a in 'abc') } World")
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
  |
7 | # snapshot: unnecessary-generator-set
  - print(f"Hello { set(f(a) for a in 'abc') } World")
8 + print(f"Hello { {f(a) for a in 'abc'} } World")
9 | # snapshot: unnecessary-generator-set
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: unnecessary-generator-set
print(f"Hello {set(a for a in range(3))} World")
```

```snapshot
error[C401]: Unnecessary generator (rewrite using `set()`)
  --> src/mdtest_snippet.py:10:16
   |
10 | print(f"Hello {set(a for a in range(3))} World")
   |                ^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite using `set()`
   |
9  | # snapshot: unnecessary-generator-set
   - print(f"Hello {set(a for a in range(3))} World")
10 + print(f"Hello {set(range(3))} World")
11 | # snapshot: unnecessary-generator-set
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-generator-set
# snapshot: unnecessary-generator-set
print(f"{set(a for a in 'abc') - set(a for a in 'ab')}")
```

```snapshot
error[C401]: Unnecessary generator (rewrite using `set()`)
  --> src/mdtest_snippet.py:13:10
   |
13 | print(f"{set(a for a in 'abc') - set(a for a in 'ab')}")
   |          ^^^^^^^^^^^^^^^^^^^^^
help: Rewrite using `set()`
   |
12 | # snapshot: unnecessary-generator-set
   - print(f"{set(a for a in 'abc') - set(a for a in 'ab')}")
13 + print(f"{set('abc') - set(a for a in 'ab')}")
14 | # snapshot: unnecessary-generator-set
   |
note: This is an unsafe fix and may change runtime behavior


error[C401]: Unnecessary generator (rewrite using `set()`)
  --> src/mdtest_snippet.py:13:34
   |
13 | print(f"{set(a for a in 'abc') - set(a for a in 'ab')}")
   |                                  ^^^^^^^^^^^^^^^^^^^^
help: Rewrite using `set()`
   |
12 | # snapshot: unnecessary-generator-set
   - print(f"{set(a for a in 'abc') - set(a for a in 'ab')}")
13 + print(f"{set(a for a in 'abc') - set('ab')}")
14 | # snapshot: unnecessary-generator-set
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-set
# snapshot: unnecessary-generator-set
print(f"{ set(a for a in 'abc') - set(a for a in 'ab') }")
```

```snapshot
error[C401]: Unnecessary generator (rewrite using `set()`)
  --> src/mdtest_snippet.py:16:11
   |
16 | print(f"{ set(a for a in 'abc') - set(a for a in 'ab') }")
   |           ^^^^^^^^^^^^^^^^^^^^^
help: Rewrite using `set()`
   |
15 | # snapshot: unnecessary-generator-set
   - print(f"{ set(a for a in 'abc') - set(a for a in 'ab') }")
16 + print(f"{ set('abc') - set(a for a in 'ab') }")
   |
note: This is an unsafe fix and may change runtime behavior


error[C401]: Unnecessary generator (rewrite using `set()`)
  --> src/mdtest_snippet.py:16:35
   |
16 | print(f"{ set(a for a in 'abc') - set(a for a in 'ab') }")
   |                                   ^^^^^^^^^^^^^^^^^^^^
help: Rewrite using `set()`
   |
15 | # snapshot: unnecessary-generator-set
   - print(f"{ set(a for a in 'abc') - set(a for a in 'ab') }")
16 + print(f"{ set(a for a in 'abc') - set('ab') }")
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Set generators in template strings

The same brace-padding and call rewrites apply to template-string interpolations.

```py
def f(x):
    return x
```

```py
# snapshot: unnecessary-generator-set
print(t"Hello {set(f(a) for a in 'abc')} World")
```

```snapshot
error[C401]: Unnecessary generator (rewrite as a set comprehension)
 --> src/mdtest_snippet.py:4:16
  |
4 | print(t"Hello {set(f(a) for a in 'abc')} World")
  |                ^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
  |
3 | # snapshot: unnecessary-generator-set
  - print(t"Hello {set(f(a) for a in 'abc')} World")
4 + print(t"Hello { {f(a) for a in 'abc'} } World")
5 | # snapshot: unnecessary-generator-set
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-set
print(t"Hello { set(f(a) for a in 'abc') } World")
```

```snapshot
error[C401]: Unnecessary generator (rewrite as a set comprehension)
 --> src/mdtest_snippet.py:6:17
  |
6 | print(t"Hello { set(f(a) for a in 'abc') } World")
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
  |
5 | # snapshot: unnecessary-generator-set
  - print(t"Hello { set(f(a) for a in 'abc') } World")
6 + print(t"Hello { {f(a) for a in 'abc'} } World")
7 | # snapshot: unnecessary-generator-set
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: unnecessary-generator-set
small_nums = t"{set(a if a < 6 else 0 for a in range(3))}"
```

```snapshot
error[C401]: Unnecessary generator (rewrite as a set comprehension)
 --> src/mdtest_snippet.py:8:17
  |
8 | small_nums = t"{set(a if a < 6 else 0 for a in range(3))}"
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a set comprehension
  |
7 | # snapshot: unnecessary-generator-set
  - small_nums = t"{set(a if a < 6 else 0 for a in range(3))}"
8 + small_nums = t"{ {a if a < 6 else 0 for a in range(3)} }"
9 | # snapshot: unnecessary-generator-set
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-generator-set
print(t"Hello {set(a for a in range(3))} World")
```

```snapshot
error[C401]: Unnecessary generator (rewrite using `set()`)
  --> src/mdtest_snippet.py:10:16
   |
10 | print(t"Hello {set(a for a in range(3))} World")
   |                ^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite using `set()`
   |
9  | # snapshot: unnecessary-generator-set
   - print(t"Hello {set(a for a in range(3))} World")
10 + print(t"Hello {set(range(3))} World")
11 | # snapshot: unnecessary-generator-set
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-generator-set
# snapshot: unnecessary-generator-set
print(t"{set(a for a in 'abc') - set(a for a in 'ab')}")
```

```snapshot
error[C401]: Unnecessary generator (rewrite using `set()`)
  --> src/mdtest_snippet.py:13:10
   |
13 | print(t"{set(a for a in 'abc') - set(a for a in 'ab')}")
   |          ^^^^^^^^^^^^^^^^^^^^^
help: Rewrite using `set()`
   |
12 | # snapshot: unnecessary-generator-set
   - print(t"{set(a for a in 'abc') - set(a for a in 'ab')}")
13 + print(t"{set('abc') - set(a for a in 'ab')}")
14 | # snapshot: unnecessary-generator-set
   |
note: This is an unsafe fix and may change runtime behavior


error[C401]: Unnecessary generator (rewrite using `set()`)
  --> src/mdtest_snippet.py:13:34
   |
13 | print(t"{set(a for a in 'abc') - set(a for a in 'ab')}")
   |                                  ^^^^^^^^^^^^^^^^^^^^
help: Rewrite using `set()`
   |
12 | # snapshot: unnecessary-generator-set
   - print(t"{set(a for a in 'abc') - set(a for a in 'ab')}")
13 + print(t"{set(a for a in 'abc') - set('ab')}")
14 | # snapshot: unnecessary-generator-set
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-set
# snapshot: unnecessary-generator-set
print(t"{ set(a for a in 'abc') - set(a for a in 'ab') }")
```

```snapshot
error[C401]: Unnecessary generator (rewrite using `set()`)
  --> src/mdtest_snippet.py:16:11
   |
16 | print(t"{ set(a for a in 'abc') - set(a for a in 'ab') }")
   |           ^^^^^^^^^^^^^^^^^^^^^
help: Rewrite using `set()`
   |
15 | # snapshot: unnecessary-generator-set
   - print(t"{ set(a for a in 'abc') - set(a for a in 'ab') }")
16 + print(t"{ set('abc') - set(a for a in 'ab') }")
   |
note: This is an unsafe fix and may change runtime behavior


error[C401]: Unnecessary generator (rewrite using `set()`)
  --> src/mdtest_snippet.py:16:35
   |
16 | print(t"{ set(a for a in 'abc') - set(a for a in 'ab') }")
   |                                   ^^^^^^^^^^^^^^^^^^^^
help: Rewrite using `set()`
   |
15 | # snapshot: unnecessary-generator-set
   - print(t"{ set(a for a in 'abc') - set(a for a in 'ab') }")
16 + print(t"{ set(a for a in 'abc') - set('ab') }")
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Shadowed set

A function named `set` is accepted when it does not resolve to the builtin.

```py
def set(*args, **kwargs):
    return None
```

```py
set(2 * x for x in range(3))
set(x for x in range(3))
```
