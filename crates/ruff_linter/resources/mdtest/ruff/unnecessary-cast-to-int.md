# `unnecessary-cast-to-int` (`RUF046`)

```toml
target-version = "py315"
lint.select = ["RUF046"]
```

## Integer cast results

The examples use one inferred integer, one inferred float, and functions from `math`.

```py
import math


inferred_int = 1
inferred_float = 1.0
```

Casts around built-ins known to return integers are unnecessary and can be removed safely.

```py
# snapshot: unnecessary-cast-to-int
int(id())
# snapshot: unnecessary-cast-to-int
int(len([]))
# snapshot: unnecessary-cast-to-int
int(ord(foo))
# snapshot: unnecessary-cast-to-int
int(hash(foo, bar))
```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
 --> src/mdtest_snippet.py:7:1
  |
7 | int(id())
  | ^^^^^^^^^
help: Remove unnecessary `int` call
  |
6 | # snapshot: unnecessary-cast-to-int
  - int(id())
7 + id()
8 | # snapshot: unnecessary-cast-to-int
  |


error[RUF046]: Value being cast to `int` is already an integer
 --> src/mdtest_snippet.py:9:1
  |
9 | int(len([]))
  | ^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
8  | # snapshot: unnecessary-cast-to-int
   - int(len([]))
9  + len([])
10 | # snapshot: unnecessary-cast-to-int
   |


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:11:1
   |
11 | int(ord(foo))
   | ^^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
10 | # snapshot: unnecessary-cast-to-int
   - int(ord(foo))
11 + ord(foo)
12 | # snapshot: unnecessary-cast-to-int
   |


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:13:1
   |
13 | int(hash(foo, bar))
   | ^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
12 | # snapshot: unnecessary-cast-to-int
   - int(hash(foo, bar))
13 + hash(foo, bar)
14 | # snapshot: unnecessary-cast-to-int
   |
```

The fix preserves the spelling of the inner call’s argument.

<!-- fmt:off -->

```py
# snapshot: unnecessary-cast-to-int
int(int(''))
```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:15:1
   |
15 | int(int(''))
   | ^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
14 | # snapshot: unnecessary-cast-to-int
   - int(int(''))
15 + int('')
16 | # snapshot: unnecessary-cast-to-int
   |
```

<!-- fmt:on -->

The integer-returning `math` functions have the same safe removal.

```py
# snapshot: unnecessary-cast-to-int
int(math.comb())
# snapshot: unnecessary-cast-to-int
int(math.factorial())
# snapshot: unnecessary-cast-to-int
int(math.gcd())
# snapshot: unnecessary-cast-to-int
int(math.lcm())
# snapshot: unnecessary-cast-to-int
int(math.isqrt())
# snapshot: unnecessary-cast-to-int
int(math.perm())
```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:17:1
   |
17 | int(math.comb())
   | ^^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
16 | # snapshot: unnecessary-cast-to-int
   - int(math.comb())
17 + math.comb()
18 | # snapshot: unnecessary-cast-to-int
   |


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:19:1
   |
19 | int(math.factorial())
   | ^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
18 | # snapshot: unnecessary-cast-to-int
   - int(math.factorial())
19 + math.factorial()
20 | # snapshot: unnecessary-cast-to-int
   |


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:21:1
   |
21 | int(math.gcd())
   | ^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
20 | # snapshot: unnecessary-cast-to-int
   - int(math.gcd())
21 + math.gcd()
22 | # snapshot: unnecessary-cast-to-int
   |


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:23:1
   |
23 | int(math.lcm())
   | ^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
22 | # snapshot: unnecessary-cast-to-int
   - int(math.lcm())
23 + math.lcm()
24 | # snapshot: unnecessary-cast-to-int
   |


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:25:1
   |
25 | int(math.isqrt())
   | ^^^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
24 | # snapshot: unnecessary-cast-to-int
   - int(math.isqrt())
25 + math.isqrt()
26 | # snapshot: unnecessary-cast-to-int
   |


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:27:1
   |
27 | int(math.perm())
   | ^^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
26 | # snapshot: unnecessary-cast-to-int
   - int(math.perm())
27 + math.perm()
28 | # snapshot: unnecessary-cast-to-int
   |
```

`round` returns an integer for these literal inputs and optional digit arguments.

<!-- fmt:off -->

```py
# snapshot: unnecessary-cast-to-int
int(round(1, 0))
# error: 1 [unnecessary-cast-to-int] "Value being cast to `int` is already an integer"
int(round(1, 10))

