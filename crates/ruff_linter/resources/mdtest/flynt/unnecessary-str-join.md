# `unnecessary-str-join` (`FLY002`)

```toml
target-version = "py315"
lint.select = ["FLY002"]
```

## Fixed-length joins and interpolated strings

A literal separator and a fixed-length list can be replaced with an interpolated string. Literal
pieces stay outside replacement fields, and an empty separator adds no characters.

```py
import secrets
from random import random, choice

a = "Hello"
# snapshot: unnecessary-str-join
ok1 = " ".join([a, " World"])  # trailing comment
# snapshot: unnecessary-str-join
ok2 = "".join(["Finally, ", a, " World"])
```

```snapshot
error[FLY002]: Consider `f"{a}  World"` instead of string join
 --> src/mdtest_snippet.py:6:7
  |
6 | ok1 = " ".join([a, " World"])  # trailing comment
  |       ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `f"{a}  World"`
  |
5 | # snapshot: unnecessary-str-join
  - ok1 = " ".join([a, " World"])  # trailing comment
6 + ok1 = f"{a}  World"  # trailing comment
7 | # snapshot: unnecessary-str-join
  |
note: This is an unsafe fix and may change runtime behavior

error[FLY002]: Consider `f"Finally, {a} World"` instead of string join
 --> src/mdtest_snippet.py:8:7
  |
8 | ok2 = "".join(["Finally, ", a, " World"])
  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `f"Finally, {a} World"`
  |
7 | # snapshot: unnecessary-str-join
  - ok2 = "".join(["Finally, ", a, " World"])
8 + ok2 = f"Finally, {a} World"
9 | # snapshot: unnecessary-str-join
  |
note: This is an unsafe fix and may change runtime behavior
```

When every element is a string literal, the fix folds a tuple into a plain string literal instead.

```py
# snapshot: unnecessary-str-join
ok3 = "x".join(("1", "2", "3"))
```

```snapshot
error[FLY002]: Consider `"1x2x3"` instead of string join
  --> src/mdtest_snippet.py:10:7
   |
10 | ok3 = "x".join(("1", "2", "3"))
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `"1x2x3"`
   |
9  | # snapshot: unnecessary-str-join
   - ok3 = "x".join(("1", "2", "3"))
10 + ok3 = "1x2x3"
11 | # snapshot: unnecessary-str-join
   |
note: This is an unsafe fix and may change runtime behavior
```

The fix is unsafe: interpolation can format non-string values, whereas the original join would raise
an error for them.

```py
# snapshot: unnecessary-str-join
ok4 = "y".join([1, 2, 3])
```

```snapshot
error[FLY002]: Consider `f"{1}y{2}y{3}"` instead of string join
  --> src/mdtest_snippet.py:12:7
   |
12 | ok4 = "y".join([1, 2, 3])
   |       ^^^^^^^^^^^^^^^^^^^
help: Replace with `f"{1}y{2}y{3}"`
   |
11 | # snapshot: unnecessary-str-join
   - ok4 = "y".join([1, 2, 3])
12 + ok4 = f"{1}y{2}y{3}"
13 | # snapshot: unnecessary-str-join
   |
note: This is an unsafe fix and may change runtime behavior
```

Simple function and attribute calls can become replacement fields without duplicating the calls.

```py
# snapshot: unnecessary-str-join
ok5 = "a".join([random(), random()])
# snapshot: unnecessary-str-join
ok6 = "a".join([secrets.token_urlsafe(), secrets.token_hex()])
```

