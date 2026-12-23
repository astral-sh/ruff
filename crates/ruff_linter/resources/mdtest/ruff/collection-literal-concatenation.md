# `collection-literal-concatenation` (`RUF005`)

```toml
target-version = "py315"
lint.select = ["RUF005"]
```

## Concatenation and unpacking

A concatenation involving a list literal can use iterable unpacking. Ruff reports it without a fix
when replacing the expression would discard a comment.

<!-- fmt:off -->

```py
# snapshot: collection-literal-concatenation
foo + [  # This will be preserved.
]
```

```snapshot
error[RUF005]: Consider `[*foo]` instead of concatenation
 --> src/mdtest_snippet.py:2:1
  |
2 | / foo + [  # This will be preserved.
3 | | ]
  | |_^
help: Replace with `[*foo]`
```

<!-- fmt:on -->

The same restriction applies when the left list already contains an unpacked iterable.

<!-- fmt:off -->

```py
# snapshot: collection-literal-concatenation
[*foo] + [  # This will be preserved.
]
```

```snapshot
error[RUF005]: Consider `[*foo]` instead of concatenation
 --> src/mdtest_snippet.py:5:1
  |
5 | / [*foo] + [  # This will be preserved.
6 | | ]
  | |_^
help: Replace with `[*foo]`
```

<!-- fmt:on -->

Comments within either literal are retained in the example, and the commented concatenation is
diagnosed without a fix.

```py
first = [
    # The order
    1,  # here
    2,  # is
    # extremely
    3,  # critical
    # to preserve
]
# snapshot: collection-literal-concatenation
second = first + [
    # please
    4,
    # don't
    5,
    # touch
    6,
]
```

```snapshot
error[RUF005]: Consider `[*first, 4, 5, 6]` instead of concatenation
  --> src/mdtest_snippet.py:16:10
   |
16 |   second = first + [
   |  __________^
17 | |     # please
18 | |     4,
19 | |     # don't
20 | |     5,
21 | |     # touch
22 | |     6,
23 | | ]
   | |_^
help: Replace with `[*first, 4, 5, 6]`
```

The remaining examples share a callable and ordinary list and tuple bindings.

```py
class Fun:
    words = ("how", "fun!")

    def yay(self):
        return self.words


yay = Fun().yay

foo = [4, 5, 6]
```

An unsafe fix incorporates the other operand into a list or tuple literal.

```py
# snapshot: collection-literal-concatenation
bar = [1, 2, 3] + foo
zoob = tuple(bar)
# snapshot: collection-literal-concatenation
quux = (7, 8, 9) + zoob
```

```snapshot
error[RUF005]: Consider `[1, 2, 3, *foo]` instead of concatenation
  --> src/mdtest_snippet.py:35:7
   |
35 | bar = [1, 2, 3] + foo
   |       ^^^^^^^^^^^^^^^
help: Replace with `[1, 2, 3, *foo]`
   |
34 | # snapshot: collection-literal-concatenation
   - bar = [1, 2, 3] + foo
35 + bar = [1, 2, 3, *foo]
36 | zoob = tuple(bar)
   |
note: This is an unsafe fix and may change runtime behavior

error[RUF005]: Consider `(7, 8, 9, *zoob)` instead of concatenation
  --> src/mdtest_snippet.py:38:8
   |
38 | quux = (7, 8, 9) + zoob
   |        ^^^^^^^^^^^^^^^^
help: Replace with `(7, 8, 9, *zoob)`
   |
37 | # snapshot: collection-literal-concatenation
   - quux = (7, 8, 9) + zoob
38 + quux = (7, 8, 9, *zoob)
39 | # snapshot: collection-literal-concatenation
   |
note: This is an unsafe fix and may change runtime behavior
```

The iterable can appear before the literal as well.

```py
# snapshot: collection-literal-concatenation
spam = quux + (10, 11, 12)
spom = list(spam)
# snapshot: collection-literal-concatenation
eggs = spom + [13, 14, 15]
```

