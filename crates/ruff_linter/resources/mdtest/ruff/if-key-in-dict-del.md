# `if-key-in-dict-del` (`RUF051`)

```toml
target-version = "py315"
lint.select = ["RUF051"]
```

## Safe replacements

A membership check followed by deletion of the same dictionary key can be replaced with `pop`. The
fix copies the spelling of the key in the condition.

```py
d = {}
```

```py
if k in d:
    del d[k]  # snapshot: if-key-in-dict-del
```

```snapshot
error[RUF051]: Use `pop` instead of `key in dict` followed by `del dict[key]`
 --> src/mdtest_snippet.py:3:5
  |
3 |     del d[k]  # snapshot: if-key-in-dict-del
  |     ^^^^^^^^
help: Replace `if` statement with `.pop(..., None)`
  |
1 | d = {}
  - if k in d:
  -     del d[k]  # snapshot: if-key-in-dict-del
2 + d.pop(k, None)  # snapshot: if-key-in-dict-del
3 | if '' in d:
  |
```

<!-- fmt:off -->

```py
if '' in d:
    del d[""]  # snapshot: if-key-in-dict-del
```

<!-- fmt:on -->

```snapshot
error[RUF051]: Use `pop` instead of `key in dict` followed by `del dict[key]`
 --> src/mdtest_snippet.py:5:5
  |
5 |     del d[""]  # snapshot: if-key-in-dict-del
  |     ^^^^^^^^^
help: Replace `if` statement with `.pop(..., None)`
  |
3 |     del d[k]  # snapshot: if-key-in-dict-del
  - if '' in d:
  -     del d[""]  # snapshot: if-key-in-dict-del
4 + d.pop('', None)  # snapshot: if-key-in-dict-del
5 | if 0 in d: del d[0]  # snapshot: if-key-in-dict-del
  |
```

<!-- fmt:off -->

```py
if 0 in d: del d[0]  # snapshot: if-key-in-dict-del
```

<!-- fmt:on -->

```snapshot
error[RUF051]: Use `pop` instead of `key in dict` followed by `del dict[key]`
 --> src/mdtest_snippet.py:6:12
  |
6 | if 0 in d: del d[0]  # snapshot: if-key-in-dict-del
  |            ^^^^^^^^
help: Replace `if` statement with `.pop(..., None)`
  |
5 |     del d[""]  # snapshot: if-key-in-dict-del
  - if 0 in d: del d[0]  # snapshot: if-key-in-dict-del
6 + d.pop(0, None)  # snapshot: if-key-in-dict-del
7 | if 3j in d:
  |
```

```py
if 3j in d:
    del d[3j]  # snapshot: if-key-in-dict-del
```

```snapshot
error[RUF051]: Use `pop` instead of `key in dict` followed by `del dict[key]`
 --> src/mdtest_snippet.py:8:5
  |
8 |     del d[3j]  # snapshot: if-key-in-dict-del
  |     ^^^^^^^^^
help: Replace `if` statement with `.pop(..., None)`
  |
6 | if 0 in d: del d[0]  # snapshot: if-key-in-dict-del
  - if 3j in d:
  -     del d[3j]  # snapshot: if-key-in-dict-del
7 + d.pop(3j, None)  # snapshot: if-key-in-dict-del
8 | if 0.1234 in d:
  |
```

<!-- fmt:off -->

```py
if 0.1234 in d:
    del d[.1_2_3_4]  # snapshot: if-key-in-dict-del
```

<!-- fmt:on -->

```snapshot
error[RUF051]: Use `pop` instead of `key in dict` followed by `del dict[key]`
  --> src/mdtest_snippet.py:10:5
   |
10 |     del d[.1_2_3_4]  # snapshot: if-key-in-dict-del
   |     ^^^^^^^^^^^^^^^
help: Replace `if` statement with `.pop(..., None)`
   |
8  |     del d[3j]  # snapshot: if-key-in-dict-del
   - if 0.1234 in d:
   -     del d[.1_2_3_4]  # snapshot: if-key-in-dict-del
9  + d.pop(0.1234, None)  # snapshot: if-key-in-dict-del
10 | if True in d:
   |
```

```py
if True in d:
    del d[True]  # snapshot: if-key-in-dict-del
```

