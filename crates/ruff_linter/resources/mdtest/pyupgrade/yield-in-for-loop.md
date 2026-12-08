# `yield-in-for-loop` (`UP028`)

```toml
target-version = "py315"
lint.select = ["UP028"]
```

## Delegating iteration

A generator that yields each loop target unchanged can use `yield from`. Ruff marks the rewrite
unsafe because delegation can expose additional generator methods.

```py
def f():
    # snapshot: yield-in-for-loop
    for x in y:
        yield x
```

```snapshot
error[UP028]: Replace `yield` over `for` loop with `yield from`
 --> src/mdtest_snippet.py:3:5
  |
3 | /     for x in y:
4 | |         yield x
  | |_______________^
help: Replace with `yield from`
  |
2 |     # snapshot: yield-in-for-loop
  -     for x in y:
  -         yield x
3 +     yield from y
4 | def g():
  |
note: This is an unsafe fix and may change runtime behavior
```

Unpacked targets are recognized when the yielded tuple keeps the same order.

```py
def g():
    # snapshot: yield-in-for-loop
    for x, y in z:
        yield (x, y)
```

```snapshot
error[UP028]: Replace `yield` over `for` loop with `yield from`
 --> src/mdtest_snippet.py:7:5
  |
7 | /     for x, y in z:
8 | |         yield (x, y)
  | |____________________^
help: Replace with `yield from`
  |
6 |     # snapshot: yield-in-for-loop
  -     for x, y in z:
  -         yield (x, y)
7 +     yield from z
8 | def h():
  |
note: This is an unsafe fix and may change runtime behavior
```

Literal iterables and comprehensions are handled in the same way.

```py
def h():
    # snapshot: yield-in-for-loop
    for x in [1, 2, 3]:
        yield x
```

```snapshot
error[UP028]: Replace `yield` over `for` loop with `yield from`
  --> src/mdtest_snippet.py:11:5
   |
11 | /     for x in [1, 2, 3]:
12 | |         yield x
   | |_______________^
help: Replace with `yield from`
   |
10 |     # snapshot: yield-in-for-loop
   -     for x in [1, 2, 3]:
   -         yield x
11 +     yield from [1, 2, 3]
12 | def i():
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def i():
    # snapshot: yield-in-for-loop
    for x in {x for x in y}:
        yield x
```

```snapshot
error[UP028]: Replace `yield` over `for` loop with `yield from`
  --> src/mdtest_snippet.py:15:5
   |
15 | /     for x in {x for x in y}:
16 | |         yield x
   | |_______________^
help: Replace with `yield from`
   |
14 |     # snapshot: yield-in-for-loop
   -     for x in {x for x in y}:
   -         yield x
15 +     yield from {x for x in y}
16 | def j():
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def j():
    # snapshot: yield-in-for-loop
    for x in (1, 2, 3):
        yield x
```

```snapshot
error[UP028]: Replace `yield` over `for` loop with `yield from`
  --> src/mdtest_snippet.py:19:5
   |
19 | /     for x in (1, 2, 3):
20 | |         yield x
   | |_______________^
help: Replace with `yield from`
   |
18 |     # snapshot: yield-in-for-loop
   -     for x in (1, 2, 3):
   -         yield x
19 +     yield from (1, 2, 3)
20 | def k():
   |
note: This is an unsafe fix and may change runtime behavior
```

Dictionary iteration and nested literal iterables are recognized as well.

```py
def k():
    # snapshot: yield-in-for-loop
    for x, y in {3: "x", 6: "y"}:
        yield x, y
```

```snapshot
error[UP028]: Replace `yield` over `for` loop with `yield from`
  --> src/mdtest_snippet.py:23:5
   |
23 | /     for x, y in {3: "x", 6: "y"}:
24 | |         yield x, y
   | |__________________^
help: Replace with `yield from`
   |
22 |     # snapshot: yield-in-for-loop
   -     for x, y in {3: "x", 6: "y"}:
   -         yield x, y
23 +     yield from {3: "x", 6: "y"}
24 | def f():  # Comment one\n'
   |
note: This is an unsafe fix and may change runtime behavior
```

The unsafe rewrite carries comments on the iterable and yielded value forward, but can discard
comments attached to the removed loop syntax.

```py
def f():  # Comment one\n'
    # Comment two\n'
    # snapshot: yield-in-for-loop
    for x, y in {  # Comment three\n'
        3: "x",  # Comment four\n'
        # Comment five\n'
        6: "y",  # Comment six\n'
    }:  # Comment seven\n'
        # Comment eight\n'
        yield x, y  # Comment nine\n'
        # Comment ten',
```

