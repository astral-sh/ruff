# `for-loop-writes` (`FURB122`)

```toml
target-version = "py315"
lint.select = ["FURB122"]
```

## Writing successive values

A loop whose entire body writes one value to an open file can use `writelines`. An unchanged loop
value can be passed as the iterable directly; a transformed or different value needs a generator.

```py
from pathlib import Path

lines = ["line 1", "line 2", "line 3"]
```

```py
def _():
    with open("file", "w") as f:
        # snapshot: for-loop-writes
        for line in lines:
            f.write(line)
```

```snapshot
error[FURB122]: Use of `f.write` in a for loop
 --> src/mdtest_snippet.py:7:9
  |
7 | /         for line in lines:
8 | |             f.write(line)
  | |_________________________^
help: Replace with `f.writelines`
  |
6 |         # snapshot: for-loop-writes
  -         for line in lines:
  -             f.write(line)
7 +         f.writelines(lines)
8 | def _():
  |
```

```py
def _():
    other_line = "other line"
    with Path("file").open("w") as f:
        # snapshot: for-loop-writes
        for line in lines:
            f.write(other_line)
```

```snapshot
error[FURB122]: Use of `f.write` in a for loop
  --> src/mdtest_snippet.py:13:9
   |
13 | /         for line in lines:
14 | |             f.write(other_line)
   | |_______________________________^
help: Replace with `f.writelines`
   |
12 |         # snapshot: for-loop-writes
   -         for line in lines:
   -             f.write(other_line)
13 +         f.writelines(other_line for line in lines)
14 | def _():
   |
```

The same rule applies to files opened through `Path`, including binary files and values
transformed by a method.

```py
def _():
    with Path("file").open("w") as f:
        # error: [for-loop-writes] "Use of `f.write` in a for loop"
        for line in lines:
            f.write(line)
```

```py
def _():
    with Path("file").open("wb") as f:
        # snapshot: for-loop-writes
        for line in lines:
            f.write(line.encode())
```

```snapshot
error[FURB122]: Use of `f.write` in a for loop
  --> src/mdtest_snippet.py:23:9
   |
23 | /         for line in lines:
24 | |             f.write(line.encode())
   | |__________________________________^
help: Replace with `f.writelines`
   |
22 |         # snapshot: for-loop-writes
   -         for line in lines:
   -             f.write(line.encode())
23 +         f.writelines(line.encode() for line in lines)
24 | def _():
   |
```

```py
def _():
    with Path("file").open("w") as f:
        # snapshot: for-loop-writes
        for line in lines:
            f.write(line.upper())
```

```snapshot
error[FURB122]: Use of `f.write` in a for loop
  --> src/mdtest_snippet.py:28:9
   |
28 | /         for line in lines:
29 | |             f.write(line.upper())
   | |_________________________________^
help: Replace with `f.writelines`
   |
27 |         # snapshot: for-loop-writes
   -         for line in lines:
   -             f.write(line.upper())
28 +         f.writelines(line.upper() for line in lines)
29 | def _():
   |
```

Statements before the loop do not prevent the rewrite. Deleting a comment inside the loop makes
its fix unsafe.

```py
def _():
    with Path("file").open("w") as f:
        pass

        # error: [for-loop-writes] "Use of `f.write` in a for loop"
        for line in lines:
            f.write(line)
```

```py
def _():
    with open("file", "w") as f:
        # snapshot: for-loop-writes
        for line in lines:
            # a really important comment
            f.write(line)
```

```snapshot
error[FURB122]: Use of `f.write` in a for loop
  --> src/mdtest_snippet.py:40:9
   |
40 | /         for line in lines:
41 | |             # a really important comment
42 | |             f.write(line)
   | |_________________________^
help: Replace with `f.writelines`
   |
39 |         # snapshot: for-loop-writes
   -         for line in lines:
   -             # a really important comment
   -             f.write(line)
40 +         f.writelines(lines)
41 | def _():
   |
note: This is an unsafe fix and may change runtime behavior
```

Unusual loop targets are preserved when the replacement needs a generator.

```py
def _():
    with open("file", "w") as f:
        # snapshot: for-loop-writes
        for () in a:
            f.write(())
```

```snapshot
error[FURB122]: Use of `f.write` in a for loop
  --> src/mdtest_snippet.py:46:9
   |
46 | /         for () in a:
47 | |             f.write(())
   | |_______________________^
help: Replace with `f.writelines`
   |
45 |         # snapshot: for-loop-writes
   -         for () in a:
   -             f.write(())
46 +         f.writelines(() for () in a)
47 | def _():
   |
```

```py
def _():
    with open("file", "w") as f:
        # snapshot: for-loop-writes
        for a, b, c in d:
            f.write((a, b))
```

