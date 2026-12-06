# `unnecessary-regular-expression` (`RUF055`)

```toml
target-version = "py315"
lint.preview = true
lint.select = ["RUF055"]
```

## `re.prefixmatch`

`re.prefixmatch` anchors its pattern at the start of the string, so a plain string pattern used in
a truth-value context can be replaced with `str.startswith`.

```py
import re

source = "abc"

if re.prefixmatch("abc", source):  # snapshot: unnecessary-regular-expression
    pass

# A match object used outside a truth-value context cannot be replaced.
re.prefixmatch("abc", source)
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
 --> src/mdtest_snippet.py:5:4
  |
5 | if re.prefixmatch("abc", source):  # snapshot: unnecessary-regular-expression
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `source.startswith("abc")`
  |
4 |
  - if re.prefixmatch("abc", source):  # snapshot: unnecessary-regular-expression
5 + if source.startswith("abc"):  # snapshot: unnecessary-regular-expression
6 |     pass
  |
```

## Plain patterns and string methods

A literal pattern without regular-expression metacharacters can use a string method instead.

```py
import re

s = "str"

# snapshot: unnecessary-regular-expression
re.sub("abc", "", s)
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
 --> src/mdtest_snippet.py:6:1
  |
6 | re.sub("abc", "", s)
  | ^^^^^^^^^^^^^^^^^^^^
help: Replace with `s.replace("abc", "")`
  |
5 | # snapshot: unnecessary-regular-expression
  - re.sub("abc", "", s)
6 + s.replace("abc", "")
7 | def dashrepl(matchobj):
  |
```

A callable replacement is outside this check.

```py
def dashrepl(matchobj):
    if matchobj.group(0) == "-":
        return " "
    else:
        return "-"


re.sub("-", dashrepl, "pro----gram-files")
```

A match used as an `if` condition can use `startswith`; retaining the match object or using an
assignment expression is accepted.

```py
# snapshot: unnecessary-regular-expression
if re.match("abc", s):
    pass
if m := re.match("abc", s):  # this should *not* be replaced
    pass
re.match("abc", s)  # this should not be replaced because match returns a Match
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:16:4
   |
16 | if re.match("abc", s):
   |    ^^^^^^^^^^^^^^^^^^
help: Replace with `s.startswith("abc")`
   |
15 | # snapshot: unnecessary-regular-expression
   - if re.match("abc", s):
16 + if s.startswith("abc"):
17 |     pass
   |
```

A search used as a condition becomes a membership test. A search whose match object is used
directly is accepted.

```py
# snapshot: unnecessary-regular-expression
if re.search("abc", s):
    pass
re.search("abc", s)  # this should not be replaced
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:22:4
   |
22 | if re.search("abc", s):
   |    ^^^^^^^^^^^^^^^^^^^
help: Replace with `"abc" in s`
   |
21 | # snapshot: unnecessary-regular-expression
   - if re.search("abc", s):
22 + if "abc" in s:
23 |     pass
   |
```

A full match used as a condition becomes a string comparison.

```py
# snapshot: unnecessary-regular-expression
if re.fullmatch("abc", s):
    pass
re.fullmatch("abc", s)  # this should not be replaced
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:26:4
   |
26 | if re.fullmatch("abc", s):
   |    ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `s == "abc"`
   |
25 | # snapshot: unnecessary-regular-expression
   - if re.fullmatch("abc", s):
26 + if s == "abc":
27 |     pass
   |
```

A plain split pattern becomes a string `split` call.

```py
# snapshot: unnecessary-regular-expression
re.split("abc", s)
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:30:1
   |
30 | re.split("abc", s)
   | ^^^^^^^^^^^^^^^^^^
help: Replace with `s.split("abc")`
   |
29 | # snapshot: unnecessary-regular-expression
   - re.split("abc", s)
30 + s.split("abc")
31 | re.sub("ab[c]", "", s)
   |
```

Patterns containing regular-expression metacharacters are not replaced.

```py
re.sub("ab[c]", "", s)
re.match("ab[c]", s)
re.search("ab[c]", s)
re.fullmatch("ab[c]", s)
re.split("ab[c]", s)
```

The same applies to punctuation, quantifiers, groups, alternatives, and escapes in raw patterns.

