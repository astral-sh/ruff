# `unnecessary-positional-str-format-indices` (`UP030`)

```toml
target-version = "py315"
lint.select = ["UP030"]
```

## Explicit positional fields

Ruff removes explicit positional indices when the format fields can be numbered implicitly. The fix remains unsafe because formatting behavior can differ.

<!-- fmt:off -->

```py
# snapshot: unnecessary-positional-str-format-indices
"{0}" "{1}" "{2}".format(1, 2, 3)

# snapshot: unnecessary-positional-str-format-indices
"a {3} complicated {1} string with {0} {2}".format(
    "first", "second", "third", "fourth"
)

# snapshot: unnecessary-positional-str-format-indices
'{0}'.format(1)

# snapshot: unnecessary-positional-str-format-indices
'{0:x}'.format(30)

# snapshot: unnecessary-positional-str-format-indices
x = '{0}'.format(1)

# snapshot: unnecessary-positional-str-format-indices
'''{0}\n{1}\n'''.format(1, 2)

# snapshot: unnecessary-positional-str-format-indices
x = "foo {0}" \
    "bar {1}".format(1, 2)

# snapshot: unnecessary-positional-str-format-indices
("{0}").format(1)

# snapshot: unnecessary-positional-str-format-indices
"\N{snowman} {0}".format(1)

# snapshot: unnecessary-positional-str-format-indices
"{0}{1}".format(1, 2)

# snapshot: unnecessary-positional-str-format-indices
"{0}{1}{2}".format(1, 2, 3)

# snapshot: unnecessary-positional-str-format-indices
"{0}}}{1}".format(1, 2)

```

```snapshot
error[UP030]: Use implicit references for positional format fields
 --> src/mdtest_snippet.py:2:1
  |
2 | "{0}" "{1}" "{2}".format(1, 2, 3)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
  |
1 | # snapshot: unnecessary-positional-str-format-indices
  - "{0}" "{1}" "{2}".format(1, 2, 3)
2 + "{}" "{}" "{}".format(1, 2, 3)
3 |
  |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
 --> src/mdtest_snippet.py:5:1
  |
5 | / "a {3} complicated {1} string with {0} {2}".format(
6 | |     "first", "second", "third", "fourth"
7 | | )
  | |_^
help: Remove explicit positional indices
  |
4 | # snapshot: unnecessary-positional-str-format-indices
  - "a {3} complicated {1} string with {0} {2}".format(
  -     "first", "second", "third", "fourth"
5 + "a {} complicated {} string with {} {}".format(
6 +     "fourth", "second", "first", "third"
7 | )
  |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:10:1
   |
10 | '{0}'.format(1)
   | ^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
9  | # snapshot: unnecessary-positional-str-format-indices
   - '{0}'.format(1)
10 + '{}'.format(1)
11 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:13:1
   |
13 | '{0:x}'.format(30)
   | ^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
12 | # snapshot: unnecessary-positional-str-format-indices
   - '{0:x}'.format(30)
13 + '{:x}'.format(30)
14 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:16:5
   |
16 | x = '{0}'.format(1)
   |     ^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
15 | # snapshot: unnecessary-positional-str-format-indices
   - x = '{0}'.format(1)
16 + x = '{}'.format(1)
17 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:19:1
   |
19 | '''{0}\n{1}\n'''.format(1, 2)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
18 | # snapshot: unnecessary-positional-str-format-indices
   - '''{0}\n{1}\n'''.format(1, 2)
19 + '''{}\n{}\n'''.format(1, 2)
20 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:22:5
   |
22 |   x = "foo {0}" \
   |  _____^
23 | |     "bar {1}".format(1, 2)
   | |__________________________^
help: Remove explicit positional indices
   |
21 | # snapshot: unnecessary-positional-str-format-indices
   - x = "foo {0}" \
   -     "bar {1}".format(1, 2)
22 + x = "foo {}" \
23 +     "bar {}".format(1, 2)
24 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:26:1
   |
26 | ("{0}").format(1)
   | ^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
25 | # snapshot: unnecessary-positional-str-format-indices
   - ("{0}").format(1)
26 + ("{}").format(1)
27 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:29:1
   |
29 | "\N{snowman} {0}".format(1)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
28 | # snapshot: unnecessary-positional-str-format-indices
   - "\N{snowman} {0}".format(1)
29 + "\N{snowman} {}".format(1)
30 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:32:1
   |
32 | "{0}{1}".format(1, 2)
   | ^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
31 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}{1}".format(1, 2)
32 + "{}{}".format(1, 2)
33 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:35:1
   |
35 | "{0}{1}{2}".format(1, 2, 3)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
34 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}{1}{2}".format(1, 2, 3)
35 + "{}{}{}".format(1, 2, 3)
36 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:38:1
   |
38 | "{0}}}{1}".format(1, 2)
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
37 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}}}{1}".format(1, 2)
38 + "{}}}{}".format(1, 2)
39 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Implicitly concatenated strings are handled across physical lines. When a field is split between literal tokens, the diagnostic has no fix.

<!-- fmt:off -->

```py
print(
    # snapshot: unnecessary-positional-str-format-indices
    'foo{0}'
    'bar{1}'.format(1, 2)
)