```snapshot
error[UP028]: Replace `yield` over `for` loop with `yield from`
  --> src/mdtest_snippet.py:28:5
   |
28 | /     for x, y in {  # Comment three\n'
29 | |         3: "x",  # Comment four\n'
30 | |         # Comment five\n'
31 | |         6: "y",  # Comment six\n'
32 | |     }:  # Comment seven\n'
33 | |         # Comment eight\n'
34 | |         yield x, y  # Comment nine\n'
   | |__________________^
help: Replace with `yield from`
   |
27 |     # snapshot: yield-in-for-loop
   -     for x, y in {  # Comment three\n'
28 +     yield from {  # Comment three\n'
29 |         3: "x",  # Comment four\n'
30 |         # Comment five\n'
31 |         6: "y",  # Comment six\n'
   -     }:  # Comment seven\n'
   -         # Comment eight\n'
   -         yield x, y  # Comment nine\n'
32 +     }  # Comment nine\n'
33 |         # Comment ten',
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def f():
    # snapshot: yield-in-for-loop
    for x, y in [{3: (3, [44, "long ss"]), 6: "y"}]:
        yield x, y
```

```snapshot
error[UP028]: Replace `yield` over `for` loop with `yield from`
  --> src/mdtest_snippet.py:38:5
   |
38 | /     for x, y in [{3: (3, [44, "long ss"]), 6: "y"}]:
39 | |         yield x, y
   | |__________________^
help: Replace with `yield from`
   |
37 |     # snapshot: yield-in-for-loop
   -     for x, y in [{3: (3, [44, "long ss"]), 6: "y"}]:
   -         yield x, y
38 +     yield from [{3: (3, [44, "long ss"]), 6: "y"}]
39 | def f():
   |
note: This is an unsafe fix and may change runtime behavior
```

The iterable can also be a call.

```py
def f():
    # snapshot: yield-in-for-loop
    for x, y in z():
        yield x, y
```

```snapshot
error[UP028]: Replace `yield` over `for` loop with `yield from`
  --> src/mdtest_snippet.py:42:5
   |
42 | /     for x, y in z():
43 | |         yield x, y
   | |__________________^
help: Replace with `yield from`
   |
41 |     # snapshot: yield-in-for-loop
   -     for x, y in z():
   -         yield x, y
42 +     yield from z()
43 | def f():
   |
note: This is an unsafe fix and may change runtime behavior
```

In a nested generator, the comment before the loop remains, and the yielded value’s trailing
comment moves to the delegation. The intervening body comment is discarded.

```py
def f():
    def func():
        # This comment is preserved\n'
        # snapshot: yield-in-for-loop
        for x, y in z():  # Comment one\n'
            # Comment two\n'
            yield x, y  # Comment three\n'
            # Comment four\n'


# Comment\n'
def g():
    print(3)
```

```snapshot
error[UP028]: Replace `yield` over `for` loop with `yield from`
  --> src/mdtest_snippet.py:48:9
   |
48 | /         for x, y in z():  # Comment one\n'
49 | |             # Comment two\n'
50 | |             yield x, y  # Comment three\n'
   | |______________________^
help: Replace with `yield from`
   |
47 |         # snapshot: yield-in-for-loop
   -         for x, y in z():  # Comment one\n'
   -             # Comment two\n'
   -             yield x, y  # Comment three\n'
48 +         yield from z()  # Comment three\n'
49 |             # Comment four\n'
   |
note: This is an unsafe fix and may change runtime behavior
```

A later use of the first target prevents its loop from being rewritten, but a second independent
loop can still be delegated.

```py
def f():
    for x in y:
        yield x
    # snapshot: yield-in-for-loop
    for z in x:
        yield z
```

```snapshot
error[UP028]: Replace `yield` over `for` loop with `yield from`
  --> src/mdtest_snippet.py:61:5
   |
61 | /     for z in x:
62 | |         yield z
   | |_______________^
help: Replace with `yield from`
   |
60 |     # snapshot: yield-in-for-loop
   -     for z in x:
   -         yield z
61 +     yield from x
62 | def f():
   |
note: This is an unsafe fix and may change runtime behavior
```

Assigning a new value to the target after the loop does not require its previous value.

```py
def f():
    # snapshot: yield-in-for-loop
    for x, y in z():
        yield x, y
    x = 1
```