```py
re.sub(r"abc.", "", s)
re.sub(r"^abc", "", s)
re.sub(r"abc$", "", s)
re.sub(r"abc*", "", s)
re.sub(r"abc+", "", s)
re.sub(r"abc?", "", s)
re.sub(r"abc{2,3}", "", s)
re.sub(r"abc\n", "", s)  # this one could be fixed but is not currently
re.sub(r"abc|def", "", s)
re.sub(r"(a)bc", "", s)
re.sub(r"a)bc", "", s)  # https://github.com/astral-sh/ruff/issues/15316
```

Extra flags or a split limit prevent the replacement.

```py
re.sub("abc", "", s, flags=re.A)
re.match("abc", s, flags=re.I)
re.search("abc", s, flags=re.L)
re.fullmatch("abc", s, flags=re.M)
re.split("abc", s, maxsplit=2)
```

Removing comments inside the replaced call makes its fix unsafe.

```py
# snapshot: unnecessary-regular-expression
re.sub(
    # pattern
    "abc",
    # repl
    "",
    s,  # string
)
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:53:1
   |
53 | / re.sub(
54 | |     # pattern
55 | |     "abc",
56 | |     # repl
57 | |     "",
58 | |     s,  # string
59 | | )
   | |_^
help: Replace with `s.replace("abc", "")`
   |
52 | # snapshot: unnecessary-regular-expression
   - re.sub(
   -     # pattern
   -     "abc",
   -     # repl
   -     "",
   -     s,  # string
   - )
53 + s.replace("abc", "")
54 | re.sub(r"a", r"\g<0>\g<0>\g<0>", "a")
   |
note: This is an unsafe fix and may change runtime behavior
```

Backreferences and unsupported replacement escapes are accepted.

```py
re.sub(r"a", r"\g<0>\g<0>\g<0>", "a")
re.sub(r"a", r"\1", "a")
re.sub(r"a", r"\s", "a")
```

A processed newline has a safe string-method fix. A raw newline replacement is reported without a fix.

```py
# snapshot: unnecessary-regular-expression
re.sub(r"a", "\n", "a")
# snapshot: unnecessary-regular-expression
re.sub(r"a", r"\n", "a")
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:64:1
   |
64 | re.sub(r"a", "\n", "a")
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `"a".replace(r"a", "\n")`
   |
63 | # snapshot: unnecessary-regular-expression
   - re.sub(r"a", "\n", "a")
64 + "a".replace(r"a", "\n")
65 | # snapshot: unnecessary-regular-expression
   |


error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:66:1
   |
66 | re.sub(r"a", r"\n", "a")
   | ^^^^^^^^^^^^^^^^^^^^^^^^
```

A raw bell replacement is also reported without a fix.

```py
# snapshot: unnecessary-regular-expression
re.sub(r"a", r"\a", "a")
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:68:1
   |
68 | re.sub(r"a", r"\a", "a")
   | ^^^^^^^^^^^^^^^^^^^^^^^^
```

Escaped punctuation retains its replacement spelling in both ordinary and raw strings.

```py
# snapshot: unnecessary-regular-expression
re.sub(r"a", "\?", "a")
# snapshot: unnecessary-regular-expression
re.sub(r"a", r"\?", "a")
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:70:1
   |
70 | re.sub(r"a", "\?", "a")
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `"a".replace(r"a", "\\?")`
   |
69 | # snapshot: unnecessary-regular-expression
   - re.sub(r"a", "\?", "a")
70 + "a".replace(r"a", "\\?")
71 | # snapshot: unnecessary-regular-expression
   |


error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:72:1
   |
72 | re.sub(r"a", r"\?", "a")
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `"a".replace(r"a", r"\?")`
   |
71 | # snapshot: unnecessary-regular-expression
   - re.sub(r"a", r"\?", "a")
72 + "a".replace(r"a", r"\?")
73 | # snapshot: unnecessary-regular-expression
   |
```

Raw-string quoting style is preserved in the replacement.

<!-- fmt:off -->

```py
# snapshot: unnecessary-regular-expression
re.sub(r'abc', "", s)
# snapshot: unnecessary-regular-expression
re.sub(r"""abc""", "", s)
# snapshot: unnecessary-regular-expression
re.sub(r'''abc''', "", s)

```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:74:1
   |
74 | re.sub(r'abc', "", s)
   | ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `s.replace(r'abc', "")`
   |
73 | # snapshot: unnecessary-regular-expression
   - re.sub(r'abc', "", s)
74 + s.replace(r'abc', "")
75 | # snapshot: unnecessary-regular-expression
   |


error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:76:1
   |
76 | re.sub(r"""abc""", "", s)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `s.replace(r"""abc""", "")`
   |