```snapshot
error[RUF005]: Consider `(*quux, 10, 11, 12)` instead of concatenation
  --> src/mdtest_snippet.py:40:8
   |
40 | spam = quux + (10, 11, 12)
   |        ^^^^^^^^^^^^^^^^^^^
help: Replace with `(*quux, 10, 11, 12)`
   |
39 | # snapshot: collection-literal-concatenation
   - spam = quux + (10, 11, 12)
40 + spam = (*quux, 10, 11, 12)
41 | spom = list(spam)
   |
note: This is an unsafe fix and may change runtime behavior

error[RUF005]: Consider `[*spom, 13, 14, 15]` instead of concatenation
  --> src/mdtest_snippet.py:43:8
   |
43 | eggs = spom + [13, 14, 15]
   |        ^^^^^^^^^^^^^^^^^^^
help: Replace with `[*spom, 13, 14, 15]`
   |
42 | # snapshot: collection-literal-concatenation
   - eggs = spom + [13, 14, 15]
43 + eggs = [*spom, 13, 14, 15]
44 | # snapshot: collection-literal-concatenation
   |
note: This is an unsafe fix and may change runtime behavior
```

Calls and attributes are unpacked without evaluating them twice.

```py
# snapshot: collection-literal-concatenation
elatement = ("we all say",) + yay()
# snapshot: collection-literal-concatenation
excitement = ("we all think",) + Fun().yay()
# snapshot: collection-literal-concatenation
astonishment = ("we all feel",) + Fun.words
```

```snapshot
error[RUF005]: Consider `("we all say", *yay())` instead of concatenation
  --> src/mdtest_snippet.py:45:13
   |
45 | elatement = ("we all say",) + yay()
   |             ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `("we all say", *yay())`
   |
44 | # snapshot: collection-literal-concatenation
   - elatement = ("we all say",) + yay()
45 + elatement = ("we all say", *yay())
46 | # snapshot: collection-literal-concatenation
   |
note: This is an unsafe fix and may change runtime behavior

error[RUF005]: Consider `("we all think", *Fun().yay())` instead of concatenation
  --> src/mdtest_snippet.py:47:14
   |
47 | excitement = ("we all think",) + Fun().yay()
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `("we all think", *Fun().yay())`
   |
46 | # snapshot: collection-literal-concatenation
   - excitement = ("we all think",) + Fun().yay()
47 + excitement = ("we all think", *Fun().yay())
48 | # snapshot: collection-literal-concatenation
   |
note: This is an unsafe fix and may change runtime behavior

error[RUF005]: Consider `("we all feel", *Fun.words)` instead of concatenation
  --> src/mdtest_snippet.py:49:16
   |
49 | astonishment = ("we all feel",) + Fun.words
   |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `("we all feel", *Fun.words)`
   |
48 | # snapshot: collection-literal-concatenation
   - astonishment = ("we all feel",) + Fun.words
49 + astonishment = ("we all feel", *Fun.words)
50 | # snapshot: collection-literal-concatenation
   |
note: This is an unsafe fix and may change runtime behavior
```

A nested concatenation can produce more than one independently highlighted suggestion.

```py
# snapshot: collection-literal-concatenation
# snapshot: collection-literal-concatenation
chain = ["a", "b", "c"] + eggs + list(("yes", "no", "pants") + zoob)
```

```snapshot
error[RUF005]: Consider iterable unpacking instead of concatenation
  --> src/mdtest_snippet.py:52:9
   |
52 | chain = ["a", "b", "c"] + eggs + list(("yes", "no", "pants") + zoob)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with iterable unpacking
   |
51 | # snapshot: collection-literal-concatenation
   - chain = ["a", "b", "c"] + eggs + list(("yes", "no", "pants") + zoob)
52 + chain = ["a", "b", "c", *eggs, *list(("yes", "no", "pants") + zoob)]
53 |
   |
note: This is an unsafe fix and may change runtime behavior

error[RUF005]: Consider `("yes", "no", "pants", *zoob)` instead of concatenation
  --> src/mdtest_snippet.py:52:39
   |
52 | chain = ["a", "b", "c"] + eggs + list(("yes", "no", "pants") + zoob)
   |                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `("yes", "no", "pants", *zoob)`
   |
51 | # snapshot: collection-literal-concatenation
   - chain = ["a", "b", "c"] + eggs + list(("yes", "no", "pants") + zoob)
52 + chain = ["a", "b", "c"] + eggs + list(("yes", "no", "pants", *zoob))
53 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Empty literals and multiline displays are handled too.

<!-- fmt:off -->

```py

# snapshot: collection-literal-concatenation
baz = () + zoob

