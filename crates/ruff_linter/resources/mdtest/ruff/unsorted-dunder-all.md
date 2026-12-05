# `unsorted-dunder-all` (`RUF022`)

```toml
target-version = "py315"
lint.select = ["RUF022"]
```

## Unsorted exports

Ruff reports unsorted module-level `__all__` assignments and additions. The fix leaves a trailing
comment outside the literal unchanged.

```py
# snapshot: unsorted-dunder-all
__all__ = ["d", "c", "b", "a"]  # a comment that is untouched
# snapshot: unsorted-dunder-all
__all__ += ["foo", "bar", "antipasti"]
# snapshot: unsorted-dunder-all
__all__ = ("d", "c", "b", "a")
```

```snapshot
error[RUF022]: `__all__` is not sorted
 --> src/mdtest_snippet.py:2:11
  |
2 | __all__ = ["d", "c", "b", "a"]  # a comment that is untouched
  |           ^^^^^^^^^^^^^^^^^^^^
help: Apply an isort-style sorting to `__all__`
  |
1 | # snapshot: unsorted-dunder-all
  - __all__ = ["d", "c", "b", "a"]  # a comment that is untouched
2 + __all__ = ["a", "b", "c", "d"]  # a comment that is untouched
3 | # snapshot: unsorted-dunder-all
  |


error[RUF022]: `__all__` is not sorted
 --> src/mdtest_snippet.py:4:12
  |
4 | __all__ += ["foo", "bar", "antipasti"]
  |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Apply an isort-style sorting to `__all__`
  |
3 | # snapshot: unsorted-dunder-all
  - __all__ += ["foo", "bar", "antipasti"]
4 + __all__ += ["antipasti", "bar", "foo"]
5 | # snapshot: unsorted-dunder-all
  |


error[RUF022]: `__all__` is not sorted
 --> src/mdtest_snippet.py:6:11
  |
6 | __all__ = ("d", "c", "b", "a")
  |           ^^^^^^^^^^^^^^^^^^^^
help: Apply an isort-style sorting to `__all__`
  |
5 | # snapshot: unsorted-dunder-all
  - __all__ = ("d", "c", "b", "a")
6 + __all__ = ("a", "b", "c", "d")
7 | # snapshot: unsorted-dunder-all
  |
```

Element quote style is retained, while unnecessary parentheses around an element are removed.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__: list = ['b', "c", ((('a')))]
```

```snapshot
error[RUF022]: `__all__` is not sorted
 --> src/mdtest_snippet.py:8:17
  |
8 | __all__: list = ['b', "c", ((('a')))]
  |                 ^^^^^^^^^^^^^^^^^^^^^
help: Apply an isort-style sorting to `__all__`
  |
7 | # snapshot: unsorted-dunder-all
  - __all__: list = ['b', "c", ((('a')))]
8 + __all__: list = ['a', 'b', "c"]
9 | # snapshot: unsorted-dunder-all
  |
```

<!-- fmt:on -->

A trailing comma is removed from a single-line tuple.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__: tuple = ("b", "c", "a",)
```

```snapshot
error[RUF022]: `__all__` is not sorted
  --> src/mdtest_snippet.py:10:18
   |
10 | __all__: tuple = ("b", "c", "a",)
   |                  ^^^^^^^^^^^^^^^^
help: Apply an isort-style sorting to `__all__`
   |
9  | # snapshot: unsorted-dunder-all
   - __all__: tuple = ("b", "c", "a",)
10 + __all__: tuple = ("a", "b", "c")
11 | if bool():
   |
```

<!-- fmt:on -->

Assignments in module-level conditionals are checked, including an implicit tuple.

```py
if bool():
    # snapshot: unsorted-dunder-all
    __all__ += ("x", "m", "a", "s")
else:
    # snapshot: unsorted-dunder-all
    __all__ += "foo3", "foo2", "foo1"  # NB: an implicit tuple (without parens)
```

```snapshot
error[RUF022]: `__all__` is not sorted
  --> src/mdtest_snippet.py:13:16
   |
13 |     __all__ += ("x", "m", "a", "s")
   |                ^^^^^^^^^^^^^^^^^^^^
help: Apply an isort-style sorting to `__all__`
   |
12 |     # snapshot: unsorted-dunder-all
   -     __all__ += ("x", "m", "a", "s")
13 +     __all__ += ("a", "m", "s", "x")
14 | else:
   |


error[RUF022]: `__all__` is not sorted
  --> src/mdtest_snippet.py:16:16
   |
16 |     __all__ += "foo3", "foo2", "foo1"  # NB: an implicit tuple (without parens)
   |                ^^^^^^^^^^^^^^^^^^^^^^
help: Apply an isort-style sorting to `__all__`
   |
15 |     # snapshot: unsorted-dunder-all
   -     __all__ += "foo3", "foo2", "foo1"  # NB: an implicit tuple (without parens)
16 +     __all__ += "foo1", "foo2", "foo3"  # NB: an implicit tuple (without parens)
17 | # snapshot: unsorted-dunder-all
   |
```

