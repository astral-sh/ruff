# `fromisoformat-replace-z` (`FURB162`)

```toml
target-version = "py315"
lint.select = ["FURB162"]
```

## Zero-offset replacements

On Python 3.11 and later, `datetime.fromisoformat` accepts a trailing `Z`. Replacing or stripping
it before adding a zero offset is unnecessary; every fix is unsafe because the original
transformation may also change other parts of the string.

```py
from datetime import datetime

date = ""
```

<!-- fmt:off -->

```py
# snapshot: fromisoformat-replace-z
datetime.fromisoformat(date.replace("Z", "+00:00"))
# snapshot: fromisoformat-replace-z
datetime.fromisoformat(date.replace("Z", "-00:" "00"))

```

<!-- fmt:on -->

```snapshot
error[FURB162]: Unnecessary timezone replacement with zero offset
 --> src/mdtest_snippet.py:5:24
  |
5 | datetime.fromisoformat(date.replace("Z", "+00:00"))
  |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `.replace()` call
  |
4 | # snapshot: fromisoformat-replace-z
  - datetime.fromisoformat(date.replace("Z", "+00:00"))
5 + datetime.fromisoformat(date)
6 | # snapshot: fromisoformat-replace-z
  |
note: This is an unsafe fix and may change runtime behavior


error[FURB162]: Unnecessary timezone replacement with zero offset
 --> src/mdtest_snippet.py:7:24
  |
7 | datetime.fromisoformat(date.replace("Z", "-00:" "00"))
  |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `.replace()` call
  |
6 | # snapshot: fromisoformat-replace-z
  - datetime.fromisoformat(date.replace("Z", "-00:" "00"))
7 + datetime.fromisoformat(date)
8 |
  |
note: This is an unsafe fix and may change runtime behavior
```

Removing the final character and appending an offset, or stripping `Z` and concatenating offset
literals, are recognized as well.

<!-- fmt:off -->

```py
# snapshot: fromisoformat-replace-z
datetime.fromisoformat(date[:-1] + "-00")
# snapshot: fromisoformat-replace-z
datetime.fromisoformat(date[:-1:] + "-0000")

# snapshot: fromisoformat-replace-z
datetime.fromisoformat(date.strip("Z") + """+0"""
                                         """0""")

```

<!-- fmt:on -->

```snapshot
error[FURB162]: Unnecessary timezone replacement with zero offset
  --> src/mdtest_snippet.py:10:24
   |
10 | datetime.fromisoformat(date[:-1] + "-00")
   |                        ^^^^^^^^^^^^^^^^^
help: Remove `.replace()` call
   |
9  | # snapshot: fromisoformat-replace-z
   - datetime.fromisoformat(date[:-1] + "-00")
10 + datetime.fromisoformat(date)
11 | # snapshot: fromisoformat-replace-z
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB162]: Unnecessary timezone replacement with zero offset
  --> src/mdtest_snippet.py:12:24
   |
12 | datetime.fromisoformat(date[:-1:] + "-0000")
   |                        ^^^^^^^^^^^^^^^^^^^^
help: Remove `.replace()` call
   |
11 | # snapshot: fromisoformat-replace-z
   - datetime.fromisoformat(date[:-1:] + "-0000")
12 + datetime.fromisoformat(date)
13 |
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB162]: Unnecessary timezone replacement with zero offset
  --> src/mdtest_snippet.py:15:24
   |
15 |   datetime.fromisoformat(date.strip("Z") + """+0"""
   |  ________________________^
16 | |                                          """0""")
   | |________________________________________________^
help: Remove `.replace()` call
   |
14 | # snapshot: fromisoformat-replace-z
   - datetime.fromisoformat(date.strip("Z") + """+0"""
   -                                          """0""")
15 + datetime.fromisoformat(date)
16 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Parenthesized date expressions and surrounding comments are preserved where possible; comments
inside the removed operation are discarded.

<!-- fmt:off -->

```py
datetime.fromisoformat(
    # Preserved
    # snapshot: fromisoformat-replace-z
    (  # Preserved
        date
    ).replace("Z", "+00")
)

datetime.fromisoformat(
    # snapshot: fromisoformat-replace-z
    (date
     # Preserved
    )
      .
        rstrip("Z"
               # Unsafe
               ) + "-00" # Preserved
)

datetime.fromisoformat(
    # snapshot: fromisoformat-replace-z
    (  # Preserved
        date
    ).strip("Z") + "+0000"
)

datetime.fromisoformat(
    # snapshot: fromisoformat-replace-z
    (date
     # Preserved
    )
    [  # Unsafe
        :-1
    ] + "-00"
)