# snapshot: collection-literal-concatenation
[] + foo + [
]
```

```snapshot
error[RUF005]: Consider `(*zoob,)` instead of concatenation
  --> src/mdtest_snippet.py:55:7
   |
55 | baz = () + zoob
   |       ^^^^^^^^^
help: Replace with `(*zoob,)`
   |
54 | # snapshot: collection-literal-concatenation
   - baz = () + zoob
55 + baz = (*zoob,)
56 |
   |
note: This is an unsafe fix and may change runtime behavior

error[RUF005]: Consider `[*foo]` instead of concatenation
  --> src/mdtest_snippet.py:58:1
   |
58 | / [] + foo + [
59 | | ]
   | |_^
help: Replace with `[*foo]`
   |
57 | # snapshot: collection-literal-concatenation
   - [] + foo + [
   - ]
58 + [*foo]
59 | # snapshot: collection-literal-concatenation
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Longer chains preserve the order of their operands.

```py
# snapshot: collection-literal-concatenation
pylint_call = [sys.executable, "-m", "pylint"] + args + [path]
# snapshot: collection-literal-concatenation
pylint_call_tuple = (sys.executable, "-m", "pylint") + args + (path, path2)
# snapshot: collection-literal-concatenation
b = a + [2, 3] + [4]
```

```snapshot
error[RUF005]: Consider `[sys.executable, "-m", "pylint", *args, path]` instead of concatenation
  --> src/mdtest_snippet.py:61:15
   |
61 | pylint_call = [sys.executable, "-m", "pylint"] + args + [path]
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `[sys.executable, "-m", "pylint", *args, path]`
   |
60 | # snapshot: collection-literal-concatenation
   - pylint_call = [sys.executable, "-m", "pylint"] + args + [path]
61 + pylint_call = [sys.executable, "-m", "pylint", *args, path]
62 | # snapshot: collection-literal-concatenation
   |
note: This is an unsafe fix and may change runtime behavior

error[RUF005]: Consider iterable unpacking instead of concatenation
  --> src/mdtest_snippet.py:63:21
   |
63 | pylint_call_tuple = (sys.executable, "-m", "pylint") + args + (path, path2)
   |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with iterable unpacking
   |
62 | # snapshot: collection-literal-concatenation
   - pylint_call_tuple = (sys.executable, "-m", "pylint") + args + (path, path2)
63 + pylint_call_tuple = (sys.executable, "-m", "pylint", *args, path, path2)
64 | # snapshot: collection-literal-concatenation
   |
note: This is an unsafe fix and may change runtime behavior

error[RUF005]: Consider `[*a, 2, 3, 4]` instead of concatenation
  --> src/mdtest_snippet.py:65:5
   |
65 | b = a + [2, 3] + [4]
   |     ^^^^^^^^^^^^^^^^
help: Replace with `[*a, 2, 3, 4]`
   |
64 | # snapshot: collection-literal-concatenation
   - b = a + [2, 3] + [4]
65 + b = [*a, 2, 3, 4]
66 | # snapshot: collection-literal-concatenation
   |
note: This is an unsafe fix and may change runtime behavior
```

A fix inside an f-string preserves its non-preferred quote style.

```py
# snapshot: collection-literal-concatenation
f"{a() + ['b']}"
```

```snapshot
error[RUF005]: Consider `[*a(), 'b']` instead of concatenation
  --> src/mdtest_snippet.py:67:4
   |
67 | f"{a() + ['b']}"
   |    ^^^^^^^^^^^
help: Replace with `[*a(), 'b']`
   |
66 | # snapshot: collection-literal-concatenation
   - f"{a() + ['b']}"
67 + f"{[*a(), 'b']}"
68 | a = (1,) + [2]
   |
note: This is an unsafe fix and may change runtime behavior
```

Concatenating different collection types is not rewritten.

```py
a = (1,) + [2]
a = [1, 2] + (3, 4)
a = ([1, 2, 3] + b) + (4, 5, 6)
```

Slices can be unpacked on either side of a list literal. Index operations are not treated as slices.

```py
# snapshot: collection-literal-concatenation
slicing1 = foo[:1] + [7, 8, 9]
# snapshot: collection-literal-concatenation
slicing2 = [7, 8, 9] + bar[1:]
# snapshot: collection-literal-concatenation
slicing3 = foo[:1] + [7, 8, 9] + bar[1:]
indexing = (
    foo[0] + [7, 8, 9] + bar[1]
)  # Not changed; looks a little suspect for concatenation.
```

