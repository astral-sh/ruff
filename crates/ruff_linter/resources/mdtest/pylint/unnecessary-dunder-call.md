# `unnecessary-dunder-call` (`PLC2801`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["PLC2801"]
```

## Dunder calls and replacements

Explicit arithmetic, comparison, conversion, and unary dunder calls can use Python operators or builtins.

```py
from typing import Any

a = 2
# snapshot: unnecessary-dunder-call
print((3.0).__add__(4.0))  # PLC2801
# snapshot: unnecessary-dunder-call
print((3.0).__sub__(4.0))  # PLC2801
# snapshot: unnecessary-dunder-call
print((3.0).__mul__(4.0))  # PLC2801
# snapshot: unnecessary-dunder-call
print((3.0).__truediv__(4.0))  # PLC2801
# snapshot: unnecessary-dunder-call
print((3.0).__floordiv__(4.0))  # PLC2801
# snapshot: unnecessary-dunder-call
print((3.0).__mod__(4.0))  # PLC2801
# snapshot: unnecessary-dunder-call
print((3.0).__eq__(4.0))  # PLC2801
# snapshot: unnecessary-dunder-call
print((3.0).__ne__(4.0))  # PLC2801
# snapshot: unnecessary-dunder-call
print((3.0).__lt__(4.0))  # PLC2801
# snapshot: unnecessary-dunder-call
print((3.0).__le__(4.0))  # PLC2801
# snapshot: unnecessary-dunder-call
print((3.0).__gt__(4.0))  # PLC2801
# snapshot: unnecessary-dunder-call
print((3.0).__ge__(4.0))  # PLC2801
# snapshot: unnecessary-dunder-call
print((3.0).__str__())  # PLC2801
# snapshot: unnecessary-dunder-call
print((3.0).__repr__())  # PLC2801
# snapshot: unnecessary-dunder-call
print([1, 2, 3].__len__())  # PLC2801
# snapshot: unnecessary-dunder-call
print((1).__neg__())  # PLC2801
```

```snapshot
error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
 --> src/mdtest_snippet.py:5:7
  |
5 | print((3.0).__add__(4.0))  # PLC2801
  |       ^^^^^^^^^^^^^^^^^^
help: Use `+` operator
  |
4 | # snapshot: unnecessary-dunder-call
  - print((3.0).__add__(4.0))  # PLC2801
5 + print(3.0 + 4.0)  # PLC2801
6 | # snapshot: unnecessary-dunder-call
  |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__sub__`. Use `-` operator.
 --> src/mdtest_snippet.py:7:7
  |
7 | print((3.0).__sub__(4.0))  # PLC2801
  |       ^^^^^^^^^^^^^^^^^^
help: Use `-` operator
  |
6 | # snapshot: unnecessary-dunder-call
  - print((3.0).__sub__(4.0))  # PLC2801
7 + print(3.0 - 4.0)  # PLC2801
8 | # snapshot: unnecessary-dunder-call
  |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__mul__`. Use `*` operator.
 --> src/mdtest_snippet.py:9:7
  |
9 | print((3.0).__mul__(4.0))  # PLC2801
  |       ^^^^^^^^^^^^^^^^^^
help: Use `*` operator
   |
8  | # snapshot: unnecessary-dunder-call
   - print((3.0).__mul__(4.0))  # PLC2801
9  + print(3.0 * 4.0)  # PLC2801
10 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__truediv__`. Use `/` operator.
  --> src/mdtest_snippet.py:11:7
   |
11 | print((3.0).__truediv__(4.0))  # PLC2801
   |       ^^^^^^^^^^^^^^^^^^^^^^
help: Use `/` operator
   |
10 | # snapshot: unnecessary-dunder-call
   - print((3.0).__truediv__(4.0))  # PLC2801
11 + print(3.0 / 4.0)  # PLC2801
12 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__floordiv__`. Use `//` operator.
  --> src/mdtest_snippet.py:13:7
   |
13 | print((3.0).__floordiv__(4.0))  # PLC2801
   |       ^^^^^^^^^^^^^^^^^^^^^^^
help: Use `//` operator
   |
12 | # snapshot: unnecessary-dunder-call
   - print((3.0).__floordiv__(4.0))  # PLC2801
