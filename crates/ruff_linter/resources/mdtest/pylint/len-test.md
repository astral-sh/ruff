# `len-test` (`PLC1802`)

```toml
target-version = "py315"
lint.select = ["PLC1802"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Length calls in truth tests

Ruff replaces `len(value)` used directly as a condition with the value itself when it can infer an
appropriate collection type. The ordinary fixes are safe.

<!-- fmt:off -->

```py
# snapshot: len-test
if len('TEST'):  # [PLC1802]
    pass
```

```snapshot
error[PLC1802]: `len('TEST')` used as condition without comparison
 --> src/mdtest_snippet.py:2:4
  |
2 | if len('TEST'):  # [PLC1802]
  |    ^^^^^^^^^^^
help: Remove `len`
  |
1 | # snapshot: len-test
  - if len('TEST'):  # [PLC1802]
2 + if 'TEST':  # [PLC1802]
3 |     pass
  |
```

<!-- fmt:on -->

The diagnostic and fix retain the spelling of the original expression.

<!-- fmt:off -->

```py
# snapshot: len-test
if not len('TEST'):  # [PLC1802]
    pass

z = []
# snapshot: len-test
if z and len(['T', 'E', 'S', 'T']):  # [PLC1802]
    pass

# snapshot: len-test
if True or len('TEST'):  # [PLC1802]
    pass
```

<!-- fmt:on -->

```snapshot
error[PLC1802]: `len('TEST')` used as condition without comparison
 --> src/mdtest_snippet.py:5:8
  |
5 | if not len('TEST'):  # [PLC1802]
  |        ^^^^^^^^^^^
help: Remove `len`
  |
4 | # snapshot: len-test
  - if not len('TEST'):  # [PLC1802]
5 + if not 'TEST':  # [PLC1802]
6 |     pass
  |


error[PLC1802]: `len(['T', 'E', 'S', 'T'])` used as condition without comparison
  --> src/mdtest_snippet.py:10:10
   |
10 | if z and len(['T', 'E', 'S', 'T']):  # [PLC1802]
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `len`
   |
9  | # snapshot: len-test
   - if z and len(['T', 'E', 'S', 'T']):  # [PLC1802]
10 + if z and ['T', 'E', 'S', 'T']:  # [PLC1802]
11 |     pass
   |


error[PLC1802]: `len('TEST')` used as condition without comparison
  --> src/mdtest_snippet.py:14:12
   |
14 | if True or len('TEST'):  # [PLC1802]
   |            ^^^^^^^^^^^
help: Remove `len`
   |
13 | # snapshot: len-test
   - if True or len('TEST'):  # [PLC1802]
14 + if True or 'TEST':  # [PLC1802]
15 |     pass
   |
```

Explicit length comparisons, including chained comparisons, are accepted.

```py
if len("TEST") == 0:  # Should be fine
    pass

if len("TEST") < 1:  # Should be fine
    pass

if len("TEST") <= 0:  # Should be fine
    pass

if 1 > len("TEST"):  # Should be fine
    pass

if 0 >= len("TEST"):  # Should be fine
    pass

if z and len("TEST") == 0:  # Should be fine
    pass

if 0 == len("TEST") < 10:  # Should be fine
    pass

# Should be fine
if 0 < 1 <= len("TEST") < 10:  # [comparison-of-constants]
    pass

if 10 > len("TEST") != 0:  # Should be fine
    pass

if 10 > len("TEST") > 1 > 0:  # Should be fine
    pass

if 0 <= len("TEST") < 100:  # Should be fine
    pass

if z or 10 > len("TEST") != 0:  # Should be fine
    pass
```

Conditions in `elif` branches are checked too.

<!-- fmt:off -->

```py
if z:
    pass
# snapshot: len-test
elif len('TEST'):  # [PLC1802]
    pass

if z:
    pass
# snapshot: len-test
elif not len('TEST'):  # [PLC1802]
    pass
```

<!-- fmt:on -->

```snapshot
error[PLC1802]: `len('TEST')` used as condition without comparison
  --> src/mdtest_snippet.py:55:6
   |
55 | elif len('TEST'):  # [PLC1802]
   |      ^^^^^^^^^^^