```snapshot
error[FURB122]: Use of `f.write` in a for loop
  --> src/mdtest_snippet.py:51:9
   |
51 | /         for a, b, c in d:
52 | |             f.write((a, b))
   | |___________________________^
help: Replace with `f.writelines`
   |
50 |         # snapshot: for-loop-writes
   -         for a, b, c in d:
   -             f.write((a, b))
51 +         f.writelines((a, b) for a, b, c in d)
52 | def _():
   |
```

```py
def _():
    with open("file", "w") as f:
        # snapshot: for-loop-writes
        for [(), [a.b], (c,)] in d:
            f.write(())
```

```snapshot
error[FURB122]: Use of `f.write` in a for loop
  --> src/mdtest_snippet.py:56:9
   |
56 | /         for [(), [a.b], (c,)] in d:
57 | |             f.write(())
   | |_______________________^
help: Replace with `f.writelines`
   |
55 |         # snapshot: for-loop-writes
   -         for [(), [a.b], (c,)] in d:
   -             f.write(())
56 +         f.writelines(() for [(), [a.b], (c,)] in d)
57 | def _():
   |
```

```py
def _():
    with open("file", "w") as f:
        # snapshot: for-loop-writes
        for [([([a[b]],)],), [], (c[d],)] in e:
            f.write(())
```

```snapshot
error[FURB122]: Use of `f.write` in a for loop
  --> src/mdtest_snippet.py:61:9
   |
61 | /         for [([([a[b]],)],), [], (c[d],)] in e:
62 | |             f.write(())
   | |_______________________^
help: Replace with `f.writelines`
   |
60 |         # snapshot: for-loop-writes
   -         for [([([a[b]],)],), [], (c[d],)] in e:
   -             f.write(())
61 +         f.writelines(() for [([([a[b]],)],), [], (c[d],)] in e)
62 | def _():
   |
```

