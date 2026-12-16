# `outdated-version-block` (`UP036`)

```toml
target-version = "py315"
lint.select = ["UP036"]
```

## Target-version comparisons

```py
import sys
```

Ruff reports a version check made obsolete by the configured minimum Python version and offers an
unsafe fix. For an always-false check with an `else`, the fix replaces the conditional with the
`else` body.

```py
# snapshot: outdated-version-block
if sys.version_info < (3, 0):
    print("py2")
else:
    print("py3")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
 --> src/mdtest_snippet.py:3:4
  |
3 | if sys.version_info < (3, 0):
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
  |
2 | # snapshot: outdated-version-block
  - if sys.version_info < (3, 0):
  -     print("py2")
  - else:
  -     print("py3")
3 + print("py3")
4 | # snapshot: outdated-version-block
  |
note: This is an unsafe fix and may change runtime behavior
```

Nested statements and inline suites retain the surviving branch.

```py
# snapshot: outdated-version-block
if sys.version_info < (3, 0):
    if True:
        print("py2!")
    else:
        print("???")
else:
    print("py3")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
 --> src/mdtest_snippet.py:8:4
  |
8 | if sys.version_info < (3, 0):
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
  |
7 | # snapshot: outdated-version-block
  - if sys.version_info < (3, 0):
  -     if True:
  -         print("py2!")
  -     else:
  -         print("???")
  - else:
  -     print("py3")
8 + print("py3")
9 | # snapshot: outdated-version-block
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: outdated-version-block
if sys.version_info < (3,0): print("PY2!")
else: print("PY3!")

```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:16:4
   |
16 | if sys.version_info < (3,0): print("PY2!")
   |    ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
15 | # snapshot: outdated-version-block
   - if sys.version_info < (3,0): print("PY2!")
   - else: print("PY3!")
16 + print("PY3!")
17 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
if True:
    # snapshot: outdated-version-block
    if sys.version_info < (3, 0):
        print("PY2")
    else:
        print("PY3")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:21:8
   |
21 |     if sys.version_info < (3, 0):
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
20 |     # snapshot: outdated-version-block
   -     if sys.version_info < (3, 0):
   -         print("PY2")
   -     else:
   -         print("PY3")
21 +     print("PY3")
22 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: outdated-version-block
if sys.version_info < (3,0): print(1 if True else 3)
else:
    print("py3")

```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:26:4
   |
26 | if sys.version_info < (3,0): print(1 if True else 3)
   |    ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
25 | # snapshot: outdated-version-block
   - if sys.version_info < (3,0): print(1 if True else 3)
   - else:
   -     print("py3")
26 + print("py3")
27 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Definitions in the surviving branch remain in their original scope.

```py
# snapshot: outdated-version-block
if sys.version_info < (3, 0):

    def f():
        print("py2")
else:

    def f():
        print("py3")
        print("This the next")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:31:4
   |
31 | if sys.version_info < (3, 0):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
30 | # snapshot: outdated-version-block
   - if sys.version_info < (3, 0):
   -
   -     def f():
   -         print("py2")
   - else:
   -
   -     def f():
   -         print("py3")
   -         print("This the next")
31 + def f():
32 +     print("py3")
33 +     print("This the next")
34 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

An always-true condition keeps its body and removes the other branch.

```py
# snapshot: outdated-version-block
if sys.version_info > (3, 0):
    print("py3")
else:
    print("py2")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:41:4
   |
41 | if sys.version_info > (3, 0):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
40 | # snapshot: outdated-version-block
   - if sys.version_info > (3, 0):
   -     print("py3")
   - else:
   -     print("py2")
41 + print("py3")
42 | x = 1
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
x = 1
```

The unsafe fix leaves a trailing comment in place even when it removes the branch the comment
appeared in.

```py
# snapshot: outdated-version-block
if sys.version_info > (3, 0):
    print("py3")
else:
    print("py2")
    # ohai
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:47:4
   |
47 | if sys.version_info > (3, 0):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
46 | # snapshot: outdated-version-block
   - if sys.version_info > (3, 0):
   -     print("py3")
   - else:
   -     print("py2")
47 + print("py3")
48 |     # ohai
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
x = 1
```

<!-- fmt:off -->

```py
# snapshot: outdated-version-block
if sys.version_info > (3,0): print("py3")
else: print("py2")

```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:54:4
   |
54 | if sys.version_info > (3,0): print("py3")
   |    ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
53 | # snapshot: outdated-version-block
   - if sys.version_info > (3,0): print("py3")
   - else: print("py2")
54 + print("py3")
55 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Major-only version tuples and nested conditionals follow the same target-version comparison.

```py
# snapshot: outdated-version-block
if sys.version_info > (3,):
    print("py3")
else:
    print("py2")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:58:4
   |
58 | if sys.version_info > (3,):
   |    ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
57 | # snapshot: outdated-version-block
   - if sys.version_info > (3,):
   -     print("py3")
   - else:
   -     print("py2")
58 + print("py3")
59 | if True:
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
if True:
    # snapshot: outdated-version-block
    if sys.version_info > (3,):
        print("py3")
    else:
        print("py2")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:64:8
   |
64 |     if sys.version_info > (3,):
   |        ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
63 |     # snapshot: outdated-version-block
   -     if sys.version_info > (3,):
   -         print("py3")
   -     else:
   -         print("py2")
64 +     print("py3")
65 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info < (3,):
    print("py2")
else:
    print("py3")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:69:4
   |
69 | if sys.version_info < (3,):
   |    ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
68 | # snapshot: outdated-version-block
   - if sys.version_info < (3,):
   -     print("py2")
   - else:
   -     print("py3")
69 + print("py3")
70 | def f():
   |
note: This is an unsafe fix and may change runtime behavior
```

