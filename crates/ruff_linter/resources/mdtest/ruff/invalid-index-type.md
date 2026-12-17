# `invalid-index-type` (`RUF016`)

```toml
target-version = "py315"
lint.select = ["RUF016"]
```

## Index and slice expression types

Integer indices and integer or `None` slice bounds are accepted.

```py
var = "abc"[0]
var = f"abc"[0]
var = [1, 2, 3][0]
var = (1, 2, 3)[0]
var = b"abc"[0]

var = "abc"[0:2]
var = f"abc"[0:2]
var = b"abc"[0:2]
var = [1, 2, 3][0:2]
var = (1, 2, 3)[0:2]
var = [1, 2, 3][None:2]
var = [1, 2, 3][0:None]
var = [1, 2, 3][:2]
var = [1, 2, 3][0:]
```

A string index is reported on strings, f-strings, and bytes.

```py
# snapshot: invalid-index-type
var = "abc"["x"]
# error: 14 [invalid-index-type] "Indexed access to type `str` uses type `str` instead of an integer or slice"
var = f"abc"["x"]

# snapshot: invalid-index-type
var = b"abc"["x"]
```

```snapshot
error[RUF016]: Indexed access to type `str` uses type `str` instead of an integer or slice
  --> src/mdtest_snippet.py:17:13
   |
17 | var = "abc"["x"]
   |             ^^^


error[RUF016]: Indexed access to type `bytes` uses type `str` instead of an integer or slice
  --> src/mdtest_snippet.py:22:14
   |
22 | var = b"abc"["x"]
   |              ^^^
```

Lists, tuples, and list comprehensions are checked as well.

```py
# snapshot: invalid-index-type
var = [1, 2, 3]["x"]
# snapshot: invalid-index-type
var = (1, 2, 3)["x"]

# snapshot: invalid-index-type
var = [x for x in range(10)]["x"]
```

```snapshot
error[RUF016]: Indexed access to type `list` uses type `str` instead of an integer or slice
  --> src/mdtest_snippet.py:24:17
   |
24 | var = [1, 2, 3]["x"]
   |                 ^^^


error[RUF016]: Indexed access to type `tuple` uses type `str` instead of an integer or slice
  --> src/mdtest_snippet.py:26:17
   |
26 | var = (1, 2, 3)["x"]
   |                 ^^^


error[RUF016]: Indexed access to type `list comprehension` uses type `str` instead of an integer or slice
  --> src/mdtest_snippet.py:29:30
   |
29 | var = [x for x in range(10)]["x"]
   |                              ^^^
```

An implicit tuple index or a floating-point index is not an integer index.

```py
# snapshot: invalid-index-type
var = "abc"[1, 2]

# error: 14 [invalid-index-type] "Indexed access to type `list` uses type `str` instead of an integer or slice"
var = [1, 2]["x"]

# snapshot: invalid-index-type
var = [1, 2][0.25]
```

```snapshot
error[RUF016]: Indexed access to type `str` uses type `tuple` instead of an integer or slice
  --> src/mdtest_snippet.py:31:13
   |
31 | var = "abc"[1, 2]
   |             ^^^^


error[RUF016]: Indexed access to type `list` uses type `float` instead of an integer or slice
  --> src/mdtest_snippet.py:37:14
   |
37 | var = [1, 2][0.25]
   |              ^^^^
```

Dictionary displays, comprehensions, and implicit tuple indices are reported using their concrete
expression types.

```py
# snapshot: invalid-index-type
var = [1, 2][{"x": "y"}]

# snapshot: invalid-index-type
var = [1, 2][{x: "y" for x in range(2)}]

# snapshot: invalid-index-type
var = [1, 2][2, 3]

# snapshot: invalid-index-type
var = [1, 2][[x for x in range(2)]]
```

```snapshot
error[RUF016]: Indexed access to type `list` uses type `dict` instead of an integer or slice
  --> src/mdtest_snippet.py:39:14
   |
39 | var = [1, 2][{"x": "y"}]
   |              ^^^^^^^^^^


error[RUF016]: Indexed access to type `list` uses type `dict comprehension` instead of an integer or slice
  --> src/mdtest_snippet.py:42:14
   |
42 | var = [1, 2][{x: "y" for x in range(2)}]
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^


error[RUF016]: Indexed access to type `list` uses type `tuple` instead of an integer or slice
  --> src/mdtest_snippet.py:45:14
   |
45 | var = [1, 2][2, 3]
   |              ^^^^


error[RUF016]: Indexed access to type `list` uses type `list comprehension` instead of an integer or slice
  --> src/mdtest_snippet.py:48:14
   |
48 | var = [1, 2][[x for x in range(2)]]
   |              ^^^^^^^^^^^^^^^^^^^^^
```