help: Remove `len`
   |
54 | # snapshot: len-test
   - elif len('TEST'):  # [PLC1802]
55 + elif 'TEST':  # [PLC1802]
56 |     pass
   |


error[PLC1802]: `len('TEST')` used as condition without comparison
  --> src/mdtest_snippet.py:61:10
   |
61 | elif not len('TEST'):  # [PLC1802]
   |          ^^^^^^^^^^^
help: Remove `len`
   |
60 | # snapshot: len-test
   - elif not len('TEST'):  # [PLC1802]
61 + elif not 'TEST':  # [PLC1802]
62 |     pass
   |
```

The rule also checks `while` conditions, including boolean combinations.

<!-- fmt:off -->

```py
# snapshot: len-test
while len('TEST'):  # [PLC1802]
    pass

# snapshot: len-test
while not len('TEST'):  # [PLC1802]
    pass

# snapshot: len-test
while z and len('TEST'):  # [PLC1802]
    pass

# snapshot: len-test
while not len('TEST') and z:  # [PLC1802]
    pass
```

<!-- fmt:on -->

```snapshot
error[PLC1802]: `len('TEST')` used as condition without comparison
  --> src/mdtest_snippet.py:64:7
   |
64 | while len('TEST'):  # [PLC1802]
   |       ^^^^^^^^^^^
help: Remove `len`
   |
63 | # snapshot: len-test
   - while len('TEST'):  # [PLC1802]
64 + while 'TEST':  # [PLC1802]
65 |     pass
   |


error[PLC1802]: `len('TEST')` used as condition without comparison
  --> src/mdtest_snippet.py:68:11
   |
68 | while not len('TEST'):  # [PLC1802]
   |           ^^^^^^^^^^^
help: Remove `len`
   |
67 | # snapshot: len-test
   - while not len('TEST'):  # [PLC1802]
68 + while not 'TEST':  # [PLC1802]
69 |     pass
   |


error[PLC1802]: `len('TEST')` used as condition without comparison
  --> src/mdtest_snippet.py:72:13
   |
72 | while z and len('TEST'):  # [PLC1802]
   |             ^^^^^^^^^^^
help: Remove `len`
   |
71 | # snapshot: len-test
   - while z and len('TEST'):  # [PLC1802]
72 + while z and 'TEST':  # [PLC1802]
73 |     pass
   |


error[PLC1802]: `len('TEST')` used as condition without comparison
  --> src/mdtest_snippet.py:76:11
   |
76 | while not len('TEST') and z:  # [PLC1802]
   |           ^^^^^^^^^^^
help: Remove `len`
   |
75 | # snapshot: len-test
   - while not len('TEST') and z:  # [PLC1802]
76 + while not 'TEST' and z:  # [PLC1802]
77 |     pass
   |
```

Comparisons, noncondition boolean values, return values, conditional-expression values, and
assertion messages are not treated as direct truth tests.

```py
assert len("TEST") > 0  # Should be fine

x = 1 if len("TEST") != 0 else 2  # Should be fine

f_o_o = len("TEST") or 42  # Should be fine

a = x and len(x)  # Should be fine


def some_func():
    return len("TEST") > 0  # Should be fine


def github_issue_1325():
    l = [1, 2, 3]
    length = len(l) if l else 0  # Should be fine
    return length


def github_issue_1331(*args):
    assert False, len(args)  # Should be fine
```

Assertions are truth-test contexts, including nested `and` and `or` expressions.

```py
def github_issue_1331_v2(*args):
    # snapshot: len-test
    assert len(args), args  # [PLC1802]


def github_issue_1331_v3(*args):
    # snapshot: len-test
    assert len(args) or z, args  # [PLC1802]


def github_issue_1331_v4(*args):
    # snapshot: len-test
    assert z and len(args), args  # [PLC1802]


def github_issue_1331_v5(**args):
    # snapshot: len-test
    assert z and len(args), args  # [PLC1802]
```

```snapshot
error[PLC1802]: `len(args)` used as condition without comparison
   --> src/mdtest_snippet.py:101:12
    |
101 |     assert len(args), args  # [PLC1802]
    |            ^^^^^^^^^