The rewrite preserves generators and class members inside their surviving scopes.

```py
def f():
    # snapshot: outdated-version-block
    if sys.version_info < (3, 0):
        try:
            yield
        finally:
            pass
    else:
        yield
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:75:8
   |
75 |     if sys.version_info < (3, 0):
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
74 |     # snapshot: outdated-version-block
   -     if sys.version_info < (3, 0):
   -         try:
   -             yield
   -         finally:
   -             pass
   -     else:
   -         yield
75 +     yield
76 | class C:
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
class C:
    def g():
        pass

    # snapshot: outdated-version-block
    if sys.version_info < (3, 0):

        def f(py2):
            pass
    else:

        def f(py3):
            pass

    def h():
        pass
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:87:8
   |
87 |     if sys.version_info < (3, 0):
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
86 |     # snapshot: outdated-version-block
   -     if sys.version_info < (3, 0):
   -
   -         def f(py2):
   -             pass
   -     else:
   -
   -         def f(py3):
   -             pass
87 +     def f(py3):
88 +         pass
89 |
   |
note: This is an unsafe fix and may change runtime behavior
```

When removing a nested conditional, Ruff keeps unrelated surrounding statements and comments.

```py
if True:
    # snapshot: outdated-version-block
    if sys.version_info < (3, 0):
        2
    else:
        3

    # comment
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:100:8
    |
100 |     if sys.version_info < (3, 0):
    |        ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
99  |     # snapshot: outdated-version-block
    -     if sys.version_info < (3, 0):
    -         2
    -     else:
    -         3
100 +     3
101 |
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info < (3, 0):

    def f():
        print("py2")

    def g():
        print("py2")
else:

    def f():
        print("py3")

    def g():
        print("py3")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:107:4
    |
107 | if sys.version_info < (3, 0):
    |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
106 | # snapshot: outdated-version-block
    - if sys.version_info < (3, 0):
    -
    -     def f():
    -         print("py2")
    -
    -     def g():
    -         print("py2")
    - else:
    -
    -     def f():
    -         print("py3")
107 + def f():
108 +     print("py3")
109 |
    -     def g():
    -         print("py3")
110 + def g():
111 +     print("py3")
112 | if True:
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
if True:
    # snapshot: outdated-version-block
    if sys.version_info > (3,):
        print(3)
    # comment
    print(2 + 3)
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:123:8
    |
123 |     if sys.version_info > (3,):
    |        ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
122 |     # snapshot: outdated-version-block
    -     if sys.version_info > (3,):
    -         print(3)
123 +     print(3)
124 |     # comment
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
if True:
    # snapshot: outdated-version-block
    if sys.version_info > (3,): print(3)

```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:129:8
    |
129 |     if sys.version_info > (3,): print(3)
    |        ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
128 |     # snapshot: outdated-version-block
    -     if sys.version_info > (3,): print(3)
129 +     print(3)
130 |
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
if True:
    # error: 8 [outdated-version-block] "Version block is outdated for minimum Python version"
    if sys.version_info > (3,):
        print(3)
```

Multiline list contents retain their original indentation when a surviving branch is unindented.

<!-- fmt:off -->

```py
if True:
    # snapshot: outdated-version-block
    if sys.version_info <= (3, 0):
        expected_error = []
    else:
        expected_error = [
"<stdin>:1:5: Generator expression must be parenthesized",
"max(1 for i in range(10), key=lambda x: x+1)",
"    ^",
        ]


```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:137:8
    |
137 |     if sys.version_info <= (3, 0):
    |        ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
136 |     # snapshot: outdated-version-block
    -     if sys.version_info <= (3, 0):
    -         expected_error = []
    -     else:
    -         expected_error = [
137 +     expected_error = [
138 | "<stdin>:1:5: Generator expression must be parenthesized",
139 | "max(1 for i in range(10), key=lambda x: x+1)",
140 | "    ^",
    -         ]
141 +     ]
142 |
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: outdated-version-block
if sys.version_info <= (3, 0):
    expected_error = []
else:
    expected_error = [
"<stdin>:1:5: Generator expression must be parenthesized",
"max(1 for i in range(10), key=lambda x: x+1)",
"    ^",
    ]


```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:148:4
    |
148 | if sys.version_info <= (3, 0):
    |    ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
147 | # snapshot: outdated-version-block
    - if sys.version_info <= (3, 0):
    -     expected_error = []
    - else:
    -     expected_error = [
148 + expected_error = [
149 | "<stdin>:1:5: Generator expression must be parenthesized",
150 | "max(1 for i in range(10), key=lambda x: x+1)",
151 | "    ^",
    -     ]
152 + ]
153 |
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Multiline strings and explicit continuations retain their original token layout in the unsafe
rewrite.

<!-- fmt:off -->

