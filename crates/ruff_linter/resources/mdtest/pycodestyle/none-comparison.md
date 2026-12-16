# `none-comparison` (`E711`)

```toml
target-version = "py315"
lint.select = ["E711"]
```

## Comparisons with `None`

Equality and inequality comparisons with `None` are reported. The unsafe fix changes the operator
to `is` or `is not`, regardless of which side contains `None`.

```py
# snapshot: none-comparison
if res == None:
    pass
```

```snapshot
error[E711]: Comparison to `None` should be `cond is None`
 --> src/mdtest_snippet.py:2:11
  |
2 | if res == None:
  |           ^^^^
help: Replace with `cond is None`
  |
1 | # snapshot: none-comparison
  - if res == None:
2 + if res is None:
3 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: none-comparison
if res != None:
    pass
```

```snapshot
error[E711]: Comparison to `None` should be `cond is not None`
 --> src/mdtest_snippet.py:5:11
  |
5 | if res != None:
  |           ^^^^
help: Replace with `cond is not None`
  |
4 | # snapshot: none-comparison
  - if res != None:
5 + if res is not None:
6 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: none-comparison
if None == res:
    pass
```

```snapshot
error[E711]: Comparison to `None` should be `cond is None`
 --> src/mdtest_snippet.py:8:4
  |
8 | if None == res:
  |    ^^^^
help: Replace with `cond is None`
  |
7 | # snapshot: none-comparison
  - if None == res:
8 + if None is res:
9 |     pass
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: none-comparison
if None != res:
    pass
```

```snapshot
error[E711]: Comparison to `None` should be `cond is not None`
  --> src/mdtest_snippet.py:11:4
   |
11 | if None != res:
   |    ^^^^
help: Replace with `cond is not None`
   |
10 | # snapshot: none-comparison
   - if None != res:
11 + if None is not res:
12 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

The same fix applies when the other operand is a subscript.

```py
# snapshot: none-comparison
if res[1] == None:
    pass
```

```snapshot
error[E711]: Comparison to `None` should be `cond is None`
  --> src/mdtest_snippet.py:14:14
   |
14 | if res[1] == None:
   |              ^^^^
help: Replace with `cond is None`
   |
13 | # snapshot: none-comparison
   - if res[1] == None:
14 + if res[1] is None:
15 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: none-comparison
if res[1] != None:
    pass
```

```snapshot
error[E711]: Comparison to `None` should be `cond is not None`
  --> src/mdtest_snippet.py:17:14
   |
17 | if res[1] != None:
   |              ^^^^
help: Replace with `cond is not None`
   |
16 | # snapshot: none-comparison
   - if res[1] != None:
17 + if res[1] is not None:
18 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: none-comparison
if None != res[1]:
    pass
```

```snapshot
error[E711]: Comparison to `None` should be `cond is not None`
  --> src/mdtest_snippet.py:20:4
   |
20 | if None != res[1]:
   |    ^^^^
help: Replace with `cond is not None`
   |
19 | # snapshot: none-comparison
   - if None != res[1]:
20 + if None is not res[1]:
21 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: none-comparison
if None == res[1]:
    pass
```

```snapshot
error[E711]: Comparison to `None` should be `cond is None`
  --> src/mdtest_snippet.py:23:4
   |
23 | if None == res[1]:
   |    ^^^^
help: Replace with `cond is None`
   |
22 | # snapshot: none-comparison
   - if None == res[1]:
23 + if None is res[1]:
24 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

Both `None` operands in `x == None != None` are reported separately. Each diagnostic offers the
change to the entire comparison.

```py
# snapshot: none-comparison
# snapshot: none-comparison
if x == None != None:
    pass
```

```snapshot
error[E711]: Comparison to `None` should be `cond is None`
  --> src/mdtest_snippet.py:27:9
   |
27 | if x == None != None:
   |         ^^^^
help: Replace with `cond is None`
   |
26 | # snapshot: none-comparison
   - if x == None != None:
27 + if x is None is not None:
28 |     pass
   |
note: This is an unsafe fix and may change runtime behavior


error[E711]: Comparison to `None` should be `cond is not None`
  --> src/mdtest_snippet.py:27:17
   |
27 | if x == None != None:
   |                 ^^^^
help: Replace with `cond is not None`
   |
26 | # snapshot: none-comparison
   - if x == None != None:
27 + if x is None is not None:
28 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

A `None` comparison at the end of this mixed comparison chain is not reported.

```py
assert x in c > 0 == None
```