# snapshot: unnecessary-cast-to-int
int(round(1))
# snapshot: unnecessary-cast-to-int
int(round(1, None))

# snapshot: unnecessary-cast-to-int
int(round(1.))
# snapshot: unnecessary-cast-to-int
int(round(1., None))
```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:29:1
   |
29 | int(round(1, 0))
   | ^^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
28 | # snapshot: unnecessary-cast-to-int
   - int(round(1, 0))
29 + round(1, 0)
30 | # error: 1 [unnecessary-cast-to-int] "Value being cast to `int` is already an integer"
   |


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:34:1
   |
34 | int(round(1))
   | ^^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
33 | # snapshot: unnecessary-cast-to-int
   - int(round(1))
34 + round(1)
35 | # snapshot: unnecessary-cast-to-int
   |


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:36:1
   |
36 | int(round(1, None))
   | ^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
35 | # snapshot: unnecessary-cast-to-int
   - int(round(1, None))
36 + round(1, None)
37 |
   |


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:39:1
   |
39 | int(round(1.))
   | ^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
38 | # snapshot: unnecessary-cast-to-int
   - int(round(1.))
39 + round(1.)
40 | # snapshot: unnecessary-cast-to-int
   |


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:41:1
   |
41 | int(round(1., None))
   | ^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
40 | # snapshot: unnecessary-cast-to-int
   - int(round(1., None))
41 + round(1., None)
42 | # snapshot: unnecessary-cast-to-int
   |
```

<!-- fmt:on -->

Integer literals, an assignment expression, and integer unary operations retain their original
values after removing the cast.

```py
# snapshot: unnecessary-cast-to-int
int(1)
# snapshot: unnecessary-cast-to-int
int(v := 1)
# snapshot: unnecessary-cast-to-int
int(~1)
# snapshot: unnecessary-cast-to-int
int(-1)
# error: 1 [unnecessary-cast-to-int] "Value being cast to `int` is already an integer"
int(+1)
```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:43:1
   |
43 | int(1)
   | ^^^^^^
help: Remove unnecessary `int` call
   |
42 | # snapshot: unnecessary-cast-to-int
   - int(1)
43 + 1
44 | # snapshot: unnecessary-cast-to-int
   |


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:45:1
   |
45 | int(v := 1)
   | ^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
44 | # snapshot: unnecessary-cast-to-int
   - int(v := 1)
45 + (v := 1)
46 | # snapshot: unnecessary-cast-to-int
   |


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:47:1
   |
47 | int(~1)
   | ^^^^^^^
help: Remove unnecessary `int` call
   |
46 | # snapshot: unnecessary-cast-to-int
   - int(~1)
47 + ~1
48 | # snapshot: unnecessary-cast-to-int
   |


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:49:1
   |
49 | int(-1)
   | ^^^^^^^
help: Remove unnecessary `int` call
   |
48 | # snapshot: unnecessary-cast-to-int
   - int(-1)
49 + -1
50 | # error: 1 [unnecessary-cast-to-int] "Value being cast to `int` is already an integer"
   |
```

Integer arithmetic, shifts, and bitwise operations also produce integers.

```py
# snapshot: unnecessary-cast-to-int
int(1 + 1)
# error: 1 [unnecessary-cast-to-int] "Value being cast to `int` is already an integer"
int(1 - 1)
# error: 1 [unnecessary-cast-to-int] "Value being cast to `int` is already an integer"
int(1 * 1)
# error: 1 [unnecessary-cast-to-int] "Value being cast to `int` is already an integer"
int(1 % 1)
```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:53:1
   |
53 | int(1 + 1)
   | ^^^^^^^^^^
help: Remove unnecessary `int` call
   |
52 | # snapshot: unnecessary-cast-to-int
   - int(1 + 1)
53 + 1 + 1
54 | # error: 1 [unnecessary-cast-to-int] "Value being cast to `int` is already an integer"
   |
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-cast-to-int
int(1 ** 1)
```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:61:1
   |
61 | int(1 ** 1)
   | ^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
60 | # snapshot: unnecessary-cast-to-int
   - int(1 ** 1)
61 + 1 ** 1
62 | # snapshot: unnecessary-cast-to-int
   |
