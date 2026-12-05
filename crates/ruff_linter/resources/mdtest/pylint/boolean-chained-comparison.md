# `boolean-chained-comparison` (`PLR1716`)

```toml
target-version = "py315"
lint.select = ["PLR1716"]
```

## Chaining adjacent comparisons

Adjacent comparisons joined by `and` can be chained when they share an operand and point in the same direction. Strict and non-strict less-than comparisons can be combined.

```py
a = int(input())
b = int(input())
c = int(input())
# snapshot: boolean-chained-comparison
if a < b and b < c:  # [boolean-chained-comparison]
    pass

a = int(input())
b = int(input())
c = int(input())
# snapshot: boolean-chained-comparison
if a < b and b <= c:  # [boolean-chained-comparison]
    pass

a = int(input())
b = int(input())
c = int(input())
# snapshot: boolean-chained-comparison
if a <= b and b < c:  # [boolean-chained-comparison]
    pass

a = int(input())
b = int(input())
c = int(input())
# snapshot: boolean-chained-comparison
if a <= b and b <= c:  # [boolean-chained-comparison]
    pass
```

```snapshot
error[PLR1716]: Contains chained boolean comparison that can be simplified
 --> src/mdtest_snippet.py:5:4
  |
5 | if a < b and b < c:  # [boolean-chained-comparison]
  |    ^^^^^^^^^^^^^^^
help: Use a single compare expression
  |
4 | # snapshot: boolean-chained-comparison
  - if a < b and b < c:  # [boolean-chained-comparison]
5 + if a < b < c:  # [boolean-chained-comparison]
6 |     pass
  |


error[PLR1716]: Contains chained boolean comparison that can be simplified
  --> src/mdtest_snippet.py:12:4
   |
12 | if a < b and b <= c:  # [boolean-chained-comparison]
   |    ^^^^^^^^^^^^^^^^
help: Use a single compare expression
   |
11 | # snapshot: boolean-chained-comparison
   - if a < b and b <= c:  # [boolean-chained-comparison]
12 + if a < b <= c:  # [boolean-chained-comparison]
13 |     pass
   |


error[PLR1716]: Contains chained boolean comparison that can be simplified
  --> src/mdtest_snippet.py:19:4
   |
19 | if a <= b and b < c:  # [boolean-chained-comparison]
   |    ^^^^^^^^^^^^^^^^
help: Use a single compare expression
   |
18 | # snapshot: boolean-chained-comparison
   - if a <= b and b < c:  # [boolean-chained-comparison]
19 + if a <= b < c:  # [boolean-chained-comparison]
20 |     pass
   |


error[PLR1716]: Contains chained boolean comparison that can be simplified
  --> src/mdtest_snippet.py:26:4
   |
26 | if a <= b and b <= c:  # [boolean-chained-comparison]
   |    ^^^^^^^^^^^^^^^^^
help: Use a single compare expression
   |
25 | # snapshot: boolean-chained-comparison
   - if a <= b and b <= c:  # [boolean-chained-comparison]
26 + if a <= b <= c:  # [boolean-chained-comparison]
27 |     pass
   |
```

The same applies to greater-than comparisons.

```py
a = int(input())
b = int(input())
c = int(input())
# snapshot: boolean-chained-comparison
if a > b and b > c:  # [boolean-chained-comparison]
    pass

a = int(input())
b = int(input())
c = int(input())
# snapshot: boolean-chained-comparison
if a >= b and b > c:  # [boolean-chained-comparison]
    pass

a = int(input())
b = int(input())
c = int(input())
# snapshot: boolean-chained-comparison
if a > b and b >= c:  # [boolean-chained-comparison]
    pass

a = int(input())
b = int(input())
c = int(input())
# snapshot: boolean-chained-comparison
if a >= b and b >= c:  # [boolean-chained-comparison]
    pass
```

```snapshot
error[PLR1716]: Contains chained boolean comparison that can be simplified
  --> src/mdtest_snippet.py:32:4
   |
32 | if a > b and b > c:  # [boolean-chained-comparison]
   |    ^^^^^^^^^^^^^^^
help: Use a single compare expression
   |
31 | # snapshot: boolean-chained-comparison
   - if a > b and b > c:  # [boolean-chained-comparison]
32 + if a > b > c:  # [boolean-chained-comparison]
33 |     pass
   |


error[PLR1716]: Contains chained boolean comparison that can be simplified
  --> src/mdtest_snippet.py:39:4
   |
39 | if a >= b and b > c:  # [boolean-chained-comparison]
   |    ^^^^^^^^^^^^^^^^
help: Use a single compare expression
   |
38 | # snapshot: boolean-chained-comparison
   - if a >= b and b > c:  # [boolean-chained-comparison]
39 + if a >= b > c:  # [boolean-chained-comparison]
40 |     pass
   |


error[PLR1716]: Contains chained boolean comparison that can be simplified
  --> src/mdtest_snippet.py:46:4
   |
46 | if a > b and b >= c:  # [boolean-chained-comparison]
   |    ^^^^^^^^^^^^^^^^
help: Use a single compare expression
   |
45 | # snapshot: boolean-chained-comparison
   - if a > b and b >= c:  # [boolean-chained-comparison]
46 + if a > b >= c:  # [boolean-chained-comparison]
47 |     pass
   |


error[PLR1716]: Contains chained boolean comparison that can be simplified
  --> src/mdtest_snippet.py:53:4
   |
53 | if a >= b and b >= c:  # [boolean-chained-comparison]
   |    ^^^^^^^^^^^^^^^^^
help: Use a single compare expression
   |
52 | # snapshot: boolean-chained-comparison
   - if a >= b and b >= c:  # [boolean-chained-comparison]
53 + if a >= b >= c:  # [boolean-chained-comparison]
54 |     pass
   |
```

