# `split-static-string` (`SIM905`)

```toml
target-version = "py315"
lint.select = ["SIM905"]
```

## Splitting static strings

A split of a static string can be evaluated ahead of time and written as a list literal.

```py
sep = ","
no_sep = None
```

Literal separators, `None`, positional arguments, and keyword arguments are evaluated when their values are known.

```py
# snapshot: split-static-string
"a,b,c,d".split(",")
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
 --> src/mdtest_snippet.py:4:1
  |
4 | "a,b,c,d".split(",")
  | ^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
  |
3 | # snapshot: split-static-string
  - "a,b,c,d".split(",")
4 + ["a", "b", "c", "d"]
5 | # snapshot: split-static-string
  |
```

```py
# snapshot: split-static-string
"a,b,c,d".split(None)
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
 --> src/mdtest_snippet.py:6:1
  |
6 | "a,b,c,d".split(None)
  | ^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
  |
5 | # snapshot: split-static-string
  - "a,b,c,d".split(None)
6 + ["a,b,c,d"]
7 | # snapshot: split-static-string
  |
```

```py
# snapshot: split-static-string
"a,b,c,d".split(",", 1)
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
 --> src/mdtest_snippet.py:8:1
  |
8 | "a,b,c,d".split(",", 1)
  | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
  |
7 | # snapshot: split-static-string
  - "a,b,c,d".split(",", 1)
8 + ["a", "b,c,d"]
9 | # snapshot: split-static-string
  |
```

```py
# snapshot: split-static-string
"a,b,c,d".split(None, 1)
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:10:1
   |
10 | "a,b,c,d".split(None, 1)
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
9  | # snapshot: split-static-string
   - "a,b,c,d".split(None, 1)
10 + ["a,b,c,d"]
11 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
"a,b,c,d".split(sep=",")
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:12:1
   |
12 | "a,b,c,d".split(sep=",")
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
11 | # snapshot: split-static-string
   - "a,b,c,d".split(sep=",")
12 + ["a", "b", "c", "d"]
13 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
"a,b,c,d".split(sep=None)
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:14:1
   |
14 | "a,b,c,d".split(sep=None)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
13 | # snapshot: split-static-string
   - "a,b,c,d".split(sep=None)
14 + ["a,b,c,d"]
15 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
"a,b,c,d".split(sep=",", maxsplit=1)
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:16:1
   |
16 | "a,b,c,d".split(sep=",", maxsplit=1)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
15 | # snapshot: split-static-string
   - "a,b,c,d".split(sep=",", maxsplit=1)
16 + ["a", "b,c,d"]
17 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
"a,b,c,d".split(sep=None, maxsplit=1)
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:18:1
   |
18 | "a,b,c,d".split(sep=None, maxsplit=1)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
17 | # snapshot: split-static-string
   - "a,b,c,d".split(sep=None, maxsplit=1)
18 + ["a,b,c,d"]
19 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
"a,b,c,d".split(maxsplit=1, sep=",")
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:20:1
   |
20 | "a,b,c,d".split(maxsplit=1, sep=",")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
19 | # snapshot: split-static-string
   - "a,b,c,d".split(maxsplit=1, sep=",")
20 + ["a", "b,c,d"]
21 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
"a,b,c,d".split(maxsplit=1, sep=None)
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:22:1
   |
22 | "a,b,c,d".split(maxsplit=1, sep=None)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
21 | # snapshot: split-static-string
   - "a,b,c,d".split(maxsplit=1, sep=None)
22 + ["a,b,c,d"]
23 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
"a,b,c,d".split(",", maxsplit=1)
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:24:1
   |
24 | "a,b,c,d".split(",", maxsplit=1)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
23 | # snapshot: split-static-string
   - "a,b,c,d".split(",", maxsplit=1)
24 + ["a", "b,c,d"]
25 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
"a,b,c,d".split(None, maxsplit=1)
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:26:1
   |
26 | "a,b,c,d".split(None, maxsplit=1)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
25 | # snapshot: split-static-string
   - "a,b,c,d".split(None, maxsplit=1)
26 + ["a,b,c,d"]
27 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
"a,b,c,d".split(maxsplit=1)
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:28:1
   |
28 | "a,b,c,d".split(maxsplit=1)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
27 | # snapshot: split-static-string
   - "a,b,c,d".split(maxsplit=1)
28 + ["a,b,c,d"]
29 | "a,b,c,d".split(maxsplit=1.0)
   |
```

