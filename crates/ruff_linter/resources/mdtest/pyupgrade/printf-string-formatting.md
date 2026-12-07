# `printf-string-formatting` (`UP031`)

```toml
target-version = "py315"
lint.select = ["UP031"]
```

## Percent format conversion

Ruff offers an unsafe `str.format` rewrite for supported percent-format expressions because
formatting semantics can differ.

<!-- fmt:off -->

```py
a, b, x, y = 1, 2, 3, 4

# snapshot: printf-string-formatting
print('%s %s' % (a, b))
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
 --> src/mdtest_snippet.py:4:7
  |
4 | print('%s %s' % (a, b))
  |       ^^^^^^^^^^^^^^^^
help: Replace with format specifiers
  |
3 | # snapshot: printf-string-formatting
  - print('%s %s' % (a, b))
4 + print('{} {}'.format(a, b))
5 |
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py

# snapshot: printf-string-formatting
print('%s%s' % (a, b))
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
 --> src/mdtest_snippet.py:7:7
  |
7 | print('%s%s' % (a, b))
  |       ^^^^^^^^^^^^^^^
help: Replace with format specifiers
  |
6 | # snapshot: printf-string-formatting
  - print('%s%s' % (a, b))
7 + print('{}{}'.format(a, b))
8 | # snapshot: printf-string-formatting
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

An empty tuple of arguments can still produce a `format()` call.

```py
# snapshot: printf-string-formatting
print("trivial" % ())
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
 --> src/mdtest_snippet.py:9:7
  |
9 | print("trivial" % ())
  |       ^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
8  | # snapshot: printf-string-formatting
   - print("trivial" % ())
9  + print("trivial".format())
10 | # snapshot: printf-string-formatting
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: printf-string-formatting
print("%s" % ("simple",))
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:11:7
   |
11 | print("%s" % ("simple",))
   |       ^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
10 | # snapshot: printf-string-formatting
   - print("%s" % ("simple",))
11 + print("{}".format("simple"))
12 | # snapshot: printf-string-formatting
   |
note: This is an unsafe fix and may change runtime behavior
```

Nested percent-format expressions are reported separately.

```py
# snapshot: printf-string-formatting
# snapshot: printf-string-formatting
print("%s" % ("%s" % ("nested",),))
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:14:7
   |
14 | print("%s" % ("%s" % ("nested",),))
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
13 | # snapshot: printf-string-formatting
   - print("%s" % ("%s" % ("nested",),))
14 + print("{}".format("%s" % ("nested",)))
15 | # snapshot: printf-string-formatting
   |
note: This is an unsafe fix and may change runtime behavior


error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:14:15
   |
14 | print("%s" % ("%s" % ("nested",),))
   |               ^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
13 | # snapshot: printf-string-formatting
   - print("%s" % ("%s" % ("nested",),))
14 + print("%s" % ("{}".format("nested"),))
15 | # snapshot: printf-string-formatting
   |
note: This is an unsafe fix and may change runtime behavior
```

Literal percent signs and numeric format specifications are translated into the corresponding
format fields.

```py
# snapshot: printf-string-formatting
print("%s%% percent" % (15,))
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:16:7
   |
16 | print("%s%% percent" % (15,))
   |       ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
15 | # snapshot: printf-string-formatting
   - print("%s%% percent" % (15,))
16 + print("{}% percent".format(15))
17 | # snapshot: printf-string-formatting
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: printf-string-formatting
print("%f" % (15,))
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:18:7
   |
18 | print("%f" % (15,))
   |       ^^^^^^^^^^^^
help: Replace with format specifiers
   |
17 | # snapshot: printf-string-formatting
   - print("%f" % (15,))
18 + print("{:f}".format(15))
19 | # snapshot: printf-string-formatting
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: printf-string-formatting
print("%.f" % (15,))
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:20:7
   |
20 | print("%.f" % (15,))
   |       ^^^^^^^^^^^^^
help: Replace with format specifiers
   |
19 | # snapshot: printf-string-formatting
   - print("%.f" % (15,))