75 | # snapshot: unnecessary-regular-expression
   - re.sub(r"""abc""", "", s)
76 + s.replace(r"""abc""", "")
77 | # snapshot: unnecessary-regular-expression
   |


error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:78:1
   |
78 | re.sub(r'''abc''', "", s)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `s.replace(r'''abc''', "")`
   |
77 | # snapshot: unnecessary-regular-expression
   - re.sub(r'''abc''', "", s)
78 + s.replace(r'''abc''', "")
79 |
   |
```

<!-- fmt:on -->

An empty split pattern is accepted: `str.split("")` would raise while `re.split("", ...)`
succeeds.

```py
re.split("", s)
re.split(r"", s)
```

## Assigned patterns and replacements

A single assignment to a string pattern is followed.

```py
import re

pat1 = "needle"

# snapshot: unnecessary-regular-expression
re.sub(pat1, "", haystack)
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
 --> src/mdtest_snippet.py:6:1
  |
6 | re.sub(pat1, "", haystack)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `haystack.replace(pat1, "")`
  |
5 | # snapshot: unnecessary-regular-expression
  - re.sub(pat1, "", haystack)
6 + haystack.replace(pat1, "")
7 | if pat4 := pat1:
  |
```

An alias introduced by an assignment expression is not followed.

```py
if pat4 := pat1:
    re.sub(pat4, "", haystack)
```

A single assignment to the replacement string is followed as well.

```py
repl = "new"
# snapshot: unnecessary-regular-expression
re.sub(r"abc", repl, haystack)
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:11:1
   |
11 | re.sub(r"abc", repl, haystack)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `haystack.replace(r"abc", repl)`
   |
10 | # snapshot: unnecessary-regular-expression
   - re.sub(r"abc", repl, haystack)
11 + haystack.replace(r"abc", repl)
   |
```

## Comparisons with None

A search compared with `None` becomes a negated membership test.

```py
import re

s = "str"

# snapshot: unnecessary-regular-expression
re.search("abc", s) is None
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
 --> src/mdtest_snippet.py:6:1
  |
6 | re.search("abc", s) is None
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `"abc" not in s`
  |
5 | # snapshot: unnecessary-regular-expression
  - re.search("abc", s) is None
6 + "abc" not in s
7 | # snapshot: unnecessary-regular-expression
  |
```

The opposite comparison becomes a positive membership test.

```py
# snapshot: unnecessary-regular-expression
re.search("abc", s) is not None
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
 --> src/mdtest_snippet.py:8:1
  |
8 | re.search("abc", s) is not None
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `"abc" in s`
  |
7 | # snapshot: unnecessary-regular-expression
  - re.search("abc", s) is not None
8 + "abc" in s
9 | # snapshot: unnecessary-regular-expression
  |
```

A match compared with `None` becomes a negated `startswith` call.

```py
# snapshot: unnecessary-regular-expression
re.match("abc", s) is None
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:10:1
   |
10 | re.match("abc", s) is None
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `not s.startswith("abc")`
   |
9  | # snapshot: unnecessary-regular-expression
   - re.match("abc", s) is None
10 + not s.startswith("abc")
11 | # snapshot: unnecessary-regular-expression
   |
```

The opposite comparison removes the negation.

```py
# snapshot: unnecessary-regular-expression
re.match("abc", s) is not None
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:12:1
   |
12 | re.match("abc", s) is not None
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `s.startswith("abc")`
   |
11 | # snapshot: unnecessary-regular-expression
   - re.match("abc", s) is not None
12 + s.startswith("abc")
13 | # snapshot: unnecessary-regular-expression
   |
```

A full match compared with `None` becomes an inequality.

```py
# snapshot: unnecessary-regular-expression
re.fullmatch("abc", s) is None
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:14:1
   |
14 | re.fullmatch("abc", s) is None
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `s != "abc"`
   |
13 | # snapshot: unnecessary-regular-expression
   - re.fullmatch("abc", s) is None
14 + s != "abc"
15 | # snapshot: unnecessary-regular-expression
   |
```

The opposite comparison becomes an equality.

```py
# snapshot: unnecessary-regular-expression
re.fullmatch("abc", s) is not None
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:16:1
   |
16 | re.fullmatch("abc", s) is not None
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `s == "abc"`
   |
15 | # snapshot: unnecessary-regular-expression
   - re.fullmatch("abc", s) is not None