```snapshot
error[RUF051]: Use `pop` instead of `key in dict` followed by `del dict[key]`
  --> src/mdtest_snippet.py:12:5
   |
12 |     del d[True]  # snapshot: if-key-in-dict-del
   |     ^^^^^^^^^^^
help: Replace `if` statement with `.pop(..., None)`
   |
10 |     del d[.1_2_3_4]  # snapshot: if-key-in-dict-del
   - if True in d:
   -     del d[True]  # snapshot: if-key-in-dict-del
11 + d.pop(True, None)  # snapshot: if-key-in-dict-del
12 | if False in d:
   |
```

```py
if False in d:
    del d[False]  # snapshot: if-key-in-dict-del
```

```snapshot
error[RUF051]: Use `pop` instead of `key in dict` followed by `del dict[key]`
  --> src/mdtest_snippet.py:14:5
   |
14 |     del d[False]  # snapshot: if-key-in-dict-del
   |     ^^^^^^^^^^^^
help: Replace `if` statement with `.pop(..., None)`
   |
12 |     del d[True]  # snapshot: if-key-in-dict-del
   - if False in d:
   -     del d[False]  # snapshot: if-key-in-dict-del
13 + d.pop(False, None)  # snapshot: if-key-in-dict-del
14 | if "a" "bc" in d:
   |
```

<!-- fmt:off -->

```py
if "a" "bc" in d:
    del d['abc']  # snapshot: if-key-in-dict-del
```

<!-- fmt:on -->

```snapshot
error[RUF051]: Use `pop` instead of `key in dict` followed by `del dict[key]`
  --> src/mdtest_snippet.py:16:5
   |
16 |     del d['abc']  # snapshot: if-key-in-dict-del
   |     ^^^^^^^^^^^^
help: Replace `if` statement with `.pop(..., None)`
   |
14 |     del d[False]  # snapshot: if-key-in-dict-del
   - if "a" "bc" in d:
   -     del d['abc']  # snapshot: if-key-in-dict-del
15 + d.pop("a" "bc", None)  # snapshot: if-key-in-dict-del
16 | if b'yt' b'es' in d:
   |
```

<!-- fmt:off -->

```py
if b'yt' b'es' in d:
    del d[rb"""ytes"""]  # snapshot: if-key-in-dict-del # This should not make the fix unsafe
```

<!-- fmt:on -->

```snapshot
error[RUF051]: Use `pop` instead of `key in dict` followed by `del dict[key]`
  --> src/mdtest_snippet.py:18:5
   |
18 |     del d[rb"""ytes"""]  # snapshot: if-key-in-dict-del # This should not make the fix unsafe
   |     ^^^^^^^^^^^^^^^^^^^
help: Replace `if` statement with `.pop(..., None)`
   |
16 |     del d['abc']  # snapshot: if-key-in-dict-del
   - if b'yt' b'es' in d:
   -     del d[rb"""ytes"""]  # snapshot: if-key-in-dict-del # This should not make the fix unsafe
17 + d.pop(b'yt' b'es', None)  # snapshot: if-key-in-dict-del # This should not make the fix unsafe
   |
```

## Comments and fix safety

Comments within the `if` statement make the replacement unsafe. A comment following the final
deletion lies outside the replaced statement and is preserved.

```py
d = {}
```

```py
if k in d:  # Bare name
    del d[k]  # snapshot: if-key-in-dict-del
```

```snapshot
error[RUF051]: Use `pop` instead of `key in dict` followed by `del dict[key]`
 --> src/mdtest_snippet.py:3:5
  |
3 |     del d[k]  # snapshot: if-key-in-dict-del
  |     ^^^^^^^^
help: Replace `if` statement with `.pop(..., None)`
  |
1 | d = {}
  - if k in d:  # Bare name
  -     del d[k]  # snapshot: if-key-in-dict-del
2 + d.pop(k, None)  # snapshot: if-key-in-dict-del
3 | if '' in d:  # String
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
if '' in d:  # String
    del d[""]  # snapshot: if-key-in-dict-del # Different quotes
```

<!-- fmt:on -->

