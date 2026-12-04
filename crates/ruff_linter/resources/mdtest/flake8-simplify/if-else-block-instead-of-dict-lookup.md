# `if-else-block-instead-of-dict-lookup` (`SIM116`)

```toml
target-version = "py315"
lint.select = ["SIM116"]
```

## Consecutive literal branches

At least three consecutive equality checks of the same value can be expressed as a dictionary
lookup when their branches return literal values.

```py
def foo():
    a = "hello"

    # snapshot: if-else-block-instead-of-dict-lookup
    if a == "foo":
        return "bar"
    elif a == "bar":
        return "baz"
    elif a == "boo":
        return "ooh"
    else:
        return 42
```

```snapshot
error[SIM116]: Use a dictionary instead of consecutive `if` statements
  --> src/mdtest_snippet.py:5:5
   |
 5 | /     if a == "foo":
 6 | |         return "bar"
 7 | |     elif a == "bar":
 8 | |         return "baz"
 9 | |     elif a == "boo":
10 | |         return "ooh"
11 | |     else:
12 | |         return 42
   | |_________________^
```

The rule also reports tuple return values, with or without a final `else` branch.

```py
def foo():
    a = "hello"

    # snapshot: if-else-block-instead-of-dict-lookup
    if a == 1:
        return (1, 2, 3)
    elif a == 2:
        return (4, 5, 6)
    elif a == 3:
        return (7, 8, 9)
    else:
        return (10, 11, 12)

    # snapshot: if-else-block-instead-of-dict-lookup
    if a == 1:
        return (1, 2, 3)
    elif a == 2:
        return (4, 5, 6)
    elif a == 3:
        return (7, 8, 9)
```

```snapshot
error[SIM116]: Use a dictionary instead of consecutive `if` statements
  --> src/mdtest_snippet.py:17:5
   |
17 | /     if a == 1:
18 | |         return (1, 2, 3)
19 | |     elif a == 2:
20 | |         return (4, 5, 6)
21 | |     elif a == 3:
22 | |         return (7, 8, 9)
23 | |     else:
24 | |         return (10, 11, 12)
   | |___________________________^


error[SIM116]: Use a dictionary instead of consecutive `if` statements
  --> src/mdtest_snippet.py:27:5
   |
27 | /     if a == 1:
28 | |         return (1, 2, 3)
29 | |     elif a == 2:
30 | |         return (4, 5, 6)
31 | |     elif a == 3:
32 | |         return (7, 8, 9)
   | |________________________^
```

The rule recognizes string keys with different quoting styles and byte-string keys.

```py
def foo():
    a = "hello"

    # snapshot: if-else-block-instead-of-dict-lookup
    if a == "hello 'sir'":
        return (1, 2, 3)
    elif a == 'goodbye "mam"':
        return (4, 5, 6)
    elif a == """Fairwell 'mister'""":
        return (7, 8, 9)
    else:
        return (10, 11, 12)

    # snapshot: if-else-block-instead-of-dict-lookup
    if a == b"one":
        return 1
    elif a == b"two":
        return 2
    elif a == b"three":
        return 3
```

```snapshot
error[SIM116]: Use a dictionary instead of consecutive `if` statements
  --> src/mdtest_snippet.py:37:5
   |
37 | /     if a == "hello 'sir'":
38 | |         return (1, 2, 3)
39 | |     elif a == 'goodbye "mam"':
40 | |         return (4, 5, 6)
41 | |     elif a == """Fairwell 'mister'""":
42 | |         return (7, 8, 9)
43 | |     else:
44 | |         return (10, 11, 12)
   | |___________________________^


error[SIM116]: Use a dictionary instead of consecutive `if` statements
  --> src/mdtest_snippet.py:47:5
   |
47 | /     if a == b"one":
48 | |         return 1
49 | |     elif a == b"two":
50 | |         return 2
51 | |     elif a == b"three":
52 | |         return 3
   | |________________^
```

A tuple value can itself contain string literals with different quote characters.

```py
def foo():
    a = "hello"

    # snapshot: if-else-block-instead-of-dict-lookup
    if a == "hello 'sir'":
        return ("hello'", 'hi"', 3)
    elif a == 'goodbye "mam"':
        return (4, 5, 6)
    elif a == """Fairwell 'mister'""":
        return (7, 8, 9)
    else:
        return (10, 11, 12)
```

```snapshot
error[SIM116]: Use a dictionary instead of consecutive `if` statements
  --> src/mdtest_snippet.py:57:5
   |
57 | /     if a == "hello 'sir'":
58 | |         return ("hello'", 'hi"', 3)
59 | |     elif a == 'goodbye "mam"':
60 | |         return (4, 5, 6)
61 | |     elif a == """Fairwell 'mister'""":
62 | |         return (7, 8, 9)
63 | |     else:
64 | |         return (10, 11, 12)
   | |___________________________^
```

A call in a return value or a comparison against a different name prevents the suggestion.

```py
def foo():
    a = "hello"

    # OK
    if a == "foo":
        return "bar"
    elif a == "bar":
        return baz()
    elif a == "boo":
        return "ooh"
    else:
        return 42

    # OK
    if a == b"one":
        return 1
    elif b == b"two":
        return 2
    elif a == b"three":
        return 3
```

The chain may have more than three matching branches.

```py
def foo():
    a = "hello"

    # snapshot: if-else-block-instead-of-dict-lookup
    if func_name == "create":
        return "A"
    elif func_name == "modify":
        return "M"
    elif func_name == "remove":
        return "D"
    elif func_name == "move":
        return "MV"
```

```snapshot
error[SIM116]: Use a dictionary instead of consecutive `if` statements
  --> src/mdtest_snippet.py:89:5
   |
89 | /     if func_name == "create":
90 | |         return "A"
91 | |     elif func_name == "modify":
92 | |         return "M"
93 | |     elif func_name == "remove":
94 | |         return "D"
95 | |     elif func_name == "move":
96 | |         return "MV"
   | |___________________^
```

An `else` branch that raises instead of returning a literal is not reported.

```py
def foo():
    a = "hello"

    # OK
    def no_return_in_else(platform):
        if platform == "linux":
            return "auditwheel repair -w {dest_dir} {wheel}"
        elif platform == "macos":
            return "delocate-wheel --require-archs {delocate_archs} -w {dest_dir} -v {wheel}"
        elif platform == "windows":
            return ""
        else:
            msg = f"Unknown platform: {platform!r}"
            raise ValueError(msg)
```