Annotated assignments and unparenthesized tuples are sorted too.

```py
# snapshot: unsorted-dunder-all
__all__: list[str] = ["the", "three", "little", "pigs"]

# snapshot: unsorted-dunder-all
__all__ = ("parenthesized_item"), "in", ("an_unparenthesized_tuple")
```

```snapshot
error[RUF022]: `__all__` is not sorted
  --> src/mdtest_snippet.py:18:22
   |
18 | __all__: list[str] = ["the", "three", "little", "pigs"]
   |                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Apply an isort-style sorting to `__all__`
   |
17 | # snapshot: unsorted-dunder-all
   - __all__: list[str] = ["the", "three", "little", "pigs"]
18 + __all__: list[str] = ["little", "pigs", "the", "three"]
19 |
   |


error[RUF022]: `__all__` is not sorted
  --> src/mdtest_snippet.py:21:11
   |
21 | __all__ = ("parenthesized_item"), "in", ("an_unparenthesized_tuple")
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Apply an isort-style sorting to `__all__`
   |
20 | # snapshot: unsorted-dunder-all
   - __all__ = ("parenthesized_item"), "in", ("an_unparenthesized_tuple")
21 + __all__ = "an_unparenthesized_tuple", "in", "parenthesized_item"
22 | # snapshot: unsorted-dunder-all
   |
```

The list or tuple supplied to `__all__.extend` is sorted, including when the argument has extra
parentheses.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__.extend(["foo", "bar"])
# snapshot: unsorted-dunder-all
__all__.extend(("foo", "bar"))
# snapshot: unsorted-dunder-all
__all__.extend((((["foo", "bar"]))))

```

```snapshot
error[RUF022]: `__all__` is not sorted
  --> src/mdtest_snippet.py:23:16
   |
23 | __all__.extend(["foo", "bar"])
   |                ^^^^^^^^^^^^^^
help: Apply an isort-style sorting to `__all__`
   |
22 | # snapshot: unsorted-dunder-all
   - __all__.extend(["foo", "bar"])
23 + __all__.extend(["bar", "foo"])
24 | # snapshot: unsorted-dunder-all
   |


error[RUF022]: `__all__` is not sorted
  --> src/mdtest_snippet.py:25:16
   |
25 | __all__.extend(("foo", "bar"))
   |                ^^^^^^^^^^^^^^
help: Apply an isort-style sorting to `__all__`
   |
24 | # snapshot: unsorted-dunder-all
   - __all__.extend(("foo", "bar"))
25 + __all__.extend(("bar", "foo"))
26 | # snapshot: unsorted-dunder-all
   |


error[RUF022]: `__all__` is not sorted
  --> src/mdtest_snippet.py:27:19
   |
27 | __all__.extend((((["foo", "bar"]))))
   |                   ^^^^^^^^^^^^^^
help: Apply an isort-style sorting to `__all__`
   |
26 | # snapshot: unsorted-dunder-all
   - __all__.extend((((["foo", "bar"]))))
27 + __all__.extend((((["bar", "foo"]))))
28 |
   |
```

<!-- fmt:on -->

In a multiline list, comments remain attached to the elements they describe.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__ = [
    "d",
    "c",  # a comment regarding 'c'
    "b",
    # a comment regarding 'a':
    "a"
]

```

```snapshot
error[RUF022]: `__all__` is not sorted
  --> src/mdtest_snippet.py:30:11
   |
30 |   __all__ = [
   |  ___________^
31 | |     "d",
32 | |     "c",  # a comment regarding 'c'
33 | |     "b",
34 | |     # a comment regarding 'a':
35 | |     "a"
36 | | ]
   | |_^
help: Apply an isort-style sorting to `__all__`
   |
30 | __all__ = [
   -     "d",
31 +     # a comment regarding 'a':
32 +     "a",
33 +     "b",
34 |     "c",  # a comment regarding 'c'
   -     "b",
   -     # a comment regarding 'a':
   -     "a"
35 +     "d"
36 | ]
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Sorting follows isort-style groups: uppercase constants first, then class names, then lowercase
names.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__ = [
    "APRIL",
    "AUGUST",
    "Calendar",
    "DECEMBER",
    "Day",
    "FEBRUARY",
    "FRIDAY",
    "HTMLCalendar",
    "IllegalMonthError",
    "JANUARY",
    "JULY",
    "JUNE",
    "LocaleHTMLCalendar",
    "MARCH",
    "MAY",
    "MONDAY",
    "Month",
    "NOVEMBER",
    "OCTOBER",
    "SATURDAY",
    "SEPTEMBER",
    "SUNDAY",
    "THURSDAY",
    "TUESDAY",
    "TextCalendar",
    "WEDNESDAY",
    "calendar",
    "timegm",
    "weekday",
    "weekheader"]

```

