# `unused-loop-control-variable` (`B007`)

```toml
target-version = "py315"
lint.select = ["B007"]
```

## Unused loop variables

A loop variable is reported when the body does not use it. Names prefixed with an underscore are treated as intentional throwaways.

```py
for i in range(10):
    print(i)

print(i)  # name no longer defined on Python 3; no warning yet

# snapshot: unused-loop-control-variable
for i in range(10):  # name not used within the loop; B007
    print(10)

print(i)  # name no longer defined on Python 3; no warning yet
```

```snapshot
error[B007]: Loop control variable `i` not used within loop body
 --> src/mdtest_snippet.py:7:5
  |
7 | for i in range(10):  # name not used within the loop; B007
  |     ^
help: Rename unused `i` to `_i`
```

```py
for _ in range(10):  # _ is okay for a throw-away variable
    print(10)
```

Uses in nested loops count for their enclosing targets; destructuring can leave only some targets unused.

```py
for i in range(10):
    for j in range(10):
        # snapshot: unused-loop-control-variable
        for k in range(10):  # k not used, i and j used transitively
            print(i + j)
```

```snapshot
error[B007]: Loop control variable `k` not used within loop body
  --> src/mdtest_snippet.py:16:13
   |
16 |         for k in range(10):  # k not used, i and j used transitively
   |             ^
help: Rename unused `k` to `_k`
   |
15 |         # snapshot: unused-loop-control-variable
   -         for k in range(10):  # k not used, i and j used transitively
16 +         for _k in range(10):  # k not used, i and j used transitively
17 |             print(i + j)
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def strange_generator():
    for i in range(10):
        for j in range(10):
            for k in range(10):
                for l in range(10):
                    yield i, (j, (k, l))


# snapshot: unused-loop-control-variable
# snapshot: unused-loop-control-variable
for i, (j, (k, l)) in strange_generator():  # i, k not used
    print(j, l)
```

```snapshot
error[B007]: Loop control variable `i` not used within loop body
  --> src/mdtest_snippet.py:28:5
   |
28 | for i, (j, (k, l)) in strange_generator():  # i, k not used
   |     ^
help: Rename unused `i` to `_i`


error[B007]: Loop control variable `k` not used within loop body
  --> src/mdtest_snippet.py:28:13
   |
28 | for i, (j, (k, l)) in strange_generator():  # i, k not used
   |             ^
help: Rename unused `k` to `_k`
   |
27 | # snapshot: unused-loop-control-variable
   - for i, (j, (k, l)) in strange_generator():  # i, k not used
28 + for i, (j, (_k, l)) in strange_generator():  # i, k not used
29 |     print(j, l)
   |
note: This is an unsafe fix and may change runtime behavior
```

Dynamic access through `locals`, `globals`, `vars`, or `eval` makes the diagnostic uncertain and prevents a fix.

```py
FMT = "{foo} {bar}"
# snapshot: unused-loop-control-variable
for foo, bar in [(1, 2)]:
    if foo:
        print(FMT.format(**locals()))
```

```snapshot
error[B007]: Loop control variable `bar` may not be used within loop body
  --> src/mdtest_snippet.py:32:10
   |
32 | for foo, bar in [(1, 2)]:
   |          ^^^
help: Rename unused `bar` to `_bar`
```

```py
# snapshot: unused-loop-control-variable
for foo, bar in [(1, 2)]:
    if foo:
        print(FMT.format(**globals()))
```

```snapshot
error[B007]: Loop control variable `bar` may not be used within loop body
  --> src/mdtest_snippet.py:36:10
   |
36 | for foo, bar in [(1, 2)]:
   |          ^^^
help: Rename unused `bar` to `_bar`
```

```py
# snapshot: unused-loop-control-variable
for foo, bar in [(1, 2)]:
    if foo:
        print(FMT.format(**vars()))
```

```snapshot
error[B007]: Loop control variable `bar` may not be used within loop body
  --> src/mdtest_snippet.py:40:10
   |
40 | for foo, bar in [(1, 2)]:
   |          ^^^
help: Rename unused `bar` to `_bar`
```

