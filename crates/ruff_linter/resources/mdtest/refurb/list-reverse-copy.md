# `list-reverse-copy` (`FURB187`)

```toml
target-version = "py315"
lint.select = ["FURB187"]
```

## Reverse a list in place

Assigning a reversed form back to the same known list can use `list.reverse()`. The fix is unsafe
because it mutates the list rather than assigning a separate result.

```py
def a():
    l = []
    # snapshot: list-reverse-copy
    l = reversed(l)


def b():
    l = []
    # snapshot: list-reverse-copy
    l = list(reversed(l))


def c():
    l = []
    # snapshot: list-reverse-copy
    l = l[::-1]
```

```snapshot
error[FURB187]: Use of assignment of `reversed` on list `l`
 --> src/mdtest_snippet.py:4:5
  |
4 |     l = reversed(l)
  |     ^^^^^^^^^^^^^^^
help: Replace with `l.reverse()`
  |
3 |     # snapshot: list-reverse-copy
  -     l = reversed(l)
4 +     l.reverse()
5 |
  |
note: This is an unsafe fix and may change runtime behavior


error[FURB187]: Use of assignment of `reversed` on list `l`
  --> src/mdtest_snippet.py:10:5
   |
10 |     l = list(reversed(l))
   |     ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `l.reverse()`
   |
9  |     # snapshot: list-reverse-copy
   -     l = list(reversed(l))
10 +     l.reverse()
11 |
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB187]: Use of assignment of `reversed` on list `l`
  --> src/mdtest_snippet.py:16:5
   |
16 |     l = l[::-1]
   |     ^^^^^^^^^^^
help: Replace with `l.reverse()`
   |
15 |     # snapshot: list-reverse-copy
   -     l = l[::-1]
16 +     l.reverse()
   |
note: This is an unsafe fix and may change runtime behavior
```

## Assignments that are not rewritten

Assignments through an attribute are not reported, even when the attribute is annotated as a list.

```py
def c2():
    class Wrapper:
        l: list[int]

    w = Wrapper()
    w.l = list(reversed(w.l))
    w.l = w.l[::-1]
    w.l = reversed(w.l)
```

A different assignment target, a non-reversing slice, a dictionary, or an expression that does not
assign back to the original list is left unchanged.

```py
def d():
    l = []
    _ = reversed(l)


def e():
    l = []
    l = l[::-2]
    l = l[1:]
    l = l[1::-1]
    l = l[:1:-1]


def f():
    d = {}

    # Don't warn: `d` is a dictionary, which doesn't have a `reverse` method.
    d = reversed(d)


def g():
    l = "abc"[::-1]


def h():
    l = reversed([1, 2, 3])


def i():
    l = list(reversed([1, 2, 3]))
```