print(
    # snapshot: unnecessary-positional-str-format-indices
    'foo{0}'  # ohai\n"
    'bar{1}'.format(1, 2)
)

# snapshot: unnecessary-positional-str-format-indices
'{' '0}'.format(1)

```

```snapshot
error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:42:5
   |
42 | /     'foo{0}'
43 | |     'bar{1}'.format(1, 2)
   | |_________________________^
help: Remove explicit positional indices
   |
41 |     # snapshot: unnecessary-positional-str-format-indices
   -     'foo{0}'
   -     'bar{1}'.format(1, 2)
42 +     'foo{}'
43 +     'bar{}'.format(1, 2)
44 | )
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:48:5
   |
48 | /     'foo{0}'  # ohai\n"
49 | |     'bar{1}'.format(1, 2)
   | |_________________________^
help: Remove explicit positional indices
   |
47 |     # snapshot: unnecessary-positional-str-format-indices
   -     'foo{0}'  # ohai\n"
   -     'bar{1}'.format(1, 2)
48 +     'foo{}'  # ohai\n"
49 +     'bar{}'.format(1, 2)
50 | )
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:53:1
   |
53 | '{' '0}'.format(1)
   | ^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
```

<!-- fmt:on -->

Starred and keyword arguments can be retained when the fields stay in order. Explicit positional arguments can also be reordered by the unsafe fix.

```py
args = list(range(10))
kwargs = {x: x for x in range(10)}

# snapshot: unnecessary-positional-str-format-indices
"{0}".format(*args)

# snapshot: unnecessary-positional-str-format-indices
"{0}".format(**kwargs)

# snapshot: unnecessary-positional-str-format-indices
"{0}_{1}".format(*args)

# snapshot: unnecessary-positional-str-format-indices
"{0}_{1}".format(1, *args)

# snapshot: unnecessary-positional-str-format-indices
"{0}_{1}".format(1, 2, *args)

# snapshot: unnecessary-positional-str-format-indices
"{0}_{1}".format(*args, 1, 2)

# snapshot: unnecessary-positional-str-format-indices
"{0}_{1}_{2}".format(1, **kwargs)

# snapshot: unnecessary-positional-str-format-indices
"{0}_{1}_{2}".format(1, 2, **kwargs)

# snapshot: unnecessary-positional-str-format-indices
"{0}_{1}_{2}".format(1, 2, 3, **kwargs)

# snapshot: unnecessary-positional-str-format-indices
"{0}_{1}_{2}".format(1, 2, 3, *args, **kwargs)

# snapshot: unnecessary-positional-str-format-indices
"{1}_{0}".format(1, 2, *args)

# snapshot: unnecessary-positional-str-format-indices
"{1}_{0}".format(1, 2)

# snapshot: unnecessary-positional-str-format-indices
r"\d{{1,2}} {0}".format(42)

