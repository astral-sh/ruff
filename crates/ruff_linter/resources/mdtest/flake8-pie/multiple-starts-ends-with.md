# `multiple-starts-ends-with` (`PIE810`)

```toml
target-version = "py315"
lint.select = ["PIE810"]
```

## Adjacent checks

Repeated `startswith` and `endswith` calls can be merged into one call with a tuple. The fixes are unsafe.

```py
obj.startswith("foo") or obj.startswith("bar")  # snapshot: multiple-starts-ends-with

obj.endswith("foo") or obj.endswith("bar")  # snapshot: multiple-starts-ends-with
```

```snapshot
error[PIE810]: Call `startswith` once with a `tuple`
 --> src/mdtest_snippet.py:1:1
  |
1 | obj.startswith("foo") or obj.startswith("bar")  # snapshot: multiple-starts-ends-with
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge into a single `startswith` call
  |
  - obj.startswith("foo") or obj.startswith("bar")  # snapshot: multiple-starts-ends-with
1 + obj.startswith(("foo", "bar"))  # snapshot: multiple-starts-ends-with
2 |
  |
note: This is an unsafe fix and may change runtime behavior


error[PIE810]: Call `endswith` once with a `tuple`
 --> src/mdtest_snippet.py:3:1
  |
3 | obj.endswith("foo") or obj.endswith("bar")  # snapshot: multiple-starts-ends-with
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge into a single `endswith` call
  |
2 |
  - obj.endswith("foo") or obj.endswith("bar")  # snapshot: multiple-starts-ends-with
3 + obj.endswith(("foo", "bar"))  # snapshot: multiple-starts-ends-with
4 | obj.startswith(foo) or obj.startswith(bar)  # snapshot: multiple-starts-ends-with
  |
note: This is an unsafe fix and may change runtime behavior
```

Arguments may be names as well as string literals.

```py
obj.startswith(foo) or obj.startswith(bar)  # snapshot: multiple-starts-ends-with

obj.startswith(foo) or obj.startswith("foo")  # error: [multiple-starts-ends-with] "startswith"
```

```snapshot
error[PIE810]: Call `startswith` once with a `tuple`
 --> src/mdtest_snippet.py:4:1
  |
4 | obj.startswith(foo) or obj.startswith(bar)  # snapshot: multiple-starts-ends-with
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge into a single `startswith` call
  |
3 | obj.endswith("foo") or obj.endswith("bar")  # snapshot: multiple-starts-ends-with
  - obj.startswith(foo) or obj.startswith(bar)  # snapshot: multiple-starts-ends-with
4 + obj.startswith((foo, bar))  # snapshot: multiple-starts-ends-with
5 |
  |
note: This is an unsafe fix and may change runtime behavior
```

An unrelated method call is retained when the matching calls are merged.

```py
obj.endswith(foo) or obj.startswith(foo) or obj.startswith("foo")  # snapshot: multiple-starts-ends-with

```

```snapshot
error[PIE810]: Call `startswith` once with a `tuple`
 --> src/mdtest_snippet.py:7:1
  |
7 | obj.endswith(foo) or obj.startswith(foo) or obj.startswith("foo")  # snapshot: multiple-starts-ends-with
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge into a single `startswith` call
  |
6 | obj.startswith(foo) or obj.startswith("foo")  # error: [multiple-starts-ends-with] "startswith"
  - obj.endswith(foo) or obj.startswith(foo) or obj.startswith("foo")  # snapshot: multiple-starts-ends-with
7 + obj.endswith(foo) or obj.startswith((foo, "foo"))  # snapshot: multiple-starts-ends-with
  |
note: This is an unsafe fix and may change runtime behavior
```

## Tuple arguments

A name known to contain a tuple is left as a separate call while the other arguments are combined.

```py
def func():
    msg = "hello world"

    x = "h"
    y = ("h", "e", "l", "l", "o")
    z = "w"

    if msg.startswith(x) or msg.startswith(y) or msg.startswith(z):  # snapshot: multiple-starts-ends-with
        print("yes")
```