```snapshot
error[RUF022]: `__all__` is not sorted
  --> src/mdtest_snippet.py:39:11
   |
39 |   __all__ = [
   |  ___________^
40 | |     "APRIL",
41 | |     "AUGUST",
42 | |     "Calendar",
43 | |     "DECEMBER",
44 | |     "Day",
45 | |     "FEBRUARY",
46 | |     "FRIDAY",
47 | |     "HTMLCalendar",
48 | |     "IllegalMonthError",
49 | |     "JANUARY",
50 | |     "JULY",
51 | |     "JUNE",
52 | |     "LocaleHTMLCalendar",
53 | |     "MARCH",
54 | |     "MAY",
55 | |     "MONDAY",
56 | |     "Month",
57 | |     "NOVEMBER",
58 | |     "OCTOBER",
59 | |     "SATURDAY",
60 | |     "SEPTEMBER",
61 | |     "SUNDAY",
62 | |     "THURSDAY",
63 | |     "TUESDAY",
64 | |     "TextCalendar",
65 | |     "WEDNESDAY",
66 | |     "calendar",
67 | |     "timegm",
68 | |     "weekday",
69 | |     "weekheader"]
   | |_________________^
help: Apply an isort-style sorting to `__all__`
   |
41 |     "AUGUST",
   -     "Calendar",
42 |     "DECEMBER",
   -     "Day",
43 |     "FEBRUARY",
44 |     "FRIDAY",
   -     "HTMLCalendar",
   -     "IllegalMonthError",
45 |     "JANUARY",
46 |     "JULY",
47 |     "JUNE",
   -     "LocaleHTMLCalendar",
48 |     "MARCH",
49 |     "MAY",
50 |     "MONDAY",
   -     "Month",
51 |     "NOVEMBER",
--------------------------------------------------------------------------------
57 |     "TUESDAY",
   -     "TextCalendar",
58 |     "WEDNESDAY",
59 +     "Calendar",
60 +     "Day",
61 +     "HTMLCalendar",
62 +     "IllegalMonthError",
63 +     "LocaleHTMLCalendar",
64 +     "Month",
65 +     "TextCalendar",
66 |     "calendar",
67 |     "timegm",
68 |     "weekday",
   -     "weekheader"]
69 +     "weekheader",
70 + ]
71 |
   |
```

<!-- fmt:on -->

The fix sorts a multiline list while preserving comments around its opening delimiter, entries, and
closing delimiter.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__ = [  # comment0
    # comment1
    # comment2
    "dx", "cx", "bx", "ax"  # comment3
    # comment4
    # comment5
    # comment6
]  # comment7

```

```snapshot
error[RUF022]: `__all__` is not sorted
  --> src/mdtest_snippet.py:72:11
   |
72 |   __all__ = [  # comment0
   |  ___________^
73 | |     # comment1
74 | |     # comment2
75 | |     "dx", "cx", "bx", "ax"  # comment3
76 | |     # comment4
77 | |     # comment5
78 | |     # comment6
79 | | ]  # comment7
   | |_^
help: Apply an isort-style sorting to `__all__`
   |
