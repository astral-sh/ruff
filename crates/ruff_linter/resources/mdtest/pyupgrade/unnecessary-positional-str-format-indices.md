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
```

<!-- fmt:on -->

Implicitly concatenated strings are handled across physical lines, including fields split between literal tokens.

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
  --> src/mdtest_snippet.py:33:5
   |
33 | /     'foo{0}'
34 | |     'bar{1}'.format(1, 2)
   | |_________________________^
help: Remove explicit positional indices
   |
32 |     # snapshot: unnecessary-positional-str-format-indices
   -     'foo{0}'
   -     'bar{1}'.format(1, 2)
33 +     'foo{}'
34 +     'bar{}'.format(1, 2)
35 | )
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:39:5
   |
39 | /     'foo{0}'  # ohai\n"
40 | |     'bar{1}'.format(1, 2)
   | |_________________________^
help: Remove explicit positional indices
   |
38 |     # snapshot: unnecessary-positional-str-format-indices
   -     'foo{0}'  # ohai\n"
   -     'bar{1}'.format(1, 2)
39 +     'foo{}'  # ohai\n"
40 +     'bar{}'.format(1, 2)
41 | )
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:44:1
   |
44 | '{' '0}'.format(1)
   | ^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
43 | # snapshot: unnecessary-positional-str-format-indices
   - '{' '0}'.format(1)
44 + '{' '}'.format(1)
45 |
   |
note: This is an unsafe fix and may change runtime behavior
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
  --> src/mdtest_snippet.py:50:1
   |
50 | "{0}".format(*args)
   | ^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
49 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}".format(*args)
50 + "{}".format(*args)
51 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:53:1
   |
53 | "{0}".format(**kwargs)
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
52 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}".format(**kwargs)
53 + "{}".format(**kwargs)
54 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:56:1
   |
56 | "{0}_{1}".format(*args)
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
55 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}_{1}".format(*args)
56 + "{}_{}".format(*args)
57 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:59:1
   |
59 | "{0}_{1}".format(1, *args)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
58 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}_{1}".format(1, *args)
59 + "{}_{}".format(1, *args)
60 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:62:1
   |
62 | "{0}_{1}".format(1, 2, *args)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
61 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}_{1}".format(1, 2, *args)
62 + "{}_{}".format(1, 2, *args)
63 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:65:1
   |
65 | "{0}_{1}".format(*args, 1, 2)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
64 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}_{1}".format(*args, 1, 2)
65 + "{}_{}".format(*args, 1, 2)
66 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:68:1
   |
68 | "{0}_{1}_{2}".format(1, **kwargs)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
67 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}_{1}_{2}".format(1, **kwargs)
68 + "{}_{}_{}".format(1, **kwargs)
69 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:71:1
   |
71 | "{0}_{1}_{2}".format(1, 2, **kwargs)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
70 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}_{1}_{2}".format(1, 2, **kwargs)
71 + "{}_{}_{}".format(1, 2, **kwargs)
72 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:74:1
   |
74 | "{0}_{1}_{2}".format(1, 2, 3, **kwargs)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
73 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}_{1}_{2}".format(1, 2, 3, **kwargs)
74 + "{}_{}_{}".format(1, 2, 3, **kwargs)
75 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:77:1
   |
77 | "{0}_{1}_{2}".format(1, 2, 3, *args, **kwargs)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
76 | # snapshot: unnecessary-positional-str-format-indices
   - "{0}_{1}_{2}".format(1, 2, 3, *args, **kwargs)
77 + "{}_{}_{}".format(1, 2, 3, *args, **kwargs)
78 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:80:1
   |
80 | "{1}_{0}".format(1, 2, *args)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
79 | # snapshot: unnecessary-positional-str-format-indices
   - "{1}_{0}".format(1, 2, *args)
80 + "{}_{}".format(2, 1, )
81 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:83:1
   |
83 | "{1}_{0}".format(1, 2)
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
82 | # snapshot: unnecessary-positional-str-format-indices
   - "{1}_{0}".format(1, 2)
83 + "{}_{}".format(2, 1)
84 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:86:1
   |
86 | r"\d{{1,2}} {0}".format(42)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
85 | # snapshot: unnecessary-positional-str-format-indices
   - r"\d{{1,2}} {0}".format(42)
86 + r"\d{{1,2}} {}".format(42)
87 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:89:1
   |
89 | "{{{0}}}".format(123)
   | ^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
88 | # snapshot: unnecessary-positional-str-format-indices
   - "{{{0}}}".format(123)
89 + "{{{}}}".format(123)
   |
note: This is an unsafe fix and may change runtime behavior
```

## Adjacent fields, escapes, and split literals

Adjacent positional format fields, nested braces inside subscript keys, escaped braces, and fields split across concatenated literals are rewritten without losing indices or introducing triple-quote hazards.

<!-- fmt:off -->