An unparenthesized tuple iterable is parenthesized where needed in the replacement. A comment
inside the iterable is removed only by an unsafe fix. See [the tuple-iterable
regression](https://github.com/astral-sh/ruff/issues/15936).

```py
def _():
    with open("file", "w") as f:
        # snapshot: for-loop-writes
        for char in "a", "b":
            f.write(char)
```

```snapshot
error[FURB122]: Use of `f.write` in a for loop
  --> src/mdtest_snippet.py:66:9
   |
66 | /         for char in "a", "b":
67 | |             f.write(char)
   | |_________________________^
help: Replace with `f.writelines`
   |
65 |         # snapshot: for-loop-writes
   -         for char in "a", "b":
   -             f.write(char)
66 +         f.writelines(("a", "b"))
67 | def _():
   |
```

```py
def _():
    with open("file", "w") as f:
        # snapshot: for-loop-writes
        for char in "a", "b":
            f.write(f"{char}")
```

```snapshot
error[FURB122]: Use of `f.write` in a for loop
  --> src/mdtest_snippet.py:71:9
   |
71 | /         for char in "a", "b":
72 | |             f.write(f"{char}")
   | |______________________________^
help: Replace with `f.writelines`
   |
70 |         # snapshot: for-loop-writes
   -         for char in "a", "b":
   -             f.write(f"{char}")
71 +         f.writelines(f"{char}" for char in ("a", "b"))
72 | def _():
   |
```

<!-- fmt:off -->

```py
def _():
    with open("file", "w") as f:
        # snapshot: for-loop-writes
        for char in (
            "a",  # Comment
            "b"
        ):
            f.write(f"{char}")

```

<!-- fmt:on -->

```snapshot
error[FURB122]: Use of `f.write` in a for loop
  --> src/mdtest_snippet.py:76:9
   |
76 | /         for char in (
77 | |             "a",  # Comment
78 | |             "b"
79 | |         ):
80 | |             f.write(f"{char}")
   | |______________________________^
help: Replace with `f.writelines`
   |
75 |         # snapshot: for-loop-writes
   -         for char in (
76 +         f.writelines(f"{char}" for char in (
77 |             "a",  # Comment
78 |             "b"
   -         ):
   -             f.write(f"{char}")
79 +         ))
80 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Other loops remain unchanged when the receiver is not an open-file binding, the loop has
additional statements or an `else`, it is async, or the call does not write a value.

```py
def _():
    for line in lines:
        Path("file").open("w").write(line)


def _():
    with Path("file").open("w") as f:
        for line in lines:
            pass

            f.write(line)


def _():
    with Path("file").open("w") as f:
        for line in lines:
            f.write(line)
        else:
            pass


async def func():
    with Path("file").open("w") as f:
        async for line in lines:  # type: ignore
            f.write(line)


def _():
    with Path("file").open("w") as f:
        for line in lines:
            f.write()  # type: ignore
```

The loop target must not escape into a global, nonlocal, existing, or later-used binding.

```py
def _():
    with open("file", "w") as f:
        global CURRENT_LINE
        for CURRENT_LINE in lines:
            f.write(CURRENT_LINE)


def _():
    foo = 1

    def __():
        with open("file", "w") as f:
            nonlocal foo
            for foo in lines:
                f.write(foo)


def _():
    with open("file", "w") as f:
        line = ""
        for line in lines:
            f.write(line)


def _():
    with open("file", "w") as f:
        for a, b, c in d:
            f.write((a, b))
        print(a)


def _():
    with open("file", "w") as f:
        for [*[*a]], b, [[c]] in d:
            f.write((a, b))
        print(c)


def _():
    with open("file", "w") as f:
        global global_foo
        for [a, b, (global_foo, c)] in d:
            f.write((a, b))
```

Lambda and conditional iterables receive parentheses inside a generator expression, but not when
passed directly as the `writelines` argument. Existing parentheses are retained. See [the
iterable-expression regression](https://github.com/astral-sh/ruff/issues/18590).

```py
def _():
    with Path("file.txt").open("w", encoding="utf-8") as f:
        # snapshot: for-loop-writes
        for l in lambda: 0:
            f.write(f"[{l}]")
```

```snapshot
error[FURB122]: Use of `f.write` in a for loop
   --> src/mdtest_snippet.py:159:9
    |
159 | /         for l in lambda: 0:
160 | |             f.write(f"[{l}]")
    | |_____________________________^
help: Replace with `f.writelines`
    |
158 |         # snapshot: for-loop-writes
    -         for l in lambda: 0:
    -             f.write(f"[{l}]")
159 +         f.writelines(f"[{l}]" for l in (lambda: 0))
160 | def _():
    |
```

```py
def _():
    with Path("file.txt").open("w", encoding="utf-8") as f:
        # snapshot: for-loop-writes
        for l in (1,) if True else (2,):
            f.write(f"[{l}]")
```

```snapshot
error[FURB122]: Use of `f.write` in a for loop
   --> src/mdtest_snippet.py:164:9
    |
164 | /         for l in (1,) if True else (2,):
165 | |             f.write(f"[{l}]")
    | |_____________________________^
help: Replace with `f.writelines`
    |
163 |         # snapshot: for-loop-writes
    -         for l in (1,) if True else (2,):
    -             f.write(f"[{l}]")
164 +         f.writelines(f"[{l}]" for l in ((1,) if True else (2,)))
165 | def _():
    |
```

```py
def _():
    with open("file", "w") as f:
        # snapshot: for-loop-writes
        for line in lambda: 0:
            f.write(line)
```

```snapshot
error[FURB122]: Use of `f.write` in a for loop
   --> src/mdtest_snippet.py:169:9
    |
169 | /         for line in lambda: 0:
170 | |             f.write(line)
    | |_________________________^
help: Replace with `f.writelines`
    |
168 |         # snapshot: for-loop-writes
    -         for line in lambda: 0:
    -             f.write(line)
169 +         f.writelines(lambda: 0)
170 | def _():
    |
```

```py
def _():
    with open("file", "w") as f:
        # snapshot: for-loop-writes
        for line in (1,) if True else (2,):
            f.write(line)
```

```snapshot
error[FURB122]: Use of `f.write` in a for loop
   --> src/mdtest_snippet.py:174:9
    |
174 | /         for line in (1,) if True else (2,):
175 | |             f.write(line)
    | |_________________________^
help: Replace with `f.writelines`
    |
173 |         # snapshot: for-loop-writes
    -         for line in (1,) if True else (2,):
    -             f.write(line)
174 +         f.writelines((1,) if True else (2,))
175 | def _():
    |
```

<!-- fmt:off -->

```py
def _():
    with open("file", "w") as f:
        # snapshot: for-loop-writes
        for line in (lambda: 0):
            f.write(f"{line}")

```

<!-- fmt:on -->

```snapshot
error[FURB122]: Use of `f.write` in a for loop
   --> src/mdtest_snippet.py:179:9
    |
179 | /         for line in (lambda: 0):
180 | |             f.write(f"{line}")
    | |______________________________^
help: Replace with `f.writelines`
    |
178 |         # snapshot: for-loop-writes
    -         for line in (lambda: 0):
    -             f.write(f"{line}")
179 +         f.writelines(f"{line}" for line in (lambda: 0))
180 |
    |
```

<!-- fmt:off -->

```py
def _():
    with open("file", "w") as f:
        # snapshot: for-loop-writes
        for line in ((1,) if True else (2,)):
            f.write(f"{line}")

```

<!-- fmt:on -->

```snapshot
error[FURB122]: Use of `f.write` in a for loop
   --> src/mdtest_snippet.py:185:9
    |
185 | /         for line in ((1,) if True else (2,)):
186 | |             f.write(f"{line}")
    | |______________________________^
help: Replace with `f.writelines`
    |
184 |         # snapshot: for-loop-writes
    -         for line in ((1,) if True else (2,)):
    -             f.write(f"{line}")
185 +         f.writelines(f"{line}" for line in ((1,) if True else (2,)))
    |
```
