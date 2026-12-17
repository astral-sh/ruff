# `unnecessary-literal-constructor` (`UP018`)

```toml
target-version = "py315"
lint.select = ["UP018"]
```

## Literal constructors and expression context

Ruff replaces supported builtin constructor calls with equivalent literals. A fix that removes an
intervening comment is unsafe; the ordinary replacements are safe.

Conversions that require work, variadic arguments, or encoding are not replaced. An implicitly
concatenated string is still a literal.

<!-- fmt:off -->

```py
str(1)
str(*a)
str("foo", *a)
str(**k)
str("foo", **k)
str("foo", encoding="UTF-8")
# snapshot: unnecessary-literal-constructor
str("foo"
    "bar")
```

```snapshot
error[UP018]: Unnecessary `str` call (rewrite as a literal)
 --> src/mdtest_snippet.py:8:1
  |
8 | / str("foo"
9 | |     "bar")
  | |__________^
help: Replace with string literal
  |
7 | # snapshot: unnecessary-literal-constructor
  - str("foo"
8 + ("foo"
9 |     "bar")
  |
```

<!-- fmt:on -->

Byte literals follow the same distinction.

<!-- fmt:off -->

```py
str(b"foo")
bytes("foo", encoding="UTF-8")
bytes(*a)
bytes("foo", *a)
bytes("foo", **a)
# snapshot: unnecessary-literal-constructor
bytes(b"foo"
      b"bar")
```

```snapshot
error[UP018]: Unnecessary `bytes` call (rewrite as a literal)
  --> src/mdtest_snippet.py:16:1
   |
16 | / bytes(b"foo"
17 | |       b"bar")
   | |_____________^
help: Replace with bytes literal
   |
15 | # snapshot: unnecessary-literal-constructor
   - bytes(b"foo"
16 + (b"foo"
17 |       b"bar")
   |
```

<!-- fmt:on -->

Nonliteral or nontrivial arguments are not replaced. An integer result used as an attribute receiver
still needs parentheses.

```py
bytes("foo")
bytes(1)
f"{f'{str()}'}"
int(1.0)
int("1")
int(b"11")
int(10, base=2)
int("10", base=2)
int("10", 2)
float("1.0")
float(b"1.0")
bool(1)
bool(0)
bool("foo")
bool("")
bool(b"")
bool(1.0)
# snapshot: unnecessary-literal-constructor
int().denominator
```

```snapshot
error[UP018]: Unnecessary `int` call (rewrite as a literal)
  --> src/mdtest_snippet.py:36:1
   |
36 | int().denominator
   | ^^^^^
help: Replace with integer literal
   |
35 | # snapshot: unnecessary-literal-constructor
   - int().denominator
36 + (0).denominator
37 | # snapshot: unnecessary-literal-constructor
   |
```

An empty constructor becomes its default literal; a constructor around a literal unwraps it.

```py
# snapshot: unnecessary-literal-constructor
str()
# snapshot: unnecessary-literal-constructor
str("foo")
```

```snapshot
error[UP018]: Unnecessary `str` call (rewrite as a literal)
  --> src/mdtest_snippet.py:38:1
   |
38 | str()
   | ^^^^^
help: Replace with string literal
   |
37 | # snapshot: unnecessary-literal-constructor
   - str()
38 + ""
39 | # snapshot: unnecessary-literal-constructor
   |


error[UP018]: Unnecessary `str` call (rewrite as a literal)
  --> src/mdtest_snippet.py:40:1
   |
40 | str("foo")
   | ^^^^^^^^^^
help: Replace with string literal
   |
39 | # snapshot: unnecessary-literal-constructor
   - str("foo")
40 + "foo"
41 | # snapshot: unnecessary-literal-constructor
   |
```

Multiline string and byte literals retain their spelling.

```py
# snapshot: unnecessary-literal-constructor
str("""
foo""")
```

```snapshot
error[UP018]: Unnecessary `str` call (rewrite as a literal)
  --> src/mdtest_snippet.py:42:1
   |
42 | / str("""
43 | | foo""")
   | |_______^
help: Replace with string literal
   |
41 | # snapshot: unnecessary-literal-constructor
   - str("""
   - foo""")
42 + """
43 + foo"""
44 | # snapshot: unnecessary-literal-constructor
   |
```

```py
# snapshot: unnecessary-literal-constructor
bytes()
# snapshot: unnecessary-literal-constructor
bytes(b"foo")
# snapshot: unnecessary-literal-constructor
bytes(b"""
foo""")
```

