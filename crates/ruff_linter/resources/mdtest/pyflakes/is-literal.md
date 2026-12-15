# `is-literal` (`F632`)

## Identity comparisons with non-singleton literals

```toml
target-version = "py315"
lint.select = ["F632"]
```

Identity checks between a literal and another expression are rewritten as equality checks; `is not`
becomes inequality.

```py
# snapshot: is-literal
if x is "abc":
    pass

# snapshot: is-literal
if 123 is not y:
    pass
```

```snapshot
error[F632]: Use `==` to compare constant literals
 --> src/mdtest_snippet.py:2:4
  |
2 | if x is "abc":
  |    ^^^^^^^^^^
help: Replace `is` with `==`
  |
1 | # snapshot: is-literal
  - if x is "abc":
2 + if x == "abc":
3 |     pass
  |


error[F632]: Use `!=` to compare constant literals
 --> src/mdtest_snippet.py:6:4
  |
6 | if 123 is not y:
  |    ^^^^^^^^^^^^
help: Replace `is not` with `!=`
  |
5 | # snapshot: is-literal
  - if 123 is not y:
6 + if 123 != y:
7 |     pass
  |
```

The rewrite preserves explicit line continuations and comparisons in chains or nested expressions.

<!-- fmt:off -->

```py
# snapshot: is-literal
if 123 is \
        not y:
    pass

# snapshot: is-literal
if "123" is x < 3:
    pass

# snapshot: is-literal
if "123" != x is 3:
    pass

# snapshot: is-literal
if ("123" != x) is 3:
    pass

# snapshot: is-literal
if "123" != (x is 3):
    pass

```

```snapshot
error[F632]: Use `!=` to compare constant literals
  --> src/mdtest_snippet.py:9:4
   |
 9 |   if 123 is \
   |  ____^
10 | |         not y:
   | |_____________^
help: Replace `is not` with `!=`
   |
8  | # snapshot: is-literal
   - if 123 is \
   -         not y:
9  + if 123 != y:
10 |     pass
   |


error[F632]: Use `==` to compare constant literals
  --> src/mdtest_snippet.py:14:4
   |
14 | if "123" is x < 3:
   |    ^^^^^^^^^^^^^^
help: Replace `is` with `==`
   |
13 | # snapshot: is-literal
   - if "123" is x < 3:
14 + if "123" == x < 3:
15 |     pass
   |


error[F632]: Use `==` to compare constant literals
  --> src/mdtest_snippet.py:18:4
   |
18 | if "123" != x is 3:
   |    ^^^^^^^^^^^^^^^
help: Replace `is` with `==`
   |
17 | # snapshot: is-literal
   - if "123" != x is 3:
18 + if "123" != x == 3:
19 |     pass
   |


error[F632]: Use `==` to compare constant literals
  --> src/mdtest_snippet.py:22:4
   |
22 | if ("123" != x) is 3:
   |    ^^^^^^^^^^^^^^^^^
help: Replace `is` with `==`
   |
21 | # snapshot: is-literal
   - if ("123" != x) is 3:
22 + if ("123" != x) == 3:
23 |     pass
   |


error[F632]: Use `==` to compare constant literals
  --> src/mdtest_snippet.py:26:14
   |
26 | if "123" != (x is 3):
   |              ^^^^^^
help: Replace `is` with `==`
   |
25 | # snapshot: is-literal
   - if "123" != (x is 3):
26 + if "123" != (x == 3):
27 |     pass
   |
```

<!-- fmt:on -->

Multiline identity comparisons and independently nested comparisons receive separate edits.

<!-- fmt:off -->

```py
# snapshot: is-literal
{2 is
not ''}

# snapshot: is-literal
{2 is
 not ''}

# snapshot: is-literal
# snapshot: is-literal
if values[1is not None ] is not '-':
    pass

```

```snapshot
error[F632]: Use `!=` to compare constant literals
  --> src/mdtest_snippet.py:30:2
   |
30 |   {2 is
   |  __^
31 | | not ''}
   | |______^
help: Replace `is not` with `!=`
   |
29 | # snapshot: is-literal
   - {2 is
   - not ''}
30 + {2 != ''}
31 |
   |


error[F632]: Use `!=` to compare constant literals
  --> src/mdtest_snippet.py:34:2
   |
34 |   {2 is
   |  __^
35 | |  not ''}
   | |_______^
help: Replace `is not` with `!=`
   |
33 | # snapshot: is-literal
   - {2 is
   -  not ''}
34 + {2 != ''}
35 |
   |


error[F632]: Use `!=` to compare constant literals
  --> src/mdtest_snippet.py:39:4
   |
39 | if values[1is not None ] is not '-':
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `is not` with `!=`
   |
38 | # snapshot: is-literal
   - if values[1is not None ] is not '-':
39 + if values[1is not None ] != '-':
40 |     pass
   |


error[F632]: Use `!=` to compare constant literals
  --> src/mdtest_snippet.py:39:11
   |
39 | if values[1is not None ] is not '-':
   |           ^^^^^^^^^^^^
help: Replace `is not` with `!=`
   |
38 | # snapshot: is-literal
   - if values[1is not None ] is not '-':
39 + if values[1!= None ] is not '-':
40 |     pass
   |
```

<!-- fmt:on -->

The check also reports an identity comparison inside a quoted annotation.

```py
# snapshot: is-literal
variable: "123 is not y"
```

```snapshot
error[F632]: Use `!=` to compare constant literals
  --> src/mdtest_snippet.py:43:12
   |
43 | variable: "123 is not y"
   |            ^^^^^^^^^^^^
help: Replace `is not` with `!=`
   |
42 | # snapshot: is-literal
   - variable: "123 is not y"
43 + variable: "123 != y"
   |
```