```

<!-- fmt:on -->

```snapshot
error[FURB162]: Unnecessary timezone replacement with zero offset
  --> src/mdtest_snippet.py:21:5
   |
21 | /     (  # Preserved
22 | |         date
23 | |     ).replace("Z", "+00")
   | |_________________________^
help: Remove `.replace()` call
   |
22 |         date
   -     ).replace("Z", "+00")
23 +     )
24 | )
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB162]: Unnecessary timezone replacement with zero offset
  --> src/mdtest_snippet.py:28:5
   |
28 | /     (date
29 | |      # Preserved
30 | |     )
31 | |       .
32 | |         rstrip("Z"
33 | |                # Unsafe
34 | |                ) + "-00" # Preserved
   | |________________________^
help: Remove `.replace()` call
   |
29 |      # Preserved
   -     )
   -       .
   -         rstrip("Z"
   -                # Unsafe
   -                ) + "-00" # Preserved
30 +     ) # Preserved
31 | )
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB162]: Unnecessary timezone replacement with zero offset
  --> src/mdtest_snippet.py:39:5
   |
39 | /     (  # Preserved
40 | |         date
41 | |     ).strip("Z") + "+0000"
   | |__________________________^
help: Remove `.replace()` call
   |
40 |         date
   -     ).strip("Z") + "+0000"
41 +     )
42 | )
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB162]: Unnecessary timezone replacement with zero offset
  --> src/mdtest_snippet.py:46:5
   |
46 | /     (date
47 | |      # Preserved
48 | |     )
49 | |     [  # Unsafe
50 | |         :-1
51 | |     ] + "-00"
   | |_____________^
help: Remove `.replace()` call
   |
48 |     )
   -     [  # Unsafe
   -         :-1
   -     ] + "-00"
49 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

A leading `Z` illustrates why stripping before parsing is not always equivalent to passing the
original string.

```py
# snapshot: fromisoformat-replace-z
datetime.fromisoformat("Z2025-01-01T00:00:00Z".strip("Z") + "+00:00")
```

```snapshot
error[FURB162]: Unnecessary timezone replacement with zero offset
  --> src/mdtest_snippet.py:55:24
   |
55 | datetime.fromisoformat("Z2025-01-01T00:00:00Z".strip("Z") + "+00:00")
   |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `.replace()` call
   |
54 | # snapshot: fromisoformat-replace-z
   - datetime.fromisoformat("Z2025-01-01T00:00:00Z".strip("Z") + "+00:00")
55 + datetime.fromisoformat("Z2025-01-01T00:00:00Z")
56 | datetime.fromisoformat(date.replace("Z"))
   |
note: This is an unsafe fix and may change runtime behavior
```

Other argument forms, offsets, operations, or slices are left unchanged.

```py
datetime.fromisoformat(date.replace("Z"))
datetime.fromisoformat(date.replace("Z", "+0000"), foo)
datetime.fromisoformat(date.replace("Z", "-0000"), foo=" bar")

datetime.fromisoformat(date.replace("Z", "-00", lorem=ipsum))
datetime.fromisoformat(date.replace("Z", -0000))

datetime.fromisoformat(date.replace("z", "+00"))
datetime.fromisoformat(date.replace("Z", "0000"))

datetime.fromisoformat(date.replace("Z", "-000"))

datetime.fromisoformat(date.rstrip("Z") + f"-00")
datetime.fromisoformat(date[:-1] + "-00" + "00")
```

<!-- fmt:off -->

```py
datetime.fromisoformat(date[:-1] * "-00"'00')
```

<!-- fmt:on -->

```py
datetime.fromisoformat(date[-1:] + "+00")
datetime.fromisoformat(date[-1::1] + "+00")
```

## Escapes in adjacent offset literals

Adjacent escaped literals are decoded to the same zero UTC offset.

<!-- fmt:off -->

```py
from datetime import datetime

date = ""

# snapshot: fromisoformat-replace-z
datetime.fromisoformat(date.rstrip("Z") + "+\x30\60" '\u0030\N{DIGIT ZERO}')
```

```snapshot
error[FURB162]: Unnecessary timezone replacement with zero offset
 --> src/mdtest_snippet.py:6:24
  |
6 | datetime.fromisoformat(date.rstrip("Z") + "+\x30\60" '\u0030\N{DIGIT ZERO}')
  |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `.replace()` call
  |
5 | # snapshot: fromisoformat-replace-z
  - datetime.fromisoformat(date.rstrip("Z") + "+\x30\60" '\u0030\N{DIGIT ZERO}')
6 + datetime.fromisoformat(date)
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