```snapshot
error[FLY002]: Consider `f"{random()}a{random()}"` instead of string join
  --> src/mdtest_snippet.py:14:7
   |
14 | ok5 = "a".join([random(), random()])
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `f"{random()}a{random()}"`
   |
13 | # snapshot: unnecessary-str-join
   - ok5 = "a".join([random(), random()])
14 + ok5 = f"{random()}a{random()}"
15 | # snapshot: unnecessary-str-join
   |
note: This is an unsafe fix and may change runtime behavior

error[FLY002]: Consider `f"{secrets.token_urlsafe()}a{secrets.token_hex()}"` instead of string join
  --> src/mdtest_snippet.py:16:7
   |
16 | ok6 = "a".join([secrets.token_urlsafe(), secrets.token_hex()])
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `f"{secrets.token_urlsafe()}a{secrets.token_hex()}"`
   |
15 | # snapshot: unnecessary-str-join
   - ok6 = "a".join([secrets.token_urlsafe(), secrets.token_hex()])
16 + ok6 = f"{secrets.token_urlsafe()}a{secrets.token_hex()}"
17 | nok1 = "x".join({"4", "5", "yee"})  # ok
   |
note: This is an unsafe fix and may change runtime behavior
```

Sets, nonliteral separators, nonliteral iterables, starred elements, calls with arguments, generators,
and existing f-strings are not converted.

```py
nok1 = "x".join({"4", "5", "yee"})  # ok
nok2 = a.join(["1", "2", "3"])  # ok
nok3 = "a".join(a)  # ok
nok4 = "a".join([a, a, *a])  # ok
nok5 = "a".join([choice("flarp")])  # ok
nok6 = "a".join(x for x in "feefoofum")  # ok
nok7 = "a".join([f"foo{8}", "bar"])  # ok
```

**Newlines in raw string literals.**