```snapshot
error[RUF005]: Consider `[*foo[:1], 7, 8, 9]` instead of concatenation
  --> src/mdtest_snippet.py:72:12
   |
72 | slicing1 = foo[:1] + [7, 8, 9]
   |            ^^^^^^^^^^^^^^^^^^^
help: Replace with `[*foo[:1], 7, 8, 9]`
   |
71 | # snapshot: collection-literal-concatenation
   - slicing1 = foo[:1] + [7, 8, 9]
72 + slicing1 = [*foo[:1], 7, 8, 9]
73 | # snapshot: collection-literal-concatenation
   |
note: This is an unsafe fix and may change runtime behavior

error[RUF005]: Consider `[7, 8, 9, *bar[1:]]` instead of concatenation
  --> src/mdtest_snippet.py:74:12
   |
74 | slicing2 = [7, 8, 9] + bar[1:]
   |            ^^^^^^^^^^^^^^^^^^^
help: Replace with `[7, 8, 9, *bar[1:]]`
   |
73 | # snapshot: collection-literal-concatenation
   - slicing2 = [7, 8, 9] + bar[1:]
74 + slicing2 = [7, 8, 9, *bar[1:]]
75 | # snapshot: collection-literal-concatenation
   |
note: This is an unsafe fix and may change runtime behavior

error[RUF005]: Consider `[*foo[:1], 7, 8, 9, *bar[1:]]` instead of concatenation
  --> src/mdtest_snippet.py:76:12
   |
76 | slicing3 = foo[:1] + [7, 8, 9] + bar[1:]
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `[*foo[:1], 7, 8, 9, *bar[1:]]`
   |
75 | # snapshot: collection-literal-concatenation
   - slicing3 = foo[:1] + [7, 8, 9] + bar[1:]
76 + slicing3 = [*foo[:1], 7, 8, 9, *bar[1:]]
77 | indexing = (
   |
note: This is an unsafe fix and may change runtime behavior
```

## Multiline collections

Unpacking into a multiline tuple keeps the indentation of the elements inside the call.

<!-- fmt:off -->

```py
register(
    # snapshot: collection-literal-concatenation
    defaults
    + (
        case(1),
        case(2),
    ),
)
```

```snapshot
error[RUF005]: Consider `(*defaults, case(1), case(2))` instead of concatenation
 --> src/mdtest_snippet.py:3:5
  |
3 | /     defaults
4 | |     + (
5 | |         case(1),
6 | |         case(2),
7 | |     ),
  | |_____^
help: Replace with `(*defaults, case(1), case(2))`
  |
2 |     # snapshot: collection-literal-concatenation
  -     defaults
  -     + (
3 +     (
4 +         *defaults,
5 |         case(1),
  |
note: This is an unsafe fix and may change runtime behavior
```

The fix preserves grouping parentheses and nested line breaks when merging multiple lists.

```py
# snapshot: collection-literal-concatenation
values = [
    (x for x in items),
] + others + [
    call(
        arg,
    ),
    *more,
]
```

```snapshot
error[RUF005]: Consider `[(x for x in items), *others, call(arg), *more]` instead of concatenation
  --> src/mdtest_snippet.py:10:10
   |
10 |   values = [
   |  __________^
11 | |     (x for x in items),
12 | | ] + others + [
13 | |     call(
14 | |         arg,
15 | |     ),
16 | |     *more,
17 | | ]
   | |_^
help: Replace with `[(x for x in items), *others, call(arg), *more]`
   |
11 |     (x for x in items),
   - ] + others + [
12 +     *others,
13 |     call(
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

When only the operands start on separate lines, the fix uses the file's indentation style.

<!-- fmt:off -->

```py
def build():
    return (
        # snapshot: collection-literal-concatenation
        [first]
        + items[1:]
    )
```

```snapshot
error[RUF005]: Consider `[first, *items[1:]]` instead of concatenation
  --> src/mdtest_snippet.py:21:9
   |
21 | /         [first]
22 | |         + items[1:]
   | |___________________^
help: Replace with `[first, *items[1:]]`
   |
20 |         # snapshot: collection-literal-concatenation
   -         [first]
   -         + items[1:]
21 +         [
22 +             first,
23 +             *items[1:],
24 +         ]
25 |     )
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