```py
# snapshot: unnecessary-positional-str-format-indices
r"{0}{1}".format(1, 2)

# snapshot: unnecessary-positional-str-format-indices
"{0}{1}{2}".format(1, 2, 3)

# snapshot: unnecessary-positional-str-format-indices
"{1}{0}".format(1, 2)

# snapshot: unnecessary-positional-str-format-indices
"{0[{0}{1}]}".format({"{0}{1}": 42})

# snapshot: unnecessary-positional-str-format-indices
"{" "{{{{0} {1}".format(1, 2)

# snapshot: unnecessary-positional-str-format-indices
"\x7b{" "0}\x7d \x7b0\x7d".format(1)

# snapshot: unnecessary-positional-str-format-indices
"{\x30}{\61}".format(1, 2)

# snapshot: unnecessary-positional-str-format-indices
"{" "0""}".format(1)

# snapshot: unnecessary-positional-str-format-indices
"{" "0""}" "suffix""".format(1)

# snapshot: unnecessary-positional-str-format-indices
"{""0""}".format(1)

# snapshot: unnecessary-positional-str-format-indices
"{" r"0""}".format(1)

# snapshot: unnecessary-positional-str-format-indices
"{" ""r"0""}".format(1)

# snapshot: unnecessary-positional-str-format-indices
"{""0"r"0""}".format(1)
```

```snapshot
error[UP030]: Use implicit references for positional format fields
 --> src/mdtest_snippet.py:2:1
  |
2 | r"{0}{1}".format(1, 2)
  | ^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
  |
1 | # snapshot: unnecessary-positional-str-format-indices
  - r"{0}{1}".format(1, 2)
2 + r"{}{}".format(1, 2)
3 |
  |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
 --> src/mdtest_snippet.py:5:1
  |
5 | "{0}{1}{2}".format(1, 2, 3)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
  |
4 | # snapshot: unnecessary-positional-str-format-indices
  - "{0}{1}{2}".format(1, 2, 3)
5 + "{}{}{}".format(1, 2, 3)
6 |
  |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
 --> src/mdtest_snippet.py:8:1
  |
8 | "{1}{0}".format(1, 2)
  | ^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
  |
7 | # snapshot: unnecessary-positional-str-format-indices
  - "{1}{0}".format(1, 2)
8 + "{}{}".format(2, 1)
9 |
  |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:11:1
   |
11 | "{0[{0}{1}]}".format({"{0}{1}": 42})
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
10 | # snapshot: unnecessary-positional-str-format-indices
   - "{0[{0}{1}]}".format({"{0}{1}": 42})
11 + "{[{0}{1}]}".format({"{0}{1}": 42})
12 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:14:1
   |
14 | "{" "{{{{0} {1}".format(1, 2)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
13 | # snapshot: unnecessary-positional-str-format-indices
   - "{" "{{{{0} {1}".format(1, 2)
14 + "{" "{{{{} {}".format(1, 2)
15 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:17:1
   |
17 | "\x7b{" "0}\x7d \x7b0\x7d".format(1)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
16 | # snapshot: unnecessary-positional-str-format-indices
   - "\x7b{" "0}\x7d \x7b0\x7d".format(1)
17 + "\x7b{" "0}\x7d \x7b\x7d".format(1)
18 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:20:1
   |
20 | "{\x30}{\61}".format(1, 2)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
19 | # snapshot: unnecessary-positional-str-format-indices
   - "{\x30}{\61}".format(1, 2)
20 + "{}{}".format(1, 2)
21 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:23:1
   |
23 | "{" "0""}".format(1)
   | ^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
22 | # snapshot: unnecessary-positional-str-format-indices
   - "{" "0""}".format(1)
23 + "{" "}".format(1)
24 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:26:1
   |
26 | "{" "0""}" "suffix""".format(1)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
25 | # snapshot: unnecessary-positional-str-format-indices
   - "{" "0""}" "suffix""".format(1)
26 + "{" "}" "suffix""".format(1)
27 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:29:1
   |
29 | "{""0""}".format(1)
   | ^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
28 | # snapshot: unnecessary-positional-str-format-indices
   - "{""0""}".format(1)
29 + "{""}".format(1)
30 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:32:1
   |
32 | "{" r"0""}".format(1)
   | ^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
31 | # snapshot: unnecessary-positional-str-format-indices
   - "{" r"0""}".format(1)
32 + "{" "}".format(1)
33 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:35:1
   |
35 | "{" ""r"0""}".format(1)
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
34 | # snapshot: unnecessary-positional-str-format-indices
   - "{" ""r"0""}".format(1)
35 + "{" "" "}".format(1)
36 |
   |
note: This is an unsafe fix and may change runtime behavior


error[UP030]: Use implicit references for positional format fields
  --> src/mdtest_snippet.py:38:1
   |
38 | "{""0"r"0""}".format(1)
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove explicit positional indices
   |
37 | # snapshot: unnecessary-positional-str-format-indices
   - "{""0"r"0""}".format(1)
38 + "{""" "}".format(1)
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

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