```py
# snapshot: outdated-version-block
if sys.version_info > (3,0):
    """this
is valid"""

    """the indentation on
    this line is significant"""

    "this is" \
    "allowed too"

    ("so is"
     "this for some reason")

```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:159:4
    |
159 | if sys.version_info > (3,0):
    |    ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
158 | # snapshot: outdated-version-block
    - if sys.version_info > (3,0):
    -     """this
159 + """this
160 | is valid"""
161 |
    -     """the indentation on
162 + """the indentation on
163 |     this line is significant"""
164 |
    -     "this is" \
165 + "this is" \
166 |     "allowed too"
167 |
    -     ("so is"
    -      "this for some reason")
168 + ("so is"
169 +  "this for some reason")
170 |
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A continuation can also follow the assignment operator.

<!-- fmt:off -->

```py
# snapshot: outdated-version-block
if sys.version_info > (3, 0): expected_error = \
    []

```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:173:4
    |
173 | if sys.version_info > (3, 0): expected_error = \
    |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
172 | # snapshot: outdated-version-block
    - if sys.version_info > (3, 0): expected_error = \
173 + expected_error = \
174 |     []
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A one-line assignment can be retained when its guard is always true.

<!-- fmt:off -->

```py
# snapshot: outdated-version-block
if sys.version_info > (3, 0): expected_error = []

```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:177:4
    |
177 | if sys.version_info > (3, 0): expected_error = []
    |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
176 | # snapshot: outdated-version-block
    - if sys.version_info > (3, 0): expected_error = []
177 + expected_error = []
178 |
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

The continuation can follow the condition or appear in a nested one-line suite.

<!-- fmt:off -->

```py
# snapshot: outdated-version-block
if sys.version_info > (3, 0): \
    expected_error = []

```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:180:4
    |
180 | if sys.version_info > (3, 0): \
    |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
179 | # snapshot: outdated-version-block
    - if sys.version_info > (3, 0): \
    -     expected_error = []
180 + expected_error = []
181 |
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
if True:
    # snapshot: outdated-version-block
    if sys.version_info > (3, 0): expected_error = \
    []

```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:185:8
    |
185 |     if sys.version_info > (3, 0): expected_error = \
    |        ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
184 |     # snapshot: outdated-version-block
    -     if sys.version_info > (3, 0): expected_error = \
185 +     expected_error = \
186 |     []
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
if True:
    # snapshot: outdated-version-block
    if sys.version_info > (3, 0): expected_error = []

```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:190:8
    |
190 |     if sys.version_info > (3, 0): expected_error = []
    |        ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
189 |     # snapshot: outdated-version-block
    -     if sys.version_info > (3, 0): expected_error = []
190 +     expected_error = []
191 |
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A nested guard with a continued body is unindented without changing the continuation.

<!-- fmt:off -->

```py
if True:
    # snapshot: outdated-version-block
    if sys.version_info > (3, 0): \
    expected_error = []

```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:194:8
    |
194 |     if sys.version_info > (3, 0): \
    |        ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
193 |     # snapshot: outdated-version-block
    -     if sys.version_info > (3, 0): \
194 |     expected_error = []
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Minor-version bounds are compared with the configured minimum; invalid integer components are
reported without an automatic fix.

```py
# snapshot: outdated-version-block
if sys.version_info < (3, 13):
    print("py3")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:198:4
    |
198 | if sys.version_info < (3, 13):
    |    ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
197 | # snapshot: outdated-version-block
    - if sys.version_info < (3, 13):
    -     print("py3")
198 | # snapshot: outdated-version-block
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info <= (3, 13):
    print("py3")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:201:4
    |
201 | if sys.version_info <= (3, 13):
    |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
200 | # snapshot: outdated-version-block
    - if sys.version_info <= (3, 13):
    -     print("py3")
201 | # snapshot: outdated-version-block
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info == 10000000:
    print("py3")
```

```snapshot
error[UP036]: Version specifier is invalid
   --> src/mdtest_snippet.py:204:24
    |
204 | if sys.version_info == 10000000:
    |                        ^^^^^^^^
```

```py
# snapshot: outdated-version-block
if sys.version_info < (3, 10000000):
    print("py3")
```

```snapshot
error[UP036]: Version specifier is invalid
   --> src/mdtest_snippet.py:207:23
    |
207 | if sys.version_info < (3, 10000000):
    |                       ^^^^^^^^^^^^^
```

```py
# snapshot: outdated-version-block
if sys.version_info <= (3, 10000000):
    print("py3")
```

```snapshot
error[UP036]: Version specifier is invalid
   --> src/mdtest_snippet.py:210:24
    |
210 | if sys.version_info <= (3, 10000000):
    |                        ^^^^^^^^^^^^^
```

```py
# snapshot: outdated-version-block
if sys.version_info > (3, 13):
    print("py3")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:213:4
    |
213 | if sys.version_info > (3, 13):
    |    ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
212 | # snapshot: outdated-version-block
    - if sys.version_info > (3, 13):
    -     print("py3")
213 + print("py3")
214 | # snapshot: outdated-version-block
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info >= (3, 13):
    print("py3")

# Slices on `sys.version_info` should be treated equivalently.
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:216:4
    |
216 | if sys.version_info >= (3, 13):
    |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
215 | # snapshot: outdated-version-block
    - if sys.version_info >= (3, 13):
    -     print("py3")
216 + print("py3")
217 |
    |
note: This is an unsafe fix and may change runtime behavior
```