```

<!-- fmt:on -->

```py
# snapshot: unnecessary-cast-to-int
int(1 << 1)
# error: 1 [unnecessary-cast-to-int] "Value being cast to `int` is already an integer"
int(1 >> 1)
# snapshot: unnecessary-cast-to-int
int(1 | 1)
# error: 1 [unnecessary-cast-to-int] "Value being cast to `int` is already an integer"
int(1 ^ 1)
# error: 1 [unnecessary-cast-to-int] "Value being cast to `int` is already an integer"
int(1 & 1)
# snapshot: unnecessary-cast-to-int
int(1 // 1)
```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:63:1
   |
63 | int(1 << 1)
   | ^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
62 | # snapshot: unnecessary-cast-to-int
   - int(1 << 1)
63 + 1 << 1
64 | # error: 1 [unnecessary-cast-to-int] "Value being cast to `int` is already an integer"
   |


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:67:1
   |
67 | int(1 | 1)
   | ^^^^^^^^^^
help: Remove unnecessary `int` call
   |
66 | # snapshot: unnecessary-cast-to-int
   - int(1 | 1)
67 + 1 | 1
68 | # error: 1 [unnecessary-cast-to-int] "Value being cast to `int` is already an integer"
   |


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:73:1
   |
73 | int(1 // 1)
   | ^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
72 | # snapshot: unnecessary-cast-to-int
   - int(1 // 1)
73 + 1 // 1
74 | # snapshot: unnecessary-cast-to-int
   |
```

Conditional and boolean expressions can be known integers, and a nested arithmetic expression
remains correctly grouped.

```py
# snapshot: unnecessary-cast-to-int
int(1 if ... else 2)

# snapshot: unnecessary-cast-to-int
int(1 and 0)
# snapshot: unnecessary-cast-to-int
int(0 or -1)


# snapshot: unnecessary-cast-to-int
if int(1 + 2) * 3:
    ...
```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:75:1
   |
75 | int(1 if ... else 2)
   | ^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
74 | # snapshot: unnecessary-cast-to-int
   - int(1 if ... else 2)
75 + 1 if ... else 2
76 |
   |


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:78:1
   |
78 | int(1 and 0)
   | ^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
77 | # snapshot: unnecessary-cast-to-int
   - int(1 and 0)
78 + 1 and 0
79 | # snapshot: unnecessary-cast-to-int
   |


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:80:1
   |
80 | int(0 or -1)
   | ^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
79 | # snapshot: unnecessary-cast-to-int
   - int(0 or -1)
80 + 0 or -1
81 |
   |


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:84:4
   |
84 | if int(1 + 2) * 3:
   |    ^^^^^^^^^^
help: Remove unnecessary `int` call
   |
83 | # snapshot: unnecessary-cast-to-int
   - if int(1 + 2) * 3:
84 + if (1 + 2) * 3:
85 |     ...
   |
```

The `ceil`, `floor`, and `trunc` results are inferred less precisely, so Ruff marks removing these
casts unsafe.

```py
# snapshot: unnecessary-cast-to-int
int(math.ceil())
# snapshot: unnecessary-cast-to-int
int(math.floor())
# snapshot: unnecessary-cast-to-int
int(math.trunc())
```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:87:1
   |
87 | int(math.ceil())
   | ^^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
86 | # snapshot: unnecessary-cast-to-int
   - int(math.ceil())
87 + math.ceil()
88 | # snapshot: unnecessary-cast-to-int
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:89:1
   |
89 | int(math.floor())
   | ^^^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
88 | # snapshot: unnecessary-cast-to-int
   - int(math.floor())
89 + math.floor()
90 | # snapshot: unnecessary-cast-to-int
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:91:1
   |
91 | int(math.trunc())
   | ^^^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
90 | # snapshot: unnecessary-cast-to-int
   - int(math.trunc())
91 + math.trunc()
92 | # snapshot: unnecessary-cast-to-int
   |
note: This is an unsafe fix and may change runtime behavior
```

Casts around `round` calls using inferred or unknown values are also removed only by an unsafe
fix.

```py
# snapshot: unnecessary-cast-to-int
int(round(inferred_int, 0))
# error: 1 [unnecessary-cast-to-int] "Value being cast to `int` is already an integer"
int(round(inferred_int, 10))

# snapshot: unnecessary-cast-to-int
int(round(inferred_int))
# snapshot: unnecessary-cast-to-int
int(round(inferred_int, None))

# snapshot: unnecessary-cast-to-int
int(round(inferred_float))
# snapshot: unnecessary-cast-to-int
int(round(inferred_float, None))

# snapshot: unnecessary-cast-to-int
int(round(unknown))
# snapshot: unnecessary-cast-to-int
int(round(unknown, None))
```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:93:1
   |
93 | int(round(inferred_int, 0))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
92 | # snapshot: unnecessary-cast-to-int
   - int(round(inferred_int, 0))
93 + round(inferred_int, 0)
94 | # error: 1 [unnecessary-cast-to-int] "Value being cast to `int` is already an integer"
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF046]: Value being cast to `int` is already an integer
  --> src/mdtest_snippet.py:98:1
   |
