# `if-stmt-min-max` (`PLR1730`)

```toml
target-version = "py315"
lint.select = ["PLR1730"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Replacing bounded assignments

Ruff replaces a comparison followed by assignment of the compared value with the corresponding `min`
or `max` call.

```py
a, b = [], []
```

For non-strict comparisons assigning the left operand, the compared value comes first in the
replacement.

```py
# snapshot: if-stmt-min-max
if a >= b:
    a = b

# snapshot: if-stmt-min-max
if a <= b:
    a = b
```

```snapshot
error[PLR1730]: Replace `if` statement with `a = min(b, a)`
 --> src/mdtest_snippet.py:3:1
  |
3 | / if a >= b:
4 | |     a = b
  | |_________^
help: Replace with `a = min(b, a)`
  |
2 | # snapshot: if-stmt-min-max
  - if a >= b:
  -     a = b
3 + a = min(b, a)
4 |
  |


error[PLR1730]: Replace `if` statement with `a = max(b, a)`
 --> src/mdtest_snippet.py:7:1
  |
7 | / if a <= b:
8 | |     a = b
  | |_________^
help: Replace with `a = max(b, a)`
  |
6 | # snapshot: if-stmt-min-max
  - if a <= b:
  -     a = b
7 + a = max(b, a)
8 | # snapshot: if-stmt-min-max
  |
```

Assigning the right operand reverses which value is updated and which extremum is needed.

```py
# snapshot: if-stmt-min-max
if a <= b:
    b = a

# snapshot: if-stmt-min-max
if a >= b:
    b = a
```

```snapshot
error[PLR1730]: Replace `if` statement with `b = min(a, b)`
  --> src/mdtest_snippet.py:10:1
   |
10 | / if a <= b:
11 | |     b = a
   | |_________^
help: Replace with `b = min(a, b)`
   |
9  | # snapshot: if-stmt-min-max
   - if a <= b:
   -     b = a
10 + b = min(a, b)
11 |
   |


error[PLR1730]: Replace `if` statement with `b = max(a, b)`
  --> src/mdtest_snippet.py:14:1
   |
14 | / if a >= b:
15 | |     b = a
   | |_________^
help: Replace with `b = max(a, b)`
   |
13 | # snapshot: if-stmt-min-max
   - if a >= b:
   -     b = a
14 + b = max(a, b)
15 | # snapshot: if-stmt-min-max
   |
```

Strict comparisons preserve the original assignment target as the first argument.

```py
# snapshot: if-stmt-min-max
if a > b:
    a = b

# snapshot: if-stmt-min-max
if a < b:
    a = b
```

```snapshot
error[PLR1730]: Replace `if` statement with `a = min(a, b)`
  --> src/mdtest_snippet.py:17:1
   |
17 | / if a > b:
18 | |     a = b
   | |_________^
help: Replace with `a = min(a, b)`
   |
16 | # snapshot: if-stmt-min-max
   - if a > b:
   -     a = b
17 + a = min(a, b)
18 |
   |


error[PLR1730]: Replace `if` statement with `a = max(a, b)`
  --> src/mdtest_snippet.py:21:1
   |
21 | / if a < b:
22 | |     a = b
   | |_________^
help: Replace with `a = max(a, b)`
   |
20 | # snapshot: if-stmt-min-max
   - if a < b:
   -     a = b
21 + a = max(a, b)
22 | # snapshot: if-stmt-min-max
   |
```

The same strict-comparison patterns can update the right operand.

```py
# snapshot: if-stmt-min-max
if a < b:
    b = a

# snapshot: if-stmt-min-max
if a > b:
    b = a
```

```snapshot
error[PLR1730]: Replace `if` statement with `b = min(b, a)`
  --> src/mdtest_snippet.py:24:1
   |
24 | / if a < b:
25 | |     b = a
   | |_________^
help: Replace with `b = min(b, a)`
   |
23 | # snapshot: if-stmt-min-max
   - if a < b:
   -     b = a
24 + b = min(b, a)
25 |
   |


error[PLR1730]: Replace `if` statement with `b = max(b, a)`
  --> src/mdtest_snippet.py:28:1
   |
28 | / if a > b:
29 | |     b = a
   | |_________^
help: Replace with `b = max(b, a)`
   |
27 | # snapshot: if-stmt-min-max
   - if a > b:
   -     b = a
28 + b = max(b, a)
29 | value = 10
   |
```

Literal bounds are supported for both strict and non-strict comparisons.

```py
value = 10
value2 = 0
value3 = 3

# snapshot: if-stmt-min-max
if value < 10:
    value = 10

# snapshot: if-stmt-min-max
if value <= 10:
    value = 10