help: Remove `len`
    |
100 |     # snapshot: len-test
    -     assert len(args), args  # [PLC1802]
101 +     assert args, args  # [PLC1802]
102 |
    |


error[PLC1802]: `len(args)` used as condition without comparison
   --> src/mdtest_snippet.py:106:12
    |
106 |     assert len(args) or z, args  # [PLC1802]
    |            ^^^^^^^^^
help: Remove `len`
    |
105 |     # snapshot: len-test
    -     assert len(args) or z, args  # [PLC1802]
106 +     assert args or z, args  # [PLC1802]
107 |
    |


error[PLC1802]: `len(args)` used as condition without comparison
   --> src/mdtest_snippet.py:111:18
    |
111 |     assert z and len(args), args  # [PLC1802]
    |                  ^^^^^^^^^
help: Remove `len`
    |
110 |     # snapshot: len-test
    -     assert z and len(args), args  # [PLC1802]
111 +     assert z and args, args  # [PLC1802]
112 |
    |


error[PLC1802]: `len(args)` used as condition without comparison
   --> src/mdtest_snippet.py:116:18
    |
116 |     assert z and len(args), args  # [PLC1802]
    |                  ^^^^^^^^^
help: Remove `len`
    |
115 |     # snapshot: len-test
    -     assert z and len(args), args  # [PLC1802]
116 +     assert z and args, args  # [PLC1802]
117 | # snapshot: len-test
    |
```

The argument of `bool` is also a truth-test context.

```py
# snapshot: len-test
b = bool(len(z))  # [PLC1802]
```

```snapshot
error[PLC1802]: `len(z)` used as condition without comparison
   --> src/mdtest_snippet.py:118:10
    |
118 | b = bool(len(z))  # [PLC1802]
    |          ^^^^^^
help: Remove `len`
    |
117 | # snapshot: len-test
    - b = bool(len(z))  # [PLC1802]
118 + b = bool(z)  # [PLC1802]
119 | # snapshot: len-test
    |
```

<!-- fmt:off -->

```py
# snapshot: len-test
c = bool(len('TEST') or 42)  # [PLC1802]
```

<!-- fmt:on -->

```snapshot
error[PLC1802]: `len('TEST')` used as condition without comparison
   --> src/mdtest_snippet.py:120:10
    |
120 | c = bool(len('TEST') or 42)  # [PLC1802]
    |          ^^^^^^^^^^^
help: Remove `len`
    |
119 | # snapshot: len-test
    - c = bool(len('TEST') or 42)  # [PLC1802]
120 + c = bool('TEST' or 42)  # [PLC1802]
121 | def github_issue_1879():
    |
```

Collection literals and recognized builtin constructors are checked, while user-defined classes
whose truthiness may differ are left unchanged.

```py
def github_issue_1879():

    class ClassWithBool(list):
        def __bool__(self):
            return True

    class ClassWithoutBool(list):
        pass

    class ChildClassWithBool(ClassWithBool):
        pass

    class ChildClassWithoutBool(ClassWithoutBool):
        pass

    assert len(ClassWithBool())
    assert len(ChildClassWithBool())
    assert len(ClassWithoutBool())
    assert len(ChildClassWithoutBool())
    # snapshot: len-test
    assert len(range(0))  # [PLC1802]
    # snapshot: len-test
    assert len([t + 1 for t in []])  # [PLC1802]
    # assert len(u + 1 for u in []) generator has no len
    # snapshot: len-test
    assert len(set((w + 1) for w in set()))  # [PLC1802]
```

```snapshot
error[PLC1802]: `len(range(0))` used as condition without comparison
   --> src/mdtest_snippet.py:141:12
    |
141 |     assert len(range(0))  # [PLC1802]
    |            ^^^^^^^^^^^^^
help: Remove `len`
    |
140 |     # snapshot: len-test
    -     assert len(range(0))  # [PLC1802]
141 +     assert range(0)  # [PLC1802]
142 |     # snapshot: len-test
    |


error[PLC1802]: `len([t + 1 for t in []])` used as condition without comparison
   --> src/mdtest_snippet.py:143:12
    |
