# `single-item-membership-test` (`FURB171`)

```toml
target-version = "py315"
lint.select = ["FURB171"]
```

## Single-item literal containers

Membership in a one-item tuple, list, set, or string can be written as an equality comparison. The
fix is unsafe because membership and equality can have different semantics.

```py
# snapshot: single-item-membership-test
if 1 in (1,):
    print("Single-element tuple")
```

```snapshot
error[FURB171]: Membership test against single-item container
 --> src/mdtest_snippet.py:2:4
  |
2 | if 1 in (1,):
  |    ^^^^^^^^^
help: Convert to equality test
  |
1 | # snapshot: single-item-membership-test
  - if 1 in (1,):
2 + if 1 == 1:
3 |     print("Single-element tuple")
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: single-item-membership-test
if 1 in [1]:
    print("Single-element list")
```

```snapshot
error[FURB171]: Membership test against single-item container
 --> src/mdtest_snippet.py:5:4
  |
5 | if 1 in [1]:
  |    ^^^^^^^^
help: Convert to equality test
  |
4 | # snapshot: single-item-membership-test
  - if 1 in [1]:
5 + if 1 == 1:
6 |     print("Single-element list")
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: single-item-membership-test
if 1 in {1}:
    print("Single-element set")
```

```snapshot
error[FURB171]: Membership test against single-item container
 --> src/mdtest_snippet.py:8:4
  |
8 | if 1 in {1}:
  |    ^^^^^^^^
help: Convert to equality test
  |
7 | # snapshot: single-item-membership-test
  - if 1 in {1}:
8 + if 1 == 1:
9 |     print("Single-element set")
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: single-item-membership-test
if "a" in "a":
    print("Single-element string")
```

```snapshot
error[FURB171]: Membership test against single-item container
  --> src/mdtest_snippet.py:11:4
   |
11 | if "a" in "a":
   |    ^^^^^^^^^^
help: Convert to equality test
   |
10 | # snapshot: single-item-membership-test
   - if "a" in "a":
11 + if "a" == "a":
12 |     print("Single-element string")
   |
note: This is an unsafe fix and may change runtime behavior
```

`not in` becomes inequality; a separate `not` operator remains outside the rewritten comparison.

```py
# snapshot: single-item-membership-test
if 1 not in (1,):
    print("Check `not in` membership test")
```

```snapshot
error[FURB171]: Membership test against single-item container
  --> src/mdtest_snippet.py:14:4
   |
14 | if 1 not in (1,):
   |    ^^^^^^^^^^^^^
help: Convert to inequality test
   |
13 | # snapshot: single-item-membership-test
   - if 1 not in (1,):
14 + if 1 != 1:
15 |     print("Check `not in` membership test")
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: single-item-membership-test
if not 1 in (1,):
    print("Check the negated membership test")
```

```snapshot
error[FURB171]: Membership test against single-item container
  --> src/mdtest_snippet.py:17:8
   |
17 | if not 1 in (1,):
   |        ^^^^^^^^^
help: Convert to equality test
   |
16 | # snapshot: single-item-membership-test
   - if not 1 in (1,):
17 + if not 1 == 1:
18 |     print("Check the negated membership test")
   |
note: This is an unsafe fix and may change runtime behavior
```

Larger containers, other comparison operators, and a starred set element are left unchanged.

```py
if 1 in (1, 2):
    pass

if 1 in [1, 2]:
    pass

if 1 in {1, 2}:
    pass

if "a" in "ab":
    pass

if 1 == (1,):
    pass

if 1 > [1]:
    pass

if 1 is {1}:
    pass

if "a" == "a":
    pass

if 1 in {*[1]}:
    pass
```

## Comments around the item