```snapshot
error[RUF051]: Use `pop` instead of `key in dict` followed by `del dict[key]`
 --> src/mdtest_snippet.py:5:5
  |
5 |     del d[""]  # snapshot: if-key-in-dict-del # Different quotes
  |     ^^^^^^^^^
help: Replace `if` statement with `.pop(..., None)`
  |
3 |     del d[k]  # snapshot: if-key-in-dict-del
  - if '' in d:  # String
  -     del d[""]  # snapshot: if-key-in-dict-del # Different quotes
4 + d.pop('', None)  # snapshot: if-key-in-dict-del # Different quotes
5 | if b"" in d:  # Bytes
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
if b"" in d:  # Bytes
    del d[  # snapshot: if-key-in-dict-del # Multiline slice
        b''''''  # Triple quotes
    ]
```

<!-- fmt:on -->

```snapshot
error[RUF051]: Use `pop` instead of `key in dict` followed by `del dict[key]`
 --> src/mdtest_snippet.py:7:5
  |
7 | /     del d[  # snapshot: if-key-in-dict-del # Multiline slice
8 | |         b''''''  # Triple quotes
9 | |     ]
  | |_____^
help: Replace `if` statement with `.pop(..., None)`
  |
5 |     del d[""]  # snapshot: if-key-in-dict-del # Different quotes
  - if b"" in d:  # Bytes
  -     del d[  # snapshot: if-key-in-dict-del # Multiline slice
  -         b''''''  # Triple quotes
  -     ]
6 + d.pop(b"", None)
7 | if 0 in d: del d[0]  # snapshot: if-key-in-dict-del # Single-line statement
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
if 0 in d: del d[0]  # snapshot: if-key-in-dict-del # Single-line statement
```

<!-- fmt:on -->

```snapshot
error[RUF051]: Use `pop` instead of `key in dict` followed by `del dict[key]`
  --> src/mdtest_snippet.py:10:12
   |
10 | if 0 in d: del d[0]  # snapshot: if-key-in-dict-del # Single-line statement
   |            ^^^^^^^^
help: Replace `if` statement with `.pop(..., None)`
   |
9  |     ]
   - if 0 in d: del d[0]  # snapshot: if-key-in-dict-del # Single-line statement
10 + d.pop(0, None)  # snapshot: if-key-in-dict-del # Single-line statement
11 | if 3j in d:  # Complex
   |
```

```py
if 3j in d:  # Complex
    del d[3j]  # snapshot: if-key-in-dict-del
```

```snapshot
error[RUF051]: Use `pop` instead of `key in dict` followed by `del dict[key]`
  --> src/mdtest_snippet.py:12:5
   |
12 |     del d[3j]  # snapshot: if-key-in-dict-del
   |     ^^^^^^^^^
help: Replace `if` statement with `.pop(..., None)`
   |
10 | if 0 in d: del d[0]  # snapshot: if-key-in-dict-del # Single-line statement
   - if 3j in d:  # Complex
   -     del d[3j]  # snapshot: if-key-in-dict-del
11 + d.pop(3j, None)  # snapshot: if-key-in-dict-del
12 | if 0.1234 in d:  # Float
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
if 0.1234 in d:  # Float
    del d[.1_2_3_4]  # snapshot: if-key-in-dict-del # Number separators and shorthand syntax
```

<!-- fmt:on -->

```snapshot
error[RUF051]: Use `pop` instead of `key in dict` followed by `del dict[key]`
  --> src/mdtest_snippet.py:14:5
   |
14 |     del d[.1_2_3_4]  # snapshot: if-key-in-dict-del # Number separators and shorthand syntax
   |     ^^^^^^^^^^^^^^^
help: Replace `if` statement with `.pop(..., None)`
   |
12 |     del d[3j]  # snapshot: if-key-in-dict-del
   - if 0.1234 in d:  # Float
   -     del d[.1_2_3_4]  # snapshot: if-key-in-dict-del # Number separators and shorthand syntax
13 + d.pop(0.1234, None)  # snapshot: if-key-in-dict-del # Number separators and shorthand syntax
14 | if True in d:  # True
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
if True in d:  # True
    del d[True]  # snapshot: if-key-in-dict-del
```

```snapshot
error[RUF051]: Use `pop` instead of `key in dict` followed by `del dict[key]`
  --> src/mdtest_snippet.py:16:5
   |
16 |     del d[True]  # snapshot: if-key-in-dict-del
   |     ^^^^^^^^^^^
help: Replace `if` statement with `.pop(..., None)`
   |
14 |     del d[.1_2_3_4]  # snapshot: if-key-in-dict-del # Number separators and shorthand syntax
   - if True in d:  # True
   -     del d[True]  # snapshot: if-key-in-dict-del
15 + d.pop(True, None)  # snapshot: if-key-in-dict-del
16 | if False in d:  # False
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
if False in d:  # False
    del d[False]  # snapshot: if-key-in-dict-del
```