```snapshot
error[UP028]: Replace `yield` over `for` loop with `yield from`
  --> src/mdtest_snippet.py:65:5
   |
65 | /     for x, y in z():
66 | |         yield x, y
   | |__________________^
help: Replace with `yield from`
   |
64 |     # snapshot: yield-in-for-loop
   -     for x, y in z():
   -         yield x, y
65 +     yield from z()
66 |     x = 1
   |
note: This is an unsafe fix and may change runtime behavior
```

A parenthesized multiline iterable retains its grouping.

<!-- fmt:off -->

```py
# Regression test for: https://github.com/astral-sh/ruff/issues/7103
def _serve_method(fn):
    # snapshot: yield-in-for-loop
    for h in (
        TaggedText.from_file(args.input)
            .markup(highlight=args.region)
    ):
        yield h


```

```snapshot
error[UP028]: Replace `yield` over `for` loop with `yield from`
  --> src/mdtest_snippet.py:71:5
   |
71 | /     for h in (
72 | |         TaggedText.from_file(args.input)
73 | |             .markup(highlight=args.region)
74 | |     ):
75 | |         yield h
   | |_______________^
help: Replace with `yield from`
   |
70 |     # snapshot: yield-in-for-loop
   -     for h in (
71 +     yield from (
72 |         TaggedText.from_file(args.input)
73 |             .markup(highlight=args.region)
   -     ):
   -         yield h
74 +     )
75 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Consecutive loops that both bind the same target are left unchanged.

```py
def f():
    for x in (1, 2, 3):
        yield x
    # Shadowing with another loop
    for x in (1, 2, 3):
        yield x
```

A later exception, context-manager, or annotation binding can replace the target without reading
its old value.

```py
# UP028: The exception binding is not a reference to the loop variable
def f():
    # snapshot: yield-in-for-loop
    for x in (1, 2, 3):
        yield x
    # Shadowing with an `except`
    try:
        pass
    except Exception as x:
        pass
```

```snapshot
error[UP028]: Replace `yield` over `for` loop with `yield from`
  --> src/mdtest_snippet.py:87:5
   |
87 | /     for x in (1, 2, 3):
88 | |         yield x
   | |_______________^
help: Replace with `yield from`
   |
86 |     # snapshot: yield-in-for-loop
   -     for x in (1, 2, 3):
   -         yield x
87 +     yield from (1, 2, 3)
88 |     # Shadowing with an `except`
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# UP028: The context binding is not a reference to the loop variable
def f():
    # snapshot: yield-in-for-loop
    for x in (1, 2, 3):
        yield x
    # Shadowing with `with`
    with contextlib.nullcontext() as x:
        pass
```

```snapshot
error[UP028]: Replace `yield` over `for` loop with `yield from`
  --> src/mdtest_snippet.py:97:5
   |
97 | /     for x in (1, 2, 3):
98 | |         yield x
   | |_______________^
help: Replace with `yield from`
   |
96 |     # snapshot: yield-in-for-loop
   -     for x in (1, 2, 3):
   -         yield x
97 +     yield from (1, 2, 3)
98 |     # Shadowing with `with`
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# UP028: The type annotation binding is not a reference to the loop variable
def f():
    # snapshot: yield-in-for-loop
    for x in (1, 2, 3):
        yield x
    # Shadowing with a type annotation
    x: int
```

```snapshot
error[UP028]: Replace `yield` over `for` loop with `yield from`
   --> src/mdtest_snippet.py:105:5
    |
105 | /     for x in (1, 2, 3):
106 | |         yield x
    | |_______________^
help: Replace with `yield from`
    |
104 |     # snapshot: yield-in-for-loop
    -     for x in (1, 2, 3):
    -         yield x
105 +     yield from (1, 2, 3)
106 |     # Shadowing with a type annotation
    |
note: This is an unsafe fix and may change runtime behavior
```

Deleting the target requires the value to remain bound, so that loop is not reported.

```py
# OK: The `del` statement requires the loop variable to exist
def f():
    for x in (1, 2, 3):
        yield x
    # Shadowing with `del`
    del x
```

Several exception bindings can independently replace a previous target.

```py
# UP028: The exception bindings are not a reference to the loop variable
def f():
    # snapshot: yield-in-for-loop
    for x in (1, 2, 3):
        yield x
    # Shadowing with multiple `except` blocks
    try:
        pass
    except Exception as x:
        pass
    try:
        pass
    except Exception as x:
        pass
```

```snapshot
error[UP028]: Replace `yield` over `for` loop with `yield from`
   --> src/mdtest_snippet.py:118:5
    |
118 | /     for x in (1, 2, 3):
119 | |         yield x
    | |_______________^
