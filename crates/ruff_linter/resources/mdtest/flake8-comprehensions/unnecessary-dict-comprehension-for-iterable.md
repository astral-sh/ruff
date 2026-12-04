# `unnecessary-dict-comprehension-for-iterable` (`C420`)

```toml
target-version = "py315"
lint.select = ["C420"]
```

## Constant dictionary values

Dictionary comprehensions with a constant value can use `dict.fromkeys`; a value-producing call is
accepted.

```py
def func():
    numbers = [1, 2, 3]
    {n: None for n in numbers}  # snapshot: unnecessary-dict-comprehension-for-iterable


def func():
    # snapshot: unnecessary-dict-comprehension-for-iterable
    for key, value in {n: 1 for n in [1, 2, 3]}.items():
        pass


def func():
    {n: 1.1 for n in [1, 2, 3]}  # snapshot: unnecessary-dict-comprehension-for-iterable


def func():
    {n: complex(3, 5) for n in [1, 2, 3]}  # ok
```

```snapshot
error[C420]: Unnecessary dict comprehension for iterable; use `dict.fromkeys` instead
 --> src/mdtest_snippet.py:3:5
  |
3 |     {n: None for n in numbers}  # snapshot: unnecessary-dict-comprehension-for-iterable
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `dict.fromkeys(iterable, value)`)
  |
2 |     numbers = [1, 2, 3]
  -     {n: None for n in numbers}  # snapshot: unnecessary-dict-comprehension-for-iterable
3 +     dict.fromkeys(numbers)  # snapshot: unnecessary-dict-comprehension-for-iterable
4 |
  |


error[C420]: Unnecessary dict comprehension for iterable; use `dict.fromkeys` instead
 --> src/mdtest_snippet.py:8:23
  |
8 |     for key, value in {n: 1 for n in [1, 2, 3]}.items():
  |                       ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `dict.fromkeys(iterable)`)
  |
7 |     # snapshot: unnecessary-dict-comprehension-for-iterable
  -     for key, value in {n: 1 for n in [1, 2, 3]}.items():
8 +     for key, value in dict.fromkeys([1, 2, 3], 1).items():
9 |         pass
  |


error[C420]: Unnecessary dict comprehension for iterable; use `dict.fromkeys` instead
  --> src/mdtest_snippet.py:13:5
   |
13 |     {n: 1.1 for n in [1, 2, 3]}  # snapshot: unnecessary-dict-comprehension-for-iterable
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `dict.fromkeys(iterable)`)
   |
12 | def func():
   -     {n: 1.1 for n in [1, 2, 3]}  # snapshot: unnecessary-dict-comprehension-for-iterable
13 +     dict.fromkeys([1, 2, 3], 1.1)  # snapshot: unnecessary-dict-comprehension-for-iterable
14 |
   |
```

Other immutable constant values are rewritten too, including when the comprehension is passed as an
argument.

```py
def func():
    def f(data):
        return data

    # snapshot: unnecessary-dict-comprehension-for-iterable
    f({c: "a" for c in "12345"})


def func():
    # snapshot: unnecessary-dict-comprehension-for-iterable
    {n: True for n in [1, 2, 2]}


def func():
    # snapshot: unnecessary-dict-comprehension-for-iterable
    {n: b"hello" for n in (1, 2, 2)}


def func():
    {n: ... for n in [1, 2, 3]}  # snapshot: unnecessary-dict-comprehension-for-iterable


def func():
    # snapshot: unnecessary-dict-comprehension-for-iterable
    {n: False for n in {1: "a", 2: "b"}}
```