Slices of `sys.version_info` are recognized, while comparisons that still depend on the runtime
version remain unchanged.

```py
# snapshot: outdated-version-block
if sys.version_info[:2] >= (3, 0):
    print("py3")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:221:4
    |
221 | if sys.version_info[:2] >= (3, 0):
    |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
220 | # snapshot: outdated-version-block
    - if sys.version_info[:2] >= (3, 0):
    -     print("py3")
221 + print("py3")
222 | # snapshot: outdated-version-block
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info[:3] >= (3, 0):
    print("py3")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:224:4
    |
224 | if sys.version_info[:3] >= (3, 0):
    |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
223 | # snapshot: outdated-version-block
    - if sys.version_info[:3] >= (3, 0):
    -     print("py3")
224 + print("py3")
225 | if sys.version_info[:2] > (3, 15):
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
if sys.version_info[:2] > (3, 15):
    print("py3")
```

```py
if sys.version_info[:3] > (3, 15):
    print("py3")
```

Backslash continuations inside string and f-string tokens are preserved when the body is
unindented.

```py
# snapshot: outdated-version-block
if sys.version_info > (3, 0):
    f"this is\
    allowed too"

    f"""the indentation on
    this line is significant"""

    "this is\
    allowed too"
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:231:4
    |
231 | if sys.version_info > (3, 0):
    |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
230 | # snapshot: outdated-version-block
    - if sys.version_info > (3, 0):
    -     f"this is\
231 + f"this is\
232 |     allowed too"
233 |
    -     f"""the indentation on
234 + f"""the indentation on
235 |     this line is significant"""
236 |
    -     "this is\
237 + "this is\
238 |     allowed too"
    |
note: This is an unsafe fix and may change runtime behavior
```

Indexing the major version supports equality and ordering comparisons against Python 2 and Python
3\.

```py
# snapshot: outdated-version-block
if sys.version_info[0] == 3:
    print("py3")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:241:4
    |
241 | if sys.version_info[0] == 3:
    |    ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
240 | # snapshot: outdated-version-block
    - if sys.version_info[0] == 3:
    -     print("py3")
241 + print("py3")
242 | # snapshot: outdated-version-block
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info[0] <= 3:
    print("py3")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:244:4
    |
244 | if sys.version_info[0] <= 3:
    |    ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
243 | # snapshot: outdated-version-block
    - if sys.version_info[0] <= 3:
    -     print("py3")
244 + print("py3")
245 | # snapshot: outdated-version-block
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info[0] < 3:
    print("py3")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:247:4
    |
247 | if sys.version_info[0] < 3:
    |    ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
246 | # snapshot: outdated-version-block
    - if sys.version_info[0] < 3:
    -     print("py3")
247 | # snapshot: outdated-version-block
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info[0] >= 3:
    print("py3")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:250:4
    |
250 | if sys.version_info[0] >= 3:
    |    ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
249 | # snapshot: outdated-version-block
    - if sys.version_info[0] >= 3:
    -     print("py3")
250 + print("py3")
251 | # snapshot: outdated-version-block
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info[0] > 3:
    print("py3")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:253:4
    |
253 | if sys.version_info[0] > 3:
    |    ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
252 | # snapshot: outdated-version-block
    - if sys.version_info[0] > 3:
    -     print("py3")
253 | # snapshot: outdated-version-block
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info[0] == 2:
    print("py3")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:256:4
    |
256 | if sys.version_info[0] == 2:
    |    ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
255 | # snapshot: outdated-version-block
    - if sys.version_info[0] == 2:
    -     print("py3")
256 | # snapshot: outdated-version-block
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info[0] <= 2:
    print("py3")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:259:4
    |
259 | if sys.version_info[0] <= 2:
    |    ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
258 | # snapshot: outdated-version-block
    - if sys.version_info[0] <= 2:
    -     print("py3")
259 | # snapshot: outdated-version-block
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info[0] < 2:
    print("py3")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:262:4
    |
262 | if sys.version_info[0] < 2:
    |    ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
261 | # snapshot: outdated-version-block
    - if sys.version_info[0] < 2:
    -     print("py3")
262 | # snapshot: outdated-version-block
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info[0] >= 2:
    print("py3")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:265:4
    |
265 | if sys.version_info[0] >= 2:
    |    ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
264 | # snapshot: outdated-version-block
    - if sys.version_info[0] >= 2:
    -     print("py3")
265 + print("py3")
266 | # snapshot: outdated-version-block
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info[0] > 2:
    print("py3")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
   --> src/mdtest_snippet.py:268:4
    |
268 | if sys.version_info[0] > 2:
    |    ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
    |
267 | # snapshot: outdated-version-block
    - if sys.version_info[0] > 2:
    -     print("py3")
268 + print("py3")
    |
note: This is an unsafe fix and may change runtime behavior
```

## Integer, tuple, and elif guards

```py
import sys
```

Ruff interprets an integer compared with `version_info` as a major-version check. This can differ
from Python’s tuple-like comparison semantics, which is one reason the fix is unsafe.