72 | __all__ = [  # comment0
73 +     "ax",
74 +     "bx",
75 +     "cx",
76 |     # comment1
77 |     # comment2
   -     "dx", "cx", "bx", "ax"  # comment3
78 +     "dx"  # comment3
79 |     # comment4
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A long, compact export list is sorted and reformatted with the established indentation.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__ = ["register", "lookup", "open", "EncodedFile", "BOM", "BOM_BE",
           "BOM_LE", "BOM32_BE", "BOM32_LE", "BOM64_BE", "BOM64_LE",
           "BOM_UTF8", "BOM_UTF16", "BOM_UTF16_LE", "BOM_UTF16_BE",
           "BOM_UTF32", "BOM_UTF32_LE", "BOM_UTF32_BE",
           "CodecInfo", "Codec", "IncrementalEncoder", "IncrementalDecoder",
           "StreamReader", "StreamWriter",
           "StreamReaderWriter", "StreamRecoder",
           "getencoder", "getdecoder", "getincrementalencoder",
           "getincrementaldecoder", "getreader", "getwriter",
           "encode", "decode", "iterencode", "iterdecode",
           "strict_errors", "ignore_errors", "replace_errors",
           "xmlcharrefreplace_errors",
           "backslashreplace_errors", "namereplace_errors",
           "register_error", "lookup_error"]

```

```snapshot
error[RUF022]: `__all__` is not sorted
  --> src/mdtest_snippet.py:82:11
   |
82 |   __all__ = ["register", "lookup", "open", "EncodedFile", "BOM", "BOM_BE",
   |  ___________^
83 | |            "BOM_LE", "BOM32_BE", "BOM32_LE", "BOM64_BE", "BOM64_LE",
84 | |            "BOM_UTF8", "BOM_UTF16", "BOM_UTF16_LE", "BOM_UTF16_BE",
85 | |            "BOM_UTF32", "BOM_UTF32_LE", "BOM_UTF32_BE",
86 | |            "CodecInfo", "Codec", "IncrementalEncoder", "IncrementalDecoder",
87 | |            "StreamReader", "StreamWriter",
88 | |            "StreamReaderWriter", "StreamRecoder",
89 | |            "getencoder", "getdecoder", "getincrementalencoder",
90 | |            "getincrementaldecoder", "getreader", "getwriter",
91 | |            "encode", "decode", "iterencode", "iterdecode",
92 | |            "strict_errors", "ignore_errors", "replace_errors",
93 | |            "xmlcharrefreplace_errors",
94 | |            "backslashreplace_errors", "namereplace_errors",
95 | |            "register_error", "lookup_error"]
   | |____________________________________________^
help: Apply an isort-style sorting to `__all__`
    |
81  | # snapshot: unsorted-dunder-all
    - __all__ = ["register", "lookup", "open", "EncodedFile", "BOM", "BOM_BE",
    -            "BOM_LE", "BOM32_BE", "BOM32_LE", "BOM64_BE", "BOM64_LE",
    -            "BOM_UTF8", "BOM_UTF16", "BOM_UTF16_LE", "BOM_UTF16_BE",
    -            "BOM_UTF32", "BOM_UTF32_LE", "BOM_UTF32_BE",
    -            "CodecInfo", "Codec", "IncrementalEncoder", "IncrementalDecoder",
    -            "StreamReader", "StreamWriter",
    -            "StreamReaderWriter", "StreamRecoder",
    -            "getencoder", "getdecoder", "getincrementalencoder",
    -            "getincrementaldecoder", "getreader", "getwriter",
    -            "encode", "decode", "iterencode", "iterdecode",
    -            "strict_errors", "ignore_errors", "replace_errors",
    -            "xmlcharrefreplace_errors",
    -            "backslashreplace_errors", "namereplace_errors",
    -            "register_error", "lookup_error"]
82  + __all__ = [
83  +     "BOM",
84  +     "BOM32_BE",
85  +     "BOM32_LE",
86  +     "BOM64_BE",
87  +     "BOM64_LE",
88  +     "BOM_BE",
89  +     "BOM_LE",
90  +     "BOM_UTF8",
91  +     "BOM_UTF16",
92  +     "BOM_UTF16_BE",
93  +     "BOM_UTF16_LE",
94  +     "BOM_UTF32",
95  +     "BOM_UTF32_BE",
96  +     "BOM_UTF32_LE",
97  +     "Codec",
98  +     "CodecInfo",
99  +     "EncodedFile",
100 +     "IncrementalDecoder",
101 +     "IncrementalEncoder",
102 +     "StreamReader",
103 +     "StreamReaderWriter",
104 +     "StreamRecoder",
105 +     "StreamWriter",
106 +     "backslashreplace_errors",
107 +     "decode",
108 +     "encode",
109 +     "getdecoder",
110 +     "getencoder",
111 +     "getincrementaldecoder",
112 +     "getincrementalencoder",
113 +     "getreader",
114 +     "getwriter",
115 +     "ignore_errors",
116 +     "iterdecode",
117 +     "iterencode",
118 +     "lookup",
119 +     "lookup_error",
120 +     "namereplace_errors",
121 +     "open",
122 +     "register",
123 +     "register_error",
124 +     "replace_errors",
125 +     "strict_errors",
126 +     "xmlcharrefreplace_errors",
127 + ]
128 |
    |
```

<!-- fmt:on -->

In an annotated tuple, comments remain attached to the entries they describe.

```py
# snapshot: unsorted-dunder-all
__all__: tuple[str, ...] = (  # a comment about the opening paren
    # multiline comment about "bbb" part 1
    # multiline comment about "bbb" part 2
    "bbb",
    # multiline comment about "aaa" part 1
    # multiline comment about "aaa" part 2
    "aaa",
)
```

```snapshot
error[RUF022]: `__all__` is not sorted
   --> src/mdtest_snippet.py:98:28
    |
 98 |   __all__: tuple[str, ...] = (  # a comment about the opening paren
    |  ____________________________^
 99 | |     # multiline comment about "bbb" part 1
100 | |     # multiline comment about "bbb" part 2
101 | |     "bbb",
102 | |     # multiline comment about "aaa" part 1
103 | |     # multiline comment about "aaa" part 2
104 | |     "aaa",
105 | | )
    | |_^
help: Apply an isort-style sorting to `__all__`
    |
98  | __all__: tuple[str, ...] = (  # a comment about the opening paren
99  +     # multiline comment about "aaa" part 1
100 +     # multiline comment about "aaa" part 2
101 +     "aaa",
102 |     # multiline comment about "bbb" part 1
103 |     # multiline comment about "bbb" part 2
104 |     "bbb",
    -     # multiline comment about "aaa" part 1
    -     # multiline comment about "aaa" part 2
    -     "aaa",
105 | )
    |
note: This is an unsafe fix and may change runtime behavior
```

Export names use natural sorting rather than ordinary alphabetical sorting. When the tuple has no
trailing comma, the fix does not introduce one; the original spacing before entry comments is
retained.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__ = (
    "aadvark237",
    "aadvark10092",
    "aadvark174",         # the very long whitespace span before this comment is retained
    "aadvark532"                       # the even longer whitespace span before this comment is retained
)

```

```snapshot
error[RUF022]: `__all__` is not sorted
   --> src/mdtest_snippet.py:107:11
    |
107 |   __all__ = (
    |  ___________^
108 | |     "aadvark237",
109 | |     "aadvark10092",
110 | |     "aadvark174",         # the very long whitespace span before this comment is retained
111 | |     "aadvark532"                       # the even longer whitespace span before this comment is retained
112 | | )
    | |_^
help: Apply an isort-style sorting to `__all__`
    |
107 | __all__ = (
108 +     "aadvark174",         # the very long whitespace span before this comment is retained
109 |     "aadvark237",
    -     "aadvark10092",
    -     "aadvark174",         # the very long whitespace span before this comment is retained
    -     "aadvark532"                       # the even longer whitespace span before this comment is retained
110 +     "aadvark532",                       # the even longer whitespace span before this comment is retained
111 +     "aadvark10092"
112 | )
    |
```

<!-- fmt:on -->

The fix also preserves comments on a tuple passed directly to `__all__.extend`.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__.extend((  # comment0
    # comment about foo
    "foo",  # comment about foo
    # comment about bar
    "bar"  # comment about bar
    # comment1
))  # comment2

```

```snapshot
error[RUF022]: `__all__` is not sorted
   --> src/mdtest_snippet.py:115:16
    |
115 |   __all__.extend((  # comment0
    |  ________________^
116 | |     # comment about foo
117 | |     "foo",  # comment about foo
118 | |     # comment about bar
119 | |     "bar"  # comment about bar
120 | |     # comment1
121 | | ))  # comment2
    | |_^
help: Apply an isort-style sorting to `__all__`
    |
115 | __all__.extend((  # comment0
116 +     # comment about bar
117 +     "bar",  # comment about bar
118 |     # comment about foo
    -     "foo",  # comment about foo
    -     # comment about bar
    -     "bar"  # comment about bar
119 +     "foo"  # comment about foo
120 |     # comment1
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A list passed directly to `__all__.extend` retains its entry and delimiter comments.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__.extend([  # comment0
    # comment about foo
    "foo",  # comment about foo
    # comment about bar
    "bar"  # comment about bar
    # comment1
])  # comment2

```

```snapshot
error[RUF022]: `__all__` is not sorted
   --> src/mdtest_snippet.py:124:16
    |
124 |   __all__.extend([  # comment0
    |  ________________^
125 | |     # comment about foo
126 | |     "foo",  # comment about foo
127 | |     # comment about bar
128 | |     "bar"  # comment about bar
129 | |     # comment1
130 | | ])  # comment2
    | |_^
help: Apply an isort-style sorting to `__all__`
    |
124 | __all__.extend([  # comment0
125 +     # comment about bar
126 +     "bar",  # comment about bar
127 |     # comment about foo
    -     "foo",  # comment about foo
    -     # comment about bar
    -     "bar"  # comment about bar
128 +     "foo"  # comment about foo
129 |     # comment1
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

An unsorted export list remains sortable when its entries and comments use irregular indentation.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__ = ["Style", "Treeview",
           # Extensions
           "LabeledScale", "OptionMenu",
]

```

```snapshot
error[RUF022]: `__all__` is not sorted
   --> src/mdtest_snippet.py:133:11
    |
133 |   __all__ = ["Style", "Treeview",
    |  ___________^
134 | |            # Extensions
135 | |            "LabeledScale", "OptionMenu",
136 | | ]
    | |_^
help: Apply an isort-style sorting to `__all__`
    |
132 | # snapshot: unsorted-dunder-all
    - __all__ = ["Style", "Treeview",
    -            # Extensions
    -            "LabeledScale", "OptionMenu",
133 + __all__ = [
134 +     # Extensions
135 +     "LabeledScale",
136 +     "OptionMenu",
137 +     "Style",
138 +     "Treeview",
139 | ]
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

The fix also restores ordinary indentation for a compact multiline list.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__ = ["Awaitable", "Coroutine",
           "AsyncIterable", "AsyncIterator", "AsyncGenerator",
           ]

```

```snapshot
error[RUF022]: `__all__` is not sorted
   --> src/mdtest_snippet.py:139:11
    |
139 |   __all__ = ["Awaitable", "Coroutine",
    |  ___________^
140 | |            "AsyncIterable", "AsyncIterator", "AsyncGenerator",
141 | |            ]
    | |____________^
help: Apply an isort-style sorting to `__all__`
    |
138 | # snapshot: unsorted-dunder-all
    - __all__ = ["Awaitable", "Coroutine",
    -            "AsyncIterable", "AsyncIterator", "AsyncGenerator",
    -            ]
139 + __all__ = [
140 +     "AsyncGenerator",
141 +     "AsyncIterable",
142 +     "AsyncIterator",
143 +     "Awaitable",
144 +     "Coroutine",
145 + ]
146 |
    |
```

<!-- fmt:on -->

A closing delimiter at a different indentation is aligned by the fix.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__ = [
    "foo",
    "bar",
    "baz",
    ]

```

```snapshot
error[RUF022]: `__all__` is not sorted
   --> src/mdtest_snippet.py:144:11
    |
144 |   __all__ = [
    |  ___________^
145 | |     "foo",
146 | |     "bar",
147 | |     "baz",
148 | |     ]
    | |_____^
help: Apply an isort-style sorting to `__all__`
    |
144 | __all__ = [
    -     "foo",
145 |     "bar",
146 |     "baz",
147 +     "foo",
148 |     ]
    |
```

<!-- fmt:on -->

A parenthesized item in a multiline tuple is reported without a fix.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__ = (
    "look",
    (
        "a_veeeeeeeeeeeeeeeeeeery_long_parenthesized_item"
    ),
)

```

```snapshot
error[RUF022]: `__all__` is not sorted
   --> src/mdtest_snippet.py:151:11
    |
151 |   __all__ = (
    |  ___________^
152 | |     "look",
153 | |     (
154 | |         "a_veeeeeeeeeeeeeeeeeeery_long_parenthesized_item"
155 | |     ),
156 | | )
    | |_^
help: Apply an isort-style sorting to `__all__`
```

<!-- fmt:on -->

The same limitation applies to nested parentheses.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__ = (
    "b",
    ((
        "c"
    )),
    "a"
)

```

```snapshot
error[RUF022]: `__all__` is not sorted
   --> src/mdtest_snippet.py:159:11
    |
159 |   __all__ = (
    |  ___________^
160 | |     "b",
161 | |     ((
162 | |         "c"
163 | |     )),
164 | |     "a"
165 | | )
    | |_^
help: Apply an isort-style sorting to `__all__`
```

<!-- fmt:on -->

Implicitly concatenated string items are reported without a fix.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__ = ("don't" "care" "about", "__all__" "with", "concatenated" "strings")

```

```snapshot
error[RUF022]: `__all__` is not sorted
   --> src/mdtest_snippet.py:168:11
    |
168 | __all__ = ("don't" "care" "about", "__all__" "with", "concatenated" "strings")
    |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Apply an isort-style sorting to `__all__`
```

<!-- fmt:on -->

A multiline tuple keeps its trailing comma.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__ = (
    "loads",
    "dumps",)

```

```snapshot
error[RUF022]: `__all__` is not sorted
   --> src/mdtest_snippet.py:171:11
    |
171 |   __all__ = (
    |  ___________^
172 | |     "loads",
173 | |     "dumps",)
    | |_____________^
help: Apply an isort-style sorting to `__all__`
    |
171 | __all__ = (
172 +     "dumps",
173 |     "loads",
    -     "dumps",)
174 + )
175 |
    |
```

<!-- fmt:on -->

A multiline list keeps a trailing comma as well.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__ = [
    "loads",
    "dumps"       ,     ]

```

```snapshot
error[RUF022]: `__all__` is not sorted
   --> src/mdtest_snippet.py:176:11
    |
176 |   __all__ = [
    |  ___________^
177 | |     "loads",
178 | |     "dumps"       ,     ]
    | |_________________________^
help: Apply an isort-style sorting to `__all__`
    |
176 | __all__ = [
    -     "loads",
    -     "dumps"       ,     ]
177 +     "dumps",
178 +     "loads"       ,     ]
179 |
    |
```

<!-- fmt:on -->

Comments separated from the final entry and its comma remain in the sorted list.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__ = ['xp', 'yp',
                'canvas'

                # very strangely placed comment

                ,

                # another strangely placed comment
                ]

```

```snapshot
error[RUF022]: `__all__` is not sorted
   --> src/mdtest_snippet.py:181:11
    |
181 |   __all__ = ['xp', 'yp',
    |  ___________^
182 | |                 'canvas'
183 | |
184 | |                 # very strangely placed comment
185 | |
186 | |                 ,
187 | |
188 | |                 # another strangely placed comment
189 | |                 ]
    | |_________________^
help: Apply an isort-style sorting to `__all__`
    |
180 | # snapshot: unsorted-dunder-all
    - __all__ = ['xp', 'yp',
    -                 'canvas'
181 + __all__ = [
182 +     'canvas',
183 +     'xp',
184 +     'yp'
185 |
    |
```

<!-- fmt:on -->

Comments between tuple entries and their commas are retained.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__ = (
    "foo"
    # strange comment 1
    ,
    # comment about bar
    "bar"
    # strange comment 2
    ,
)

```

```snapshot
error[RUF022]: `__all__` is not sorted
   --> src/mdtest_snippet.py:192:11
    |
192 |   __all__ = (
    |  ___________^
193 | |     "foo"
194 | |     # strange comment 1
195 | |     ,
196 | |     # comment about bar
197 | |     "bar"
198 | |     # strange comment 2
199 | |     ,
200 | | )
    | |_^
help: Apply an isort-style sorting to `__all__`
    |
192 | __all__ = (
    -     "foo"
193 |     # strange comment 1
    -     ,
194 |     # comment about bar
    -     "bar"
195 +     "bar",
196 +     "foo"
197 |     # strange comment 2
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Comments around the opening and closing delimiters, entries, and commas are retained in the
reordered tuple.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__ = (  # comment about the opening paren
    # multiline strange comment 0a
    # multiline strange comment 0b
    "foo"  # inline comment about foo
    # multiline strange comment 1a
    # multiline strange comment 1b
    ,  # comment about the comma??
    # comment about bar part a
    # comment about bar part b
    "bar"  # inline comment about bar
    # strange multiline comment comment 2a
    # strange multiline comment 2b
    ,
    # strange multiline comment 3a
    # strange multiline comment 3b
)  # comment about the closing paren

```

```snapshot
error[RUF022]: `__all__` is not sorted
   --> src/mdtest_snippet.py:203:11
    |
203 |   __all__ = (  # comment about the opening paren
    |  ___________^
204 | |     # multiline strange comment 0a
205 | |     # multiline strange comment 0b
206 | |     "foo"  # inline comment about foo
207 | |     # multiline strange comment 1a
208 | |     # multiline strange comment 1b
209 | |     ,  # comment about the comma??
210 | |     # comment about bar part a
211 | |     # comment about bar part b
212 | |     "bar"  # inline comment about bar
213 | |     # strange multiline comment comment 2a
214 | |     # strange multiline comment 2b
215 | |     ,
216 | |     # strange multiline comment 3a
217 | |     # strange multiline comment 3b
218 | | )  # comment about the closing paren
    | |_^
help: Apply an isort-style sorting to `__all__`
    |
203 | __all__ = (  # comment about the opening paren
    -     # multiline strange comment 0a
    -     # multiline strange comment 0b
    -     "foo"  # inline comment about foo
204 |     # multiline strange comment 1a
205 |     # multiline strange comment 1b
    -     ,  # comment about the comma??
206 +       # comment about the comma??
207 |     # comment about bar part a
208 |     # comment about bar part b
    -     "bar"  # inline comment about bar
209 +     "bar",  # inline comment about bar
210 +     # multiline strange comment 0a
211 +     # multiline strange comment 0b
212 +     "foo"  # inline comment about foo
213 |     # strange multiline comment comment 2a
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Accepted export declarations

Empty, single-item, and already sorted export sequences are accepted.

<!-- fmt:off -->

```py

__all__ = ()
__all__ = []
__all__ = ("single_item",)
__all__ = (
    "single_item_multiline",
)
__all__ = ["single_item",]
__all__ = ["single_item_no_trailing_comma"]
__all__ = [
    "single_item_multiline_no_trailing_comma"
]
__all__ = ("not_a_tuple_just_a_string")
__all__ = ["a", "b", "c", "d"]
__all__ += ["e", "f", "g"]
__all__ = ("a", "b", "c", "d")

```

<!-- fmt:on -->

Sorted additions inside conditionals are accepted.

```py
if bool():
    __all__ += ("e", "f", "g")
else:
    __all__ += ["alpha", "omega"]
```

An `__all__` binding inside a class is outside the module-level check.

```py
class IntroducesNonModuleScope:
    __all__ = ("b", "a", "e", "d")
    __all__ = ["b", "a", "e", "d"]
    __all__ += ["foo", "bar", "antipasti"]
    __all__.extend(["zebra", "giraffe", "antelope"])
```

Sets, dictionaries, non-string entries, and an effectively empty tuple are accepted.

```py
__all__ = {"look", "a", "set"}
__all__ = {"very": "strange", "not": "sorted", "we don't": "care"}
["not", "an", "assignment", "just", "an", "expression"]
__all__ = (9, 8, 7)
__all__ = (  # This is just an empty tuple,
    # but,
    # it's very well
)  # documented
```

Appending one name and extending by sorted names are accepted.

```py
__all__.append("foo")
__all__.extend(["bar", "foo"])
__all__.extend(
    [
        "bar",  # comment0
        "foo",  # comment1
    ]
)
__all__.extend(("bar", "foo"))
__all__.extend(
    (
        "bar",
        "foo",
    )
)
```

Duplicate elements and their attached comments retain their order.

```py
__all__ = (
    "duplicate_element",  # comment1
    "duplicate_element",  # comment3
    "duplicate_element",  # comment2
    "duplicate_element",  # comment0
)
```

Other expressions and sequences containing nested non-string values are not reported.

<!-- fmt:off -->

```py
__all__ =[
    []
]
__all__ [
    ()
]
__all__ = (
    ()
)
__all__ = (
    []
)
__all__ = (
    (),
)
__all__ = (
    [],
)
__all__ = (
    "foo", [], "bar"
)
__all__ = [
    "foo", (), "bar"
]

__all__ = "foo", "an" "implicitly_concatenated_second_item", not_a_string_literal

```

<!-- fmt:on -->

## Comments around exports and delimiters

The unsafe fix sorts entries while preserving comments attached to entries and surrounding delimiters.

<!-- fmt:off -->

```py
# snapshot: unsorted-dunder-all
__all__ = (
    "d0",
    "c0",  # a comment regarding 'c0'
    "b0",
    # a comment regarding 'a0':
    "a0"
)
```

```snapshot
error[RUF022]: `__all__` is not sorted
 --> src/mdtest_snippet.py:2:11
  |
2 |   __all__ = (
  |  ___________^
3 | |     "d0",
4 | |     "c0",  # a comment regarding 'c0'
5 | |     "b0",
6 | |     # a comment regarding 'a0':
7 | |     "a0"
8 | | )
  | |_^
help: Apply an isort-style sorting to `__all__`
  |
2 | __all__ = (
  -     "d0",
3 +     # a comment regarding 'a0':
4 +     "a0",
5 +     "b0",
6 |     "c0",  # a comment regarding 'c0'
  -     "b0",
  -     # a comment regarding 'a0':
  -     "a0"
7 +     "d0"
8 | )
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

The rewrite sorts irregularly indented assignments and preserves comments between entries.

<!-- fmt:off -->

```py
# comment0
# snapshot: unsorted-dunder-all
__all__ = ("d", "a",  # comment1
           # comment2
           "f", "b",
                                        "strangely",  # comment3
            # comment4
    "formatted",
    # comment5
)  # comment6
# comment7
```

```snapshot
error[RUF022]: `__all__` is not sorted
  --> src/mdtest_snippet.py:11:11
   |
11 |   __all__ = ("d", "a",  # comment1
   |  ___________^
12 | |            # comment2
13 | |            "f", "b",
14 | |                                         "strangely",  # comment3
15 | |             # comment4
16 | |     "formatted",
17 | |     # comment5
18 | | )  # comment6
   | |_^
help: Apply an isort-style sorting to `__all__`
   |
10 | # snapshot: unsorted-dunder-all
   - __all__ = ("d", "a",  # comment1
   -            # comment2
   -            "f", "b",
   -                                         "strangely",  # comment3
   -             # comment4
11 + __all__ = (
12 +     "a",
13 +     "b",
14 +     "d",  # comment1
15 +     # comment2
16 +     "f",
17 +     # comment4
18 |     "formatted",
19 +     "strangely",  # comment3
20 |     # comment5
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

The same behavior applies when a tuple or list is passed to `extend`.

<!-- fmt:off -->

```py
__all__.extend(  # comment0
    # snapshot: unsorted-dunder-all # comment1
    (  # comment2
        # comment about foo
        "foo",  # comment about foo
        # comment about bar
        "bar"  # comment about bar
        # comment3
    )  # comment4
)  # comment2
```

```snapshot
error[RUF022]: `__all__` is not sorted
  --> src/mdtest_snippet.py:22:5
   |
22 | /     (  # comment2
23 | |         # comment about foo
24 | |         "foo",  # comment about foo
25 | |         # comment about bar
26 | |         "bar"  # comment about bar
27 | |         # comment3
28 | |     )  # comment4
   | |_____^
help: Apply an isort-style sorting to `__all__`
   |
22 |     (  # comment2
23 +         # comment about bar
24 +         "bar",  # comment about bar
25 |         # comment about foo
   -         "foo",  # comment about foo
   -         # comment about bar
   -         "bar"  # comment about bar
26 +         "foo"  # comment about foo
27 |         # comment3
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
__all__.extend(  # comment0
    # snapshot: unsorted-dunder-all # comment1
    [  # comment2
        # comment about foo
        "foo",  # comment about foo
        # comment about bar
        "bar"  # comment about bar
        # comment3
    ]  # comment4
)  # comment2
```

```snapshot
error[RUF022]: `__all__` is not sorted
  --> src/mdtest_snippet.py:32:5
   |
32 | /     [  # comment2
33 | |         # comment about foo
34 | |         "foo",  # comment about foo
35 | |         # comment about bar
36 | |         "bar"  # comment about bar
37 | |         # comment3
38 | |     ]  # comment4
   | |_____^
help: Apply an isort-style sorting to `__all__`
   |
32 |     [  # comment2
33 +         # comment about bar
34 +         "bar",  # comment about bar
35 |         # comment about foo
   -         "foo",  # comment about foo
   -         # comment about bar
   -         "bar"  # comment about bar
36 +         "foo"  # comment about foo
37 |         # comment3
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