16 + s == "abc"
17 | if (
   |
```

A comment inside the replaced comparison would be deleted, so the fix is unsafe.

```py
if (
    # snapshot: unnecessary-regular-expression
    re.fullmatch(
        "a really really really really long string",
        s,
    )
    # with a comment here
    is None
):
    pass
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:19:5
   |
19 | /     re.fullmatch(
20 | |         "a really really really really long string",
21 | |         s,
22 | |     )
23 | |     # with a comment here
24 | |     is None
   | |___________^
help: Replace with `s != "a really really really really long string"`
   |
18 |     # snapshot: unnecessary-regular-expression
   -     re.fullmatch(
   -         "a really really really really long string",
   -         s,
   -     )
   -     # with a comment here
   -     is None
19 +     s != "a really really really really long string"
20 | ):
   |
note: This is an unsafe fix and may change runtime behavior
```

Comments outside the comparison are preserved and the fix remains safe.

```py
if (  # leading
    # snapshot: unnecessary-regular-expression
    re.fullmatch(
        "a really really really really long string",
        s,
    )
    is None  # trailing
):
    pass
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:29:5
   |
29 | /     re.fullmatch(
30 | |         "a really really really really long string",
31 | |         s,
32 | |     )
33 | |     is None  # trailing
   | |___________^
help: Replace with `s != "a really really really really long string"`
   |
28 |     # snapshot: unnecessary-regular-expression
   -     re.fullmatch(
   -         "a really really really really long string",
   -         s,
   -     )
   -     is None  # trailing
29 +     s != "a really really really really long string"  # trailing
30 | ):
   |
```

## Bytes patterns

Bytes patterns and replacements retain their raw-bytes spelling in the string-method fix.

```py
import re

b_src = b"abc"

# snapshot: unnecessary-regular-expression
re.sub(rb"x", b"y", b_src)
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
 --> src/mdtest_snippet.py:6:1
  |
6 | re.sub(rb"x", b"y", b_src)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `b_src.replace(rb"x", b"y")`
  |
5 | # snapshot: unnecessary-regular-expression
  - re.sub(rb"x", b"y", b_src)
6 + b_src.replace(rb"x", b"y")
7 | # snapshot: unnecessary-regular-expression
  |
```

A bytes match used as a condition becomes a `startswith` call.

```py
# snapshot: unnecessary-regular-expression
if re.match(rb"abc", b_src):
    pass
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
 --> src/mdtest_snippet.py:8:4
  |
8 | if re.match(rb"abc", b_src):
  |    ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `b_src.startswith(rb"abc")`
  |
7 | # snapshot: unnecessary-regular-expression
  - if re.match(rb"abc", b_src):
8 + if b_src.startswith(rb"abc"):
9 |     pass
  |
```

A bytes search used as a condition becomes a membership test.

```py
# snapshot: unnecessary-regular-expression
if re.search(rb"x", b_src):
    pass
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:11:4
   |
11 | if re.search(rb"x", b_src):
   |    ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `rb"x" in b_src`
   |
10 | # snapshot: unnecessary-regular-expression
   - if re.search(rb"x", b_src):
11 + if rb"x" in b_src:
12 |     pass
   |
```

A bytes split uses the corresponding method.

```py
# snapshot: unnecessary-regular-expression
re.split(rb"abc", b_src)
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
  --> src/mdtest_snippet.py:14:1
   |
14 | re.split(rb"abc", b_src)
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `b_src.split(rb"abc")`
   |
13 | # snapshot: unnecessary-regular-expression
   - re.split(rb"abc", b_src)
14 + b_src.split(rb"abc")
15 | re.sub(rb"ab[c]", b"", b_src)
   |
```

Metacharacters in bytes patterns prevent replacement.

```py
re.sub(rb"ab[c]", b"", b_src)
re.match(rb"ab[c]", b_src)
re.search(rb"ab[c]", b_src)
re.fullmatch(rb"ab[c]", b_src)
re.split(rb"ab[c]", b_src)
```

An empty bytes split pattern is accepted too.

```py
re.split(rb"", b_src)
```

## Bell replacement

The replacement string uses a hexadecimal escape for the bell character.

```py
import re

# snapshot: unnecessary-regular-expression
re.sub(r"a", "\a", "a")
```

```snapshot
error[RUF055]: Plain string pattern passed to `re` function
 --> src/mdtest_snippet.py:4:1
  |
4 | re.sub(r"a", "\a", "a")
  | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `"a".replace(r"a", "\x07")`
  |
3 | # snapshot: unnecessary-regular-expression
  - re.sub(r"a", "\a", "a")
4 + "a".replace(r"a", "\x07")
  |
```