help: Replace with `yield from`
    |
117 |     # snapshot: yield-in-for-loop
    -     for x in (1, 2, 3):
    -         yield x
118 +     yield from (1, 2, 3)
119 |     # Shadowing with multiple `except` blocks
    |
note: This is an unsafe fix and may change runtime behavior
```

Repeated deletion, or a read before rebinding, prevents the rewrite.

```py
# OK: The `del` statement requires the loop variable to exist
def f():
    for x in (1, 2, 3):
        yield x
    # Shadowing with multiple `del` statements
    del x
    del x
```

```py
# OK: The `print` call requires the loop variable to exist
def f():
    for x in (1, 2, 3):
        yield x
    # Shadowing with a reference and non-reference binding
    print(x)
    try:
        pass
    except Exception as x:
        pass
```

A one-element tuple iterable keeps its comma.

<!-- fmt:off -->

```py
# https://github.com/astral-sh/ruff/issues/15540
def f():
    # snapshot: yield-in-for-loop
    for a in 1,:
        yield a


```

```snapshot
error[UP028]: Replace `yield` over `for` loop with `yield from`
   --> src/mdtest_snippet.py:149:5
    |
149 | /     for a in 1,:
150 | |         yield a
    | |_______________^
help: Replace with `yield from`
    |
148 |     # snapshot: yield-in-for-loop
    -     for a in 1,:
    -         yield a
149 +     yield from (1,)
150 |
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Global and nonlocal loop targets are reported without a fix.

```py
SOME_GLOBAL = None


def f(iterable):
    global SOME_GLOBAL

    # snapshot: yield-in-for-loop
    for SOME_GLOBAL in iterable:
        yield SOME_GLOBAL

    some_non_local = None

    def g():
        nonlocal some_non_local

        # snapshot: yield-in-for-loop
        for some_non_local in iterable:
            yield some_non_local
```

```snapshot
error[UP028]: Replace `yield` over `for` loop with `yield from`
   --> src/mdtest_snippet.py:160:5
    |
160 | /     for SOME_GLOBAL in iterable:
161 | |         yield SOME_GLOBAL
    | |_________________________^
help: Replace with `yield from`


error[UP028]: Replace `yield` over `for` loop with `yield from`
   --> src/mdtest_snippet.py:169:9
    |
169 | /         for some_non_local in iterable:
170 | |             yield some_non_local
    | |________________________________^
help: Replace with `yield from`
```

## Loops that cannot delegate

A loop is left unchanged when it yields nothing, a different value, an incomplete target tuple, a
reordered tuple, or an augmented tuple.

```py
# OK
def f():
    for x in z:
        yield


def f():
    for x in z:
        yield y


def f():
    for x, y in z:
        yield x


def f():
    for x, y in z:
        yield y


def f():
    for a, b in z:
        yield x, y


def f():
    for x, y in z:
        yield y, x


def f():
    for x, y, c in z:
        yield x, y
```

A body with another statement, or a loop with an `else` clause, is not converted.

```py
def f():
    for x in z:
        x = 22
        yield x


def f():
    for x in z:
        yield x
    else:
        print("boom!")
```

A later direct or nested reference still needs the loop target to be bound.

```py
def f():
    for x in range(5):
        yield x
    print(x)


def f():
    def g():
        print(x)

    for x in range(5):
        yield x
    g()


def f():
    def g():
        def h():
            print(x)

        return h

    for x in range(5):
        yield x
    g()()
```

Deletion and asynchronous generators are excluded too; an earlier read of the target can also
prevent the rewrite.

```py
def f(x):
    for x in y:
        yield x
    del x


async def f():
    for x in y:
        yield x


def f():
    x = 1
    print(x)
    for x in y:
        yield x
```

Reads through lambdas or methods in a nested class count as uses of the target.

```py
def f():
    for x in y:
        yield x
    print(x)


def f():
    for x in y:
        yield x
    z = lambda: x


def f():
    for x in y:
        yield x

    class C:
        def __init__(self):
            print(x)
```

Yielding a larger expression or tuple is not delegation of the original target.

```py
def f():
    for x in y:
        yield x, x + 1


def f():
    for x, y in z:
        yield x, y, x + y
```

Assigning to a separate global or nonlocal before yielding does not match the loop target.

```py
def f():
    global some_global

    for element in iterable:
        some_global = element
        yield some_global


def f():
    some_nonlocal = 1

    def g():
        nonlocal some_nonlocal

        for element in iterable:
            some_nonlocal = element
            yield some_nonlocal
```