```snapshot
error[RUF051]: Use `pop` instead of `key in dict` followed by `del dict[key]`
  --> src/mdtest_snippet.py:18:5
   |
18 |     del d[False]  # snapshot: if-key-in-dict-del
   |     ^^^^^^^^^^^^
help: Replace `if` statement with `.pop(..., None)`
   |
16 |     del d[True]  # snapshot: if-key-in-dict-del
   - if False in d:  # False
   -     del d[False]  # snapshot: if-key-in-dict-del
17 + d.pop(False, None)  # snapshot: if-key-in-dict-del
18 | if "a" "bc" in d:  # String concatenation
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
if "a" "bc" in d:  # String concatenation
    del d['abc']  # snapshot: if-key-in-dict-del
```

<!-- fmt:on -->

```snapshot
error[RUF051]: Use `pop` instead of `key in dict` followed by `del dict[key]`
  --> src/mdtest_snippet.py:20:5
   |
20 |     del d['abc']  # snapshot: if-key-in-dict-del
   |     ^^^^^^^^^^^^
help: Replace `if` statement with `.pop(..., None)`
   |
18 |     del d[False]  # snapshot: if-key-in-dict-del
   - if "a" "bc" in d:  # String concatenation
   -     del d['abc']  # snapshot: if-key-in-dict-del
19 + d.pop("a" "bc", None)  # snapshot: if-key-in-dict-del
20 | if b'yt' b'es' in d:  # Bytes concatenation
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
if b'yt' b'es' in d:  # Bytes concatenation
    del d[rb"""ytes"""]  # snapshot: if-key-in-dict-del # Raw bytes
```

<!-- fmt:on -->

```snapshot
error[RUF051]: Use `pop` instead of `key in dict` followed by `del dict[key]`
  --> src/mdtest_snippet.py:22:5
   |
22 |     del d[rb"""ytes"""]  # snapshot: if-key-in-dict-del # Raw bytes
   |     ^^^^^^^^^^^^^^^^^^^
help: Replace `if` statement with `.pop(..., None)`
   |
20 |     del d['abc']  # snapshot: if-key-in-dict-del
   - if b'yt' b'es' in d:  # Bytes concatenation
   -     del d[rb"""ytes"""]  # snapshot: if-key-in-dict-del # Raw bytes
21 + d.pop(b'yt' b'es', None)  # snapshot: if-key-in-dict-del # Raw bytes
22 | if k in d:
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
if k in d:
    # comment that gets dropped
    del d[k]  # snapshot: if-key-in-dict-del
```

```snapshot
error[RUF051]: Use `pop` instead of `key in dict` followed by `del dict[key]`
  --> src/mdtest_snippet.py:25:5
   |
25 |     del d[k]  # snapshot: if-key-in-dict-del
   |     ^^^^^^^^
help: Replace `if` statement with `.pop(..., None)`
   |
22 |     del d[rb"""ytes"""]  # snapshot: if-key-in-dict-del # Raw bytes
   - if k in d:
   -     # comment that gets dropped
   -     del d[k]  # snapshot: if-key-in-dict-del
23 + d.pop(k, None)  # snapshot: if-key-in-dict-del
   |
note: This is an unsafe fix and may change runtime behavior
```

## Accepted patterns

The rule requires a known dictionary, matching literal or name keys, and a single deletion without
an `else` or `elif` branch.

```py
d = {}
l = []

if k in l:  # Not a dict
    del l[k]

if d.__contains__(k):  # Explicit dunder call
    del d[k]

if a.k in d:  # Attribute
    del d[a.k]

if (a, b) in d:  # Tuple
    del d[a, b]

if 2 in d:  # Different key value (int)
    del d[3]

if 2_4j in d:  # Different key value (complex)
    del d[3.6]  # Different key value (float)

if 0.1 + 0.2 in d:  # Complex expression
    del d[0.3]

if f"0" in d:  # f-string
    del d[f"0"]

if k in a.d:  # Attribute dict
    del a.d[k]

if k in d:  # else statement
    del d[k]
else:
    pass

if k in d:  # elif and else statements
    del d[k]
elif 0 in d:
    del d[0]
else:
    pass
```