```py
"a,b,c,d".split(maxsplit=1.0)
# error: 1 [split-static-string] "Consider using a list literal instead of `str.split`"
"a,b,c,d".split(maxsplit=1)
# snapshot: split-static-string
"a,b,c,d".split(maxsplit=0)
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:33:1
   |
33 | "a,b,c,d".split(maxsplit=0)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
32 | # snapshot: split-static-string
   - "a,b,c,d".split(maxsplit=0)
33 + ["a,b,c,d"]
34 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
"VERB AUX PRON ADP DET".split(" ")
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:35:1
   |
35 | "VERB AUX PRON ADP DET".split(" ")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
34 | # snapshot: split-static-string
   - "VERB AUX PRON ADP DET".split(" ")
35 + ["VERB", "AUX", "PRON", "ADP", "DET"]
36 | # snapshot: split-static-string
   |
```

<!-- fmt:off -->

```py
# snapshot: split-static-string
'   1   2   3   '.split()
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:37:1
   |
37 | '   1   2   3   '.split()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
36 | # snapshot: split-static-string
   - '   1   2   3   '.split()
37 + ['1', '2', '3']
38 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
'1<>2<>3<4'.split('<>')
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:39:1
   |
39 | '1<>2<>3<4'.split('<>')
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
38 | # snapshot: split-static-string
   - '1<>2<>3<4'.split('<>')
39 + ['1', '2', '3<4']
40 | # snapshot: split-static-string
   |
```

<!-- fmt:on -->

Whitespace, empty strings, and negative split limits retain the result of Python’s string methods.

```py
# snapshot: split-static-string
" a*a a*a a ".split("*", -1)  # [" a", "a a", "a a "]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:41:1
   |
41 | " a*a a*a a ".split("*", -1)  # [" a", "a a", "a a "]
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
40 | # snapshot: split-static-string
   - " a*a a*a a ".split("*", -1)  # [" a", "a a", "a a "]
41 + [" a", "a a", "a a "]  # [" a", "a a", "a a "]
42 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
"".split()  # []
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:43:1
   |
43 | "".split()  # []
   | ^^^^^^^^^^
help: Replace with list literal
   |
42 | # snapshot: split-static-string
   - "".split()  # []
43 + []  # []
44 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
"""
""".split()  # []
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:45:1
   |
45 | / """
46 | | """.split()  # []
   | |___________^
help: Replace with list literal
   |
44 | # snapshot: split-static-string
   - """
   - """.split()  # []
45 + []  # []
46 | # snapshot: split-static-string
   |
```

<!-- fmt:off -->

```py
# snapshot: split-static-string
"/abc/".split() # ["/abc/"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:48:1
   |
48 | "/abc/".split() # ["/abc/"]
   | ^^^^^^^^^^^^^^^
help: Replace with list literal
   |
47 | # snapshot: split-static-string
   - "/abc/".split() # ["/abc/"]
48 + ["/abc/"] # ["/abc/"]
49 | # snapshot: split-static-string
   |
```

Comments inside a multiline call make removing the call unsafe.

```py
# snapshot: split-static-string
("a,b,c"
# comment
.split()
)  # ["a,b,c"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:50:2
   |
50 |   ("a,b,c"
   |  __^
51 | | # comment
52 | | .split()
   | |________^
help: Replace with list literal
   |
49 | # snapshot: split-static-string
   - ("a,b,c"
   - # comment
   - .split()
50 + (["a,b,c"]
51 | )  # ["a,b,c"]
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: split-static-string
("a,b,c"
# comment1
.split(",")
) # ["a", "b", "c"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:55:2
   |
55 |   ("a,b,c"
   |  __^
56 | | # comment1
57 | | .split(",")
   | |___________^
help: Replace with list literal
   |
54 | # snapshot: split-static-string
   - ("a,b,c"
   - # comment1
   - .split(",")
55 + (["a", "b", "c"]
56 | ) # ["a", "b", "c"]
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: split-static-string
("a,"
# comment
"b,"
"c"
.split(",")
) # ["a", "b", "c"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:60:2
   |
60 |   ("a,"
   |  __^
61 | | # comment
62 | | "b,"
63 | | "c"
64 | | .split(",")
   | |___________^
help: Replace with list literal
   |
59 | # snapshot: split-static-string
   - ("a,"
   - # comment
   - "b,"
   - "c"
   - .split(",")
60 + (["a", "b", "c"]
61 | ) # ["a", "b", "c"]
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

String prefixes and implicit concatenation retain their escaping and quote behavior.

<!-- fmt:off -->

```py
# snapshot: split-static-string
u"a b".split()  # [u"a", u"b"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:67:1
   |