```snapshot
error[PIE810]: Call `startswith` once with a `tuple`
 --> src/mdtest_snippet.py:8:8
  |
8 |     if msg.startswith(x) or msg.startswith(y) or msg.startswith(z):  # snapshot: multiple-starts-ends-with
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge into a single `startswith` call
  |
7 |
  -     if msg.startswith(x) or msg.startswith(y) or msg.startswith(z):  # snapshot: multiple-starts-ends-with
8 +     if msg.startswith((x, z)) or msg.startswith(y):  # snapshot: multiple-starts-ends-with
9 |         print("yes")
  |
note: This is an unsafe fix and may change runtime behavior
```

A literal tuple can be extended with the other string arguments.

```py
def func():
    msg = "hello world"

    if msg.startswith(("h", "e", "l", "l", "o")) or msg.startswith("h") or msg.startswith("w"):  # snapshot: multiple-starts-ends-with
        print("yes")

```

```snapshot
error[PIE810]: Call `startswith` once with a `tuple`
  --> src/mdtest_snippet.py:13:8
   |
13 |     if msg.startswith(("h", "e", "l", "l", "o")) or msg.startswith("h") or msg.startswith("w"):  # snapshot: multiple-starts-ends-with
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge into a single `startswith` call
   |
12 |
   -     if msg.startswith(("h", "e", "l", "l", "o")) or msg.startswith("h") or msg.startswith("w"):  # snapshot: multiple-starts-ends-with
13 +     if msg.startswith(("h", "e", "l", "l", "o", "h", "w")):  # snapshot: multiple-starts-ends-with
14 |         print("yes")
   |
note: This is an unsafe fix and may change runtime behavior
```

## Checks that cannot be merged

A single tuple argument, different methods, and different receivers are accepted.

```py
obj.startswith(("foo",  "bar"))  # ok

obj.endswith(("foo",  "bar"))  # ok

obj.startswith("foo") or obj.endswith("bar")  # ok

obj.startswith("foo") or abc.startswith("bar")  # ok
```

A tuple-valued name is not merged with another argument or with itself.

```py
def func():
    msg = "hello world"

    x = "h"
    y = ("h", "e", "l", "l", "o")

    if msg.startswith(x) or msg.startswith(y): # ok
        print("yes")

def func():
    msg = "hello world"

    y = ("h", "e", "l", "l", "o")

    if msg.startswith(y): # ok
        print("yes")

def func():
    msg = "hello world"

    y = ("h", "e", "l", "l", "o")

    if msg.startswith(y) or msg.startswith(y): # ok
        print("yes")
```

Two tuple-valued names also prevent a merge, even if another string argument is present.

```py
def func():
    msg = "hello world"

    y = ("h", "e", "l", "l", "o")
    x = ("w", "o", "r", "l", "d")

    if msg.startswith(y) or msg.startswith(x) or msg.startswith("h"): # ok
        print("yes")

def func():
    msg = "hello world"

    y = ("h", "e", "l", "l", "o")
    x = ("w", "o", "r", "l", "d")

    if msg.startswith(y) or msg.endswith(x) or msg.startswith("h"): # ok
        print("yes")

```

## Unrelated escaped regular expressions

Merging adjacent `startswith` calls preserves an unrelated regular-expression argument verbatim ([#9663](https://github.com/astral-sh/ruff/issues/9663)).

```py
def func():
    # snapshot: multiple-starts-ends-with
    if x.startswith("a") or x.startswith("b") or re.match(r"a\.b", x):
        print("yes")
```

```snapshot
error[PIE810]: Call `startswith` once with a `tuple`
 --> src/mdtest_snippet.py:3:8
  |
3 |     if x.startswith("a") or x.startswith("b") or re.match(r"a\.b", x):
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge into a single `startswith` call
  |
2 |     # snapshot: multiple-starts-ends-with
  -     if x.startswith("a") or x.startswith("b") or re.match(r"a\.b", x):
3 +     if x.startswith(("a", "b")) or re.match(r"a\.b", x):
4 |         print("yes")
  |
note: This is an unsafe fix and may change runtime behavior
```