```py
# snapshot: outdated-version-block
if sys.version_info == 2:
    2
else:
    3
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
 --> src/mdtest_snippet.py:3:4
  |
3 | if sys.version_info == 2:
  |    ^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
  |
2 | # snapshot: outdated-version-block
  - if sys.version_info == 2:
  -     2
  - else:
  -     3
3 + 3
4 | # snapshot: outdated-version-block
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info < (3,):
    2
else:
    3
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
 --> src/mdtest_snippet.py:8:4
  |
8 | if sys.version_info < (3,):
  |    ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
  |
7 | # snapshot: outdated-version-block
  - if sys.version_info < (3,):
  -     2
  - else:
  -     3
8 + 3
9 | # snapshot: outdated-version-block
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info < (3, 0):
    2
else:
    3
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:13:4
   |
13 | if sys.version_info < (3, 0):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
12 | # snapshot: outdated-version-block
   - if sys.version_info < (3, 0):
   -     2
   - else:
   -     3
13 + 3
14 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info == 3:
    3
else:
    2
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:18:4
   |
18 | if sys.version_info == 3:
   |    ^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
17 | # snapshot: outdated-version-block
   - if sys.version_info == 3:
   -     3
   - else:
   -     2
18 + 3
19 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info > (3,):
    3
else:
    2
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:23:4
   |
23 | if sys.version_info > (3,):
   |    ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
22 | # snapshot: outdated-version-block
   - if sys.version_info > (3,):
   -     3
   - else:
   -     2
23 + 3
24 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info >= (3,):
    3
else:
    2
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:28:4
   |
28 | if sys.version_info >= (3,):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
27 | # snapshot: outdated-version-block
   - if sys.version_info >= (3,):
   -     3
   - else:
   -     2
28 + 3
29 | from sys import version_info
   |
note: This is an unsafe fix and may change runtime behavior
```

A directly imported `version_info` is recognized as well.

```py
from sys import version_info
```

```py
# snapshot: outdated-version-block
if version_info > (3,):
    3
else:
    2
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:34:4
   |
34 | if version_info > (3,):
   |    ^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
33 | # snapshot: outdated-version-block
   - if version_info > (3,):
   -     3
   - else:
   -     2
34 + 3
35 | if True:
   |
note: This is an unsafe fix and may change runtime behavior
```

An outdated `elif` is removed, or becomes the final `else` when its condition is always true.

```py
if True:
    print(1)
# snapshot: outdated-version-block
elif sys.version_info < (3, 0):
    print(2)
else:
    print(3)
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:41:6
   |
41 | elif sys.version_info < (3, 0):
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
40 | # snapshot: outdated-version-block
   - elif sys.version_info < (3, 0):
   -     print(2)
41 | else:
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
if True:
    print(1)
# snapshot: outdated-version-block
elif sys.version_info > (3,):
    print(3)
else:
    print(2)
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:48:6
   |
48 | elif sys.version_info > (3,):
   |      ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
47 | # snapshot: outdated-version-block
   - elif sys.version_info > (3,):
48 + else:
49 |     print(3)
   - else:
   -     print(2)
50 | if True:
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
if True:
    print(1)
# snapshot: outdated-version-block
elif sys.version_info > (3,):
    print(3)
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:55:6
   |
55 | elif sys.version_info > (3,):
   |      ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
54 | # snapshot: outdated-version-block
   - elif sys.version_info > (3,):
55 + else:
56 |     print(3)
   |
note: This is an unsafe fix and may change runtime behavior
```

The same rewrite applies inside a function while preserving its indentation.

```py
def f():
    if True:
        print(1)
    # snapshot: outdated-version-block
    elif sys.version_info > (3,):
        print(3)
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:61:10
   |
61 |     elif sys.version_info > (3,):
   |          ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
60 |     # snapshot: outdated-version-block
   -     elif sys.version_info > (3,):
61 +     else:
62 |         print(3)
   |
note: This is an unsafe fix and may change runtime behavior
```

## Direct imports and branch deletion

```py
import sys
```

```py
from sys import version_info
```

Both qualified and directly imported version checks use the configured minimum Python version.

<!-- fmt:off -->

```py
# snapshot: outdated-version-block
if sys.version_info > (3, 5):
    3+6
else:
    3-5
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
 --> src/mdtest_snippet.py:4:4
  |
4 | if sys.version_info > (3, 5):
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
  |
3 | # snapshot: outdated-version-block
  - if sys.version_info > (3, 5):
  -     3+6
  - else:
  -     3-5
4 + 3+6
5 | # snapshot: outdated-version-block
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: outdated-version-block
if version_info > (3, 5):
    3 + 6
else:
    3 - 5
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
 --> src/mdtest_snippet.py:9:4
  |
9 | if version_info > (3, 5):
  |    ^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
8  | # snapshot: outdated-version-block
   - if version_info > (3, 5):
   -     3 + 6
   - else:
   -     3 - 5
9  + 3 + 6
10 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info >= (3, 6):
    3 + 6
else:
    3 - 5
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:14:4
   |
14 | if sys.version_info >= (3, 6):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
13 | # snapshot: outdated-version-block
   - if sys.version_info >= (3, 6):
   -     3 + 6
   - else:
   -     3 - 5
14 + 3 + 6
15 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if version_info >= (3, 6):
    3 + 6
else:
    3 - 5
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:19:4
   |
19 | if version_info >= (3, 6):
   |    ^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
18 | # snapshot: outdated-version-block
   - if version_info >= (3, 6):
   -     3 + 6
   - else:
   -     3 - 5
19 + 3 + 6
20 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

Different comparison operators and tuple spacing retain their original expression ranges and
rewrite the corresponding branch.

```py
# snapshot: outdated-version-block
if sys.version_info < (3, 6):
    3 - 5