98 | int(round(inferred_int))
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
   |
97 | # snapshot: unnecessary-cast-to-int
   - int(round(inferred_int))
98 + round(inferred_int)
99 | # snapshot: unnecessary-cast-to-int
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF046]: Value being cast to `int` is already an integer
   --> src/mdtest_snippet.py:100:1
    |
100 | int(round(inferred_int, None))
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
    |
99  | # snapshot: unnecessary-cast-to-int
    - int(round(inferred_int, None))
100 + round(inferred_int, None)
101 |
    |
note: This is an unsafe fix and may change runtime behavior


error[RUF046]: Value being cast to `int` is already an integer
   --> src/mdtest_snippet.py:103:1
    |
103 | int(round(inferred_float))
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
    |
102 | # snapshot: unnecessary-cast-to-int
    - int(round(inferred_float))
103 + round(inferred_float)
104 | # snapshot: unnecessary-cast-to-int
    |
note: This is an unsafe fix and may change runtime behavior


error[RUF046]: Value being cast to `int` is already an integer
   --> src/mdtest_snippet.py:105:1
    |
105 | int(round(inferred_float, None))
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
    |
104 | # snapshot: unnecessary-cast-to-int
    - int(round(inferred_float, None))
105 + round(inferred_float, None)
106 |
    |
note: This is an unsafe fix and may change runtime behavior


error[RUF046]: Value being cast to `int` is already an integer
   --> src/mdtest_snippet.py:108:1
    |
108 | int(round(unknown))
    | ^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
    |
107 | # snapshot: unnecessary-cast-to-int
    - int(round(unknown))
108 + round(unknown)
109 | # snapshot: unnecessary-cast-to-int
    |
note: This is an unsafe fix and may change runtime behavior


error[RUF046]: Value being cast to `int` is already an integer
   --> src/mdtest_snippet.py:110:1
    |
110 | int(round(unknown, None))
    | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
    |
109 | # snapshot: unnecessary-cast-to-int
    - int(round(unknown, None))
110 + round(unknown, None)
111 | int(round(1, unknown))
    |
note: This is an unsafe fix and may change runtime behavior
```

Unknown digit counts, float results, unexpected argument types, and extra arguments are not
reported.

```py
int(round(1, unknown))
int(round(1.0, unknown))

int(round(1.0, 0))
int(round(inferred_float, 0))

int(round(inferred_int, unknown))
int(round(inferred_float, unknown))

int(round(unknown, 0))
int(round(unknown, unknown))

int(round(0, 3.14))
int(round(inferred_int, 3.14))

int(round(0, 0), base)
int(round(0, 0, extra=keyword))
```

Other unknown, floating-point, complex, or awaited values are accepted.

```py
int(foo if ... else 4)

int(3.14)
int(2.8j)


async def f():
    int(await f())


int(foo.bar)
int(bar([1][False]))
```

Comparison expressions produce booleans, so these casts are accepted.

```py
int(1 == 1)
int(1 != 1)
int(1 < 1)
int(1 <= 1)
int(1 > 1)
int(1 >= 1)
int(1 in 1)
int(1 not in 1)
int(1 is 1)
int(2 is not 3)
int(foo in 1)
int(foo not in 1)
int(foo is 1)
int(foo is not 1)

int(1 == 2 == 3)
int(foo == 1)
int(foo != 1)
int(foo < 1)
int(foo <= 1)
int(foo > 1)
int(foo >= 1)
```

Operations involving unknown values and expressions whose result is not inferred as an integer are
accepted.

```py
int(v := {}[{}[""]])