```snapshot
error[C420]: Unnecessary dict comprehension for iterable; use `dict.fromkeys` instead
  --> src/mdtest_snippet.py:23:7
   |
23 |     f({c: "a" for c in "12345"})
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `dict.fromkeys(iterable)`)
   |
22 |     # snapshot: unnecessary-dict-comprehension-for-iterable
   -     f({c: "a" for c in "12345"})
23 +     f(dict.fromkeys("12345", "a"))
24 |
   |


error[C420]: Unnecessary dict comprehension for iterable; use `dict.fromkeys` instead
  --> src/mdtest_snippet.py:28:5
   |
28 |     {n: True for n in [1, 2, 2]}
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `dict.fromkeys(iterable)`)
   |
27 |     # snapshot: unnecessary-dict-comprehension-for-iterable
   -     {n: True for n in [1, 2, 2]}
28 +     dict.fromkeys([1, 2, 2], True)
29 |
   |


error[C420]: Unnecessary dict comprehension for iterable; use `dict.fromkeys` instead
  --> src/mdtest_snippet.py:33:5
   |
33 |     {n: b"hello" for n in (1, 2, 2)}
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `dict.fromkeys(iterable)`)
   |
32 |     # snapshot: unnecessary-dict-comprehension-for-iterable
   -     {n: b"hello" for n in (1, 2, 2)}
33 +     dict.fromkeys((1, 2, 2), b"hello")
34 |
   |


error[C420]: Unnecessary dict comprehension for iterable; use `dict.fromkeys` instead
  --> src/mdtest_snippet.py:37:5
   |
37 |     {n: ... for n in [1, 2, 3]}  # snapshot: unnecessary-dict-comprehension-for-iterable
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `dict.fromkeys(iterable)`)
   |
36 | def func():
   -     {n: ... for n in [1, 2, 3]}  # snapshot: unnecessary-dict-comprehension-for-iterable
37 +     dict.fromkeys([1, 2, 3], ...)  # snapshot: unnecessary-dict-comprehension-for-iterable
38 |
   |


error[C420]: Unnecessary dict comprehension for iterable; use `dict.fromkeys` instead
  --> src/mdtest_snippet.py:42:5
   |
42 |     {n: False for n in {1: "a", 2: "b"}}
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `dict.fromkeys(iterable)`)
   |
41 |     # snapshot: unnecessary-dict-comprehension-for-iterable
   -     {n: False for n in {1: "a", 2: "b"}}
42 +     dict.fromkeys({1: "a", 2: "b"}, False)
43 | def func():
   |
```

Tuple keys and values bound outside the comprehension can also be rewritten.

```py
def func():
    # snapshot: unnecessary-dict-comprehension-for-iterable
    {(a, b): 1 for (a, b) in [(1, 2), (3, 4)]}


def func():
    def f():
        return 1

    a = f()
    {n: a for n in [1, 2, 3]}  # snapshot: unnecessary-dict-comprehension-for-iterable


def func():
    values = ["a", "b", "c"]
    # snapshot: unnecessary-dict-comprehension-for-iterable
    [{n: values for n in [1, 2, 3]}]
```

```snapshot
error[C420]: Unnecessary dict comprehension for iterable; use `dict.fromkeys` instead
  --> src/mdtest_snippet.py:45:5
   |
45 |     {(a, b): 1 for (a, b) in [(1, 2), (3, 4)]}
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `dict.fromkeys(iterable)`)
   |
44 |     # snapshot: unnecessary-dict-comprehension-for-iterable
   -     {(a, b): 1 for (a, b) in [(1, 2), (3, 4)]}
45 +     dict.fromkeys([(1, 2), (3, 4)], 1)
46 |
   |


error[C420]: Unnecessary dict comprehension for iterable; use `dict.fromkeys` instead
  --> src/mdtest_snippet.py:53:5
   |
53 |     {n: a for n in [1, 2, 3]}  # snapshot: unnecessary-dict-comprehension-for-iterable
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `dict.fromkeys(iterable)`)
   |
52 |     a = f()
   -     {n: a for n in [1, 2, 3]}  # snapshot: unnecessary-dict-comprehension-for-iterable
53 +     dict.fromkeys([1, 2, 3], a)  # snapshot: unnecessary-dict-comprehension-for-iterable
54 |
   |


error[C420]: Unnecessary dict comprehension for iterable; use `dict.fromkeys` instead
  --> src/mdtest_snippet.py:59:6
   |
59 |     [{n: values for n in [1, 2, 3]}]
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `dict.fromkeys(iterable)`)
   |
58 |     # snapshot: unnecessary-dict-comprehension-for-iterable
   -     [{n: values for n in [1, 2, 3]}]
59 +     [dict.fromkeys([1, 2, 3], values)]
60 | def func():
   |
```

Filters, multiple generators, value-producing calls, dependent values, and transformed keys are
accepted.