Comments and nested parentheses around the single item are handled by the unsafe rewrite. This
includes membership inside a lambda passed through a chained call. See [the comment
regression](https://github.com/astral-sh/ruff/issues/10063).

```py
# snapshot: single-item-membership-test
_ = a in (
    # Foo
    b,
)
```

```snapshot
error[FURB171]: Membership test against single-item container
 --> src/mdtest_snippet.py:2:5
  |
2 |   _ = a in (
  |  _____^
3 | |     # Foo
4 | |     b,
5 | | )
  | |_^
help: Convert to equality test
  |
1 | # snapshot: single-item-membership-test
  - _ = a in (
  -     # Foo
  -     b,
  - )
2 + _ = a == b
3 | # snapshot: single-item-membership-test
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: single-item-membership-test
_ = a in (  # Foo1
    (  # Foo2
    # Foo3
        (  # Tuple
            (  # Bar
       (b
        # Bar
        )
  )
       # Foo4
            # Foo5
     ,
       )
        # Foo6
    )
)

```

<!-- fmt:on -->

```snapshot
error[FURB171]: Membership test against single-item container
  --> src/mdtest_snippet.py:7:5
   |
 7 |   _ = a in (  # Foo1
   |  _____^
 8 | |     (  # Foo2
 9 | |     # Foo3
10 | |         (  # Tuple
11 | |             (  # Bar
12 | |        (b
13 | |         # Bar
14 | |         )
15 | |   )
16 | |        # Foo4
17 | |             # Foo5
18 | |      ,
19 | |        )
20 | |         # Foo6
21 | |     )
22 | | )
   | |_^
help: Convert to equality test
   |
6  | # snapshot: single-item-membership-test
   - _ = a in (  # Foo1
   -     (  # Foo2
   -     # Foo3
   -         (  # Tuple
   -             (  # Bar
7  + _ = a == (  # Bar
8  |        (b
9  |         # Bar
10 |         )
11 |   )
   -        # Foo4
   -             # Foo5
   -      ,
   -        )
   -         # Foo6
   -     )
   - )
12 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
foo = (
    lorem()
        .ipsum()
        # snapshot: single-item-membership-test
        .dolor(lambda sit: sit in (
            # Foo1
            # Foo2
            amet,
        ))
)

```

<!-- fmt:on -->

```snapshot
error[FURB171]: Membership test against single-item container
  --> src/mdtest_snippet.py:28:28
   |
28 |           .dolor(lambda sit: sit in (
   |  ____________________________^
29 | |             # Foo1
30 | |             # Foo2
31 | |             amet,
32 | |         ))
   | |_________^
help: Convert to equality test
   |
27 |         # snapshot: single-item-membership-test
   -         .dolor(lambda sit: sit in (
   -             # Foo1
   -             # Foo2
   -             amet,
   -         ))
28 +         .dolor(lambda sit: sit == amet)
29 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
foo = (
    lorem()
        .ipsum()
        # snapshot: single-item-membership-test
        .dolor(lambda sit: sit in (
            (
                # Foo1
                # Foo2
                amet
            ),
        ))
)

```

<!-- fmt:on -->

```snapshot
error[FURB171]: Membership test against single-item container
  --> src/mdtest_snippet.py:39:28
   |
39 |           .dolor(lambda sit: sit in (
   |  ____________________________^
40 | |             (
41 | |                 # Foo1
42 | |                 # Foo2
43 | |                 amet
44 | |             ),
45 | |         ))
   | |_________^
help: Convert to equality test
   |
38 |         # snapshot: single-item-membership-test
   -         .dolor(lambda sit: sit in (
   -             (
39 +         .dolor(lambda sit: sit == (
40 |                 # Foo1
41 |                 # Foo2
42 |                 amet
   -             ),
   -         ))
43 +             ))
44 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

## NaN and custom equality

A container can recognize an identical NaN object even though NaN is not equal to itself. A custom
`__eq__` can also return a non-boolean value. These examples illustrate why all the suggested
comparisons are unsafe. See [the equality
regression](https://github.com/astral-sh/ruff/issues/20255).

```py
import math

# snapshot: single-item-membership-test
if math.nan in [math.nan]:
    print("This is True")

# snapshot: single-item-membership-test
if math.nan in (math.nan,):
    print("This is True")

# snapshot: single-item-membership-test
if math.nan in {math.nan}:
    print("This is True")
```

```snapshot
error[FURB171]: Membership test against single-item container
 --> src/mdtest_snippet.py:4:4
  |
4 | if math.nan in [math.nan]:
  |    ^^^^^^^^^^^^^^^^^^^^^^
help: Convert to equality test
  |
3 | # snapshot: single-item-membership-test
  - if math.nan in [math.nan]:
4 + if math.nan == math.nan:
5 |     print("This is True")
  |
note: This is an unsafe fix and may change runtime behavior


error[FURB171]: Membership test against single-item container
 --> src/mdtest_snippet.py:8:4
  |
8 | if math.nan in (math.nan,):
  |    ^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to equality test
  |
7 | # snapshot: single-item-membership-test
  - if math.nan in (math.nan,):
8 + if math.nan == math.nan:
9 |     print("This is True")
  |
note: This is an unsafe fix and may change runtime behavior


error[FURB171]: Membership test against single-item container
  --> src/mdtest_snippet.py:12:4
   |
12 | if math.nan in {math.nan}:
   |    ^^^^^^^^^^^^^^^^^^^^^^
help: Convert to equality test
   |
11 | # snapshot: single-item-membership-test
   - if math.nan in {math.nan}:
12 + if math.nan == math.nan:
13 |     print("This is True")
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
class CustomEq:
    def __eq__(self, other):
        return "custom"


obj = CustomEq()
# snapshot: single-item-membership-test
if obj in [CustomEq()]:
    pass

# snapshot: single-item-membership-test
if obj in (CustomEq(),):
    pass

# snapshot: single-item-membership-test
if obj in {CustomEq()}:
    pass
```

```snapshot
error[FURB171]: Membership test against single-item container
  --> src/mdtest_snippet.py:21:4
   |
21 | if obj in [CustomEq()]:
   |    ^^^^^^^^^^^^^^^^^^^
help: Convert to equality test
   |
20 | # snapshot: single-item-membership-test
   - if obj in [CustomEq()]:
21 + if obj == CustomEq():
22 |     pass
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB171]: Membership test against single-item container
  --> src/mdtest_snippet.py:25:4
   |