A longer conjunction reports each adjacent pair that can be simplified.

```py
a = int(input())
b = int(input())
c = int(input())
d = int(input())
# snapshot: boolean-chained-comparison
# snapshot: boolean-chained-comparison
if a < b and b < c and c < d:  # [boolean-chained-comparison]
    pass

a = int(input())
b = int(input())
c = int(input())
d = int(input())
e = int(input())
# snapshot: boolean-chained-comparison
# snapshot: boolean-chained-comparison
# snapshot: boolean-chained-comparison
if a < b and b < c and c < d and d < e:  # [boolean-chained-comparison]
    pass
```

```snapshot
error[PLR1716]: Contains chained boolean comparison that can be simplified
  --> src/mdtest_snippet.py:61:4
   |
61 | if a < b and b < c and c < d:  # [boolean-chained-comparison]
   |    ^^^^^^^^^^^^^^^
help: Use a single compare expression
   |
60 | # snapshot: boolean-chained-comparison
   - if a < b and b < c and c < d:  # [boolean-chained-comparison]
61 + if a < b < c and c < d:  # [boolean-chained-comparison]
62 |     pass
   |


error[PLR1716]: Contains chained boolean comparison that can be simplified
  --> src/mdtest_snippet.py:61:14
   |
61 | if a < b and b < c and c < d:  # [boolean-chained-comparison]
   |              ^^^^^^^^^^^^^^^
help: Use a single compare expression
   |
60 | # snapshot: boolean-chained-comparison
   - if a < b and b < c and c < d:  # [boolean-chained-comparison]
61 + if a < b and b < c < d:  # [boolean-chained-comparison]
62 |     pass
   |


error[PLR1716]: Contains chained boolean comparison that can be simplified
  --> src/mdtest_snippet.py:72:4
   |
72 | if a < b and b < c and c < d and d < e:  # [boolean-chained-comparison]
   |    ^^^^^^^^^^^^^^^
help: Use a single compare expression
   |
71 | # snapshot: boolean-chained-comparison
   - if a < b and b < c and c < d and d < e:  # [boolean-chained-comparison]
72 + if a < b < c and c < d and d < e:  # [boolean-chained-comparison]
73 |     pass
   |


error[PLR1716]: Contains chained boolean comparison that can be simplified
  --> src/mdtest_snippet.py:72:14
   |
72 | if a < b and b < c and c < d and d < e:  # [boolean-chained-comparison]
   |              ^^^^^^^^^^^^^^^
help: Use a single compare expression
   |
71 | # snapshot: boolean-chained-comparison
   - if a < b and b < c and c < d and d < e:  # [boolean-chained-comparison]
72 + if a < b and b < c < d and d < e:  # [boolean-chained-comparison]
73 |     pass
   |


error[PLR1716]: Contains chained boolean comparison that can be simplified
  --> src/mdtest_snippet.py:72:24
   |
72 | if a < b and b < c and c < d and d < e:  # [boolean-chained-comparison]
   |                        ^^^^^^^^^^^^^^^
help: Use a single compare expression
   |
71 | # snapshot: boolean-chained-comparison
   - if a < b and b < c and c < d and d < e:  # [boolean-chained-comparison]
72 + if a < b and b < c and c < d < e:  # [boolean-chained-comparison]
73 |     pass
   |
```

An `or`, a membership test, or comparisons pointing in different directions are left unchanged.

```py
a = int(input())
b = int(input())
c = int(input())
if a > b or b > c:
    pass

a = int(input())
b = int(input())
c = int(input())
if a > b and b in (1, 2):
    pass

a = int(input())
b = int(input())
c = int(input())
if a < b and b > c:
    pass

a = int(input())
b = int(input())
c = int(input())
if a < b and b >= c:
    pass

a = int(input())
b = int(input())
c = int(input())
if a <= b and b > c:
    pass

a = int(input())
b = int(input())
c = int(input())
if a <= b and b >= c:
    pass
```

The fix balances parentheses around the combined expression. It can also extend an existing comparison chain.

<!-- fmt:off -->

```py
# snapshot: boolean-chained-comparison
(a < b) and b < c
# snapshot: boolean-chained-comparison
a < b and (b < c)
# snapshot: boolean-chained-comparison
((a < b) and b < c)
# snapshot: boolean-chained-comparison
(a < b) and (b < c)
# snapshot: boolean-chained-comparison
(((a < b))) and (b < c)

# snapshot: boolean-chained-comparison
# snapshot: boolean-chained-comparison
(a<b) and b<c and ((c<d))

# snapshot: boolean-chained-comparison
a<b<c and c<d

```