```

```snapshot
error[PLR1730]: Replace `if` statement with `value = max(value, 10)`
  --> src/mdtest_snippet.py:35:1
   |
35 | / if value < 10:
36 | |     value = 10
   | |______________^
help: Replace with `value = max(value, 10)`
   |
34 | # snapshot: if-stmt-min-max
   - if value < 10:
   -     value = 10
35 + value = max(value, 10)
36 |
   |


error[PLR1730]: Replace `if` statement with `value = max(10, value)`
  --> src/mdtest_snippet.py:39:1
   |
39 | / if value <= 10:
40 | |     value = 10
   | |______________^
help: Replace with `value = max(10, value)`
   |
38 | # snapshot: if-stmt-min-max
   - if value <= 10:
   -     value = 10
39 + value = max(10, value)
40 | # error: 1 [if-stmt-min-max] "Replace `if` statement with `value = max(value, value2)`"
   |
```

The replacement can use another variable or a literal for either a lower or upper bound.

```py
# error: 1 [if-stmt-min-max] "Replace `if` statement with `value = max(value, value2)`"
if value < value2:
    value = value2

# snapshot: if-stmt-min-max
if value > 10:
    value = 10

# snapshot: if-stmt-min-max
if value >= 10:
    value = 10

# error: 1 [if-stmt-min-max] "Replace `if` statement with `value = min(value, value2)`"
if value > value2:
    value = value2
```

```snapshot
error[PLR1730]: Replace `if` statement with `value = min(value, 10)`
  --> src/mdtest_snippet.py:46:1
   |
46 | / if value > 10:
47 | |     value = 10
   | |______________^
help: Replace with `value = min(value, 10)`
   |
45 | # snapshot: if-stmt-min-max
   - if value > 10:
   -     value = 10
46 + value = min(value, 10)
47 |
   |


error[PLR1730]: Replace `if` statement with `value = min(10, value)`
  --> src/mdtest_snippet.py:50:1
   |
50 | / if value >= 10:
51 | |     value = 10
   | |______________^
help: Replace with `value = min(10, value)`
   |
49 | # snapshot: if-stmt-min-max
   - if value >= 10:
   -     value = 10
50 + value = min(10, value)
51 |
   |
```

An attribute assignment can be replaced in the same way.

```py
class A:
    def __init__(self):
        self.value = 13


A1 = A()


# snapshot: if-stmt-min-max
if A1.value < 10:
    A1.value = 10

# snapshot: if-stmt-min-max
if A1.value > 10:
    A1.value = 10
```

```snapshot
error[PLR1730]: Replace `if` statement with `A1.value = max(A1.value, 10)`
  --> src/mdtest_snippet.py:65:1
   |
65 | / if A1.value < 10:
66 | |     A1.value = 10
   | |_________________^
help: Replace with `A1.value = max(A1.value, 10)`
   |
64 | # snapshot: if-stmt-min-max
   - if A1.value < 10:
   -     A1.value = 10
65 + A1.value = max(A1.value, 10)
66 |
   |


error[PLR1730]: Replace `if` statement with `A1.value = min(A1.value, 10)`
  --> src/mdtest_snippet.py:69:1
   |
69 | / if A1.value > 10:
70 | |     A1.value = 10
   | |_________________^
help: Replace with `A1.value = min(A1.value, 10)`
   |
68 | # snapshot: if-stmt-min-max
   - if A1.value > 10:
   -     A1.value = 10
69 + A1.value = min(A1.value, 10)
70 | class AA:
   |
```

Comparisons between objects with custom comparison methods are checked too. A comment on the
`if` header makes the fix unsafe because the replacement removes it.

```py
class AA:
    def __init__(self, value):
        self.value = value

    def __gt__(self, b):
        return self.value > b

    def __ge__(self, b):
        return self.value >= b

    def __lt__(self, b):
        return self.value < b

    def __le__(self, b):
        return self.value <= b


A1 = AA(0)
A2 = AA(3)

# snapshot: if-stmt-min-max
if A2 < A1:  # [max-instead-of-if]
    A2 = A1

# error: 1 [if-stmt-min-max] "Replace `if` statement with `A2 = max(A1, A2)`"
if A2 <= A1:  # [max-instead-of-if]
    A2 = A1

# snapshot: if-stmt-min-max
if A2 > A1:  # [min-instead-of-if]
    A2 = A1

# error: 1 [if-stmt-min-max] "Replace `if` statement with `A2 = min(A1, A2)`"
if A2 >= A1:  # [min-instead-of-if]
    A2 = A1
```

```snapshot
error[PLR1730]: Replace `if` statement with `A2 = max(A2, A1)`
  --> src/mdtest_snippet.py:92:1
   |