13 + print(3.0 // 4.0)  # PLC2801
14 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__mod__`. Use `%` operator.
  --> src/mdtest_snippet.py:15:7
   |
15 | print((3.0).__mod__(4.0))  # PLC2801
   |       ^^^^^^^^^^^^^^^^^^
help: Use `%` operator
   |
14 | # snapshot: unnecessary-dunder-call
   - print((3.0).__mod__(4.0))  # PLC2801
15 + print(3.0 % 4.0)  # PLC2801
16 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__eq__`. Use `==` operator.
  --> src/mdtest_snippet.py:17:7
   |
17 | print((3.0).__eq__(4.0))  # PLC2801
   |       ^^^^^^^^^^^^^^^^^
help: Use `==` operator
   |
16 | # snapshot: unnecessary-dunder-call
   - print((3.0).__eq__(4.0))  # PLC2801
17 + print(3.0 == 4.0)  # PLC2801
18 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__ne__`. Use `!=` operator.
  --> src/mdtest_snippet.py:19:7
   |
19 | print((3.0).__ne__(4.0))  # PLC2801
   |       ^^^^^^^^^^^^^^^^^
help: Use `!=` operator
   |
18 | # snapshot: unnecessary-dunder-call
   - print((3.0).__ne__(4.0))  # PLC2801
19 + print(3.0 != 4.0)  # PLC2801
20 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__lt__`. Use `<` operator.
  --> src/mdtest_snippet.py:21:7
   |
21 | print((3.0).__lt__(4.0))  # PLC2801
   |       ^^^^^^^^^^^^^^^^^
help: Use `<` operator
   |
20 | # snapshot: unnecessary-dunder-call
   - print((3.0).__lt__(4.0))  # PLC2801
21 + print(3.0 < 4.0)  # PLC2801
22 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__le__`. Use `<=` operator.
  --> src/mdtest_snippet.py:23:7
   |
23 | print((3.0).__le__(4.0))  # PLC2801
   |       ^^^^^^^^^^^^^^^^^
help: Use `<=` operator
   |
22 | # snapshot: unnecessary-dunder-call
   - print((3.0).__le__(4.0))  # PLC2801
23 + print(3.0 <= 4.0)  # PLC2801
24 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__gt__`. Use `>` operator.
  --> src/mdtest_snippet.py:25:7
   |
25 | print((3.0).__gt__(4.0))  # PLC2801
   |       ^^^^^^^^^^^^^^^^^
help: Use `>` operator
   |
24 | # snapshot: unnecessary-dunder-call
   - print((3.0).__gt__(4.0))  # PLC2801
25 + print(3.0 > 4.0)  # PLC2801
26 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__ge__`. Use `>=` operator.
  --> src/mdtest_snippet.py:27:7
   |
27 | print((3.0).__ge__(4.0))  # PLC2801
   |       ^^^^^^^^^^^^^^^^^
help: Use `>=` operator
   |
26 | # snapshot: unnecessary-dunder-call
   - print((3.0).__ge__(4.0))  # PLC2801
27 + print(3.0 >= 4.0)  # PLC2801
28 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__str__`. Use `str()` builtin.
  --> src/mdtest_snippet.py:29:7
   |
29 | print((3.0).__str__())  # PLC2801
   |       ^^^^^^^^^^^^^^^
help: Use `str()` builtin
   |
28 | # snapshot: unnecessary-dunder-call
   - print((3.0).__str__())  # PLC2801
29 + print(str(3.0))  # PLC2801
30 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__repr__`. Use `repr()` builtin.
  --> src/mdtest_snippet.py:31:7
   |
31 | print((3.0).__repr__())  # PLC2801
   |       ^^^^^^^^^^^^^^^^
help: Use `repr()` builtin
   |
30 | # snapshot: unnecessary-dunder-call
   - print((3.0).__repr__())  # PLC2801
31 + print(repr(3.0))  # PLC2801
32 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__len__`. Use `len()` builtin.
  --> src/mdtest_snippet.py:33:7
   |
33 | print([1, 2, 3].__len__())  # PLC2801
   |       ^^^^^^^^^^^^^^^^^^^
help: Use `len()` builtin
   |
32 | # snapshot: unnecessary-dunder-call
   - print([1, 2, 3].__len__())  # PLC2801
33 + print(len([1, 2, 3]))  # PLC2801
34 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__neg__`. Multiply by -1 instead.
  --> src/mdtest_snippet.py:35:7
   |
35 | print((1).__neg__())  # PLC2801
   |       ^^^^^^^^^^^^^
help: Multiply by -1 instead
```

The fix preserves operand order and operator precedence.

```py
# snapshot: unnecessary-dunder-call
print(-a.__sub__(1))  # PLC2801
# snapshot: unnecessary-dunder-call
print(-(a).__sub__(1))  # PLC2801
# snapshot: unnecessary-dunder-call
print(-(-a.__sub__(1)))  # PLC2801
# snapshot: unnecessary-dunder-call
print((5 - a).__sub__(1))  # PLC2801
# snapshot: unnecessary-dunder-call
print(-(5 - a).__sub__(1))  # PLC2801
# snapshot: unnecessary-dunder-call
print(-(-5 - a).__sub__(1))  # PLC2801
# snapshot: unnecessary-dunder-call
print(+-+-+-a.__sub__(1))  # PLC2801
# snapshot: unnecessary-dunder-call
print(a.__rsub__(2 - 1))  # PLC2801
```

```snapshot
error[PLC2801]: Unnecessary dunder call to `__sub__`. Use `-` operator.
  --> src/mdtest_snippet.py:37:8
   |
37 | print(-a.__sub__(1))  # PLC2801
   |        ^^^^^^^^^^^^
help: Use `-` operator
   |
36 | # snapshot: unnecessary-dunder-call
   - print(-a.__sub__(1))  # PLC2801
37 + print(-(a - 1))  # PLC2801
38 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__sub__`. Use `-` operator.
  --> src/mdtest_snippet.py:39:8
   |
39 | print(-(a).__sub__(1))  # PLC2801
   |        ^^^^^^^^^^^^^^
help: Use `-` operator
   |
38 | # snapshot: unnecessary-dunder-call
   - print(-(a).__sub__(1))  # PLC2801
39 + print(-(a - 1))  # PLC2801
40 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__sub__`. Use `-` operator.
  --> src/mdtest_snippet.py:41:10
   |
41 | print(-(-a.__sub__(1)))  # PLC2801
   |          ^^^^^^^^^^^^
help: Use `-` operator
   |
40 | # snapshot: unnecessary-dunder-call
   - print(-(-a.__sub__(1)))  # PLC2801
41 + print(-(-(a - 1)))  # PLC2801
42 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__sub__`. Use `-` operator.
  --> src/mdtest_snippet.py:43:7
   |
43 | print((5 - a).__sub__(1))  # PLC2801
   |       ^^^^^^^^^^^^^^^^^^
help: Use `-` operator
   |
42 | # snapshot: unnecessary-dunder-call
   - print((5 - a).__sub__(1))  # PLC2801
43 + print(5 - a - 1)  # PLC2801
44 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__sub__`. Use `-` operator.
  --> src/mdtest_snippet.py:45:8
   |
45 | print(-(5 - a).__sub__(1))  # PLC2801
   |        ^^^^^^^^^^^^^^^^^^
help: Use `-` operator
   |
44 | # snapshot: unnecessary-dunder-call
   - print(-(5 - a).__sub__(1))  # PLC2801
45 + print(-(5 - a - 1))  # PLC2801
46 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__sub__`. Use `-` operator.
  --> src/mdtest_snippet.py:47:8
   |
47 | print(-(-5 - a).__sub__(1))  # PLC2801
   |        ^^^^^^^^^^^^^^^^^^^
help: Use `-` operator
   |
46 | # snapshot: unnecessary-dunder-call
   - print(-(-5 - a).__sub__(1))  # PLC2801
47 + print(-(-5 - a - 1))  # PLC2801
48 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__sub__`. Use `-` operator.
  --> src/mdtest_snippet.py:49:13
   |
49 | print(+-+-+-a.__sub__(1))  # PLC2801
   |             ^^^^^^^^^^^^
help: Use `-` operator
   |
48 | # snapshot: unnecessary-dunder-call
   - print(+-+-+-a.__sub__(1))  # PLC2801
49 + print(+-+-+-(a - 1))  # PLC2801
50 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__rsub__`. Use `-` operator.
  --> src/mdtest_snippet.py:51:7
   |
51 | print(a.__rsub__(2 - 1))  # PLC2801
   |       ^^^^^^^^^^^^^^^^^
help: Use `-` operator
   |
50 | # snapshot: unnecessary-dunder-call
   - print(a.__rsub__(2 - 1))  # PLC2801
51 + print((2 - 1) - a)  # PLC2801
52 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior
```

Nested parentheses in operands are preserved by the replacement.

<!-- fmt:off -->

```py
# snapshot: unnecessary-dunder-call
print(a.__sub__(((((1))))))  # PLC2801
# snapshot: unnecessary-dunder-call
print(a.__sub__(((((2 - 1))))))  # PLC2801
```

```snapshot
error[PLC2801]: Unnecessary dunder call to `__sub__`. Use `-` operator.
  --> src/mdtest_snippet.py:53:7
   |
53 | print(a.__sub__(((((1))))))  # PLC2801
   |       ^^^^^^^^^^^^^^^^^^^^
help: Use `-` operator
   |
52 | # snapshot: unnecessary-dunder-call
   - print(a.__sub__(((((1))))))  # PLC2801
53 + print(a - 1)  # PLC2801
54 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__sub__`. Use `-` operator.
  --> src/mdtest_snippet.py:55:7
   |
55 | print(a.__sub__(((((2 - 1))))))  # PLC2801
   |       ^^^^^^^^^^^^^^^^^^^^^^^^
help: Use `-` operator
   |
54 | # snapshot: unnecessary-dunder-call
   - print(a.__sub__(((((2 - 1))))))  # PLC2801
55 + print(a - (2 - 1))  # PLC2801
56 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Multiline operands remain valid when converted to operators.

<!-- fmt:off -->

```py
# snapshot: unnecessary-dunder-call
print(a.__sub__(
    3
    +
    4
))
# snapshot: unnecessary-dunder-call
print(a.__rsub__(
    3
    +
    4
))
```

```snapshot
error[PLC2801]: Unnecessary dunder call to `__sub__`. Use `-` operator.
  --> src/mdtest_snippet.py:57:7
   |
57 |   print(a.__sub__(
   |  _______^
58 | |     3
59 | |     +
60 | |     4
61 | | ))
   | |_^
help: Use `-` operator
   |
56 | # snapshot: unnecessary-dunder-call
   - print(a.__sub__(
   -     3
57 + print(a - (3
58 |     +
   -     4
   - ))
59 +     4))
60 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__rsub__`. Use `-` operator.
  --> src/mdtest_snippet.py:63:7
   |
63 |   print(a.__rsub__(
   |  _______^
64 | |     3
65 | |     +
66 | |     4
67 | | ))
   | |_^
help: Use `-` operator
   |
62 | # snapshot: unnecessary-dunder-call
   - print(a.__rsub__(
   -     3
63 + print((3
64 |     +
   -     4
   - ))
65 +     4) - a)
66 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Parentheses are inserted where surrounding expressions require them.

```py
# snapshot: unnecessary-dunder-call
print(2 * a.__add__(3))  # PLC2801
# snapshot: unnecessary-dunder-call
x = 2 * a.__add__(3)  # PLC2801
# snapshot: unnecessary-dunder-call
x = 2 * -a.__add__(3)  # PLC2801
# error: 5 [unnecessary-dunder-call] "`__add__`"
x = a.__add__(3)  # PLC2801
# snapshot: unnecessary-dunder-call
x = -a.__add__(3)  # PLC2801
# snapshot: unnecessary-dunder-call
x = (-a).__add__(3)  # PLC2801
# snapshot: unnecessary-dunder-call
x = -(-a).__add__(3)  # PLC2801
```

```snapshot
error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
  --> src/mdtest_snippet.py:69:11
   |
69 | print(2 * a.__add__(3))  # PLC2801
   |           ^^^^^^^^^^^^
help: Use `+` operator
   |
68 | # snapshot: unnecessary-dunder-call
   - print(2 * a.__add__(3))  # PLC2801
69 + print(2 * (a + 3))  # PLC2801
70 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
  --> src/mdtest_snippet.py:71:9
   |
71 | x = 2 * a.__add__(3)  # PLC2801
   |         ^^^^^^^^^^^^
help: Use `+` operator
   |
70 | # snapshot: unnecessary-dunder-call
   - x = 2 * a.__add__(3)  # PLC2801
71 + x = 2 * (a + 3)  # PLC2801
72 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
  --> src/mdtest_snippet.py:73:10
   |
73 | x = 2 * -a.__add__(3)  # PLC2801
   |          ^^^^^^^^^^^^
help: Use `+` operator
   |
72 | # snapshot: unnecessary-dunder-call
   - x = 2 * -a.__add__(3)  # PLC2801
73 + x = 2 * -(a + 3)  # PLC2801
74 | # error: 5 [unnecessary-dunder-call] "`__add__`"
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
  --> src/mdtest_snippet.py:77:6
   |
77 | x = -a.__add__(3)  # PLC2801
   |      ^^^^^^^^^^^^
help: Use `+` operator
   |
76 | # snapshot: unnecessary-dunder-call
   - x = -a.__add__(3)  # PLC2801
77 + x = -(a + 3)  # PLC2801
78 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
  --> src/mdtest_snippet.py:79:5
   |
79 | x = (-a).__add__(3)  # PLC2801
   |     ^^^^^^^^^^^^^^^
help: Use `+` operator
   |
78 | # snapshot: unnecessary-dunder-call
   - x = (-a).__add__(3)  # PLC2801
79 + x = -a + 3  # PLC2801
80 | # snapshot: unnecessary-dunder-call
   |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
  --> src/mdtest_snippet.py:81:6
   |
81 | x = -(-a).__add__(3)  # PLC2801
   |      ^^^^^^^^^^^^^^^
help: Use `+` operator
   |
80 | # snapshot: unnecessary-dunder-call
   - x = -(-a).__add__(3)  # PLC2801
81 + x = -(-a + 3)  # PLC2801
82 | # Calls
   |
note: This is an unsafe fix and may change runtime behavior
```

An explicit `__call__` diagnostic has no fix; chained calls retain the receiver’s attribute access.

```py
# Calls
# snapshot: unnecessary-dunder-call
print(a.__call__())  # PLC2801 (no fix, intentional)


class Foo:
    def __init__(self, v):
        self.v = v

    def __add__(self, other):
        self.v += other
        return self

    def get_v(self):
        return self.v


foo = Foo(1)
# snapshot: unnecessary-dunder-call
foo.__add__(2).get_v()  # PLC2801
```

```snapshot
error[PLC2801]: Unnecessary dunder call to `__call__`
  --> src/mdtest_snippet.py:84:7
   |
84 | print(a.__call__())  # PLC2801 (no fix, intentional)
   |       ^^^^^^^^^^^^


error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
   --> src/mdtest_snippet.py:101:1
    |
101 | foo.__add__(2).get_v()  # PLC2801
    | ^^^^^^^^^^^^^^
help: Use `+` operator
    |
100 | # snapshot: unnecessary-dunder-call
    - foo.__add__(2).get_v()  # PLC2801
101 + (foo + 2).get_v()  # PLC2801
102 | # Lambda expressions
    |
note: This is an unsafe fix and may change runtime behavior
```

Dunder calls are also checked within expressions, containers, and comprehensions.

```py
# Lambda expressions
# snapshot: unnecessary-dunder-call
blah = lambda: a.__add__(1)  # PLC2801

# If expressions
# snapshot: unnecessary-dunder-call
# snapshot: unnecessary-dunder-call
print(a.__add__(1) if a > 0 else a.__sub__(1))  # PLC2801

# Dict/Set/List/Tuple
# snapshot: unnecessary-dunder-call
print({"a": a.__add__(1)})  # PLC2801
# snapshot: unnecessary-dunder-call
print({a.__add__(1)})  # PLC2801
# error: 8 [unnecessary-dunder-call] "`__add__`"
print([a.__add__(1)])  # PLC2801
# snapshot: unnecessary-dunder-call
print((a.__add__(1),))  # PLC2801

# Comprehension variants
# snapshot: unnecessary-dunder-call
print({i: i.__add__(1) for i in range(5)})  # PLC2801
# snapshot: unnecessary-dunder-call
print({i.__add__(1) for i in range(5)})  # PLC2801
# snapshot: unnecessary-dunder-call
print([i.__add__(1) for i in range(5)])  # PLC2801
# error: 8 [unnecessary-dunder-call] "`__add__`"
print((i.__add__(1) for i in range(5)))  # PLC2801

# Generators
# snapshot: unnecessary-dunder-call
gen = (i.__add__(1) for i in range(5))  # PLC2801
print(next(gen))
```

```snapshot
error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
   --> src/mdtest_snippet.py:104:16
    |
104 | blah = lambda: a.__add__(1)  # PLC2801
    |                ^^^^^^^^^^^^
help: Use `+` operator
    |
103 | # snapshot: unnecessary-dunder-call
    - blah = lambda: a.__add__(1)  # PLC2801
104 + blah = lambda: a + 1  # PLC2801
105 |
    |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
   --> src/mdtest_snippet.py:109:7
    |
109 | print(a.__add__(1) if a > 0 else a.__sub__(1))  # PLC2801
    |       ^^^^^^^^^^^^
help: Use `+` operator
    |
108 | # snapshot: unnecessary-dunder-call
    - print(a.__add__(1) if a > 0 else a.__sub__(1))  # PLC2801
109 + print(a + 1 if a > 0 else a.__sub__(1))  # PLC2801
110 |
    |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__sub__`. Use `-` operator.
   --> src/mdtest_snippet.py:109:34
    |
109 | print(a.__add__(1) if a > 0 else a.__sub__(1))  # PLC2801
    |                                  ^^^^^^^^^^^^
help: Use `-` operator
    |
108 | # snapshot: unnecessary-dunder-call
    - print(a.__add__(1) if a > 0 else a.__sub__(1))  # PLC2801
109 + print(a.__add__(1) if a > 0 else a - 1)  # PLC2801
110 |
    |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
   --> src/mdtest_snippet.py:113:13
    |
113 | print({"a": a.__add__(1)})  # PLC2801
    |             ^^^^^^^^^^^^
help: Use `+` operator
    |
112 | # snapshot: unnecessary-dunder-call
    - print({"a": a.__add__(1)})  # PLC2801
113 + print({"a": (a + 1)})  # PLC2801
114 | # snapshot: unnecessary-dunder-call
    |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
   --> src/mdtest_snippet.py:115:8
    |
115 | print({a.__add__(1)})  # PLC2801
    |        ^^^^^^^^^^^^
help: Use `+` operator
    |
114 | # snapshot: unnecessary-dunder-call
    - print({a.__add__(1)})  # PLC2801
115 + print({(a + 1)})  # PLC2801
116 | # error: 8 [unnecessary-dunder-call] "`__add__`"
    |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
   --> src/mdtest_snippet.py:119:8
    |
119 | print((a.__add__(1),))  # PLC2801
    |        ^^^^^^^^^^^^
help: Use `+` operator
    |
118 | # snapshot: unnecessary-dunder-call
    - print((a.__add__(1),))  # PLC2801
119 + print(((a + 1),))  # PLC2801
120 |
    |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
   --> src/mdtest_snippet.py:123:11
    |
123 | print({i: i.__add__(1) for i in range(5)})  # PLC2801
    |           ^^^^^^^^^^^^
help: Use `+` operator
    |
122 | # snapshot: unnecessary-dunder-call
    - print({i: i.__add__(1) for i in range(5)})  # PLC2801
123 + print({i: (i + 1) for i in range(5)})  # PLC2801
124 | # snapshot: unnecessary-dunder-call
    |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
   --> src/mdtest_snippet.py:125:8
    |
125 | print({i.__add__(1) for i in range(5)})  # PLC2801
    |        ^^^^^^^^^^^^
help: Use `+` operator
    |
124 | # snapshot: unnecessary-dunder-call
    - print({i.__add__(1) for i in range(5)})  # PLC2801
125 + print({(i + 1) for i in range(5)})  # PLC2801
126 | # snapshot: unnecessary-dunder-call
    |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
   --> src/mdtest_snippet.py:127:8
    |
127 | print([i.__add__(1) for i in range(5)])  # PLC2801
    |        ^^^^^^^^^^^^
help: Use `+` operator
    |
126 | # snapshot: unnecessary-dunder-call
    - print([i.__add__(1) for i in range(5)])  # PLC2801
127 + print([(i + 1) for i in range(5)])  # PLC2801
128 | # error: 8 [unnecessary-dunder-call] "`__add__`"
    |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
   --> src/mdtest_snippet.py:133:8
    |
133 | gen = (i.__add__(1) for i in range(5))  # PLC2801
    |        ^^^^^^^^^^^^
help: Use `+` operator
    |
132 | # snapshot: unnecessary-dunder-call
    - gen = (i.__add__(1) for i in range(5))  # PLC2801
133 + gen = ((i + 1) for i in range(5))  # PLC2801
134 | print(next(gen))
    |
note: This is an unsafe fix and may change runtime behavior
```

Subscripts, starred expressions, slices, and attribute access retain the required parentheses.

```py
# Subscripts
# snapshot: unnecessary-dunder-call
print({"a": a.__add__(1)}["a"])  # PLC2801
# https://github.com/astral-sh/ruff/issues/15745
# snapshot: unnecessary-dunder-call
print("x".__add__("y")[0])  # PLC2801

# Starred
# snapshot: unnecessary-dunder-call
print(*[a.__add__(1)])  # PLC2801

list1 = [1, 2, 3]
list2 = [4, 5, 6]
# snapshot: unnecessary-dunder-call
print([*list1.__add__(list2)])  # PLC2801

# Slices
# snapshot: unnecessary-dunder-call
# snapshot: unnecessary-dunder-call
print([a.__add__(1), a.__sub__(1)][0:1])  # PLC2801

# Attribute access
# https://github.com/astral-sh/ruff/issues/15745
# snapshot: unnecessary-dunder-call
print(1j.__add__(1.0).real)  # PLC2801
```

```snapshot
error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
   --> src/mdtest_snippet.py:137:13
    |
137 | print({"a": a.__add__(1)}["a"])  # PLC2801
    |             ^^^^^^^^^^^^
help: Use `+` operator
    |
136 | # snapshot: unnecessary-dunder-call
    - print({"a": a.__add__(1)}["a"])  # PLC2801
137 + print({"a": (a + 1)}["a"])  # PLC2801
138 | # https://github.com/astral-sh/ruff/issues/15745
    |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
   --> src/mdtest_snippet.py:140:7
    |
140 | print("x".__add__("y")[0])  # PLC2801
    |       ^^^^^^^^^^^^^^^^
help: Use `+` operator
    |
139 | # snapshot: unnecessary-dunder-call
    - print("x".__add__("y")[0])  # PLC2801
140 + print(("x" + "y")[0])  # PLC2801
141 |
    |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
   --> src/mdtest_snippet.py:144:9
    |
144 | print(*[a.__add__(1)])  # PLC2801
    |         ^^^^^^^^^^^^
help: Use `+` operator
    |
143 | # snapshot: unnecessary-dunder-call
    - print(*[a.__add__(1)])  # PLC2801
144 + print(*[(a + 1)])  # PLC2801
145 |
    |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
   --> src/mdtest_snippet.py:149:9
    |
149 | print([*list1.__add__(list2)])  # PLC2801
    |         ^^^^^^^^^^^^^^^^^^^^
help: Use `+` operator
    |
148 | # snapshot: unnecessary-dunder-call
    - print([*list1.__add__(list2)])  # PLC2801
149 + print([*list1 + list2])  # PLC2801
150 |
    |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
   --> src/mdtest_snippet.py:154:8
    |
154 | print([a.__add__(1), a.__sub__(1)][0:1])  # PLC2801
    |        ^^^^^^^^^^^^
help: Use `+` operator
    |
153 | # snapshot: unnecessary-dunder-call
    - print([a.__add__(1), a.__sub__(1)][0:1])  # PLC2801
154 + print([(a + 1), a.__sub__(1)][0:1])  # PLC2801
155 |
    |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__sub__`. Use `-` operator.
   --> src/mdtest_snippet.py:154:22
    |
154 | print([a.__add__(1), a.__sub__(1)][0:1])  # PLC2801
    |                      ^^^^^^^^^^^^
help: Use `-` operator
    |
153 | # snapshot: unnecessary-dunder-call
    - print([a.__add__(1), a.__sub__(1)][0:1])  # PLC2801
154 + print([a.__add__(1), (a - 1)][0:1])  # PLC2801
155 |
    |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__add__`. Use `+` operator.
   --> src/mdtest_snippet.py:159:7
    |
159 | print(1j.__add__(1.0).real)  # PLC2801
    |       ^^^^^^^^^^^^^^^
help: Use `+` operator
    |
158 | # snapshot: unnecessary-dunder-call
    - print(1j.__add__(1.0).real)  # PLC2801
159 + print((1j + 1.0).real)  # PLC2801
160 | class Thing:
    |
note: This is an unsafe fix and may change runtime behavior
```

Special uses such as descriptors and `super()` are accepted; ordinary dunder calls are still reported.

```py
class Thing:
    def __init__(self, stuff: Any) -> None:
        super().__init__()  # OK
        super().__class__(stuff=(1, 2, 3))  # OK

    def __getattribute__(self, item):
        return object.__getattribute__(self, item)  # OK

    def do_thing(self, item):
        # snapshot: unnecessary-dunder-call
        return object.__getattribute__(self, item)  # PLC2801

    def use_descriptor(self, item):
        item.__get__(self, type(self))  # OK
        item.__set__(self, 1)  # OK
        item.__delete__(self)  # OK


blah = lambda: {"a": 1}.__delitem__("a")  # OK

blah = dict[{"a": 1}.__delitem__("a")]  # OK

# snapshot: unnecessary-dunder-call
"abc".__contains__("a")
```

```snapshot
error[PLC2801]: Unnecessary dunder call to `__getattribute__`. Access attribute directly or use getattr built-in function.
   --> src/mdtest_snippet.py:170:16
    |
170 |         return object.__getattribute__(self, item)  # PLC2801
    |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Access attribute directly or use getattr built-in function


error[PLC2801]: Unnecessary dunder call to `__contains__`. Use `in` operator.
   --> src/mdtest_snippet.py:183:1
    |
183 | "abc".__contains__("a")
    | ^^^^^^^^^^^^^^^^^^^^^^^
help: Use `in` operator
    |
182 | # snapshot: unnecessary-dunder-call
    - "abc".__contains__("a")
183 + "a" in "abc"
184 | # https://github.com/astral-sh/ruff/issues/14597
    |
note: This is an unsafe fix and may change runtime behavior
```

Conversions used in assertions and conditional expressions preserve their surrounding syntax.

<!-- fmt:off -->

```py
# https://github.com/astral-sh/ruff/issues/14597
# snapshot: unnecessary-dunder-call
assert "abc".__str__() == "abc"

# https://github.com/astral-sh/ruff/issues/18813
# snapshot: unnecessary-dunder-call
three = 1 if 1 else(3.0).__str__()
```

```snapshot
error[PLC2801]: Unnecessary dunder call to `__str__`. Use `str()` builtin.
   --> src/mdtest_snippet.py:186:8
    |
186 | assert "abc".__str__() == "abc"
    |        ^^^^^^^^^^^^^^^
help: Use `str()` builtin
    |
185 | # snapshot: unnecessary-dunder-call
    - assert "abc".__str__() == "abc"
186 + assert str("abc") == "abc"
187 |
    |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__str__`. Use `str()` builtin.
   --> src/mdtest_snippet.py:190:20
    |
190 | three = 1 if 1 else(3.0).__str__()
    |                    ^^^^^^^^^^^^^^^
help: Use `str()` builtin
    |
189 | # snapshot: unnecessary-dunder-call
    - three = 1 if 1 else(3.0).__str__()
190 + three = 1 if 1 else str(3.0)
191 | # https://github.com/astral-sh/ruff/issues/26221
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Numeric helpers and matrix operators use the corresponding builtins or operators.

```py
# https://github.com/astral-sh/ruff/issues/26221
# snapshot: unnecessary-dunder-call
print((3.0).__floor__())  # PLC2801
# snapshot: unnecessary-dunder-call
print((3.0).__ceil__())  # PLC2801
# snapshot: unnecessary-dunder-call
print((3.0).__trunc__())  # PLC2801
# snapshot: unnecessary-dunder-call
Foo().__length_hint__()  # PLC2801
# snapshot: unnecessary-dunder-call
Foo().__matmul__(Foo())  # PLC2801
# snapshot: unnecessary-dunder-call
foo.__rmatmul__(a)  # PLC2801
# snapshot: unnecessary-dunder-call
foo.__imatmul__(foo)  # PLC2801
```

```snapshot
error[PLC2801]: Unnecessary dunder call to `__floor__`. Use `math.floor()` function.
   --> src/mdtest_snippet.py:193:7
    |
193 | print((3.0).__floor__())  # PLC2801
    |       ^^^^^^^^^^^^^^^^^
help: Use `math.floor()` function


error[PLC2801]: Unnecessary dunder call to `__ceil__`. Use `math.ceil()` function.
   --> src/mdtest_snippet.py:195:7
    |
195 | print((3.0).__ceil__())  # PLC2801
    |       ^^^^^^^^^^^^^^^^
help: Use `math.ceil()` function


error[PLC2801]: Unnecessary dunder call to `__trunc__`. Use `math.trunc()` function.
   --> src/mdtest_snippet.py:197:7
    |
197 | print((3.0).__trunc__())  # PLC2801
    |       ^^^^^^^^^^^^^^^^^
help: Use `math.trunc()` function


error[PLC2801]: Unnecessary dunder call to `__length_hint__`. Use `operator.length_hint()` function.
   --> src/mdtest_snippet.py:199:1
    |
199 | Foo().__length_hint__()  # PLC2801
    | ^^^^^^^^^^^^^^^^^^^^^^^
help: Use `operator.length_hint()` function


error[PLC2801]: Unnecessary dunder call to `__matmul__`. Use `@` operator.
   --> src/mdtest_snippet.py:201:1
    |
201 | Foo().__matmul__(Foo())  # PLC2801
    | ^^^^^^^^^^^^^^^^^^^^^^^
help: Use `@` operator
    |
200 | # snapshot: unnecessary-dunder-call
    - Foo().__matmul__(Foo())  # PLC2801
201 + Foo() @ Foo()  # PLC2801
202 | # snapshot: unnecessary-dunder-call
    |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__rmatmul__`. Use `@` operator.
   --> src/mdtest_snippet.py:203:1
    |
203 | foo.__rmatmul__(a)  # PLC2801
    | ^^^^^^^^^^^^^^^^^^
help: Use `@` operator
    |
202 | # snapshot: unnecessary-dunder-call
    - foo.__rmatmul__(a)  # PLC2801
203 + a @ foo  # PLC2801
204 | # snapshot: unnecessary-dunder-call
    |
note: This is an unsafe fix and may change runtime behavior


error[PLC2801]: Unnecessary dunder call to `__imatmul__`. Use `@=` operator.
   --> src/mdtest_snippet.py:205:1
    |
205 | foo.__imatmul__(foo)  # PLC2801
    | ^^^^^^^^^^^^^^^^^^^^
help: Use `@=` operator
    |
204 | # snapshot: unnecessary-dunder-call
    - foo.__imatmul__(foo)  # PLC2801
205 + foo @= foo  # PLC2801
    |
note: This is an unsafe fix and may change runtime behavior
```