```snapshot
error[UP018]: Unnecessary `bytes` call (rewrite as a literal)
  --> src/mdtest_snippet.py:45:1
   |
45 | bytes()
   | ^^^^^^^
help: Replace with bytes literal
   |
44 | # snapshot: unnecessary-literal-constructor
   - bytes()
45 + b""
46 | # snapshot: unnecessary-literal-constructor
   |


error[UP018]: Unnecessary `bytes` call (rewrite as a literal)
  --> src/mdtest_snippet.py:47:1
   |
47 | bytes(b"foo")
   | ^^^^^^^^^^^^^
help: Replace with bytes literal
   |
46 | # snapshot: unnecessary-literal-constructor
   - bytes(b"foo")
47 + b"foo"
48 | # snapshot: unnecessary-literal-constructor
   |


error[UP018]: Unnecessary `bytes` call (rewrite as a literal)
  --> src/mdtest_snippet.py:49:1
   |
49 | / bytes(b"""
50 | | foo""")
   | |_______^
help: Replace with bytes literal
   |
48 | # snapshot: unnecessary-literal-constructor
   - bytes(b"""
   - foo""")
49 + b"""
50 + foo"""
51 | # snapshot: unnecessary-literal-constructor
   |
```

An empty string inside an f-string uses a compatible quote style; numeric constructors produce
numeric literals.

```py
# snapshot: unnecessary-literal-constructor
f"{str()}"
# snapshot: unnecessary-literal-constructor
int()
# snapshot: unnecessary-literal-constructor
int(1)
# snapshot: unnecessary-literal-constructor
float()
# snapshot: unnecessary-literal-constructor
float(1.0)
```

```snapshot
error[UP018]: Unnecessary `str` call (rewrite as a literal)
  --> src/mdtest_snippet.py:52:4
   |
52 | f"{str()}"
   |    ^^^^^
help: Replace with string literal
   |
51 | # snapshot: unnecessary-literal-constructor
   - f"{str()}"
52 + f"{''}"
53 | # snapshot: unnecessary-literal-constructor
   |


error[UP018]: Unnecessary `int` call (rewrite as a literal)
  --> src/mdtest_snippet.py:54:1
   |
54 | int()
   | ^^^^^
help: Replace with integer literal
   |
53 | # snapshot: unnecessary-literal-constructor
   - int()
54 + 0
55 | # snapshot: unnecessary-literal-constructor
   |


error[UP018]: Unnecessary `int` call (rewrite as a literal)
  --> src/mdtest_snippet.py:56:1
   |
56 | int(1)
   | ^^^^^^
help: Replace with integer literal
   |
55 | # snapshot: unnecessary-literal-constructor
   - int(1)
56 + 1
57 | # snapshot: unnecessary-literal-constructor
   |


error[UP018]: Unnecessary `float` call (rewrite as a literal)
  --> src/mdtest_snippet.py:58:1
   |
58 | float()
   | ^^^^^^^
help: Replace with float literal
   |
57 | # snapshot: unnecessary-literal-constructor
   - float()
58 + 0.0
59 | # snapshot: unnecessary-literal-constructor
   |


error[UP018]: Unnecessary `float` call (rewrite as a literal)
  --> src/mdtest_snippet.py:60:1
   |
60 | float(1.0)
   | ^^^^^^^^^^
help: Replace with float literal
   |
59 | # snapshot: unnecessary-literal-constructor
   - float(1.0)
60 + 1.0
61 | # snapshot: unnecessary-literal-constructor
   |
```

Boolean constructors retain the corresponding boolean value.

```py
# snapshot: unnecessary-literal-constructor
bool()
# snapshot: unnecessary-literal-constructor
bool(True)
# snapshot: unnecessary-literal-constructor
bool(False)
```

```snapshot
error[UP018]: Unnecessary `bool` call (rewrite as a literal)
  --> src/mdtest_snippet.py:62:1
   |
62 | bool()
   | ^^^^^^
help: Replace with boolean literal
   |
61 | # snapshot: unnecessary-literal-constructor
   - bool()
62 + False
63 | # snapshot: unnecessary-literal-constructor
   |


error[UP018]: Unnecessary `bool` call (rewrite as a literal)
  --> src/mdtest_snippet.py:64:1
   |
64 | bool(True)
   | ^^^^^^^^^^
help: Replace with boolean literal
   |
63 | # snapshot: unnecessary-literal-constructor
   - bool(True)
64 + True
65 | # snapshot: unnecessary-literal-constructor
   |


error[UP018]: Unnecessary `bool` call (rewrite as a literal)
  --> src/mdtest_snippet.py:66:1
   |
66 | bool(False)
   | ^^^^^^^^^^^
help: Replace with boolean literal
   |
65 | # snapshot: unnecessary-literal-constructor
   - bool(False)
66 + False
67 | # snapshot: unnecessary-literal-constructor
   |
```