143 |     assert len([t + 1 for t in []])  # [PLC1802]
    |            ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `len`
    |
142 |     # snapshot: len-test
    -     assert len([t + 1 for t in []])  # [PLC1802]
143 +     assert [t + 1 for t in []]  # [PLC1802]
144 |     # assert len(u + 1 for u in []) generator has no len
    |


error[PLC1802]: `len(set((w + 1) for w in set()))` used as condition without comparison
   --> src/mdtest_snippet.py:146:12
    |
146 |     assert len(set((w + 1) for w in set()))  # [PLC1802]
    |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `len`
    |
145 |     # snapshot: len-test
    -     assert len(set((w + 1) for w in set()))  # [PLC1802]
146 +     assert set((w + 1) for w in set())  # [PLC1802]
147 | def github_issue_1879():
    |
```

The diagnostic retains the original spacing of a comprehension.

<!-- fmt:off -->

```py
def github_issue_1879():
    # snapshot: len-test
    assert len({"1":(v + 1) for v in {}})  # [PLC1802]
```

```snapshot
error[PLC1802]: `len({"1":(v + 1) for v in {}})` used as condition without comparison
   --> src/mdtest_snippet.py:149:12
    |
149 |     assert len({"1":(v + 1) for v in {}})  # [PLC1802]
    |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `len`
    |
148 |     # snapshot: len-test
    -     assert len({"1":(v + 1) for v in {}})  # [PLC1802]
149 +     assert {"1":(v + 1) for v in {}}  # [PLC1802]
150 | def github_issue_1879():
    |
```

<!-- fmt:on -->

Unknown third-party values such as arrays and dataframes are not rewritten.

```py
def github_issue_1879():

    import numpy

    numpy_array = numpy.array([0])
    if len(numpy_array) > 0:
        print("numpy_array")
    if len(numpy_array):
        print("numpy_array")
    if numpy_array:
        print("b")

    import pandas as pd

    pandas_df = pd.DataFrame()
    if len(pandas_df):
        print("this works, but pylint tells me not to use len() without comparison")
    if len(pandas_df) > 0:
        print(
            "this works and pylint likes it, but it's not the solution intended by PEP-8"
        )
    if pandas_df:
        print("this does not work (truth value of dataframe is ambiguous)")
```

Ruff does not infer collection truthiness through these function-call results.

```py
def github_issue_1879():
    def function_returning_list(r):
        if r == 1:
            return [1]
        return [2]

    def function_returning_int(r):
        if r == 1:
            return 1
        return 2

    def function_returning_generator(r):
        for i in [r, 1, 2, 3]:
            yield i

    def function_returning_comprehension(r):
        return [x + 1 for x in [r, 1, 2, 3]]

    def function_returning_function(r):
        return function_returning_generator(r)

    assert len(function_returning_list(z))
    assert len(function_returning_int(z))
    assert len(function_returning_generator(z))
    assert len(function_returning_comprehension(z))
    assert len(function_returning_function(z))
```

Undefined variables and subscripts with unknown types are left unchanged.

```py
def github_issue_4215():
    if len(undefined_var):  # [undefined-variable]
        pass
    if len(undefined_var2[0]):  # [undefined-variable]
        pass
```

A name inferred as a collection is checked across conditional rebinding and later deletion; a name
reassigned to an integer is not.

```py
def f(cond: bool):
    x = [1, 2, 3]
    if cond:
        x = [4, 5, 6]
    # snapshot: len-test
    if len(x):  # this should be addressed
        print(x)


def g(cond: bool):
    x = [1, 2, 3]
    if cond:
        x = [4, 5, 6]
    # error: 8 [len-test] "`len(x)` used as condition without comparison"
    if len(x):  # this should be addressed
        print(x)
    del x


def h(cond: bool):
    x = [1, 2, 3]
    x = 123
    if len(x):  # ok
        print(x)
```

```snapshot
error[PLC1802]: `len(x)` used as condition without comparison
   --> src/mdtest_snippet.py:209:8
    |
209 |     if len(x):  # this should be addressed
    |        ^^^^^^
help: Remove `len`
    |