67 | u"a b".split()  # [u"a", u"b"]
   | ^^^^^^^^^^^^^^
help: Replace with list literal
   |
66 | # snapshot: split-static-string
   - u"a b".split()  # [u"a", u"b"]
67 + [u"a", u"b"]  # [u"a", u"b"]
68 | # snapshot: split-static-string
   |
```

<!-- fmt:on -->

```py
# snapshot: split-static-string
r"a \n b".split()  # [r"a", r"\n", r"b"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:69:1
   |
69 | r"a \n b".split()  # [r"a", r"\n", r"b"]
   | ^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
68 | # snapshot: split-static-string
   - r"a \n b".split()  # [r"a", r"\n", r"b"]
69 + [r"a", r"\n", r"b"]  # [r"a", r"\n", r"b"]
70 | # snapshot: split-static-string
   |
```

<!-- fmt:off -->

```py
# snapshot: split-static-string
("a " "b").split()  # ["a", "b"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:71:1
   |
71 | ("a " "b").split()  # ["a", "b"]
   | ^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
70 | # snapshot: split-static-string
   - ("a " "b").split()  # ["a", "b"]
71 + ["a", "b"]  # ["a", "b"]
72 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
"a " "b".split()  # ["a", "b"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:73:1
   |
73 | "a " "b".split()  # ["a", "b"]
   | ^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
72 | # snapshot: split-static-string
   - "a " "b".split()  # ["a", "b"]
73 + ["a", "b"]  # ["a", "b"]
74 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
u"a " "b".split()  # [u"a", u"b"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:75:1
   |
75 | u"a " "b".split()  # [u"a", u"b"]
   | ^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
74 | # snapshot: split-static-string
   - u"a " "b".split()  # [u"a", u"b"]
75 + [u"a", u"b"]  # [u"a", u"b"]
76 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
"a " u"b".split()  # ["a", "b"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:77:1
   |
77 | "a " u"b".split()  # ["a", "b"]
   | ^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
76 | # snapshot: split-static-string
   - "a " u"b".split()  # ["a", "b"]
77 + ["a", "b"]  # ["a", "b"]
78 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
u"a " r"\n".split()  # [u"a", u"\\n"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:79:1
   |
79 | u"a " r"\n".split()  # [u"a", u"\\n"]
   | ^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
78 | # snapshot: split-static-string
   - u"a " r"\n".split()  # [u"a", u"\\n"]
79 + [u"a", u"\\n"]  # [u"a", u"\\n"]
80 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
r"\n " u"\n".split()  # [r"\n"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:81:1
   |
81 | r"\n " u"\n".split()  # [r"\n"]
   | ^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
80 | # snapshot: split-static-string
   - r"\n " u"\n".split()  # [r"\n"]
81 + [r"\n"]  # [r"\n"]
82 | # snapshot: split-static-string
   |
```

<!-- fmt:on -->

```py
# snapshot: split-static-string
r"\n " "\n".split()  # [r"\n"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:83:1
   |
83 | r"\n " "\n".split()  # [r"\n"]
   | ^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
82 | # snapshot: split-static-string
   - r"\n " "\n".split()  # [r"\n"]
83 + [r"\n"]  # [r"\n"]
84 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
"a " r"\n".split()  # ["a", "\\n"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:85:1
   |
85 | "a " r"\n".split()  # ["a", "\\n"]
   | ^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
84 | # snapshot: split-static-string
   - "a " r"\n".split()  # ["a", "\\n"]
85 + ["a", "\\n"]  # ["a", "\\n"]
86 | # snapshot: split-static-string
   |