```py
def func():
    {n: 1 for n in [1, 2, 3, 4, 5] if n < 3}  # OK


def func():
    {n: 1 for c in [1, 2, 3, 4, 5] for n in [1, 2, 3] if c < 3}  # OK


def func():
    def f():
        pass

    {n: f() for n in [1, 2, 3]}  # OK


def func():
    {n: n for n in [1, 2, 3, 4, 5]}  # OK


def func():
    def f():
        return {n: 1 for c in [1, 2, 3, 4, 5] for n in [1, 2, 3]}  # OK

    f()


def func():
    {(a, b): a + b for (a, b) in [(1, 2), (3, 4)]}  # OK
```

## Builtin values

A builtin value such as `NotImplemented` is defined outside the comprehension and can be passed to
`dict.fromkeys`.

```py
# snapshot: unnecessary-dict-comprehension-for-iterable
{x: NotImplemented for x in "XY"}
```

```snapshot
error[C420]: Unnecessary dict comprehension for iterable; use `dict.fromkeys` instead
 --> src/mdtest_snippet.py:2:1
  |
2 | {x: NotImplemented for x in "XY"}
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `dict.fromkeys(iterable)`)
  |
1 | # snapshot: unnecessary-dict-comprehension-for-iterable
  - {x: NotImplemented for x in "XY"}
2 + dict.fromkeys("XY", NotImplemented)
  |
```

## Adjacent operators

The fix inserts a space when the replacement follows an operator without whitespace.

<!-- fmt:off -->

```py
# snapshot: unnecessary-dict-comprehension-for-iterable
foo or{x: None for x in bar}
```

<!-- fmt:on -->

```snapshot
error[C420]: Unnecessary dict comprehension for iterable; use `dict.fromkeys` instead
 --> src/mdtest_snippet.py:2:7
  |
2 | foo or{x: None for x in bar}
  |       ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `dict.fromkeys(iterable, value)`)
  |
1 | # snapshot: unnecessary-dict-comprehension-for-iterable
  - foo or{x: None for x in bar}
2 + foo or dict.fromkeys(bar)
  |
```

## Side-effecting assignment targets

Assignment targets that update an attribute or item are accepted because replacing the comprehension
would change those side effects.

```py
class C:
    a = None


{C.a: None for C.a in "abc"}
print(C.a)

x = [None]
{x[0]: None for x[0] in "abc"}
print(x)
```

A slice assignment target is accepted too.

```py
class C(list):
    def __getitem__(self, index, /):
        item = super().__getitem__(index)
        if isinstance(index, slice):
            item = tuple(item)
        return item


x = C()
{x[:0]: None for x[:0] in "abc"}
print(x)
```

The same restriction applies to an attribute inside a tuple target.

```py
class C:
    a = None


def func():
    {(C.a,): None for (C.a,) in "abc"}  # OK
```

Tuple targets containing attribute, item, or slice assignments are accepted.

```py
def func():
    obj = type("obj", (), {"attr": 1})()
    {(obj.attr,): None for (obj.attr,) in "abc"}  # OK


def func():
    lst = [1, 2, 3]
    {(lst[0],): None for (lst[0],) in "abc"}  # OK


def func():
    lst = [1, 2, 3, 4, 5]
    {(lst[1:3],): None for (lst[1:3],) in "abc"}  # OK
```

## Comments between comprehension tokens

The fix removes internal comments while retaining the comment after the closing brace ([#18764](https://github.com/astral-sh/ruff/issues/18764)).

<!-- fmt:off -->

```py
# snapshot: unnecessary-dict-comprehension-for-iterable
{ # 1
a # 2
: # 3
None # 4
for # 5
a # 6
in # 7
iterable # 8
} # 9
```

```snapshot
error[C420]: Unnecessary dict comprehension for iterable; use `dict.fromkeys` instead
  --> src/mdtest_snippet.py:2:1
   |
 2 | / { # 1
 3 | | a # 2
 4 | | : # 3
 5 | | None # 4
 6 | | for # 5
 7 | | a # 6
 8 | | in # 7
 9 | | iterable # 8
10 | | } # 9
   | |_^
help: Replace with `dict.fromkeys(iterable, value)`)
  |
1 | # snapshot: unnecessary-dict-comprehension-for-iterable
  - { # 1
  - a # 2
  - : # 3
  - None # 4
  - for # 5
  - a # 6
  - in # 7
  - iterable # 8
  - } # 9
2 + dict.fromkeys(iterable) # 9
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