25 | if obj in (CustomEq(),):
   |    ^^^^^^^^^^^^^^^^^^^^
help: Convert to equality test
   |
24 | # snapshot: single-item-membership-test
   - if obj in (CustomEq(),):
25 + if obj == CustomEq():
26 |     pass
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB171]: Membership test against single-item container
  --> src/mdtest_snippet.py:29:4
   |
29 | if obj in {CustomEq()}:
   |    ^^^^^^^^^^^^^^^^^^^
help: Convert to equality test
   |
28 | # snapshot: single-item-membership-test
   - if obj in {CustomEq()}:
29 + if obj == CustomEq():
30 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

## Set constructors

The same check recognizes singleton literals passed to `set` or `frozenset`, including nested
constructors.

```py
# snapshot: single-item-membership-test
if 1 in set([1]):
    print("Single-element set")

# snapshot: single-item-membership-test
if 1 in set((1,)):
    print("Single-element set")

# snapshot: single-item-membership-test
if 1 in set({1}):
    print("Single-element set")
```

```snapshot
error[FURB171]: Membership test against single-item container
 --> src/mdtest_snippet.py:2:4
  |
2 | if 1 in set([1]):
  |    ^^^^^^^^^^^^^
help: Convert to equality test
  |
1 | # snapshot: single-item-membership-test
  - if 1 in set([1]):
2 + if 1 == 1:
3 |     print("Single-element set")
  |
note: This is an unsafe fix and may change runtime behavior


error[FURB171]: Membership test against single-item container
 --> src/mdtest_snippet.py:6:4
  |
6 | if 1 in set((1,)):
  |    ^^^^^^^^^^^^^^
help: Convert to equality test
  |
5 | # snapshot: single-item-membership-test
  - if 1 in set((1,)):
6 + if 1 == 1:
7 |     print("Single-element set")
  |
note: This is an unsafe fix and may change runtime behavior


error[FURB171]: Membership test against single-item container
  --> src/mdtest_snippet.py:10:4
   |
10 | if 1 in set({1}):
   |    ^^^^^^^^^^^^^
help: Convert to equality test
   |
9  | # snapshot: single-item-membership-test
   - if 1 in set({1}):
10 + if 1 == 1:
11 |     print("Single-element set")
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: single-item-membership-test
if 1 in frozenset([1]):
    print("Single-element set")

# error: [single-item-membership-test] "Membership test against single-item container"
if 1 in frozenset((1,)):
    print("Single-element set")

# error: [single-item-membership-test] "Membership test against single-item container"
if 1 in frozenset({1}):
    print("Single-element set")

# snapshot: single-item-membership-test
if 1 in set(set([1])):
    print("Recursive solution")
```

```snapshot
error[FURB171]: Membership test against single-item container
  --> src/mdtest_snippet.py:13:4
   |
13 | if 1 in frozenset([1]):
   |    ^^^^^^^^^^^^^^^^^^^
help: Convert to equality test
   |
12 | # snapshot: single-item-membership-test
   - if 1 in frozenset([1]):
13 + if 1 == 1:
14 |     print("Single-element set")
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB171]: Membership test against single-item container
  --> src/mdtest_snippet.py:25:4
   |
25 | if 1 in set(set([1])):
   |    ^^^^^^^^^^^^^^^^^^
help: Convert to equality test
   |
24 | # snapshot: single-item-membership-test
   - if 1 in set(set([1])):
25 + if 1 == 1:
26 |     print("Recursive solution")
   |
note: This is an unsafe fix and may change runtime behavior
```