```

<!-- fmt:off -->

```py
# snapshot: split-static-string
"a,b,c".split(',', maxsplit=0) # ["a,b,c"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:87:1
   |
87 | "a,b,c".split(',', maxsplit=0) # ["a,b,c"]
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
86 | # snapshot: split-static-string
   - "a,b,c".split(',', maxsplit=0) # ["a,b,c"]
87 + ["a,b,c"] # ["a,b,c"]
88 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
"a,b,c".split(',', maxsplit=-1)  # ["a", "b", "c"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:89:1
   |
89 | "a,b,c".split(',', maxsplit=-1)  # ["a", "b", "c"]
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
88 | # snapshot: split-static-string
   - "a,b,c".split(',', maxsplit=-1)  # ["a", "b", "c"]
89 + ["a", "b", "c"]  # ["a", "b", "c"]
90 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
"a,b,c".split(',', maxsplit=-2)  # ["a", "b", "c"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:91:1
   |
91 | "a,b,c".split(',', maxsplit=-2)  # ["a", "b", "c"]
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
90 | # snapshot: split-static-string
   - "a,b,c".split(',', maxsplit=-2)  # ["a", "b", "c"]
91 + ["a", "b", "c"]  # ["a", "b", "c"]
92 | # snapshot: split-static-string
   |
```

```py
# snapshot: split-static-string
"a,b,c".split(',', maxsplit=-0)  # ["a,b,c"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:93:1
   |
93 | "a,b,c".split(',', maxsplit=-0)  # ["a,b,c"]
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
   |
92 | # snapshot: split-static-string
   - "a,b,c".split(',', maxsplit=-0)  # ["a,b,c"]
93 + ["a,b,c"]  # ["a,b,c"]
94 | "a,b,c,d".split(maxsplit="hello")
   |
```

<!-- fmt:on -->

Invalid limits, arguments passed through names, f-strings, bytes, and `splitlines` are not evaluated.

```py
"a,b,c,d".split(maxsplit="hello")
"a,b,c,d".split(maxsplit=-"hello")

"a,b,c,d".split(sep)
"a,b,c,d".split(no_sep)

world = "world"
_ = f"{world}_hello_world".split("_")

hello = "hello_world"
_ = f"{hello}_world".split("_")

b"TesT.WwW.ExamplE.CoM".split(b".")

"hello\nworld".splitlines()
"hello\nworld".splitlines(keepends=True)
"hello\nworld".splitlines(keepends=False)
```

`rsplit` splits from the right when a limit is supplied ([#18042](https://github.com/astral-sh/ruff/issues/18042)).

```py
# snapshot: split-static-string
print("a,b".rsplit(","))
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.rsplit`
   --> src/mdtest_snippet.py:112:7
    |
112 | print("a,b".rsplit(","))
    |       ^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
111 | # snapshot: split-static-string
    - print("a,b".rsplit(","))
112 + print(["a", "b"])
113 | # snapshot: split-static-string
    |
```

```py
# snapshot: split-static-string
print("a,b,c".rsplit(",", 1))
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.rsplit`
   --> src/mdtest_snippet.py:114:7
    |
114 | print("a,b,c".rsplit(",", 1))
    |       ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
113 | # snapshot: split-static-string
    - print("a,b,c".rsplit(",", 1))
114 + print(["a,b", "c"])
115 | # snapshot: split-static-string
    |
```

With `maxsplit=0`, whitespace handling differs between `split` and `rsplit` ([#18069](https://github.com/astral-sh/ruff/issues/18069)).

```py
# snapshot: split-static-string
print("".split(maxsplit=0))
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
   --> src/mdtest_snippet.py:116:7
    |
116 | print("".split(maxsplit=0))
    |       ^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
115 | # snapshot: split-static-string
    - print("".split(maxsplit=0))
116 + print([])
117 | # snapshot: split-static-string
    |
```

```py
# snapshot: split-static-string
print("".split(sep=None, maxsplit=0))
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
   --> src/mdtest_snippet.py:118:7
    |
118 | print("".split(sep=None, maxsplit=0))
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
117 | # snapshot: split-static-string
    - print("".split(sep=None, maxsplit=0))
118 + print([])
119 | # snapshot: split-static-string
    |