else:
    3 + 6
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:24:4
   |
24 | if sys.version_info < (3, 6):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
23 | # snapshot: outdated-version-block
   - if sys.version_info < (3, 6):
   -     3 - 5
   - else:
   -     3 + 6
24 + 3 + 6
25 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info <= (3, 5):
    3 - 5
else:
    3 + 6
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:29:4
   |
29 | if sys.version_info <= (3, 5):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
28 | # snapshot: outdated-version-block
   - if sys.version_info <= (3, 5):
   -     3 - 5
   - else:
   -     3 + 6
29 + 3 + 6
30 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: outdated-version-block
if sys.version_info <= (3,5):
    3-5
else:
    3+6
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:34:4
   |
34 | if sys.version_info <= (3,5):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
33 | # snapshot: outdated-version-block
   - if sys.version_info <= (3,5):
   -     3-5
   - else:
   -     3+6
34 + 3+6
35 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A standalone outdated guard can be deleted; removing the only nested statement inserts `pass`.

```py
# snapshot: outdated-version-block
if sys.version_info >= (3, 5):
    pass
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:39:4
   |
39 | if sys.version_info >= (3, 5):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
38 | # snapshot: outdated-version-block
   - if sys.version_info >= (3, 5):
   -     pass
39 + pass
40 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info < (3, 0):
    pass
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:42:4
   |
42 | if sys.version_info < (3, 0):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
41 | # snapshot: outdated-version-block
   - if sys.version_info < (3, 0):
   -     pass
42 | if True:
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
if True:
    # snapshot: outdated-version-block
    if sys.version_info < (3, 0):
        pass
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:46:8
   |
46 |     if sys.version_info < (3, 0):
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
45 |     # snapshot: outdated-version-block
   -     if sys.version_info < (3, 0):
   -         pass
46 +     pass
47 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

When an `elif` follows, the rewrite either makes it the initial `if` or keeps the branch known to
be true.

```py
# snapshot: outdated-version-block
if sys.version_info < (3, 0):
    pass
elif False:
    pass
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:49:4
   |
49 | if sys.version_info < (3, 0):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
48 | # snapshot: outdated-version-block
   - if sys.version_info < (3, 0):
   -     pass
   - elif False:
49 + if False:
50 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info > (3,):
    pass
elif False:
    pass
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:54:4
   |
54 | if sys.version_info > (3,):
   |    ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
53 | # snapshot: outdated-version-block
   - if sys.version_info > (3,):
   -     pass
   - elif False:
   -     pass
54 + pass
55 | if sys.version_info[0] > "2":
   |
note: This is an unsafe fix and may change runtime behavior
```

A comparison against a string is outside the supported numeric version forms.

```py
if sys.version_info[0] > "2":
    3
else:
    2
```

## Unusual branch formatting

```py
import sys
```

The branch rewrite preserves inline suites, nested indentation, and unusually spaced headers.

<!-- fmt:off -->

```py
# snapshot: outdated-version-block
if            sys.version_info < (3,0):
    print("py2")
    for item in range(10):
        print(f"PY2-{item}")
else                                :
    print("py3")
    for item in range(10):
        print(f"PY3-{item}")

```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
 --> src/mdtest_snippet.py:3:15
  |
3 | if            sys.version_info < (3,0):
  |               ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
  |
2 | # snapshot: outdated-version-block
  - if            sys.version_info < (3,0):
  -     print("py2")
  -     for item in range(10):
  -         print(f"PY2-{item}")
  - else                                :
  -     print("py3")
  -     for item in range(10):
  -         print(f"PY3-{item}")
3 + print("py3")
4 + for item in range(10):
5 +     print(f"PY3-{item}")
6 |
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
if False:
    # snapshot: outdated-version-block
    if            sys.version_info < (3,0):
        print("py2")
        for item in range(10):
            print(f"PY2-{item}")
    else                                :
        print("py3")
        for item in range(10):
            print(f"PY3-{item}")


```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:14:19
   |
14 |     if            sys.version_info < (3,0):
   |                   ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
13 |     # snapshot: outdated-version-block
   -     if            sys.version_info < (3,0):
   -         print("py2")
   -         for item in range(10):
   -             print(f"PY2-{item}")
   -     else                                :
   -         print("py3")
   -         for item in range(10):
   -             print(f"PY3-{item}")
14 +     print("py3")
15 +     for item in range(10):
16 +         print(f"PY3-{item}")
17 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: outdated-version-block
if            sys.version_info < (3,0): print("PY2!")
else                               : print("PY3!")

```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:25:15
   |
25 | if            sys.version_info < (3,0): print("PY2!")
   |               ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
24 | # snapshot: outdated-version-block
   - if            sys.version_info < (3,0): print("PY2!")
   - else                               : print("PY3!")
25 + print("PY3!")
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Nested branch chains

```py
import sys
```

Removing the only statement in an enclosing suite inserts `pass`.

```py
if True:
    # snapshot: outdated-version-block
    if sys.version_info < (3, 3):
        cmd = [sys.executable, "-m", "test.regrtest"]
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
 --> src/mdtest_snippet.py:4:8
  |