Set displays, set comprehensions, and bytes literals are invalid indices too.

```py
# snapshot: invalid-index-type
var = [1, 2][{"x", "y"}]

# snapshot: invalid-index-type
var = [1, 2][{x for x in range(2)}]

# snapshot: invalid-index-type
var = [1, 2][b"x"]
```

```snapshot
error[RUF016]: Indexed access to type `list` uses type `set` instead of an integer or slice
  --> src/mdtest_snippet.py:50:14
   |
50 | var = [1, 2][{"x", "y"}]
   |              ^^^^^^^^^^


error[RUF016]: Indexed access to type `list` uses type `set comprehension` instead of an integer or slice
  --> src/mdtest_snippet.py:53:14
   |
53 | var = [1, 2][{x for x in range(2)}]
   |              ^^^^^^^^^^^^^^^^^^^^^


error[RUF016]: Indexed access to type `list` uses type `bytes` instead of an integer or slice
  --> src/mdtest_snippet.py:56:14
   |
56 | var = [1, 2][b"x"]
   |              ^^^^
```

For a slice, Ruff highlights the invalid lower bound and names its expression type.

```py
# snapshot: invalid-index-type
var = [1, 2, 3]["x":2]
# snapshot: invalid-index-type
var = [1, 2, 3][f"x" : 2]
# snapshot: invalid-index-type
var = [1, 2, 3][1.2:2]
# snapshot: invalid-index-type
var = [1, 2, 3][{"x"} : 2]
# snapshot: invalid-index-type
var = [1, 2, 3][{x for x in range(2)} : 2]
# snapshot: invalid-index-type
var = [1, 2, 3][{"x": x for x in range(2)} : 2]
# snapshot: invalid-index-type
var = [1, 2, 3][[x for x in range(2)] : 2]
```

```snapshot
error[RUF016]: Slice in indexed access to type `list` uses type `str` instead of an integer
  --> src/mdtest_snippet.py:58:17
   |
58 | var = [1, 2, 3]["x":2]
   |                 ^^^


error[RUF016]: Slice in indexed access to type `list` uses type `str` instead of an integer
  --> src/mdtest_snippet.py:60:17
   |
60 | var = [1, 2, 3][f"x" : 2]
   |                 ^^^^


error[RUF016]: Slice in indexed access to type `list` uses type `float` instead of an integer
  --> src/mdtest_snippet.py:62:17
   |
62 | var = [1, 2, 3][1.2:2]
   |                 ^^^


error[RUF016]: Slice in indexed access to type `list` uses type `set` instead of an integer
  --> src/mdtest_snippet.py:64:17
   |
64 | var = [1, 2, 3][{"x"} : 2]
   |                 ^^^^^


error[RUF016]: Slice in indexed access to type `list` uses type `set comprehension` instead of an integer
  --> src/mdtest_snippet.py:66:17
   |
66 | var = [1, 2, 3][{x for x in range(2)} : 2]
   |                 ^^^^^^^^^^^^^^^^^^^^^


error[RUF016]: Slice in indexed access to type `list` uses type `dict comprehension` instead of an integer
  --> src/mdtest_snippet.py:68:17
   |
68 | var = [1, 2, 3][{"x": x for x in range(2)} : 2]
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^


error[RUF016]: Slice in indexed access to type `list` uses type `list comprehension` instead of an integer
  --> src/mdtest_snippet.py:70:17
   |
70 | var = [1, 2, 3][[x for x in range(2)] : 2]
   |                 ^^^^^^^^^^^^^^^^^^^^^
```

The same check applies to an upper bound.

```py
# snapshot: invalid-index-type
var = [1, 2, 3][0:"x"]
# error: 21 [invalid-index-type] "Slice in indexed access to type `list` uses type `str` instead of an integer"
var = [1, 2, 3][0 : f"x"]
# error: 19 [invalid-index-type] "Slice in indexed access to type `list` uses type `float` instead of an integer"
var = [1, 2, 3][0:1.2]
# error: 21 [invalid-index-type] "Slice in indexed access to type `list` uses type `set` instead of an integer"
var = [1, 2, 3][0 : {"x"}]
# error: 21 [invalid-index-type] "Slice in indexed access to type `list` uses type `set comprehension` instead of an integer"
var = [1, 2, 3][0 : {x for x in range(2)}]
# error: 21 [invalid-index-type] "Slice in indexed access to type `list` uses type `dict comprehension` instead of an integer"
var = [1, 2, 3][0 : {"x": x for x in range(2)}]
# error: 21 [invalid-index-type] "Slice in indexed access to type `list` uses type `list comprehension` instead of an integer"
var = [1, 2, 3][0 : [x for x in range(2)]]
```