```

```py
# snapshot: split-static-string
print(" ".split(maxsplit=0))
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
   --> src/mdtest_snippet.py:120:7
    |
120 | print(" ".split(maxsplit=0))
    |       ^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
119 | # snapshot: split-static-string
    - print(" ".split(maxsplit=0))
120 + print([])
121 | # snapshot: split-static-string
    |
```

```py
# snapshot: split-static-string
print(" ".split(sep=None, maxsplit=0))
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
   --> src/mdtest_snippet.py:122:7
    |
122 | print(" ".split(sep=None, maxsplit=0))
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
121 | # snapshot: split-static-string
    - print(" ".split(sep=None, maxsplit=0))
122 + print([])
123 | # snapshot: split-static-string
    |
```

```py
# snapshot: split-static-string
print(" x ".split(maxsplit=0))
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
   --> src/mdtest_snippet.py:124:7
    |
124 | print(" x ".split(maxsplit=0))
    |       ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
123 | # snapshot: split-static-string
    - print(" x ".split(maxsplit=0))
124 + print(["x "])
125 | # snapshot: split-static-string
    |
```

```py
# snapshot: split-static-string
print(" x ".split(sep=None, maxsplit=0))
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
   --> src/mdtest_snippet.py:126:7
    |
126 | print(" x ".split(sep=None, maxsplit=0))
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
125 | # snapshot: split-static-string
    - print(" x ".split(sep=None, maxsplit=0))
126 + print(["x "])
127 | # snapshot: split-static-string
    |
```

```py
# snapshot: split-static-string
print("  x  ".split(maxsplit=0))
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
   --> src/mdtest_snippet.py:128:7
    |
128 | print("  x  ".split(maxsplit=0))
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
127 | # snapshot: split-static-string
    - print("  x  ".split(maxsplit=0))
128 + print(["x  "])
129 | # snapshot: split-static-string
    |
```

```py
# snapshot: split-static-string
print("  x  ".split(sep=None, maxsplit=0))
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
   --> src/mdtest_snippet.py:130:7
    |
130 | print("  x  ".split(sep=None, maxsplit=0))
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
129 | # snapshot: split-static-string
    - print("  x  ".split(sep=None, maxsplit=0))
130 + print(["x  "])
131 | # snapshot: split-static-string
    |
```

```py
# snapshot: split-static-string
print("".rsplit(maxsplit=0))
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.rsplit`
   --> src/mdtest_snippet.py:132:7
    |
132 | print("".rsplit(maxsplit=0))
    |       ^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
131 | # snapshot: split-static-string
    - print("".rsplit(maxsplit=0))
132 + print([])
133 | # snapshot: split-static-string
    |
```

```py
# snapshot: split-static-string
print("".rsplit(sep=None, maxsplit=0))
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.rsplit`
   --> src/mdtest_snippet.py:134:7
    |
134 | print("".rsplit(sep=None, maxsplit=0))
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
133 | # snapshot: split-static-string
    - print("".rsplit(sep=None, maxsplit=0))
134 + print([])
135 | # snapshot: split-static-string
    |
```

```py
# snapshot: split-static-string
print(" ".rsplit(maxsplit=0))
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.rsplit`
   --> src/mdtest_snippet.py:136:7
    |
136 | print(" ".rsplit(maxsplit=0))
    |       ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
135 | # snapshot: split-static-string
    - print(" ".rsplit(maxsplit=0))
136 + print([])
137 | # snapshot: split-static-string
    |
```

```py
# snapshot: split-static-string
print(" ".rsplit(sep=None, maxsplit=0))
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.rsplit`
   --> src/mdtest_snippet.py:138:7
    |
138 | print(" ".rsplit(sep=None, maxsplit=0))
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
137 | # snapshot: split-static-string
    - print(" ".rsplit(sep=None, maxsplit=0))
138 + print([])
139 | # snapshot: split-static-string
    |
```

```py
# snapshot: split-static-string
print(" x ".rsplit(maxsplit=0))
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.rsplit`
   --> src/mdtest_snippet.py:140:7
    |
140 | print(" x ".rsplit(maxsplit=0))
    |       ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
139 | # snapshot: split-static-string
    - print(" x ".rsplit(maxsplit=0))
140 + print([" x"])
141 | # error: 7 [split-static-string] "Consider using a list literal instead of `str.rsplit`"
    |
```