20 + print("{:.0f}".format(15))
21 | # snapshot: printf-string-formatting
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: printf-string-formatting
print("%.3f" % (15,))
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:22:7
   |
22 | print("%.3f" % (15,))
   |       ^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
21 | # snapshot: printf-string-formatting
   - print("%.3f" % (15,))
22 + print("{:.3f}".format(15))
23 | # snapshot: printf-string-formatting
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: printf-string-formatting
print("%3f" % (15,))
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:24:7
   |
24 | print("%3f" % (15,))
   |       ^^^^^^^^^^^^^
help: Replace with format specifiers
   |
23 | # snapshot: printf-string-formatting
   - print("%3f" % (15,))
24 + print("{:3f}".format(15))
25 | # snapshot: printf-string-formatting
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: printf-string-formatting
print("%-5f" % (5,))
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:26:7
   |
26 | print("%-5f" % (5,))
   |       ^^^^^^^^^^^^^
help: Replace with format specifiers
   |
25 | # snapshot: printf-string-formatting
   - print("%-5f" % (5,))
26 + print("{:<5f}".format(5))
27 | # error: 7 [printf-string-formatting] "Use format specifiers instead of percent format"
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# error: 7 [printf-string-formatting] "Use format specifiers instead of percent format"
print("%9f" % (5,))
```

```py
# snapshot: printf-string-formatting
print("%#o" % (123,))
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:30:7
   |
30 | print("%#o" % (123,))
   |       ^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
29 | # snapshot: printf-string-formatting
   - print("%#o" % (123,))
30 + print("{:#o}".format(123))
31 | # snapshot: printf-string-formatting
   |
note: This is an unsafe fix and may change runtime behavior
```

Braces already present in the format string are escaped.

```py
# snapshot: printf-string-formatting
print("brace {} %s" % (1,))
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:32:7
   |
32 | print("brace {} %s" % (1,))
   |       ^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
31 | # snapshot: printf-string-formatting
   - print("brace {} %s" % (1,))
32 + print("brace {{}} {}".format(1))
33 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Implicitly concatenated format strings can be rewritten while preserving the surrounding expression.

<!-- fmt:off -->

```py

print((
    # snapshot: printf-string-formatting
    "foo %s "
    "bar %s" % (x, y)
))
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:36:5
   |
36 | /     "foo %s "
37 | |     "bar %s" % (x, y)
   | |_____________________^
help: Replace with format specifiers
   |
35 |     # snapshot: printf-string-formatting
   -     "foo %s "
   -     "bar %s" % (x, y)
36 +     "foo {} "
37 +     "bar {}".format(x, y)
38 | ))
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

The rewrite also handles unusual indentation and a trailing comma in the argument tuple.

<!-- fmt:off -->

```py

print(
  # snapshot: printf-string-formatting
  "%s" % (
    "trailing comma",
        )
)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:42:3
   |
42 | /   "%s" % (
43 | |     "trailing comma",
44 | |         )
   | |_________^
help: Replace with format specifiers
   |