4 |     if sys.version_info < (3, 3):
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
  |
3 |     # snapshot: outdated-version-block
  -     if sys.version_info < (3, 3):
  -         cmd = [sys.executable, "-m", "test.regrtest"]
4 +     pass
5 | if True:
  |
note: This is an unsafe fix and may change runtime behavior
```

An outdated `elif` can be removed before a later `elif` or `else`. Multiple conditionals in the same
enclosing suite retain their separate branch ranges and edits.

```py
if True:
    if foo:
        print()
    # snapshot: outdated-version-block
    elif sys.version_info < (3, 3):
        cmd = [sys.executable, "-m", "test.regrtest"]
    elif foo:
        cmd = [sys.executable, "-m", "test", "-j0"]

    # snapshot: outdated-version-block
    if sys.version_info < (3, 3):
        cmd = [sys.executable, "-m", "test.regrtest"]

    if foo:
        print()
    # snapshot: outdated-version-block
    elif sys.version_info < (3, 3):
        cmd = [sys.executable, "-m", "test.regrtest"]
    else:
        cmd = [sys.executable, "-m", "test", "-j0"]

    # snapshot: outdated-version-block
    if sys.version_info < (3, 3):
        cmd = [sys.executable, "-m", "test.regrtest"]
    else:
        cmd = [sys.executable, "-m", "test", "-j0"]

    # snapshot: outdated-version-block
    if sys.version_info < (3, 3):
        cmd = [sys.executable, "-m", "test.regrtest"]
    elif foo:
        cmd = [sys.executable, "-m", "test", "-j0"]
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:10:10
   |
10 |     elif sys.version_info < (3, 3):
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
9  |     # snapshot: outdated-version-block
   -     elif sys.version_info < (3, 3):
   -         cmd = [sys.executable, "-m", "test.regrtest"]
10 |     elif foo:
   |
note: This is an unsafe fix and may change runtime behavior


error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:16:8
   |
16 |     if sys.version_info < (3, 3):
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
15 |     # snapshot: outdated-version-block
   -     if sys.version_info < (3, 3):
   -         cmd = [sys.executable, "-m", "test.regrtest"]
16 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:22:10
   |
22 |     elif sys.version_info < (3, 3):
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
21 |     # snapshot: outdated-version-block
   -     elif sys.version_info < (3, 3):
   -         cmd = [sys.executable, "-m", "test.regrtest"]
22 |     else:
   |
note: This is an unsafe fix and may change runtime behavior


error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:28:8
   |
28 |     if sys.version_info < (3, 3):
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
27 |     # snapshot: outdated-version-block
   -     if sys.version_info < (3, 3):
   -         cmd = [sys.executable, "-m", "test.regrtest"]
   -     else:
   -         cmd = [sys.executable, "-m", "test", "-j0"]
28 +     cmd = [sys.executable, "-m", "test", "-j0"]
29 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:34:8
   |
34 |     if sys.version_info < (3, 3):
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
33 |     # snapshot: outdated-version-block
   -     if sys.version_info < (3, 3):
   -         cmd = [sys.executable, "-m", "test.regrtest"]
   -     elif foo:
34 +     if foo:
35 |         cmd = [sys.executable, "-m", "test", "-j0"]
   |
note: This is an unsafe fix and may change runtime behavior
```

## Micro-version bounds and major attributes

```py
import sys
```

An always-false branch drops its nested function. When the function is in the surviving `else`, the
fix preserves and unindents it.

```py
# snapshot: outdated-version-block
if sys.version_info < (3, 8):

    def a():
        if b:
            print(1)
        elif c:
            print(2)
        return None

else:
    pass
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
 --> src/mdtest_snippet.py:3:4
  |
3 | if sys.version_info < (3, 8):
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
  |
2 | # snapshot: outdated-version-block
  - if sys.version_info < (3, 8):
  -
  -     def a():
  -         if b:
  -             print(1)
  -         elif c:
  -             print(2)
  -         return None
  -
  - else:
  -     pass
3 + pass
4 | import sys
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
import sys
```

```py
# snapshot: outdated-version-block
if sys.version_info < (3, 8):
    pass

else:

    def a():
        if b:
            print(1)
        elif c:
            print(2)
        else:
            print(3)
        return None
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:16:4
   |
16 | if sys.version_info < (3, 8):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
15 | # snapshot: outdated-version-block
   - if sys.version_info < (3, 8):
   -     pass
   -
   - else:
   -
   -     def a():
   -         if b:
   -             print(1)
   -         elif c:
   -             print(2)
   -         else:
   -             print(3)
   -         return None
16 + def a():
17 +     if b:
18 +         print(1)
19 +     elif c:
20 +         print(2)
21 +     else:
22 +         print(3)
23 +     return None
24 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