```py
# error: 7 [split-static-string] "Consider using a list literal instead of `str.rsplit`"
print(" x ".rsplit(maxsplit=0))
# snapshot: split-static-string
print(" x ".rsplit(sep=None, maxsplit=0))
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.rsplit`
   --> src/mdtest_snippet.py:144:7
    |
144 | print(" x ".rsplit(sep=None, maxsplit=0))
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
143 | # snapshot: split-static-string
    - print(" x ".rsplit(sep=None, maxsplit=0))
144 + print([" x"])
145 | # snapshot: split-static-string
    |
```

```py
# snapshot: split-static-string
print("  x  ".rsplit(maxsplit=0))
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.rsplit`
   --> src/mdtest_snippet.py:146:7
    |
146 | print("  x  ".rsplit(maxsplit=0))
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
145 | # snapshot: split-static-string
    - print("  x  ".rsplit(maxsplit=0))
146 + print(["  x"])
147 | # snapshot: split-static-string
    |
```

```py
# snapshot: split-static-string
print("  x  ".rsplit(sep=None, maxsplit=0))
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.rsplit`
   --> src/mdtest_snippet.py:148:7
    |
148 | print("  x  ".rsplit(sep=None, maxsplit=0))
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
147 | # snapshot: split-static-string
    - print("  x  ".rsplit(sep=None, maxsplit=0))
148 + print(["  x"])
149 | # snapshot: split-static-string
    |
```

Raw strings with embedded quotes preserve valid escaping in each resulting literal.

```py
# snapshot: split-static-string
r"""first
'no need' to escape
"swap" quote style
"use' ugly triple quotes""".split("\n")
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
   --> src/mdtest_snippet.py:150:1
    |
150 | / r"""first
151 | | 'no need' to escape
152 | | "swap" quote style
153 | | "use' ugly triple quotes""".split("\n")
    | |_______________________________________^
help: Replace with list literal
    |
149 | # snapshot: split-static-string
    - r"""first
    - 'no need' to escape
    - "swap" quote style
    - "use' ugly triple quotes""".split("\n")
150 + [r"first", r"'no need' to escape", r'"swap" quote style', r""""use' ugly triple quotes"""]
151 | # snapshot: split-static-string
    |
```

Leading or trailing whitespace does not count toward `maxsplit`.

```py
# snapshot: split-static-string
" a b c d ".split(maxsplit=2)  # ["a", "b", "c d "]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
   --> src/mdtest_snippet.py:155:1
    |
155 | " a b c d ".split(maxsplit=2)  # ["a", "b", "c d "]
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
154 | # snapshot: split-static-string
    - " a b c d ".split(maxsplit=2)  # ["a", "b", "c d "]
155 + ["a", "b", "c d "]  # ["a", "b", "c d "]
156 | # snapshot: split-static-string
    |
```

```py
# snapshot: split-static-string
" a b c d ".rsplit(maxsplit=2)  # [" a b", "c", "d"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.rsplit`
   --> src/mdtest_snippet.py:157:1
    |
157 | " a b c d ".rsplit(maxsplit=2)  # [" a b", "c", "d"]
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
156 | # snapshot: split-static-string
    - " a b c d ".rsplit(maxsplit=2)  # [" a b", "c", "d"]
157 + [" a b", "c", "d"]  # [" a b", "c", "d"]
158 | # snapshot: split-static-string
    |
```

```py
# snapshot: split-static-string
"a  b".split(maxsplit=1)  # ["a", "b"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
   --> src/mdtest_snippet.py:159:1
    |
159 | "a  b".split(maxsplit=1)  # ["a", "b"]
    | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
    |
158 | # snapshot: split-static-string
    - "a  b".split(maxsplit=1)  # ["a", "b"]
159 + ["a", "b"]  # ["a", "b"]
    |
```

## Literal tabs

Tabs are Python whitespace when splitting a constant string. The fix preserves the distinction between literal tabs and other source characters.

<!-- markdownlint-disable MD010 -->

```py
# snapshot: split-static-string
"""
	itemA
	itemB
	itemC
""".split()
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
 --> src/mdtest_snippet.py:2:1
  |