41 |   # snapshot: printf-string-formatting
   -   "%s" % (
42 +   "{}".format(
43 |     "trailing comma",
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: printf-string-formatting
print("foo %s " % (x,))
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:47:7
   |
47 | print("foo %s " % (x,))
   |       ^^^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
46 | # snapshot: printf-string-formatting
   - print("foo %s " % (x,))
47 + print("foo {} ".format(x))
48 | # snapshot: printf-string-formatting
   |
note: This is an unsafe fix and may change runtime behavior
```

Named fields become keyword arguments to `format()`.

```py
# snapshot: printf-string-formatting
print("%(k)s" % {"k": "v"})
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:49:7
   |
49 | print("%(k)s" % {"k": "v"})
   |       ^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
48 | # snapshot: printf-string-formatting
   - print("%(k)s" % {"k": "v"})
49 + print("{k}".format(k="v"))
50 |
   |
note: This is an unsafe fix and may change runtime behavior
```

A multiline mapping keeps the original four-space indentation in its rewritten keyword arguments.

<!-- fmt:off -->

```py

# snapshot: printf-string-formatting
print("%(k)s" % {
    "k": "v",
    "i": "j"
})
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:52:7
   |
52 |   print("%(k)s" % {
   |  _______^
53 | |     "k": "v",
54 | |     "i": "j"
55 | | })
   | |_^
help: Replace with format specifiers
   |
51 | # snapshot: printf-string-formatting
   - print("%(k)s" % {
   -     "k": "v",
   -     "i": "j"
   - })
52 + print("{k}".format(
53 +     k="v",
54 +     i="j",
55 + ))
56 | # snapshot: printf-string-formatting
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: printf-string-formatting
print("%(to_list)s" % {"to_list": []})
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:57:7
   |
57 | print("%(to_list)s" % {"to_list": []})
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
56 | # snapshot: printf-string-formatting
   - print("%(to_list)s" % {"to_list": []})
57 + print("{to_list}".format(to_list=[]))
58 | # snapshot: printf-string-formatting
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: printf-string-formatting
print("%(k)s" % {"k": "v", "i": 1, "j": []})
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:59:7
   |
59 | print("%(k)s" % {"k": "v", "i": 1, "j": []})
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
58 | # snapshot: printf-string-formatting
   - print("%(k)s" % {"k": "v", "i": 1, "j": []})
59 + print("{k}".format(k="v", i=1, j=[]))
60 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py

# snapshot: printf-string-formatting
print("%(ab)s" % {"a" "b": 1})
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:62:7
   |
62 | print("%(ab)s" % {"a" "b": 1})
   |       ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
61 | # snapshot: printf-string-formatting
   - print("%(ab)s" % {"a" "b": 1})
62 + print("{ab}".format(ab=1))
63 | # snapshot: printf-string-formatting
   |
note: This is an unsafe fix and may change runtime behavior
```

Spacing around a dictionary colon does not carry over to the generated keyword argument.

```py
# snapshot: printf-string-formatting
print("%(a)s" % {"a"  :  1})
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:64:7
   |
64 | print("%(a)s" % {"a"  :  1})
   |       ^^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
63 | # snapshot: printf-string-formatting
   - print("%(a)s" % {"a"  :  1})
64 + print("{a}".format(a=1))
65 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Named formatting can occur inside concatenated strings or use a dictionary expansion.

<!-- fmt:off -->

```py


print(
    # snapshot: printf-string-formatting
    "foo %(foo)s "
    "bar %(bar)s" % {"foo": x, "bar": y}
)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:69:5
   |
69 | /     "foo %(foo)s "
70 | |     "bar %(bar)s" % {"foo": x, "bar": y}
   | |________________________________________^
help: Replace with format specifiers
   |
68 |     # snapshot: printf-string-formatting
   -     "foo %(foo)s "
   -     "bar %(bar)s" % {"foo": x, "bar": y}
69 +     "foo {foo} "
70 +     "bar {bar}".format(foo=x, bar=y)
71 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py

bar = {"bar": y}
print(
    # snapshot: printf-string-formatting
    "foo %(foo)s "
    "bar %(bar)s" % {"foo": x, **bar}
)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:76:5
   |
76 | /     "foo %(foo)s "
77 | |     "bar %(bar)s" % {"foo": x, **bar}
   | |_____________________________________^
help: Replace with format specifiers
   |
75 |     # snapshot: printf-string-formatting
   -     "foo %(foo)s "
   -     "bar %(bar)s" % {"foo": x, **bar}
76 +     "foo {foo} "
77 +     "bar {bar}".format(foo=x, **bar)
78 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Unicode character-name escapes remain unchanged in the resulting format string.

<!-- fmt:off -->

```py

# snapshot: printf-string-formatting
print("%s \N{snowman}" % (a,))
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:81:7
   |
81 | print("%s \N{snowman}" % (a,))
   |       ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
80 | # snapshot: printf-string-formatting
   - print("%s \N{snowman}" % (a,))
81 + print("{} \N{snowman}".format(a))
82 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py

# snapshot: printf-string-formatting
print("%(foo)s \N{snowman}" % {"foo": 1})
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:84:7
   |
84 | print("%(foo)s \N{snowman}" % {"foo": 1})
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
83 | # snapshot: printf-string-formatting
   - print("%(foo)s \N{snowman}" % {"foo": 1})
84 + print("{foo} \N{snowman}".format(foo=1))
85 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py

# snapshot: printf-string-formatting
print(("foo %s " "bar %s") % (x, y))
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:87:7
   |
87 | print(("foo %s " "bar %s") % (x, y))
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
86 | # snapshot: printf-string-formatting
   - print(("foo %s " "bar %s") % (x, y))
87 + print(("foo {} " "bar {}").format(x, y))
88 |
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A single value may be a literal, f-string, name, attribute, or subscript.

<!-- fmt:off -->

```py

# snapshot: printf-string-formatting
print('Hello %s' % "World")
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:90:7
   |
90 | print('Hello %s' % "World")
   |       ^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
89 | # snapshot: printf-string-formatting
   - print('Hello %s' % "World")
90 + print('Hello {}'.format("World"))
91 | # snapshot: printf-string-formatting
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: printf-string-formatting
print('Hello %s' % f"World")
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:92:7
   |
92 | print('Hello %s' % f"World")
   |       ^^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
91 | # snapshot: printf-string-formatting
   - print('Hello %s' % f"World")
92 + print('Hello {}'.format(f"World"))
93 | # snapshot: printf-string-formatting
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: printf-string-formatting
print('Hello %s (%s)' % bar)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:94:7
   |
94 | print('Hello %s (%s)' % bar)
   |       ^^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
93 | # snapshot: printf-string-formatting
   - print('Hello %s (%s)' % bar)
94 + print('Hello {} ({})'.format(*bar))
95 | # snapshot: printf-string-formatting
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: printf-string-formatting
print('Hello %s (%s)' % bar.baz)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:96:7
   |
96 | print('Hello %s (%s)' % bar.baz)
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
95 | # snapshot: printf-string-formatting
   - print('Hello %s (%s)' % bar.baz)
96 + print('Hello {} ({})'.format(*bar.baz))
97 | # snapshot: printf-string-formatting
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: printf-string-formatting
print('Hello %s (%s)' % bar['bop'])
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
  --> src/mdtest_snippet.py:98:7
   |
98 | print('Hello %s (%s)' % bar['bop'])
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
   |
97 | # snapshot: printf-string-formatting
   - print('Hello %s (%s)' % bar['bop'])
98 + print('Hello {} ({})'.format(*bar['bop']))
99 | # snapshot: printf-string-formatting
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: printf-string-formatting
print('Hello %(arg)s' % bar)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:100:7
    |
100 | print('Hello %(arg)s' % bar)
    |       ^^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
    |
99  | # snapshot: printf-string-formatting
    - print('Hello %(arg)s' % bar)
100 + print('Hello {arg}'.format(**bar))
101 | # snapshot: printf-string-formatting
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: printf-string-formatting
print('Hello %(arg)s' % bar.baz)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:102:7
    |
102 | print('Hello %(arg)s' % bar.baz)
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
    |
101 | # snapshot: printf-string-formatting
    - print('Hello %(arg)s' % bar.baz)
102 + print('Hello {arg}'.format(**bar.baz))
103 | # snapshot: printf-string-formatting
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: printf-string-formatting
print('Hello %(arg)s' % bar['bop'])
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:104:7
    |
104 | print('Hello %(arg)s' % bar['bop'])
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
    |
103 | # snapshot: printf-string-formatting
    - print('Hello %(arg)s' % bar['bop'])
104 + print('Hello {arg}'.format(**bar['bop']))
105 |
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Parenthesized percent-format expressions are handled even when the operator appears on its own line.

<!-- fmt:off -->

```py

# snapshot: printf-string-formatting
(
    "foo %s "
    "bar %s"
) % (x, y)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:107:1
    |
107 | / (
108 | |     "foo %s "
109 | |     "bar %s"
110 | | ) % (x, y)
    | |__________^
help: Replace with format specifiers
    |
107 | (
    -     "foo %s "
    -     "bar %s"
    - ) % (x, y)
108 +     "foo {} "
109 +     "bar {}"
110 + ).format(x, y)
111 |
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py

# snapshot: printf-string-formatting
(
    "foo %(foo)s "
    "bar %(bar)s"
) % {"foo": x, "bar": y}
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:113:1
    |
113 | / (
114 | |     "foo %(foo)s "
115 | |     "bar %(bar)s"
116 | | ) % {"foo": x, "bar": y}
    | |________________________^
help: Replace with format specifiers
    |
113 | (
    -     "foo %(foo)s "
    -     "bar %(bar)s"
    - ) % {"foo": x, "bar": y}
114 +     "foo {foo} "
115 +     "bar {bar}"
116 + ).format(foo=x, bar=y)
117 |
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py