```snapshot
error[RUF016]: Slice in indexed access to type `list` uses type `str` instead of an integer
  --> src/mdtest_snippet.py:72:19
   |
72 | var = [1, 2, 3][0:"x"]
   |                   ^^^
```

It also applies to the slice step.

```py
# snapshot: invalid-index-type
var = [1, 2, 3][0:1:"x"]
# error: 25 [invalid-index-type] "Slice in indexed access to type `list` uses type `str` instead of an integer"
var = [1, 2, 3][0 : 1 : f"x"]
# error: 21 [invalid-index-type] "Slice in indexed access to type `list` uses type `float` instead of an integer"
var = [1, 2, 3][0:1:1.2]
# error: 25 [invalid-index-type] "Slice in indexed access to type `list` uses type `set` instead of an integer"
var = [1, 2, 3][0 : 1 : {"x"}]
# error: 25 [invalid-index-type] "Slice in indexed access to type `list` uses type `set comprehension` instead of an integer"
var = [1, 2, 3][0 : 1 : {x for x in range(2)}]
# error: 25 [invalid-index-type] "Slice in indexed access to type `list` uses type `dict comprehension` instead of an integer"
var = [1, 2, 3][0 : 1 : {"x": x for x in range(2)}]
# error: 25 [invalid-index-type] "Slice in indexed access to type `list` uses type `list comprehension` instead of an integer"
var = [1, 2, 3][0 : 1 : [x for x in range(2)]]
```

```snapshot
error[RUF016]: Slice in indexed access to type `list` uses type `str` instead of an integer
  --> src/mdtest_snippet.py:86:21
   |
86 | var = [1, 2, 3][0:1:"x"]
   |                     ^^^
```

Each invalid bound in one slice receives its own diagnostic.

```py
# snapshot: invalid-index-type
# snapshot: invalid-index-type
var = [1, 2, 3]["x":"y"]
```

```snapshot
error[RUF016]: Slice in indexed access to type `list` uses type `str` instead of an integer
   --> src/mdtest_snippet.py:101:17
    |
101 | var = [1, 2, 3]["x":"y"]
    |                 ^^^


error[RUF016]: Slice in indexed access to type `list` uses type `str` instead of an integer
   --> src/mdtest_snippet.py:101:21
    |
101 | var = [1, 2, 3]["x":"y"]
    |                     ^^^
```

A chain of subscriptions is reported only for the first access whose indexed value has a recognized type.

```py
# error: 17 [invalid-index-type] "Indexed access to type `list` uses type `str` instead of an integer or slice"
var = [1, 2, 3]["x"]["y"]["z"]
```

Ruff does not infer index or indexed-value types from variables or function calls, and does not
check `bytearray` calls.

```py
x = "x"
var = "abc"[x]


def func():
    return 1


var = "abc"[func()]

x = [1, 2, 3]
var = x["y"]

var = bytearray(b"abc")["x"]
```

Variable slice bounds are likewise unknown.

```py
x = "x"
var = [1, 2, 3][0:x]
var = [1, 2, 3][x:1]
```

Boolean indices and bounds are accepted ([#20204](https://github.com/astral-sh/ruff/issues/20204)).

```py
var = [1, 2, 3][False]
var = [1, 2, 3][False:True:True]
```

Template strings, lambdas, and generator expressions have distinct invalid index types.

```py
# snapshot: invalid-index-type
var = [1, 2][t"x"]

# snapshot: invalid-index-type
var = [1, 2, 3][lambda: 0]

# snapshot: invalid-index-type
var = [1, 2, 3][(x for x in ())]
```

```snapshot
error[RUF016]: Indexed access to type `list` uses type `Template` instead of an integer or slice
   --> src/mdtest_snippet.py:124:14
    |
124 | var = [1, 2][t"x"]
    |              ^^^^


error[RUF016]: Indexed access to type `list` uses type `lambda` instead of an integer or slice
   --> src/mdtest_snippet.py:127:17
    |
127 | var = [1, 2, 3][lambda: 0]
    |                 ^^^^^^^^^


error[RUF016]: Indexed access to type `list` uses type `generator` instead of an integer or slice
   --> src/mdtest_snippet.py:130:17
    |
130 | var = [1, 2, 3][(x for x in ())]
    |                 ^^^^^^^^^^^^^^^
```

An unknown lower bound does not prevent a later recognized invalid bound from being reported.

```py
x = "x"
# error: 19 [invalid-index-type] "Slice in indexed access to type `list` uses type `str` instead of an integer"
var = [1, 2, 3][x:"y"]
```