2 | / """
3 | |     itemA
4 | |     itemB
5 | |     itemC
6 | | """.split()
  | |___________^
help: Replace with list literal
  |
1 | # snapshot: split-static-string
  - """
  - 	itemA
  - 	itemB
  - 	itemC
  - """.split()
2 + ["itemA", "itemB", "itemC"]
3 | # snapshot: split-static-string
  |
```

A string containing only spaces and a tab becomes an empty list.

```py
# snapshot: split-static-string
"   	".split()  # []
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
 --> src/mdtest_snippet.py:8:1
  |
8 | "       ".split()  # []
  | ^^^^^^^^^^^^^^^^^
help: Replace with list literal
  |
7 | # snapshot: split-static-string
  - "   	".split()  # []
8 + []  # []
9 | # snapshot: split-static-string
  |
```

An explicitly continued implicit concatenation is split as one string.

<!-- fmt:off -->

```py
# snapshot: split-static-string
"hello "\
	"world".split()
# ["hello", "world"]
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:10:1
   |
10 | / "hello "\
11 | |     "world".split()
   | |___________________^
help: Replace with list literal
   |
9  | # snapshot: split-static-string
   - "hello "\
   - 	"world".split()
10 + ["hello", "world"]
11 | # ["hello", "world"]
   |
```

<!-- fmt:on -->

<!-- markdownlint-enable MD010 -->

## Variable maxsplit

A nonconstant `maxsplit` argument is accepted.

<!-- markdownlint-disable MD010 -->

<!-- fmt:off -->

```py
for n in range(3):
	"a,b,c,d".split(",", maxsplit=n)

```

<!-- fmt:on -->

<!-- markdownlint-enable MD010 -->

## Escaped content and quote preservation

Splitting a static multiline string preserves the value and spelling of embedded quotes, including raw-string backslashes ([#19581](https://github.com/astral-sh/ruff/issues/19581)).

```py
# snapshot: split-static-string
"""
"itemA"
'itemB'
'''itemC'''
"'itemD'"
""".split()
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
 --> src/mdtest_snippet.py:2:1
  |
2 | / """
3 | | "itemA"
4 | | 'itemB'
5 | | '''itemC'''
6 | | "'itemD'"
7 | | """.split()
  | |___________^
help: Replace with list literal
  |
1 | # snapshot: split-static-string
  - """
  - "itemA"
  - 'itemB'
  - '''itemC'''
  - "'itemD'"
  - """.split()
2 + ['"itemA"', "'itemB'", "'''itemC'''", "\"'itemD'\""]
3 | # snapshot: split-static-string
  |
```

```py
# snapshot: split-static-string
r"""simple@example.com
very.common@example.com
FirstName.LastName@EasierReading.org
x@example.com
long.email-address-with-hyphens@and.subdomains.example.com
user.name+tag+sorting@example.com
name/surname@example.com
xample@s.example
" "@example.org
"john..doe"@example.org
mailhost!username@example.org
"very.(),:;<>[]\".VERY.\"very@\\ \"very\".unusual"@strange.example.com
user%example.com@example.org
user-@example.org
I❤️CHOCOLATE@example.com
this\ still\"not\\allowed@example.com
stellyamburrr985@example.com
Abc.123@example.com
user+mailbox/department=shipping@example.com
!#$%&'*+-/=?^_`.{|}~@example.com
"Abc@def"@example.com
"Fred\ Bloggs"@example.com
"Joe.\\Blow"@example.com""".split("\n")
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
  --> src/mdtest_snippet.py:9:1
   |
 9 | / r"""simple@example.com
10 | | very.common@example.com
11 | | FirstName.LastName@EasierReading.org
12 | | x@example.com
13 | | long.email-address-with-hyphens@and.subdomains.example.com
14 | | user.name+tag+sorting@example.com
15 | | name/surname@example.com
16 | | xample@s.example
17 | | " "@example.org
18 | | "john..doe"@example.org
19 | | mailhost!username@example.org
20 | | "very.(),:;<>[]\".VERY.\"very@\\ \"very\".unusual"@strange.example.com
21 | | user%example.com@example.org
22 | | user-@example.org
23 | | I❤️CHOCOLATE@example.com
24 | | this\ still\"not\\allowed@example.com
25 | | stellyamburrr985@example.com
26 | | Abc.123@example.com
27 | | user+mailbox/department=shipping@example.com
28 | | !#$%&'*+-/=?^_`.{|}~@example.com
29 | | "Abc@def"@example.com
30 | | "Fred\ Bloggs"@example.com
31 | | "Joe.\\Blow"@example.com""".split("\n")
   | |_______________________________________^