208 |     # snapshot: len-test
    -     if len(x):  # this should be addressed
209 +     if x:  # this should be addressed
210 |         print(x)
    |
```

An unrelated parameter in a nested function does not shadow the outer collection, and a later
collection assignment can determine the current value.

```py
def outer():
    x = [1, 2, 3]

    def inner(x: int):
        return x + 1

    # snapshot: len-test
    if len(x):  # [PLC1802]
        print(x)


def redefined():
    x = 123
    x = [1, 2, 3]
    # snapshot: len-test
    if len(x):  # this should be addressed
        print(x)
```

```snapshot
error[PLC1802]: `len(x)` used as condition without comparison
   --> src/mdtest_snippet.py:235:8
    |
235 |     if len(x):  # [PLC1802]
    |        ^^^^^^
help: Remove `len`
    |
234 |     # snapshot: len-test
    -     if len(x):  # [PLC1802]
235 +     if x:  # [PLC1802]
236 |         print(x)
    |


error[PLC1802]: `len(x)` used as condition without comparison
   --> src/mdtest_snippet.py:243:8
    |
243 |     if len(x):  # this should be addressed
    |        ^^^^^^
help: Remove `len`
    |
242 |     # snapshot: len-test
    -     if len(x):  # this should be addressed
243 +     if x:  # this should be addressed
244 |         print(x)
    |
```

An explicitly global binding is excluded, while the locally assigned collection in the following
conditional is reported.

```py
global_seq = [1, 2, 3]


def i():
    global global_seq
    if len(global_seq):  # ok
        print(global_seq)


def j():
    if False:
        x = [1, 2, 3]
    # error: 8 [len-test] "`len(x)` used as condition without comparison"
    if len(x):  # [PLC1802]
        print(x)
```

Recognized builtin results such as `ascii` and `sorted` can be used as conditions directly
([#14690](https://github.com/astral-sh/ruff/issues/14690)).

```py
# snapshot: len-test
bool(len(ascii(1)))
# snapshot: len-test
bool(len(sorted("")))
```

```snapshot
error[PLC1802]: `len(ascii(1))` used as condition without comparison
   --> src/mdtest_snippet.py:261:6
    |
261 | bool(len(ascii(1)))
    |      ^^^^^^^^^^^^^
help: Remove `len`
    |
260 | # snapshot: len-test
    - bool(len(ascii(1)))
261 + bool(ascii(1))
262 | # snapshot: len-test
    |


error[PLC1802]: `len(sorted(""))` used as condition without comparison
   --> src/mdtest_snippet.py:263:6
    |
263 | bool(len(sorted("")))
    |      ^^^^^^^^^^^^^^^
help: Remove `len`
    |
262 | # snapshot: len-test
    - bool(len(sorted("")))
263 + bool(sorted(""))
264 | fruits = []
    |
```

A parenthesized `len` callee is rewritten with the spacing needed by the `if` statement
([#18811](https://github.com/astral-sh/ruff/issues/18811)).

<!-- fmt:off -->

```py
fruits = []
# snapshot: len-test
if(len)(fruits):
    ...

```

```snapshot
error[PLC1802]: `len(fruits)` used as condition without comparison
   --> src/mdtest_snippet.py:266:3
    |
266 | if(len)(fruits):
    |   ^^^^^^^^^^^^^
help: Remove `len`
    |
265 | # snapshot: len-test
    - if(len)(fruits):
266 + if fruits:
267 |     ...
    |
```

<!-- fmt:on -->

Removing a comment inside a multiline call makes the fix unsafe
([#18812](https://github.com/astral-sh/ruff/issues/18812)).

```py
fruits = []
# snapshot: len-test
if len(
    fruits  # comment
):
    ...
```

```snapshot
error[PLC1802]: `len(fruits)` used as condition without comparison
   --> src/mdtest_snippet.py:271:4
    |
271 |   if len(
    |  ____^
272 | |     fruits  # comment
273 | | ):
    | |_^
help: Remove `len`
    |
270 | # snapshot: len-test
    - if len(
    -     fruits  # comment
    - ):
271 + if fruits:
272 |     ...
    |
note: This is an unsafe fix and may change runtime behavior
```