```py
# snapshot: unused-loop-control-variable
for foo, bar in [(1, 2)]:
    print(FMT.format(foo=foo, bar=eval("bar")))
```

```snapshot
error[B007]: Loop control variable `bar` may not be used within loop body
  --> src/mdtest_snippet.py:44:10
   |
44 | for foo, bar in [(1, 2)]:
   |          ^^^
help: Rename unused `bar` to `_bar`
```

The unsafe rename is offered only when later uses of the same binding do not make it unsafe to rename.

```py
def f():
    # Fixable.
    # snapshot: unused-loop-control-variable
    for foo, bar, baz in (["1", "2", "3"],):
        if foo or baz:
            break
```

```snapshot
error[B007]: Loop control variable `bar` not used within loop body
  --> src/mdtest_snippet.py:49:14
   |
49 |     for foo, bar, baz in (["1", "2", "3"],):
   |              ^^^
help: Rename unused `bar` to `_bar`
   |
48 |     # snapshot: unused-loop-control-variable
   -     for foo, bar, baz in (["1", "2", "3"],):
49 +     for foo, _bar, baz in (["1", "2", "3"],):
50 |         if foo or baz:
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def f():
    # Unfixable due to usage of `bar` outside of loop.
    # snapshot: unused-loop-control-variable
    for foo, bar, baz in (["1", "2", "3"],):
        if foo or baz:
            break

    print(bar)
```

```snapshot
error[B007]: Loop control variable `bar` not used within loop body
  --> src/mdtest_snippet.py:55:14
   |
55 |     for foo, bar, baz in (["1", "2", "3"],):
   |              ^^^
help: Rename unused `bar` to `_bar`
```

```py
def f():
    # Fixable.
    # snapshot: unused-loop-control-variable
    for foo, bar, baz in (["1", "2", "3"],):
        if foo or baz:
            break

    bar = 1
```

```snapshot
error[B007]: Loop control variable `bar` not used within loop body
  --> src/mdtest_snippet.py:63:14
   |
63 |     for foo, bar, baz in (["1", "2", "3"],):
   |              ^^^
help: Rename unused `bar` to `_bar`
   |
62 |     # snapshot: unused-loop-control-variable
   -     for foo, bar, baz in (["1", "2", "3"],):
63 +     for foo, _bar, baz in (["1", "2", "3"],):
64 |         if foo or baz:
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def f():
    # Unfixable.
    # snapshot: unused-loop-control-variable
    for foo, bar, baz in (["1", "2", "3"],):
        if foo or baz:
            break
    else:
        bar = 1

    print(bar)
```

```snapshot
error[B007]: Loop control variable `bar` not used within loop body
  --> src/mdtest_snippet.py:71:14
   |
71 |     for foo, bar, baz in (["1", "2", "3"],):
   |              ^^^
help: Rename unused `bar` to `_bar`
```

```py
def f():
    # Unfixable (false negative) due to usage of `bar` outside of loop.
    # snapshot: unused-loop-control-variable
    for foo, bar, baz in (["1", "2", "3"],):
        if foo or baz:
            break

    bar = 1
    print(bar)
```

```snapshot
error[B007]: Loop control variable `bar` not used within loop body
  --> src/mdtest_snippet.py:81:14
   |
81 |     for foo, bar, baz in (["1", "2", "3"],):
   |              ^^^
help: Rename unused `bar` to `_bar`
```

A trailing underscore can make the proposed rename non-ignorable. Uses in an `elif` condition also count.

```py
# Unfixable due to trailing underscore (`_line_` wouldn't be considered an ignorable
# variable name).
# snapshot: unused-loop-control-variable
for line_ in range(self.header_lines):
    fp.readline()
```

```snapshot
error[B007]: Loop control variable `line_` not used within loop body
  --> src/mdtest_snippet.py:90:5
   |
90 | for line_ in range(self.header_lines):
   |     ^^^^^
```

```py
# Regression test: visitor didn't walk the elif test
for key, value in current_crawler_tags.items():
    if key:
        pass
    elif wanted_tag_value != value:
        pass
```