help: Replace with list literal
  |
8 | # snapshot: split-static-string
  - r"""simple@example.com
  - very.common@example.com
  - FirstName.LastName@EasierReading.org
  - x@example.com
  - long.email-address-with-hyphens@and.subdomains.example.com
  - user.name+tag+sorting@example.com
  - name/surname@example.com
  - xample@s.example
  - " "@example.org
  - "john..doe"@example.org
  - mailhost!username@example.org
  - "very.(),:;<>[]\".VERY.\"very@\\ \"very\".unusual"@strange.example.com
  - user%example.com@example.org
  - user-@example.org
  - I❤️CHOCOLATE@example.com
  - this\ still\"not\\allowed@example.com
  - stellyamburrr985@example.com
  - Abc.123@example.com
  - user+mailbox/department=shipping@example.com
  - !#$%&'*+-/=?^_`.{|}~@example.com
  - "Abc@def"@example.com
  - "Fred\ Bloggs"@example.com
  - "Joe.\\Blow"@example.com""".split("\n")
9 + [r"simple@example.com", r"very.common@example.com", r"FirstName.LastName@EasierReading.org", r"x@example.com", r"long.email-address-with-hyphens@and.subdomains.example.com", r"user.name+tag+sorting@example.com", r"name/surname@example.com", r"xample@s.example", r'" "@example.org', r'"john..doe"@example.org', r"mailhost!username@example.org", r'"very.(),:;<>[]\".VERY.\"very@\\ \"very\".unusual"@strange.example.com', r"user%example.com@example.org", r"user-@example.org", r"I❤️CHOCOLATE@example.com", r'this\ still\"not\\allowed@example.com', r"stellyamburrr985@example.com", r"Abc.123@example.com", r"user+mailbox/department=shipping@example.com", r"!#$%&'*+-/=?^_`.{|}~@example.com", r'"Abc@def"@example.com', r'"Fred\ Bloggs"@example.com', r'"Joe.\\Blow"@example.com']
  |
```

## Escaped whitespace separators

Without an explicit separator, `split()` and `rsplit()` recognize escaped control characters as whitespace. With `maxsplit=0`, they strip whitespace only from the corresponding end ([#19845](https://github.com/astral-sh/ruff/issues/19845)).

```py
# snapshot: split-static-string
print("S\x1cP\x1dL\x1eI\x1fT".split())
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
 --> src/mdtest_snippet.py:2:7
  |
2 | print("S\x1cP\x1dL\x1eI\x1fT".split())
  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
  |
1 | # snapshot: split-static-string
  - print("S\x1cP\x1dL\x1eI\x1fT".split())
2 + print(["S", "P", "L", "I", "T"])
3 | # snapshot: split-static-string
  |
```

```py
# snapshot: split-static-string
print("\x1c\x1d\x1e\x1f>".split(maxsplit=0))
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.split`
 --> src/mdtest_snippet.py:4:7
  |
4 | print("\x1c\x1d\x1e\x1f>".split(maxsplit=0))
  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
  |
3 | # snapshot: split-static-string
  - print("\x1c\x1d\x1e\x1f>".split(maxsplit=0))
4 + print([">"])
5 | # snapshot: split-static-string
  |
```

```py
# snapshot: split-static-string
print("<\x1c\x1d\x1e\x1f".rsplit(maxsplit=0))
```

```snapshot
error[SIM905]: Consider using a list literal instead of `str.rsplit`
 --> src/mdtest_snippet.py:6:7
  |
6 | print("<\x1c\x1d\x1e\x1f".rsplit(maxsplit=0))
  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with list literal
  |
5 | # snapshot: split-static-string
  - print("<\x1c\x1d\x1e\x1f".rsplit(maxsplit=0))
6 + print(["<"])
  |
```
