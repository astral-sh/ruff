# `collapsible-if` (`SIM102`)

```toml
target-version = "py315"
lint.select = ["SIM102"]
lint.preview = false
```

## Nested conditions

An `if` whose body is another `if` can combine their conditions with `and`. The fix is unsafe.

```py
# snapshot: collapsible-if
if a:
    if b:
        c
```

```snapshot
error[SIM102]: Use a single `if` statement instead of nested `if` statements
 --> src/mdtest_snippet.py:2:1
  |
2 | / if a:
3 | |     if b:
  | |_________^
help: Combine `if` statements using `and`
  |
1 | # snapshot: collapsible-if
  - if a:
  -     if b:
  -         c
2 + if a and b:
3 +     c
4 | if a:
  |
note: This is an unsafe fix and may change runtime behavior
```

An `elif` condition can also combine with its nested `if`.

```py
if a:
    pass
# snapshot: collapsible-if
elif b:
    if c:
        d
```

```snapshot
error[SIM102]: Use a single `if` statement instead of nested `if` statements
 --> src/mdtest_snippet.py:8:1
  |
8 | / elif b:
9 | |     if c:
  | |_________^
help: Combine `if` statements using `and`
   |
7  | # snapshot: collapsible-if
   - elif b:
   -     if c:
   -         d
8  + elif b and c:
9  +     d
10 | # snapshot: collapsible-if
   |
note: This is an unsafe fix and may change runtime behavior
```

A comment between the two headers prevents the fix, while a comment inside the inner body is
preserved by the fix.

```py
# snapshot: collapsible-if
if a:
    # Unfixable due to placement of this comment.
    if b:
        c

# snapshot: collapsible-if
if a:
    if b:
        # Fixable due to placement of this comment.
        c
```

```snapshot
error[SIM102]: Use a single `if` statement instead of nested `if` statements
  --> src/mdtest_snippet.py:12:1
   |
12 | / if a:
13 | |     # Unfixable due to placement of this comment.
14 | |     if b:
   | |_________^
help: Combine `if` statements using `and`


error[SIM102]: Use a single `if` statement instead of nested `if` statements
  --> src/mdtest_snippet.py:18:1
   |
18 | / if a:
19 | |     if b:
   | |_________^
help: Combine `if` statements using `and`
   |
17 | # snapshot: collapsible-if
   - if a:
   -     if b:
   -         # Fixable due to placement of this comment.
   -         c
18 + if a and b:
19 +     # Fixable due to placement of this comment.
20 +     c
21 | # OK
   |
note: This is an unsafe fix and may change runtime behavior
```

An inner `else`, a `__main__` guard, or another statement before the inner `if` prevents the
suggestion.

```py
# OK
if a:
    if b:
        c
    else:
        d

# OK
if __name__ == "__main__":
    if foo():
        ...

# OK
if a:
    d
    if b:
        c
```

## Indentation and length limits

The rewrite handles an indented outer condition and multiline inner conditions. Non-ASCII
characters count toward the replacement length; an overly long result is reported without a fix.

<!-- fmt:off -->

```py
while x > 0:
    # snapshot: collapsible-if
    if node.module:
        if node.module == "multiprocessing" or node.module.startswith(
            "multiprocessing."
        ):
            print("Bad module!")

# snapshot: collapsible-if
if node.module012345678:
    if node.module == "multiprocß9💣2ℝ" or node.module.startswith(
        "multiprocessing."
    ):
        print("Bad module!")

# snapshot: collapsible-if
if node.module0123456789:
    if node.module == "multiprocß9💣2ℝ" or node.module.startswith(
        "multiprocessing."
    ):
        print("Bad module!")

```

<!-- fmt:on -->

```snapshot
error[SIM102]: Use a single `if` statement instead of nested `if` statements
 --> src/mdtest_snippet.py:3:5
  |
3 | /     if node.module:
4 | |         if node.module == "multiprocessing" or node.module.startswith(
5 | |             "multiprocessing."
6 | |         ):
  | |__________^
help: Combine `if` statements using `and`
  |
2 |     # snapshot: collapsible-if
  -     if node.module:
  -         if node.module == "multiprocessing" or node.module.startswith(
  -             "multiprocessing."
  -         ):
  -             print("Bad module!")
3 +     if node.module and (node.module == "multiprocessing" or node.module.startswith(
4 +         "multiprocessing."
5 +     )):
6 +         print("Bad module!")
7 |
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM102]: Use a single `if` statement instead of nested `if` statements
  --> src/mdtest_snippet.py:10:1
   |
10 | / if node.module012345678:
11 | |     if node.module == "multiprocß9💣2ℝ" or node.module.startswith(
12 | |         "multiprocessing."
13 | |     ):
   | |______^
help: Combine `if` statements using `and`
   |
9  | # snapshot: collapsible-if
   - if node.module012345678:
   -     if node.module == "multiprocß9💣2ℝ" or node.module.startswith(
   -         "multiprocessing."
   -     ):
   -         print("Bad module!")
10 + if node.module012345678 and (node.module == "multiprocß9💣2ℝ" or node.module.startswith(
11 +     "multiprocessing."
12 + )):
13 +     print("Bad module!")
14 |
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM102]: Use a single `if` statement instead of nested `if` statements
  --> src/mdtest_snippet.py:17:1
   |
17 | / if node.module0123456789:
18 | |     if node.module == "multiprocß9💣2ℝ" or node.module.startswith(
19 | |         "multiprocessing."
20 | |     ):
   | |______^
help: Combine `if` statements using `and`
```