# snapshot: unnecessary-positional-str-format-indices
"{{{0}}}".format(123)
```

```snapshot
error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:59:1
   |
59 | "{0}".format(*args)
   | ^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
58 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}".format(*args)
59 + "{}".format(*args)
60 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:62:1
   |
62 | "{0}".format(**kwargs)
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
61 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}".format(**kwargs)
62 + "{}".format(**kwargs)
63 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:65:1
   |
65 | "{0}_{1}".format(*args)
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
64 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}_{1}".format(*args)
65 + "{}_{}".format(*args)
66 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:68:1
   |
68 | "{0}_{1}".format(1, *args)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
67 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}_{1}".format(1, *args)
68 + "{}_{}".format(1, *args)
69 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:71:1
   |
71 | "{0}_{1}".format(1, 2, *args)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
70 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}_{1}".format(1, 2, *args)
71 + "{}_{}".format(1, 2, *args)
72 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:74:1
   |
74 | "{0}_{1}".format(*args, 1, 2)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
73 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}_{1}".format(*args, 1, 2)
74 + "{}_{}".format(*args, 1, 2)
75 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:77:1
   |
77 | "{0}_{1}_{2}".format(1, **kwargs)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
76 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}_{1}_{2}".format(1, **kwargs)
77 + "{}_{}_{}".format(1, **kwargs)
78 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:80:1
   |
80 | "{0}_{1}_{2}".format(1, 2, **kwargs)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
79 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}_{1}_{2}".format(1, 2, **kwargs)
80 + "{}_{}_{}".format(1, 2, **kwargs)
81 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:83:1
   |
83 | "{0}_{1}_{2}".format(1, 2, 3, **kwargs)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
82 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}_{1}_{2}".format(1, 2, 3, **kwargs)
83 + "{}_{}_{}".format(1, 2, 3, **kwargs)
84 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:86:1
   |
86 | "{0}_{1}_{2}".format(1, 2, 3, *args, **kwargs)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
85 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}_{1}_{2}".format(1, 2, 3, *args, **kwargs)
86 + "{}_{}_{}".format(1, 2, 3, *args, **kwargs)
87 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:89:1
   |
89 | "{1}_{0}".format(1, 2, *args)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
88 | # snapshot: unnecessary-positional-str-format-indices
   - "{1}_{0}".format(1, 2, *args)
89 + "{}_{}".format(2, 1, )
90 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:92:1
   |
92 | "{1}_{0}".format(1, 2)
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
91 | # snapshot: unnecessary-positional-str-format-indices
   - "{1}_{0}".format(1, 2)
92 + "{}_{}".format(2, 1)
93 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:95:1
   |
95 | r"\d{{1,2}} {0}".format(42)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
94 | # snapshot: unnecessary-positional-str-format-indices
   - r"\d{{1,2}} {0}".format(42)
95 + r"\d{{1,2}} {}".format(42)
96 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:98:1
   |
98 | "{{{0}}}".format(123)
   | ^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
97 | # snapshot: unnecessary-positional-str-format-indices
   - "{{{0}}}".format(123)
98 + "{{{}}}".format(123)
   |
note: This is an unsafe fix and may change runtime behavior
```

## Formats that require explicit indices

Repeated fields, nested format specifications, and f-strings are left unchanged. Reordered fields are also left unchanged when Ruff cannot reorder their corresponding values, for example when those values come from `*args`.

```py
"{}".format(1)

x = ("{0} {1}",)

"{0} {0}".format(1)

"{0:<{1}}".format(1, 4)

f"{0}".format(a)

f"{0}".format(1)

print(f"{0}".format(1))

"".format(1)

"{1} {0}".format(*args)

"{1}_{0}".format(*args, 1)

"{1}_{0}".format(*args, 1, 2)

"{1}_{0}".format(1, **kwargs)

"{1}_{0}".format(1, foo=2)

"{1}_{0}".format(1, 2, **kwargs)

"{1}_{0}".format(1, 2, foo=3, bar=4)
```