Integer literals used as attribute receivers remain parenthesized.

```py
# snapshot: unnecessary-literal-constructor
int(1).denominator
```

```snapshot
error[UP018]: Unnecessary `int` call (rewrite as a literal)
  --> src/mdtest_snippet.py:68:1
   |
68 | int(1).denominator
   | ^^^^^^
help: Replace with integer literal
   |
67 | # snapshot: unnecessary-literal-constructor
   - int(1).denominator
68 + (1).denominator
69 | # snapshot: unnecessary-literal-constructor
   |
```

Unary signs are preserved in numeric literals.

```py
# snapshot: unnecessary-literal-constructor
int(+1)
# snapshot: unnecessary-literal-constructor
int(-1)
# snapshot: unnecessary-literal-constructor
float(+1.0)
# snapshot: unnecessary-literal-constructor
float(-1.0)
```

```snapshot
error[UP018]: Unnecessary `int` call (rewrite as a literal)
  --> src/mdtest_snippet.py:70:1
   |
70 | int(+1)
   | ^^^^^^^
help: Replace with integer literal
   |
69 | # snapshot: unnecessary-literal-constructor
   - int(+1)
70 + +1
71 | # snapshot: unnecessary-literal-constructor
   |


error[UP018]: Unnecessary `int` call (rewrite as a literal)
  --> src/mdtest_snippet.py:72:1
   |
72 | int(-1)
   | ^^^^^^^
help: Replace with integer literal
   |
71 | # snapshot: unnecessary-literal-constructor
   - int(-1)
72 + -1
73 | # snapshot: unnecessary-literal-constructor
   |


error[UP018]: Unnecessary `float` call (rewrite as a literal)
  --> src/mdtest_snippet.py:74:1
   |
74 | float(+1.0)
   | ^^^^^^^^^^^
help: Replace with float literal
   |
73 | # snapshot: unnecessary-literal-constructor
   - float(+1.0)
74 + +1.0
75 | # snapshot: unnecessary-literal-constructor
   |


error[UP018]: Unnecessary `float` call (rewrite as a literal)
  --> src/mdtest_snippet.py:76:1
   |
76 | float(-1.0)
   | ^^^^^^^^^^^
help: Replace with float literal
   |
75 | # snapshot: unnecessary-literal-constructor
   - float(-1.0)
76 + -1.0
77 | # snapshot: unnecessary-literal-constructor
   |
```