Multiple elements, invalid constructor arguments, and a generator expression remain unchanged.

```py
if 1 in set((1, 2)):
    pass

if 1 in set([1, 2]):
    pass

if 1 in set({1, 2}):
    pass

if 1 in frozenset((1, 2)):
    pass

if 1 in frozenset([1, 2]):
    pass

if 1 in frozenset({1, 2}):
    pass

if 1 in set(
    1,
):
    pass

if 1 in set(1, 2):
    pass

if 1 in set((x for x in range(2))):
    pass
```

## NaN in set constructors

Wrapping NaN in `set` or `frozenset` still requires an unsafe fix.

```py
import math

# snapshot: single-item-membership-test
if math.nan in set([math.nan]):
    print("This should be marked unsafe")

# snapshot: single-item-membership-test
if math.nan in frozenset([math.nan]):
    print("This should be marked unsafe")
```

```snapshot
error[FURB171]: Membership test against single-item container
 --> src/mdtest_snippet.py:4:4
  |
4 | if math.nan in set([math.nan]):
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to equality test
  |
3 | # snapshot: single-item-membership-test
  - if math.nan in set([math.nan]):
4 + if math.nan == math.nan:
5 |     print("This should be marked unsafe")
  |
note: This is an unsafe fix and may change runtime behavior


error[FURB171]: Membership test against single-item container
 --> src/mdtest_snippet.py:8:4
  |
8 | if math.nan in frozenset([math.nan]):
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to equality test
  |
7 | # snapshot: single-item-membership-test
  - if math.nan in frozenset([math.nan]):
8 + if math.nan == math.nan:
9 |     print("This should be marked unsafe")
  |
note: This is an unsafe fix and may change runtime behavior
```

## Continued membership comparisons

A continued `not in` comparison against one item can use `!=`, preserving any expression outside the comparison.

```py
foo = object()
```

<!-- fmt:off -->

```py
def _():
    # snapshot: single-item-membership-test
    if foo not \
        in [
        # Before
        bar
        # After
    ]: ...
```

```snapshot
error[FURB171]: Membership test against single-item container
 --> src/mdtest_snippet.py:4:8
  |
4 |       if foo not \
  |  ________^
5 | |         in [
6 | |         # Before
7 | |         bar
8 | |         # After
9 | |     ]: ...
  | |_____^
help: Convert to inequality test
  |
3 |     # snapshot: single-item-membership-test
  -     if foo not \
  -         in [
  -         # Before
  -         bar
  -         # After
  -     ]: ...
4 +     if foo != bar: ...
5 | def _():
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
def _():
    # snapshot: single-item-membership-test
    if foo not \
        in [
        # Before
        bar
        # After
    ] and \
        0 < 1: ...
```

```snapshot
error[FURB171]: Membership test against single-item container
  --> src/mdtest_snippet.py:12:8
   |
12 |       if foo not \
   |  ________^
13 | |         in [
14 | |         # Before
15 | |         bar
16 | |         # After
17 | |     ] and \
   | |_____^
help: Convert to inequality test
   |
11 |     # snapshot: single-item-membership-test
   -     if foo not \
   -         in [
   -         # Before
   -         bar
   -         # After
   -     ] and \
12 +     if foo != bar and \
13 |         0 < 1: ...
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Membership in a continued expression

The fix replaces the continued membership expression and removes comments inside its one-item
container.

<!-- fmt:off -->

```py
foo = lorem() \
    .ipsum() \
    .dolor(lambda sit: sit in (  # snapshot: single-item-membership-test
        # Foo1
        # Foo2
        amet,
    ))
```

```snapshot
error[FURB171]: Membership test against single-item container
 --> src/mdtest_snippet.py:3:24
  |
3 |       .dolor(lambda sit: sit in (  # snapshot: single-item-membership-test
  |  ________________________^
4 | |         # Foo1
5 | |         # Foo2
6 | |         amet,
7 | |     ))
  | |_____^
help: Convert to equality test
  |
2 |     .ipsum() \
  -     .dolor(lambda sit: sit in (  # snapshot: single-item-membership-test
  -         # Foo1
  -         # Foo2
  -         amet,
  -     ))
3 +     .dolor(lambda sit: sit == amet)
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