int(foo + 1)
int(foo - 1)
int(foo * 1)
int(foo @ 1)
int(foo / 1)
int(foo % 1)
int(foo**1)
int(foo << 1)
int(foo >> 1)
int(foo | 1)
int(foo ^ 1)
int(foo & 1)
int(foo // 1)

int(v := 3.7)

int(not 109)

int(1 / 1)
int(1 @ 1)
```

Multiline arithmetic and `round` expressions retain the required grouping in their fixes.

<!-- fmt:off -->

```py
int(1. if ... else .2)

# snapshot: unnecessary-cast-to-int
int(1 +
    1)

# snapshot: unnecessary-cast-to-int
int(round(1,
          0))

```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
   --> src/mdtest_snippet.py:187:1
    |
187 | / int(1 +
188 | |     1)
    | |______^
help: Remove unnecessary `int` call
    |
186 | # snapshot: unnecessary-cast-to-int
    - int(1 +
187 + (1 +
188 |     1)
    |


error[RUF046]: Value being cast to `int` is already an integer
   --> src/mdtest_snippet.py:191:1
    |
191 | / int(round(1,
192 | |           0))
    | |_____________^
help: Remove unnecessary `int` call
    |
190 | # snapshot: unnecessary-cast-to-int
    - int(round(1,
    -           0))
191 + round(1,
192 +           0)
193 |
    |
```

<!-- fmt:on -->

A call whose opening parenthesis starts on the next line needs surrounding parentheses after
removal ([#15263](https://github.com/astral-sh/ruff/issues/15263)).

<!-- fmt:off -->

```py
# snapshot: unnecessary-cast-to-int
int(round
(1))

```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
   --> src/mdtest_snippet.py:195:1
    |
195 | / int(round
196 | | (1))
    | |____^
help: Remove unnecessary `int` call
    |
194 | # snapshot: unnecessary-cast-to-int
    - int(round
195 + (round
196 | (1))
    |
```

<!-- fmt:on -->

A split attribute access also needs parentheses.

<!-- fmt:off -->

```py
# snapshot: unnecessary-cast-to-int
int(math
.floor(1.5))

```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
   --> src/mdtest_snippet.py:199:1
    |
199 | / int(math
200 | | .floor(1.5))
    | |____________^
help: Remove unnecessary `int` call
    |
198 | # snapshot: unnecessary-cast-to-int
    - int(math
199 + (math
200 | .floor(1.5))
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Comments between the callee and its argument remain inside the replacement.

<!-- fmt:off -->

```py
# snapshot: unnecessary-cast-to-int
int(round # a comment
# and another comment
(10)
)

```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
   --> src/mdtest_snippet.py:203:1
    |
203 | / int(round # a comment
204 | | # and another comment
205 | | (10)
206 | | )
    | |_^
help: Remove unnecessary `int` call
    |
202 | # snapshot: unnecessary-cast-to-int
    - int(round # a comment
203 + (round # a comment
204 | # and another comment
    - (10)
    - )
205 + (10))
206 |
    |
```

<!-- fmt:on -->

Ordinary spacing around a call does not require extra parentheses.

<!-- fmt:off -->

```py
# snapshot: unnecessary-cast-to-int
int(round (17)) # this is safe without parens

# snapshot: unnecessary-cast-to-int
int( round (
                17
            )) # this is also safe without parens

```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
   --> src/mdtest_snippet.py:209:1
    |
209 | int(round (17)) # this is safe without parens
    | ^^^^^^^^^^^^^^^
help: Remove unnecessary `int` call
    |
208 | # snapshot: unnecessary-cast-to-int
    - int(round (17)) # this is safe without parens
209 + round (17) # this is safe without parens
210 |
    |


error[RUF046]: Value being cast to `int` is already an integer
   --> src/mdtest_snippet.py:212:1
    |
212 | / int( round (
213 | |                 17
214 | |             )) # this is also safe without parens
    | |______________^
help: Remove unnecessary `int` call
    |
211 | # snapshot: unnecessary-cast-to-int
    - int( round (
212 + round (
213 |                 17
    -             )) # this is also safe without parens
214 +             ) # this is also safe without parens
215 |
    |
```

<!-- fmt:on -->

Parenthesized callees keep any intervening comments.

<!-- fmt:off -->

```py
# snapshot: unnecessary-cast-to-int
int((round)  # Comment
(42)
)

# snapshot: unnecessary-cast-to-int
int((round  # Comment
)(42)
)

```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
   --> src/mdtest_snippet.py:217:1
    |
217 | / int((round)  # Comment
218 | | (42)
219 | | )
    | |_^
help: Remove unnecessary `int` call
    |
216 | # snapshot: unnecessary-cast-to-int
    - int((round)  # Comment
    - (42)
    - )
217 + ((round)  # Comment
218 + (42))
219 |
    |


error[RUF046]: Value being cast to `int` is already an integer
   --> src/mdtest_snippet.py:222:1
    |
222 | / int((round  # Comment
223 | | )(42)
224 | | )
    | |_^
help: Remove unnecessary `int` call
    |
221 | # snapshot: unnecessary-cast-to-int
    - int((round  # Comment
222 + (round  # Comment
223 | )(42)
    - )
224 |
    |
```

<!-- fmt:on -->

Deleting a comment attached to the outer cast makes the fix unsafe.

<!-- fmt:off -->

```py
# snapshot: unnecessary-cast-to-int
int(  # Unsafe fix because of this comment
(  # Comment
    (round
)  # Comment
)(42)
)

```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
   --> src/mdtest_snippet.py:227:1
    |
227 | / int(  # Unsafe fix because of this comment
228 | | (  # Comment
229 | |     (round
230 | | )  # Comment
231 | | )(42)
232 | | )
    | |_^
help: Remove unnecessary `int` call
    |
226 | # snapshot: unnecessary-cast-to-int
    - int(  # Unsafe fix because of this comment
227 | (  # Comment
228 |     (round
229 | )  # Comment
230 | )(42)
    - )
231 |
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A comment following the inner call also makes removal unsafe if it would be deleted.

<!-- fmt:off -->

```py
# snapshot: unnecessary-cast-to-int
int(
    round(
        42
    ) # unsafe fix because of this comment
)

```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
   --> src/mdtest_snippet.py:235:1
    |
235 | / int(
236 | |     round(
237 | |         42
238 | |     ) # unsafe fix because of this comment
239 | | )
    | |_^
help: Remove unnecessary `int` call
    |
234 | # snapshot: unnecessary-cast-to-int
    - int(
    -     round(
235 + round(
236 |         42
    -     ) # unsafe fix because of this comment
    - )
237 +     )
238 |
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

The same applies to a comment before the outer closing parenthesis.

<!-- fmt:off -->

```py
# snapshot: unnecessary-cast-to-int
int(
    round(
        42
    )
# unsafe fix because of this comment
)

```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
   --> src/mdtest_snippet.py:242:1
    |
242 | / int(
243 | |     round(
244 | |         42
245 | |     )
246 | | # unsafe fix because of this comment
247 | | )
    | |_^
help: Remove unnecessary `int` call
    |
241 | # snapshot: unnecessary-cast-to-int
    - int(
    -     round(
242 + round(
243 |         42
244 |     )
    - # unsafe fix because of this comment
    - )
245 |
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

An integer literal used as an attribute receiver still needs parentheses.

```py
# snapshot: unnecessary-cast-to-int
int(1).real
```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
   --> src/mdtest_snippet.py:250:1
    |
250 | int(1).real
    | ^^^^^^
help: Remove unnecessary `int` call
    |
249 | # snapshot: unnecessary-cast-to-int
    - int(1).real
250 + (1).real
251 | # snapshot: unnecessary-cast-to-int
    |
```

Parentheses keep an integer literal separated from an adjacent keyword.

<!-- fmt:off -->

```py
# snapshot: unnecessary-cast-to-int
int(1)and True

```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
   --> src/mdtest_snippet.py:252:1
    |
252 | int(1)and True
    | ^^^^^^
help: Remove unnecessary `int` call
    |
251 | # snapshot: unnecessary-cast-to-int
    - int(1)and True
252 + (1)and True
253 |
    |
```

<!-- fmt:on -->

A parenthesized `int` callee is recognized too.

<!-- fmt:off -->

```py
def parenthesized_callee():
    # snapshot: unnecessary-cast-to-int
    return(int)(1)

```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
   --> src/mdtest_snippet.py:256:11
    |
256 |     return(int)(1)
    |           ^^^^^^^^
help: Remove unnecessary `int` call
    |
255 |     # snapshot: unnecessary-cast-to-int
    -     return(int)(1)
256 +     return(1)
    |
```

<!-- fmt:on -->

## LF line break in a unary literal

When a unary literal spans an LF line break, removing `int` preserves parentheses around the expression.

<!-- fmt:off -->

```py
# snapshot: unnecessary-cast-to-int
int(-
    1)

```

```snapshot
error[RUF046]: Value being cast to `int` is already an integer
 --> src/mdtest_snippet.py:2:1
  |
2 | / int(-
3 | |     1)
  | |______^
help: Remove unnecessary `int` call
  |
1 | # snapshot: unnecessary-cast-to-int
  - int(-
2 + (-
3 |     1)
  |
```

<!-- fmt:on -->