A unary operand may need parentheses in its surrounding expression
([#15859](https://github.com/astral-sh/ruff/issues/15859)).

```py
# snapshot: unnecessary-literal-constructor
int(-1) ** 0  # (-1) ** 0
# snapshot: unnecessary-literal-constructor
2 ** int(-1)  # 2 ** -1
```

```snapshot
error[UP018]: Unnecessary `int` call (rewrite as a literal)
  --> src/mdtest_snippet.py:78:1
   |
78 | int(-1) ** 0  # (-1) ** 0
   | ^^^^^^^
help: Replace with integer literal
   |
77 | # snapshot: unnecessary-literal-constructor
   - int(-1) ** 0  # (-1) ** 0
78 + (-1) ** 0  # (-1) ** 0
79 | # snapshot: unnecessary-literal-constructor
   |


error[UP018]: Unnecessary `int` call (rewrite as a literal)
  --> src/mdtest_snippet.py:80:6
   |
80 | 2 ** int(-1)  # 2 ** -1
   |      ^^^^^^^
help: Replace with integer literal
   |
79 | # snapshot: unnecessary-literal-constructor
   - 2 ** int(-1)  # 2 ** -1
80 + 2 ** (-1)  # 2 ** -1
81 | # snapshot: unnecessary-literal-constructor
   |
```

Subscript positions retain the grouping around the unary literal.

```py
# snapshot: unnecessary-literal-constructor
int(-1)[0]  # (-1)[0]
# snapshot: unnecessary-literal-constructor
2[int(-1)]  # 2[-1]
```

```snapshot
error[UP018]: Unnecessary `int` call (rewrite as a literal)
  --> src/mdtest_snippet.py:82:1
   |
82 | int(-1)[0]  # (-1)[0]
   | ^^^^^^^
help: Replace with integer literal
   |
81 | # snapshot: unnecessary-literal-constructor
   - int(-1)[0]  # (-1)[0]
82 + (-1)[0]  # (-1)[0]
83 | # snapshot: unnecessary-literal-constructor
   |


error[UP018]: Unnecessary `int` call (rewrite as a literal)
  --> src/mdtest_snippet.py:84:3
   |
84 | 2[int(-1)]  # 2[-1]
   |   ^^^^^^^
help: Replace with integer literal
   |
83 | # snapshot: unnecessary-literal-constructor
   - 2[int(-1)]  # 2[-1]
84 + 2[(-1)]  # 2[-1]
85 | # snapshot: unnecessary-literal-constructor
   |
```

The grouping is also retained for a call receiver or argument.

```py
# snapshot: unnecessary-literal-constructor
int(-1)(0)  # (-1)(0)
# snapshot: unnecessary-literal-constructor
2(int(-1))  # 2(-1)
```

```snapshot
error[UP018]: Unnecessary `int` call (rewrite as a literal)
  --> src/mdtest_snippet.py:86:1
   |
86 | int(-1)(0)  # (-1)(0)
   | ^^^^^^^
help: Replace with integer literal
   |
85 | # snapshot: unnecessary-literal-constructor
   - int(-1)(0)  # (-1)(0)
86 + (-1)(0)  # (-1)(0)
87 | # snapshot: unnecessary-literal-constructor
   |


error[UP018]: Unnecessary `int` call (rewrite as a literal)
  --> src/mdtest_snippet.py:88:3
   |
88 | 2(int(-1))  # 2(-1)
   |   ^^^^^^^
help: Replace with integer literal
   |
87 | # snapshot: unnecessary-literal-constructor
   - 2(int(-1))  # 2(-1)
88 + 2((-1))  # 2(-1)
89 | # snapshot: unnecessary-literal-constructor
   |
```

Attribute access and `await` preserve the required unary grouping.

```py
# snapshot: unnecessary-literal-constructor
float(-1.0).foo  # (-1.0).foo

# snapshot: unnecessary-literal-constructor
await int(-1)  # await (-1)
```

```snapshot
error[UP018]: Unnecessary `float` call (rewrite as a literal)
  --> src/mdtest_snippet.py:90:1
   |
90 | float(-1.0).foo  # (-1.0).foo
   | ^^^^^^^^^^^
help: Replace with float literal
   |
89 | # snapshot: unnecessary-literal-constructor
   - float(-1.0).foo  # (-1.0).foo
90 + (-1.0).foo  # (-1.0).foo
91 |
   |


error[UP018]: Unnecessary `int` call (rewrite as a literal)
  --> src/mdtest_snippet.py:93:7
   |
93 | await int(-1)  # await (-1)
   |       ^^^^^^^
help: Replace with integer literal
   |
92 | # snapshot: unnecessary-literal-constructor
   - await int(-1)  # await (-1)
93 + await (-1)  # await (-1)
94 | # snapshot: unnecessary-literal-constructor
   |
```

Positive signs follow the same precedence rules.

```py
# snapshot: unnecessary-literal-constructor
int(+1) ** 0
# snapshot: unnecessary-literal-constructor
float(+1.0)()
```

```snapshot
error[UP018]: Unnecessary `int` call (rewrite as a literal)
  --> src/mdtest_snippet.py:95:1
   |
95 | int(+1) ** 0
   | ^^^^^^^
help: Replace with integer literal
   |
94 | # snapshot: unnecessary-literal-constructor
   - int(+1) ** 0
95 + (+1) ** 0
96 | # snapshot: unnecessary-literal-constructor
   |


error[UP018]: Unnecessary `float` call (rewrite as a literal)
  --> src/mdtest_snippet.py:97:1
   |
97 | float(+1.0)()
   | ^^^^^^^^^^^
help: Replace with float literal
   |
96 | # snapshot: unnecessary-literal-constructor
   - float(+1.0)()
97 + (+1.0)()
98 |
   |
```

Removing a comment inside a multiline constructor makes the fix unsafe.

<!-- fmt:off -->

```py


# snapshot: unnecessary-literal-constructor
str(
    '''Lorem
    ipsum'''  # Comment
).foo
```

```snapshot
error[UP018]: Unnecessary `str` call (rewrite as a literal)
   --> src/mdtest_snippet.py:101:1
    |
101 | / str(
102 | |     '''Lorem
103 | |     ipsum'''  # Comment
104 | | ).foo
    | |_^
help: Replace with string literal
    |
100 | # snapshot: unnecessary-literal-constructor
    - str(
    -     '''Lorem
    -     ipsum'''  # Comment
    - ).foo
101 + '''Lorem
102 +     ipsum'''.foo
103 |
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A replacement next to `and` receives required spacing
([#17606](https://github.com/astral-sh/ruff/issues/17606)).

<!-- fmt:off -->

```py

# snapshot: unnecessary-literal-constructor
bool(True)and None
# snapshot: unnecessary-literal-constructor
int(1)and None
# snapshot: unnecessary-literal-constructor
float(1.)and None
# snapshot: unnecessary-literal-constructor
bool(True)and()
```

```snapshot
error[UP018]: Unnecessary `bool` call (rewrite as a literal)
   --> src/mdtest_snippet.py:107:1
    |
107 | bool(True)and None
    | ^^^^^^^^^^
help: Replace with boolean literal
    |
106 | # snapshot: unnecessary-literal-constructor
    - bool(True)and None
107 + True and None
108 | # snapshot: unnecessary-literal-constructor
    |


error[UP018]: Unnecessary `int` call (rewrite as a literal)
   --> src/mdtest_snippet.py:109:1
    |
109 | int(1)and None
    | ^^^^^^
help: Replace with integer literal
    |
108 | # snapshot: unnecessary-literal-constructor
    - int(1)and None
109 + 1 and None
110 | # snapshot: unnecessary-literal-constructor
    |


error[UP018]: Unnecessary `float` call (rewrite as a literal)
   --> src/mdtest_snippet.py:111:1
    |
111 | float(1.)and None
    | ^^^^^^^^^
help: Replace with float literal
    |
110 | # snapshot: unnecessary-literal-constructor
    - float(1.)and None
111 + 1. and None
112 | # snapshot: unnecessary-literal-constructor
    |


error[UP018]: Unnecessary `bool` call (rewrite as a literal)
   --> src/mdtest_snippet.py:113:1
    |
113 | bool(True)and()
    | ^^^^^^^^^^
help: Replace with boolean literal
    |
112 | # snapshot: unnecessary-literal-constructor
    - bool(True)and()
113 + True and()
114 | str(t"hey")
    |
```

<!-- fmt:on -->

Template strings are not treated as native literals.

```py
str(t"hey")
```

Implicitly concatenated strings are preserved, including as attribute receivers.

<!-- fmt:off -->

```py

# snapshot: unnecessary-literal-constructor
str("A" "B")
# snapshot: unnecessary-literal-constructor
str("A" "B").lower()
```

```snapshot
error[UP018]: Unnecessary `str` call (rewrite as a literal)
   --> src/mdtest_snippet.py:117:1
    |
117 | str("A" "B")
    | ^^^^^^^^^^^^
help: Replace with string literal
    |
116 | # snapshot: unnecessary-literal-constructor
    - str("A" "B")
117 + "A" "B"
118 | # snapshot: unnecessary-literal-constructor
    |


error[UP018]: Unnecessary `str` call (rewrite as a literal)
   --> src/mdtest_snippet.py:119:1
    |
119 | str("A" "B").lower()
    | ^^^^^^^^^^^^
help: Replace with string literal
    |
118 | # snapshot: unnecessary-literal-constructor
    - str("A" "B").lower()
119 + "A" "B".lower()
120 | # snapshot: unnecessary-literal-constructor
    |
```

<!-- fmt:on -->

Multiline concatenation is parenthesized; a supported keyword argument can be unwrapped too.

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-constructor
str(
    "A"
    "B"
)
# snapshot: unnecessary-literal-constructor
str(object="!")
```

```snapshot
error[UP018]: Unnecessary `str` call (rewrite as a literal)
   --> src/mdtest_snippet.py:121:1
    |
121 | / str(
122 | |     "A"
123 | |     "B"
124 | | )
    | |_^
help: Replace with string literal
    |
120 | # snapshot: unnecessary-literal-constructor
    - str(
    -     "A"
    -     "B"
    - )
121 + ("A"
122 +     "B")
123 | # snapshot: unnecessary-literal-constructor
    |


error[UP018]: Unnecessary `str` call (rewrite as a literal)
   --> src/mdtest_snippet.py:126:1
    |
126 | str(object="!")
    | ^^^^^^^^^^^^^^^
help: Replace with string literal
    |
125 | # snapshot: unnecessary-literal-constructor
    - str(object="!")
126 + "!"
127 | # snapshot: unnecessary-literal-constructor
    |
```

<!-- fmt:on -->

Complex-number constructors become the corresponding complex literal.

```py
# snapshot: unnecessary-literal-constructor
complex(1j)
# snapshot: unnecessary-literal-constructor
complex(real=1j)
# snapshot: unnecessary-literal-constructor
complex()
# error: 1 [unnecessary-literal-constructor] "Unnecessary `complex` call (rewrite as a literal)"
complex(0j)
# error: 1 [unnecessary-literal-constructor] "Unnecessary `complex` call (rewrite as a literal)"
complex(real=0j)
```

```snapshot
error[UP018]: Unnecessary `complex` call (rewrite as a literal)
   --> src/mdtest_snippet.py:128:1
    |
128 | complex(1j)
    | ^^^^^^^^^^^
help: Replace with complex literal
    |
127 | # snapshot: unnecessary-literal-constructor
    - complex(1j)
128 + 1j
129 | # snapshot: unnecessary-literal-constructor
    |


error[UP018]: Unnecessary `complex` call (rewrite as a literal)
   --> src/mdtest_snippet.py:130:1
    |
130 | complex(real=1j)
    | ^^^^^^^^^^^^^^^^
help: Replace with complex literal
    |
129 | # snapshot: unnecessary-literal-constructor
    - complex(real=1j)
130 + 1j
131 | # snapshot: unnecessary-literal-constructor
    |


error[UP018]: Unnecessary `complex` call (rewrite as a literal)
   --> src/mdtest_snippet.py:132:1
    |
132 | complex()
    | ^^^^^^^^^
help: Replace with complex literal
    |
131 | # snapshot: unnecessary-literal-constructor
    - complex()
132 + 0j
133 | # error: 1 [unnecessary-literal-constructor] "Unnecessary `complex` call (rewrite as a literal)"
    |
```

An attribute receiver preserves its surrounding parentheses when present.

```py
# snapshot: unnecessary-literal-constructor
(complex(0j)).real
# snapshot: unnecessary-literal-constructor
complex(1j).real
# error: 1 [unnecessary-literal-constructor] "Unnecessary `complex` call (rewrite as a literal)"
complex(real=1j).real
```

```snapshot
error[UP018]: Unnecessary `complex` call (rewrite as a literal)
   --> src/mdtest_snippet.py:138:2
    |
138 | (complex(0j)).real
    |  ^^^^^^^^^^^
help: Replace with complex literal
    |
137 | # snapshot: unnecessary-literal-constructor
    - (complex(0j)).real
138 + (0j).real
139 | # snapshot: unnecessary-literal-constructor
    |


error[UP018]: Unnecessary `complex` call (rewrite as a literal)
   --> src/mdtest_snippet.py:140:1
    |
140 | complex(1j).real
    | ^^^^^^^^^^^
help: Replace with complex literal
    |
139 | # snapshot: unnecessary-literal-constructor
    - complex(1j).real
140 + 1j.real
141 | # error: 1 [unnecessary-literal-constructor] "Unnecessary `complex` call (rewrite as a literal)"
    |
```

## LF line breaks in unary literals

For a signed literal split across LF lines, rewriting the constructor keeps parentheses around the preserved line break.

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-constructor
int(-
    1)

# snapshot: unnecessary-literal-constructor
int(+
    1)

```

```snapshot
error[UP018]: Unnecessary `int` call (rewrite as a literal)
 --> src/mdtest_snippet.py:2:1
  |
2 | / int(-
3 | |     1)
  | |______^
help: Replace with integer literal
  |
1 | # snapshot: unnecessary-literal-constructor
  - int(-
2 + (-
3 |     1)
  |


error[UP018]: Unnecessary `int` call (rewrite as a literal)
 --> src/mdtest_snippet.py:6:1
  |
6 | / int(+
7 | |     1)
  | |______^
help: Replace with integer literal
  |
5 | # snapshot: unnecessary-literal-constructor
  - int(+
6 + (+
7 |     1)
  |
```

<!-- fmt:on -->