(
    # snapshot: printf-string-formatting
    """foo %s"""
    % (x,)
)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:120:5
    |
120 | /     """foo %s"""
121 | |     % (x,)
    | |__________^
help: Replace with format specifiers
    |
119 |     # snapshot: printf-string-formatting
    -     """foo %s"""
    -     % (x,)
120 +     """foo {}""".format(x)
121 | )
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
(
    # snapshot: printf-string-formatting
    """
    foo %s
    """
    % (x,)
)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:125:5
    |
125 | /     """
126 | |     foo %s
127 | |     """
128 | |     % (x,)
    | |__________^
help: Replace with format specifiers
    |
125 |     """
    -     foo %s
    -     """
    -     % (x,)
126 +     foo {}
127 +     """.format(x)
128 | )
    |
note: This is an unsafe fix and may change runtime behavior
```

Comments in the arguments remain part of the unsafe rewrite.

```py
# snapshot: printf-string-formatting
"%s" % (
    x,  # comment
)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:131:1
    |
131 | / "%s" % (
132 | |     x,  # comment
133 | | )
    | |_^
help: Replace with format specifiers
    |
130 | # snapshot: printf-string-formatting
    - "%s" % (
131 + "{}".format(
132 |     x,  # comment
    |
note: This is an unsafe fix and may change runtime behavior
```

A multiline argument tuple retains its comments and formatting.

<!-- fmt:off -->

```py


# snapshot: printf-string-formatting
path = "%s-%s-%s.pem" % (
    safe_domain_name(cn), # common name, which should be filename safe because it is IDNA-encoded, but in case of a malformed cert make sure it's ok to use as a filename
    cert.not_valid_after.date().isoformat().replace("-", ""), # expiration date
    hexlify(cert.fingerprint(hashes.SHA256())).decode("ascii")[0:8], # fingerprint prefix
)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:137:8
    |
137 |   path = "%s-%s-%s.pem" % (
    |  ________^
138 | |     safe_domain_name(cn), # common name, which should be filename safe because it is IDNA-encoded, but in case of a malformed cert …
139 | |     cert.not_valid_after.date().isoformat().replace("-", ""), # expiration date
140 | |     hexlify(cert.fingerprint(hashes.SHA256())).decode("ascii")[0:8], # fingerprint prefix
141 | | )
    | |_^
help: Replace with format specifiers
    |
136 | # snapshot: printf-string-formatting
    - path = "%s-%s-%s.pem" % (
137 + path = "{}-{}-{}.pem".format(
138 |     safe_domain_name(cn), # common name, which should be filename safe because it is IDNA-encoded, but in case of a malformed cert make sure it's ok to use as a filename
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Standalone expressions using a value, attribute, or subscript can also receive an unsafe fix.

<!-- fmt:off -->

```py

# snapshot: printf-string-formatting
'Hello %s' % bar
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:144:1
    |
144 | 'Hello %s' % bar
    | ^^^^^^^^^^^^^^^^
help: Replace with format specifiers
    |
143 | # snapshot: printf-string-formatting
    - 'Hello %s' % bar
144 + 'Hello {}'.format(bar)
145 |
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py

# snapshot: printf-string-formatting
'Hello %s' % bar.baz
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:147:1
    |
147 | 'Hello %s' % bar.baz
    | ^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
    |
146 | # snapshot: printf-string-formatting
    - 'Hello %s' % bar.baz
147 + 'Hello {}'.format(bar.baz)
148 |
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py

# snapshot: printf-string-formatting
'Hello %s' % bar['bop']
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:150:1
    |
150 | 'Hello %s' % bar['bop']
    | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
    |
149 | # snapshot: printf-string-formatting
    - 'Hello %s' % bar['bop']
150 + 'Hello {}'.format(bar['bop'])
151 | # snapshot: printf-string-formatting
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

An invalid quoted type annotation containing a percent expression is handled without a panic
([#11736](https://github.com/astral-sh/ruff/issues/11736)).

```py
# snapshot: printf-string-formatting
x: "'%s + %s' % (1, 2)"
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:152:5
    |
152 | x: "'%s + %s' % (1, 2)"
    |     ^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
    |
151 | # snapshot: printf-string-formatting
    - x: "'%s + %s' % (1, 2)"
152 + x: "'{} + {}'.format(1, 2)"
153 | # snapshot: printf-string-formatting
    |
note: This is an unsafe fix and may change runtime behavior
```

Hexadecimal precision and zero-padding are preserved in the generated format specification
([#12421](https://github.com/astral-sh/ruff/issues/12421)).

```py
# snapshot: printf-string-formatting
print("%.2X" % 1)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:154:7
    |
154 | print("%.2X" % 1)
    |       ^^^^^^^^^^
help: Replace with format specifiers
    |
153 | # snapshot: printf-string-formatting
    - print("%.2X" % 1)
154 + print("{:02X}".format(1))
155 | # snapshot: printf-string-formatting
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: printf-string-formatting
print("%.02X" % 1)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:156:7
    |
156 | print("%.02X" % 1)
    |       ^^^^^^^^^^^
help: Replace with format specifiers
    |
155 | # snapshot: printf-string-formatting
    - print("%.02X" % 1)
156 + print("{:02X}".format(1))
157 | # snapshot: printf-string-formatting
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: printf-string-formatting
print("%02X" % 1)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:158:7
    |
158 | print("%02X" % 1)
    |       ^^^^^^^^^^
help: Replace with format specifiers
    |
157 | # snapshot: printf-string-formatting
    - print("%02X" % 1)
158 + print("{:02X}".format(1))
159 | # snapshot: printf-string-formatting
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: printf-string-formatting
print("%.00002X" % 1)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:160:7
    |
160 | print("%.00002X" % 1)
    |       ^^^^^^^^^^^^^^
help: Replace with format specifiers
    |
159 | # snapshot: printf-string-formatting
    - print("%.00002X" % 1)
160 + print("{:02X}".format(1))
161 | # snapshot: printf-string-formatting
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: printf-string-formatting
print("%.20X" % 1)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:162:7
    |
162 | print("%.20X" % 1)
    |       ^^^^^^^^^^^
help: Replace with format specifiers
    |
161 | # snapshot: printf-string-formatting
    - print("%.20X" % 1)
162 + print("{:020X}".format(1))
163 | # snapshot: printf-string-formatting
    |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: printf-string-formatting
print("%2X" % 1)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:164:7
    |
164 | print("%2X" % 1)
    |       ^^^^^^^^^
help: Replace with format specifiers
    |
163 | # snapshot: printf-string-formatting
    - print("%2X" % 1)
164 + print("{:2X}".format(1))
165 | # snapshot: printf-string-formatting
    |
note: This is an unsafe fix and may change runtime behavior
```

Ruff reports some complex or unsupported format expressions without offering a fix.

```py
# snapshot: printf-string-formatting
"%d.%d" % (a, b)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:166:1
    |
166 | "%d.%d" % (a, b)
    | ^^^^^^^
help: Replace with format specifiers
```

```py
# snapshot: printf-string-formatting
"%*s" % (5, "hi")
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:168:1
    |
168 | "%*s" % (5, "hi")
    | ^^^^^
help: Replace with format specifiers
```

```py
# snapshot: printf-string-formatting
"%d" % (flt,)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:170:1
    |
170 | "%d" % (flt,)
    | ^^^^
help: Replace with format specifiers
```

```py
# snapshot: printf-string-formatting
"%c" % (some_string,)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:172:1
    |
172 | "%c" % (some_string,)
    | ^^^^
help: Replace with format specifiers
```

```py
# snapshot: printf-string-formatting
"%.2r" % (1.25)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:174:1
    |
174 | "%.2r" % (1.25)
    | ^^^^^^
help: Replace with format specifiers
```

```py
# snapshot: printf-string-formatting
"%.*s" % (5, "hi")
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:176:1
    |
176 | "%.*s" % (5, "hi")
    | ^^^^^^
help: Replace with format specifiers
```

```py
# snapshot: printf-string-formatting
"%i" % (flt,)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:178:1
    |
178 | "%i" % (flt,)
    | ^^^^
help: Replace with format specifiers
```

```py
# snapshot: printf-string-formatting
"%()s" % {"": "empty"}
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:180:1
    |
180 | "%()s" % {"": "empty"}
    | ^^^^^^
help: Replace with format specifiers
```

```py
# snapshot: printf-string-formatting
"%s" % {"k": "v"}
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:182:1
    |
182 | "%s" % {"k": "v"}
    | ^^^^
help: Replace with format specifiers
```

```py
# error: 1 [printf-string-formatting] "Use format specifiers instead of percent format"
"%()s" % {"": "bar"}
```

```py
# snapshot: printf-string-formatting
"%(1)s" % {"1": "bar"}
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:186:1
    |
186 | "%(1)s" % {"1": "bar"}
    | ^^^^^^^
help: Replace with format specifiers
```

```py
# snapshot: printf-string-formatting
"%(a)s" % {"a": 1, "a": 2}
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:188:1
    |
188 | "%(a)s" % {"a": 1, "a": 2}
    | ^^^^^^^
help: Replace with format specifiers
```

```py
# snapshot: printf-string-formatting
"%(1)s" % {1: 2, "1": 2}
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:190:1
    |
190 | "%(1)s" % {1: 2, "1": 2}
    | ^^^^^^^
help: Replace with format specifiers
```

```py
# snapshot: printf-string-formatting
"%(and)s" % {"and": 2}
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:192:1
    |
192 | "%(and)s" % {"and": 2}
    | ^^^^^^^^^
help: Replace with format specifiers
```

Parentheses around a format string are kept exactly once.

<!-- fmt:off -->

```py

# snapshot: printf-string-formatting
(("%s")) % (x,)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:195:1
    |
195 | (("%s")) % (x,)
    | ^^^^^^^^^^^^^^^
help: Replace with format specifiers
    |
194 | # snapshot: printf-string-formatting
    - (("%s")) % (x,)
195 + (("{}")).format(x)
196 | # snapshot: printf-string-formatting
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: printf-string-formatting
((("%s" "%s"))) % (x, y)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:197:1
    |
197 | ((("%s" "%s"))) % (x, y)
    | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with format specifiers
    |
196 | # snapshot: printf-string-formatting
    - ((("%s" "%s"))) % (x, y)
197 + ((("{}" "{}"))).format(x, y)
198 | # snapshot: printf-string-formatting
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: printf-string-formatting
(  # comment
    "%s"
) % (x,)
```

```snapshot
error[UP031]: Use format specifiers instead of percent format
   --> src/mdtest_snippet.py:199:1
    |
199 | / (  # comment
200 | |     "%s"
201 | | ) % (x,)
    | |________^
help: Replace with format specifiers
    |
199 | (  # comment
    -     "%s"
    - ) % (x,)
200 +     "{}"
201 + ).format(x)
    |
note: This is an unsafe fix and may change runtime behavior
```

## Unsupported percent operations

The rule leaves byte-string formatting, incomplete percent fields, arithmetic modulo, and a
percent-format example embedded in another string unchanged.

<!-- fmt:off -->

```py
# OK
b"%s" % (b"bytestring",)

"%4%" % ()

i % 3

pytest.param('"%8s" % (None,)', id="unsafe width-string conversion"),

```

<!-- fmt:on -->