```snapshot
error[PLR1716]: Contains chained boolean comparison that can be simplified
   --> src/mdtest_snippet.py:110:2
    |
110 | (a < b) and b < c
    |  ^^^^^^^^^^^^^^^^
help: Use a single compare expression
    |
109 | # snapshot: boolean-chained-comparison
    - (a < b) and b < c
110 + (a < b < c)
111 | # snapshot: boolean-chained-comparison
    |


error[PLR1716]: Contains chained boolean comparison that can be simplified
   --> src/mdtest_snippet.py:112:1
    |
112 | a < b and (b < c)
    | ^^^^^^^^^^^^^^^^
help: Use a single compare expression
    |
111 | # snapshot: boolean-chained-comparison
    - a < b and (b < c)
112 + (a < b < c)
113 | # snapshot: boolean-chained-comparison
    |


error[PLR1716]: Contains chained boolean comparison that can be simplified
   --> src/mdtest_snippet.py:114:3
    |
114 | ((a < b) and b < c)
    |   ^^^^^^^^^^^^^^^^
help: Use a single compare expression
    |
113 | # snapshot: boolean-chained-comparison
    - ((a < b) and b < c)
114 + ((a < b < c))
115 | # snapshot: boolean-chained-comparison
    |


error[PLR1716]: Contains chained boolean comparison that can be simplified
   --> src/mdtest_snippet.py:116:2
    |
116 | (a < b) and (b < c)
    |  ^^^^^^^^^^^^^^^^^
help: Use a single compare expression
    |
115 | # snapshot: boolean-chained-comparison
    - (a < b) and (b < c)
116 + (a < b < c)
117 | # snapshot: boolean-chained-comparison
    |


error[PLR1716]: Contains chained boolean comparison that can be simplified
   --> src/mdtest_snippet.py:118:4
    |
118 | (((a < b))) and (b < c)
    |    ^^^^^^^^^^^^^^^^^^^
help: Use a single compare expression
    |
117 | # snapshot: boolean-chained-comparison
    - (((a < b))) and (b < c)
118 + (((a < b < c)))
119 |
    |


error[PLR1716]: Contains chained boolean comparison that can be simplified
   --> src/mdtest_snippet.py:122:2
    |
122 | (a<b) and b<c and ((c<d))
    |  ^^^^^^^^^^^^
help: Use a single compare expression
    |
121 | # snapshot: boolean-chained-comparison
    - (a<b) and b<c and ((c<d))
122 + (a<b<c) and ((c<d))
123 |
    |


error[PLR1716]: Contains chained boolean comparison that can be simplified
   --> src/mdtest_snippet.py:122:11
    |
122 | (a<b) and b<c and ((c<d))
    |           ^^^^^^^^^^^^^
help: Use a single compare expression
    |
121 | # snapshot: boolean-chained-comparison
    - (a<b) and b<c and ((c<d))
122 + (a<b) and ((b<c<d))
123 |
    |


error[PLR1716]: Contains chained boolean comparison that can be simplified
   --> src/mdtest_snippet.py:125:1
    |
125 | a<b<c and c<d
    | ^^^^^^^^^^^^^
help: Use a single compare expression
    |
124 | # snapshot: boolean-chained-comparison
    - a<b<c and c<d
125 + a<b<c<d
    |
```

<!-- fmt:on -->

## Parenthesized operands

Ruff combines comparisons that share an operand while balancing the surrounding parentheses.

<!-- fmt:off -->

```py
# snapshot: boolean-chained-comparison
a < (b) and (((b)) < c)
```

```snapshot
error[PLR1716]: Contains chained boolean comparison that can be simplified
 --> src/mdtest_snippet.py:2:1
  |
2 | a < (b) and (((b)) < c)
  | ^^^^^^^^^^^^^^^^^^^^^^
help: Use a single compare expression
  |
1 | # snapshot: boolean-chained-comparison
  - a < (b) and (((b)) < c)
2 + (a < (b) < c)
  |
```

<!-- fmt:on -->

## Multiline comparison chains

```toml
target-version = "py315"
lint.select = ["PLR1716"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

A comparison split across lines can absorb the next comparison while balancing the surrounding
parentheses and retaining internal comments and spacing.

<!-- fmt:off -->

```py
(
    # snapshot: boolean-chained-comparison
    a
    <b
    # hmmm...
    <c
    and ((c<d))
)
```

```snapshot
error[PLR1716]: Contains chained boolean comparison that can be simplified
 --> src/mdtest_snippet.py:3:5
  |
3 | /     a
4 | |     <b
5 | |     # hmmm...
6 | |     <c
7 | |     and ((c<d))
  | |_____________^
help: Use a single compare expression
  |
2 |     # snapshot: boolean-chained-comparison
  -     a
3 +     ((a
4 |     <b
5 |     # hmmm...
  -     <c
  -     and ((c<d))
6 +     <c<d))
7 | )
  |
```

<!-- fmt:on -->