Joining string literals with a newline produces a raw triple-quoted literal when the first element
is raw. The first element uses single quotes even though this file prefers double quotes; the fix
preserves the element's delimiter. Because the replacement spans multiple lines, the diagnostic and help use the generic
f-string wording. If both triple-quote delimiters occur in the content, no valid raw delimiter can
be chosen, so the rule leaves the join unchanged. See [#19887](https://github.com/astral-sh/ruff/issues/19887).

<!-- fmt:off -->

```py
# snapshot: unnecessary-str-join
nok8 = '\n'.join([r'line1','line2'])
```

<!-- fmt:on -->

```snapshot
error[FLY002]: Consider f-string instead of string join
  --> src/mdtest_snippet.py:25:8
   |
25 | nok8 = '\n'.join([r'line1','line2'])
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with f-string
   |
24 | # snapshot: unnecessary-str-join
   - nok8 = '\n'.join([r'line1','line2'])
25 + nok8 = r'''line1
26 + line2'''
27 | nok9 = "\n".join([r"raw string", '<""">', "<'''>"])  # ok
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
nok9 = "\n".join([r"raw string", '<""">', "<'''>"])  # ok
```

If the join immediately follows `return`, the replacement inserts the space needed to separate the
keyword from the expression. See
[#7197](https://github.com/astral-sh/ruff/issues/7197).

<!-- fmt:off -->

```py
def create_file_public_url(url, filename):
    # snapshot: unnecessary-str-join
    return''.join([url, filename])
```

<!-- fmt:on -->

```snapshot
error[FLY002]: Consider `f"{url}{filename}"` instead of string join
  --> src/mdtest_snippet.py:29:11
   |
29 |     return''.join([url, filename])
   |           ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `f"{url}{filename}"`
   |
28 |     # snapshot: unnecessary-str-join
   -     return''.join([url, filename])
29 +     return f"{url}{filename}"
30 | # snapshot: unnecessary-str-join
   |
note: This is an unsafe fix and may change runtime behavior
```

The fix chooses a delimiter that does not conflict with a literal quote in the joined elements. If
both quote styles appear, the rule leaves the join unchanged. See
[#19837](https://github.com/astral-sh/ruff/issues/19837).

```py
# snapshot: unnecessary-str-join
nok10 = "".join((foo, '"'))
```

```snapshot
error[FLY002]: Consider `f'{foo}"'` instead of string join
  --> src/mdtest_snippet.py:31:9
   |
31 | nok10 = "".join((foo, '"'))
   |         ^^^^^^^^^^^^^^^^^^^
help: Replace with `f'{foo}"'`
   |
30 | # snapshot: unnecessary-str-join
   - nok10 = "".join((foo, '"'))
31 + nok10 = f'{foo}"'
32 | # snapshot: unnecessary-str-join
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-str-join
nok11 = ''.join((foo, "'"))
```

<!-- fmt:on -->

```snapshot
error[FLY002]: Consider `f"{foo}'"` instead of string join
  --> src/mdtest_snippet.py:33:9
   |
33 | nok11 = ''.join((foo, "'"))
   |         ^^^^^^^^^^^^^^^^^^^
help: Replace with `f"{foo}'"`
   |
32 | # snapshot: unnecessary-str-join
   - nok11 = ''.join((foo, "'"))
33 + nok11 = f"{foo}'"
34 | nok12 = ''.join([foo, "'", '"'])  # ok
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
nok12 = ''.join([foo, "'", '"'])  # ok
```

<!-- fmt:on -->

```py
nok13 = "".join([foo, "'", '"'])  # ok
```

## Raw string literals (#21082)

When the first literal is raw, the fix preserves the raw prefix (switching quote style if needed)
whenever the joined value can be represented as a raw literal without syntax errors or value
changes, and falls back to an escaped non-raw string literal otherwise.

```py
# snapshot: unnecessary-str-join
raw_quote = "".join((r"", '"'))
# snapshot: unnecessary-str-join
raw_both_quotes = "".join((r"", '"', "'"))
# snapshot: unnecessary-str-join
raw_trailing_backslash = "".join((r"", "\\"))
# snapshot: unnecessary-str-join
raw_three_backslashes = "".join((r"", "\\\\\\"))
# snapshot: unnecessary-str-join
raw_even_backslashes = "".join((r"", "\\\\"))
# snapshot: unnecessary-str-join
raw_escaped_r = "".join((r"", "\\r"))
# snapshot: unnecessary-str-join
raw_carriage_return = "".join((r"", "\r"))
# snapshot: unnecessary-str-join
raw_null_byte = "".join((r"", "\0"))
# snapshot: unnecessary-str-join
raw_triple_trailing_quote = "".join((r"""prefix""", '"'))
# snapshot: unnecessary-str-join
raw_injection = "".join((r"", r'".__class__.__name__, 0xA, sep="~'))
```

```snapshot
error[FLY002]: Consider `r'"'` instead of string join
 --> src/mdtest_snippet.py:2:13
  |
2 | raw_quote = "".join((r"", '"'))
  |             ^^^^^^^^^^^^^^^^^^^
help: Replace with `r'"'`
  |
1 | # snapshot: unnecessary-str-join
  - raw_quote = "".join((r"", '"'))
2 + raw_quote = r'"'
3 | # snapshot: unnecessary-str-join
  |
note: This is an unsafe fix and may change runtime behavior

error[FLY002]: Consider `"\"'"` instead of string join
 --> src/mdtest_snippet.py:4:19
  |
4 | raw_both_quotes = "".join((r"", '"', "'"))
  |                   ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `"\"'"`
  |
3 | # snapshot: unnecessary-str-join
  - raw_both_quotes = "".join((r"", '"', "'"))
4 + raw_both_quotes = "\"'"
5 | # snapshot: unnecessary-str-join
  |
note: This is an unsafe fix and may change runtime behavior

error[FLY002]: Consider `"\\"` instead of string join
 --> src/mdtest_snippet.py:6:26
  |
6 | raw_trailing_backslash = "".join((r"", "\\"))
  |                          ^^^^^^^^^^^^^^^^^^^^
help: Replace with `"\\"`
  |
5 | # snapshot: unnecessary-str-join
  - raw_trailing_backslash = "".join((r"", "\\"))
6 + raw_trailing_backslash = "\\"
7 | # snapshot: unnecessary-str-join
  |
note: This is an unsafe fix and may change runtime behavior

error[FLY002]: Consider `"\\\\\\"` instead of string join
 --> src/mdtest_snippet.py:8:25
  |
8 | raw_three_backslashes = "".join((r"", "\\\\\\"))
  |                         ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `"\\\\\\"`
  |
7 | # snapshot: unnecessary-str-join
  - raw_three_backslashes = "".join((r"", "\\\\\\"))
8 + raw_three_backslashes = "\\\\\\"
9 | # snapshot: unnecessary-str-join
  |
note: This is an unsafe fix and may change runtime behavior

error[FLY002]: Consider `r"\\"` instead of string join
  --> src/mdtest_snippet.py:10:24
   |
10 | raw_even_backslashes = "".join((r"", "\\\\"))
   |                        ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `r"\\"`
   |
9  | # snapshot: unnecessary-str-join
   - raw_even_backslashes = "".join((r"", "\\\\"))
10 + raw_even_backslashes = r"\\"
11 | # snapshot: unnecessary-str-join
   |
note: This is an unsafe fix and may change runtime behavior

error[FLY002]: Consider `r"\r"` instead of string join
  --> src/mdtest_snippet.py:12:17
   |
12 | raw_escaped_r = "".join((r"", "\\r"))
   |                 ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `r"\r"`
   |
11 | # snapshot: unnecessary-str-join
   - raw_escaped_r = "".join((r"", "\\r"))
12 + raw_escaped_r = r"\r"
13 | # snapshot: unnecessary-str-join
   |
note: This is an unsafe fix and may change runtime behavior

error[FLY002]: Consider `"\r"` instead of string join
  --> src/mdtest_snippet.py:14:23
   |
14 | raw_carriage_return = "".join((r"", "\r"))
   |                       ^^^^^^^^^^^^^^^^^^^^
help: Replace with `"\r"`
   |
13 | # snapshot: unnecessary-str-join
   - raw_carriage_return = "".join((r"", "\r"))
14 + raw_carriage_return = "\r"
15 | # snapshot: unnecessary-str-join
   |
note: This is an unsafe fix and may change runtime behavior

error[FLY002]: Consider `"\x00"` instead of string join
  --> src/mdtest_snippet.py:16:17
   |
16 | raw_null_byte = "".join((r"", "\0"))
   |                 ^^^^^^^^^^^^^^^^^^^^
help: Replace with `"\x00"`
   |
15 | # snapshot: unnecessary-str-join
   - raw_null_byte = "".join((r"", "\0"))
16 + raw_null_byte = "\x00"
17 | # snapshot: unnecessary-str-join
   |
note: This is an unsafe fix and may change runtime behavior

error[FLY002]: Consider `r'''prefix"'''` instead of string join
  --> src/mdtest_snippet.py:18:29
   |
18 | raw_triple_trailing_quote = "".join((r"""prefix""", '"'))
   |                             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `r'''prefix"'''`
   |
17 | # snapshot: unnecessary-str-join
   - raw_triple_trailing_quote = "".join((r"""prefix""", '"'))
18 + raw_triple_trailing_quote = r'''prefix"'''
19 | # snapshot: unnecessary-str-join
   |
note: This is an unsafe fix and may change runtime behavior

error[FLY002]: Consider `r'".__class__.__name__, 0xA, sep="~'` instead of string join
  --> src/mdtest_snippet.py:20:17
   |
20 | raw_injection = "".join((r"", r'".__class__.__name__, 0xA, sep="~'))
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `r'".__class__.__name__, 0xA, sep="~'`
   |
19 | # snapshot: unnecessary-str-join
   - raw_injection = "".join((r"", r'".__class__.__name__, 0xA, sep="~'))
20 + raw_injection = r'".__class__.__name__, 0xA, sep="~'
   |
note: This is an unsafe fix and may change runtime behavior
```