92 | / if A2 < A1:  # [max-instead-of-if]
93 | |     A2 = A1
   | |___________^
help: Replace with `A2 = max(A2, A1)`
   |
91 | # snapshot: if-stmt-min-max
   - if A2 < A1:  # [max-instead-of-if]
   -     A2 = A1
92 + A2 = max(A2, A1)
93 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR1730]: Replace `if` statement with `A2 = min(A2, A1)`
   --> src/mdtest_snippet.py:100:1
    |
100 | / if A2 > A1:  # [min-instead-of-if]
101 | |     A2 = A1
    | |___________^
help: Replace with `A2 = min(A2, A1)`
    |
99  | # snapshot: if-stmt-min-max
    - if A2 > A1:  # [min-instead-of-if]
    -     A2 = A1
100 + A2 = min(A2, A1)
101 |
    |
note: This is an unsafe fix and may change runtime behavior
```

Different assigned values, multiple statements, chained comparisons, and `else` or `elif` branches
are not replaced.

```py
if value < 10:
    value = 2

if value <= 3:
    value = 5

if value < 10:
    value = 2
    value2 = 3

if value < value2:
    value = value3

if value < 5:
    value = value3

if 2 < value <= 3:
    value = 1

if value < 10:
    value = 10
else:
    value = 3

if value <= 3:
    value = 5
elif value == 3:
    value = 2
```

The same exclusions apply to the reversed comparisons.

```py
if value > 10:
    value = 2

if value >= 3:
    value = 5

if value > 10:
    value = 2
    value2 = 3

if value > value2:
    value = value3

if value > 5:
    value = value3

if 2 > value >= 3:
    value = 1

if value > 10:
    value = 10
else:
    value = 3

if value >= 3:
    value = 5
elif value == 3:
    value = 2
```

A parenthesized attribute target is matched to the equivalent unparenthesized expression.

<!-- fmt:off -->

```py
# snapshot: if-stmt-min-max
if value.attr > 3:
    (
        value.
        attr
    ) = 3
```

```snapshot
error[PLR1730]: Replace `if` statement with `min` call
   --> src/mdtest_snippet.py:163:1
    |
163 | / if value.attr > 3:
164 | |     (
165 | |         value.
166 | |         attr
167 | |     ) = 3
    | |_________^
help: Replace with `min` call
    |
162 | # snapshot: if-stmt-min-max
    - if value.attr > 3:
    -     (
163 + (
164 |         value.
165 |         attr
    -     ) = 3
166 +     ) = min(value.attr, 3)
167 | class Foo:
    |
```

<!-- fmt:on -->

Instance attributes can be bounded in either comparison orientation.

```py
class Foo:
    _min = 0
    _max = 0

    def foo(self, value) -> None:
        # snapshot: if-stmt-min-max
        if value < self._min:
            self._min = value
        # snapshot: if-stmt-min-max
        if value > self._max:
            self._max = value

        # snapshot: if-stmt-min-max
        if self._min < value:
            self._min = value
        # snapshot: if-stmt-min-max
        if self._max > value:
            self._max = value
```

```snapshot
error[PLR1730]: Replace `if` statement with `self._min = min(self._min, value)`
   --> src/mdtest_snippet.py:174:9
    |
174 | /         if value < self._min:
175 | |             self._min = value
    | |_____________________________^
help: Replace with `self._min = min(self._min, value)`
    |
173 |         # snapshot: if-stmt-min-max
    -         if value < self._min:
    -             self._min = value
174 +         self._min = min(self._min, value)
175 |         # snapshot: if-stmt-min-max
    |


error[PLR1730]: Replace `if` statement with `self._max = max(self._max, value)`
   --> src/mdtest_snippet.py:177:9
    |
177 | /         if value > self._max:
178 | |             self._max = value
    | |_____________________________^
help: Replace with `self._max = max(self._max, value)`
    |
176 |         # snapshot: if-stmt-min-max
    -         if value > self._max:
    -             self._max = value
177 +         self._max = max(self._max, value)
178 |
    |


error[PLR1730]: Replace `if` statement with `self._min = max(self._min, value)`
   --> src/mdtest_snippet.py:181:9
    |
181 | /         if self._min < value:
182 | |             self._min = value
    | |_____________________________^
help: Replace with `self._min = max(self._min, value)`
    |
180 |         # snapshot: if-stmt-min-max
    -         if self._min < value:
    -             self._min = value
181 +         self._min = max(self._min, value)
182 |         # snapshot: if-stmt-min-max
    |


error[PLR1730]: Replace `if` statement with `self._max = min(self._max, value)`
   --> src/mdtest_snippet.py:184:9
    |
184 | /         if self._max > value:
185 | |             self._max = value
    | |_____________________________^