Micro-version comparisons are recognized when the entire tuple establishes an outdated bound
([#16082](https://github.com/astral-sh/ruff/issues/16082)).

```py
# snapshot: outdated-version-block
if sys.version_info < (3, 12, 0):
    print()
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:30:4
   |
30 | if sys.version_info < (3, 12, 0):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
29 | # snapshot: outdated-version-block
   - if sys.version_info < (3, 12, 0):
   -     print()
30 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info <= (3, 12, 0):
    print()
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:33:4
   |
33 | if sys.version_info <= (3, 12, 0):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
32 | # snapshot: outdated-version-block
   - if sys.version_info <= (3, 12, 0):
   -     print()
33 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info < (3, 12, 11):
    print()
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:36:4
   |
36 | if sys.version_info < (3, 12, 11):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
35 | # snapshot: outdated-version-block
   - if sys.version_info < (3, 12, 11):
   -     print()
36 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info < (3, 13, 0):
    print()
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:39:4
   |
39 | if sys.version_info < (3, 13, 0):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
38 | # snapshot: outdated-version-block
   - if sys.version_info < (3, 13, 0):
   -     print()
39 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

A micro-version component outside the supported range is invalid and is reported without a fix.

```py
# snapshot: outdated-version-block
if sys.version_info <= (3, 13, 100000):
    print()
```

```snapshot
error[UP036]: Version specifier is invalid
  --> src/mdtest_snippet.py:42:24
   |
42 | if sys.version_info <= (3, 13, 100000):
   |                        ^^^^^^^^^^^^^^^
```

An unknown or noninteger micro-version component prevents a diagnosis.

```py
if sys.version_info <= (3, 13, foo):
    print()
```

<!-- fmt:off -->

```py
if sys.version_info <= (3, 13, 'final'):
    print()

```

<!-- fmt:on -->

Python 3.13 bounds are outdated for the configured Python 3.15 target; checks against Python 3.15
micro-versions can still vary at runtime.

```py
# snapshot: outdated-version-block
if sys.version_info <= (3, 13, 0):
    print()
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:50:4
   |
50 | if sys.version_info <= (3, 13, 0):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
49 | # snapshot: outdated-version-block
   - if sys.version_info <= (3, 13, 0):
   -     print()
50 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info < (3, 13, 37):
    print()
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:53:4
   |
53 | if sys.version_info < (3, 13, 37):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
52 | # snapshot: outdated-version-block
   - if sys.version_info < (3, 13, 37):
   -     print()
53 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info <= (3, 13, 37):
    print()
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:56:4
   |
56 | if sys.version_info <= (3, 13, 37):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
55 | # snapshot: outdated-version-block
   - if sys.version_info <= (3, 13, 37):
   -     print()
56 | if sys.version_info <= (3, 15, 0):
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
if sys.version_info <= (3, 15, 0):
    print()
```

```py
if sys.version_info <= (3, 15, 15):
    print()
```

The `major` attribute supports the same integer comparisons as indexing the version tuple
([#18165](https://github.com/astral-sh/ruff/issues/18165)).

```py
# snapshot: outdated-version-block
if sys.version_info.major >= 3:
    print("3")
else:
    print("2")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:63:4
   |
63 | if sys.version_info.major >= 3:
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
62 | # snapshot: outdated-version-block
   - if sys.version_info.major >= 3:
   -     print("3")
   - else:
   -     print("2")
63 + print("3")
64 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info.major > 3:
    print("3")
else:
    print("2")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:68:4
   |
68 | if sys.version_info.major > 3:
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
67 | # snapshot: outdated-version-block
   - if sys.version_info.major > 3:
   -     print("3")
   - else:
   -     print("2")
68 + print("2")
69 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info.major <= 3:
    print("3")
else:
    print("2")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:73:4
   |
73 | if sys.version_info.major <= 3:
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
72 | # snapshot: outdated-version-block
   - if sys.version_info.major <= 3:
   -     print("3")
   - else:
   -     print("2")
73 + print("3")
74 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info.major < 3:
    print("3")
else:
    print("2")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:78:4
   |
78 | if sys.version_info.major < 3:
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
77 | # snapshot: outdated-version-block
   - if sys.version_info.major < 3:
   -     print("3")
   - else:
   -     print("2")
78 + print("2")
79 | # snapshot: outdated-version-block
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: outdated-version-block
if sys.version_info.major == 3:
    print("3")
else:
    print("2")
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:83:4
   |
83 | if sys.version_info.major == 3:
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
82 | # snapshot: outdated-version-block
   - if sys.version_info.major == 3:
   -     print("3")
   - else:
   -     print("2")
83 + print("3")
84 | if sys.version_info.major[1] > 3:
   |
note: This is an unsafe fix and may change runtime behavior
```

Ruff ignores subscripts on `major`. It still offers an unsafe rewrite when `major` is compared
with a tuple, even though that comparison raises `TypeError` at runtime.

```py
if sys.version_info.major[1] > 3:
    print(3)
else:
    print(2)
```

```py
# snapshot: outdated-version-block
if sys.version_info.major > (3, 13):
    print(3)
else:
    print(2)
```

```snapshot
error[UP036]: Version block is outdated for minimum Python version
  --> src/mdtest_snippet.py:92:4
   |
92 | if sys.version_info.major > (3, 13):
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove outdated version block
   |
91 | # snapshot: outdated-version-block
   - if sys.version_info.major > (3, 13):
   -     print(3)
   - else:
   -     print(2)
92 + print(3)
93 | if sys.version_info.major[:2] > (3, 13):
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
if sys.version_info.major[:2] > (3, 13):
    print(3)
else:
    print(2)
```