## Larger branch structures

An inner nested pair can be rewritten even when the surrounding `if` has an `elif`
([Airflow regression][airflow]).

```py
if a:
    # snapshot: collapsible-if
    if b:
        if c:
            print("if")
elif d:
    print("elif")
```

```snapshot
error[SIM102]: Use a single `if` statement instead of nested `if` statements
 --> src/mdtest_snippet.py:3:5
  |
3 | /     if b:
4 | |         if c:
  | |_____________^
help: Combine `if` statements using `and`
  |
2 |     # snapshot: collapsible-if
  -     if b:
  -         if c:
  -             print("if")
3 +     if b and c:
4 +         print("if")
5 | elif d:
  |
note: This is an unsafe fix and may change runtime behavior
```

An outer `else` prevents collapsing the outer condition.

```py
# OK
if a:
    if b:
        print("foo")
else:
    print("bar")

# OK
if a:
    if b:
        if c:
            print("foo")
        else:
            print("bar")
else:
    print("bar")
```

A nested pair inside that outer condition can still be reported.

```py
# OK
if a:
    # snapshot: collapsible-if
    if b:
        if c:
            print("foo")
else:
    print("bar")
```

```snapshot
error[SIM102]: Use a single `if` statement instead of nested `if` statements
  --> src/mdtest_snippet.py:27:5
   |
27 | /     if b:
28 | |         if c:
   | |_____________^
help: Combine `if` statements using `and`
   |
26 |     # snapshot: collapsible-if
   -     if b:
   -         if c:
   -             print("foo")
27 +     if b and c:
28 +         print("foo")
29 | else:
   |
note: This is an unsafe fix and may change runtime behavior
```

An additional statement after the inner block and literal `True` or `False` guards are left
unchanged.

```py
# OK
if a:
    if b:
        if c:
            print("foo")
        print("baz")
else:
    print("bar")


# OK
if False:
    if a:
        pass


# OK
if True:
    if a:
        pass
```

## Elif branches in functions

An `elif` can be merged with its sole nested condition inside a function. Additional statements
before the nested condition prevent that rewrite.

```py
def f():
    if a:
        pass
    # snapshot: collapsible-if
    elif b:
        if c:
            d


def f():
    if a:
        print(a)
        print(b)
    # snapshot: collapsible-if
    elif b:
        if c:
            d


# OK
def f():
    if a:
        print(a)
        print(b)
    elif b:
        print(b)
        if c:
            d
```

```snapshot
error[SIM102]: Use a single `if` statement instead of nested `if` statements
 --> src/mdtest_snippet.py:5:5
  |
5 | /     elif b:
6 | |         if c:
  | |_____________^
help: Combine `if` statements using `and`
  |
4 |     # snapshot: collapsible-if
  -     elif b:
  -         if c:
  -             d
5 +     elif b and c:
6 +         d
7 |
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM102]: Use a single `if` statement instead of nested `if` statements
  --> src/mdtest_snippet.py:15:5
   |
15 | /     elif b:
16 | |         if c:
   | |_____________^
help: Combine `if` statements using `and`
   |
14 |     # snapshot: collapsible-if
   -     elif b:
   -         if c:
   -             d
15 +     elif b and c:
16 +         d
17 |
   |
note: This is an unsafe fix and may change runtime behavior
```

## Significant indentation and explicit continuations

The fix dedents the nested body while preserving significant multiline-string contents and the
indentation of physical continuation lines.

<!-- fmt:off -->

```py
while x > 0:
    # snapshot: collapsible-if
    if y > 0:
        if z > 0:
            """this
is valid"""

            """the indentation on
            this line is significant"""

            "this is" \
"allowed too"

            ("so is"
"this for some reason")


# snapshot: collapsible-if
if x > 0:
    if y > 0:
        """this
is valid"""

        """the indentation on
        this line is significant"""

        "this is" \
"allowed too"

        ("so is"
"this for some reason")

```

<!-- fmt:on -->

```snapshot
error[SIM102]: Use a single `if` statement instead of nested `if` statements
 --> src/mdtest_snippet.py:3:5
  |
3 | /     if y > 0:
4 | |         if z > 0:
  | |_________________^
help: Combine `if` statements using `and`
   |
2  |     # snapshot: collapsible-if
   -     if y > 0:
   -         if z > 0:
   -             """this
3  +     if y > 0 and z > 0:
4  +         """this
5  | is valid"""
6  |
   -             """the indentation on
7  +         """the indentation on
8  |             this line is significant"""
9  |
   -             "this is" \
10 +         "this is" \
11 | "allowed too"
12 |
   -             ("so is"
13 +         ("so is"
14 | "this for some reason")
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM102]: Use a single `if` statement instead of nested `if` statements
  --> src/mdtest_snippet.py:19:1
   |
19 | / if x > 0:
20 | |     if y > 0:
   | |_____________^
help: Combine `if` statements using `and`
   |
18 | # snapshot: collapsible-if
   - if x > 0:
   -     if y > 0:
   -         """this
19 + if x > 0 and y > 0:
20 +     """this
21 | is valid"""
22 |
   -         """the indentation on
23 +     """the indentation on
24 |         this line is significant"""
25 |
   -         "this is" \
26 +     "this is" \
27 | "allowed too"
28 |
   -         ("so is"
29 +     ("so is"
30 | "this for some reason")
   |
note: This is an unsafe fix and may change runtime behavior
```

[airflow]: https://github.com/apache/airflow/blob/145b16caaa43f0c42bffd97344df916c602cddde/airflow/configuration.py#L1161