help: Replace with `self._max = min(self._max, value)`
    |
183 |         # snapshot: if-stmt-min-max
    -         if self._max > value:
    -             self._max = value
184 +         self._max = min(self._max, value)
185 | class Foo:
    |
```

Non-strict comparisons preserve their corresponding argument order.

```py
class Foo:
    _min = 0
    _max = 0

    def foo(self, value) -> None:

        # error: 9 [if-stmt-min-max] "Replace `if` statement with `self._min = min(value, self._min)`"
        if value <= self._min:
            self._min = value
        # error: 9 [if-stmt-min-max] "Replace `if` statement with `self._max = max(value, self._max)`"
        if value >= self._max:
            self._max = value

        # error: 9 [if-stmt-min-max] "Replace `if` statement with `self._min = max(value, self._min)`"
        if self._min <= value:
            self._min = value
        # error: 9 [if-stmt-min-max] "Replace `if` statement with `self._max = min(value, self._max)`"
        if self._max >= value:
            self._max = value
```

Dictionary subscript targets are matched structurally; the replacement selects the corresponding
extremum.

```py
counter = {"a": 0, "b": 0}

# snapshot: if-stmt-min-max
if counter["a"] <= counter["b"]:
    counter["a"] = counter["b"]

# snapshot: if-stmt-min-max
if counter["a"] <= counter["b"]:
    counter["b"] = counter["a"]

# snapshot: if-stmt-min-max
if counter["a"] > counter["b"]:
    counter["b"] = counter["a"]
```

```snapshot
error[PLR1730]: Replace `if` statement with `counter["a"] = max(counter["b"], counter["a"])`
   --> src/mdtest_snippet.py:208:1
    |
208 | / if counter["a"] <= counter["b"]:
209 | |     counter["a"] = counter["b"]
    | |_______________________________^
help: Replace with `counter["a"] = max(counter["b"], counter["a"])`
    |
207 | # snapshot: if-stmt-min-max
    - if counter["a"] <= counter["b"]:
    -     counter["a"] = counter["b"]
208 + counter["a"] = max(counter["b"], counter["a"])
209 |
    |


error[PLR1730]: Replace `if` statement with `counter["b"] = min(counter["a"], counter["b"])`
   --> src/mdtest_snippet.py:212:1
    |
212 | / if counter["a"] <= counter["b"]:
213 | |     counter["b"] = counter["a"]
    | |_______________________________^
help: Replace with `counter["b"] = min(counter["a"], counter["b"])`
    |
211 | # snapshot: if-stmt-min-max
    - if counter["a"] <= counter["b"]:
    -     counter["b"] = counter["a"]
212 + counter["b"] = min(counter["a"], counter["b"])
213 |
    |


error[PLR1730]: Replace `if` statement with `counter["b"] = max(counter["b"], counter["a"])`
   --> src/mdtest_snippet.py:216:1
    |
216 | / if counter["a"] > counter["b"]:
217 | |     counter["b"] = counter["a"]
    | |_______________________________^
help: Replace with `counter["b"] = max(counter["b"], counter["a"])`
    |
215 | # snapshot: if-stmt-min-max
    - if counter["a"] > counter["b"]:
    -     counter["b"] = counter["a"]
216 + counter["b"] = max(counter["b"], counter["a"])
217 | a, b = [], []
    |
```

A comment inside the removed `if` body makes the fix unsafe
([#17311](https://github.com/astral-sh/ruff/issues/17311)).

```py
a, b = [], []
# snapshot: if-stmt-min-max
if a >= b:
    # very important comment
    a = b
```

```snapshot
error[PLR1730]: Replace `if` statement with `a = min(b, a)`
   --> src/mdtest_snippet.py:220:1
    |
220 | / if a >= b:
221 | |     # very important comment
222 | |     a = b
    | |_________^
help: Replace with `a = min(b, a)`
    |
219 | # snapshot: if-stmt-min-max
    - if a >= b:
    -     # very important comment
    -     a = b
220 + a = min(b, a)
221 | # snapshot: if-stmt-min-max
    |
note: This is an unsafe fix and may change runtime behavior
```

A trailing comment on the assignment is retained by the safe fix.

```py
# snapshot: if-stmt-min-max
if a >= b:
    a = b  # very important comment
```

```snapshot
error[PLR1730]: Replace `if` statement with `a = min(b, a)`
   --> src/mdtest_snippet.py:224:1
    |
224 | / if a >= b:
225 | |     a = b  # very important comment
    | |_________^
help: Replace with `a = min(b, a)`
    |
223 | # snapshot: if-stmt-min-max
    - if a >= b:
    -     a = b  # very important comment
224 + a = min(b, a)  # very important comment
    |
```
