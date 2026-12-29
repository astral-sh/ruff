# `hardcoded-string-charset` (`FURB156`)

```toml
target-version = "py315"
lint.select = ["FURB156"]
lint.preview = true
```

## Hardcoded character sets

Known character-set strings can use constants from `string`. Different ordering, unrelated strings, and docstrings are accepted.

```py
# snapshot: hardcoded-string-charset
_ = "0123456789"
```

```snapshot
error[FURB156]: Use of hardcoded string charset
 --> src/mdtest_snippet.py:2:5
  |
2 | _ = "0123456789"
  |     ^^^^^^^^^^^^
help: Replace hardcoded charset with `string.digits`
  |
1 | # snapshot: hardcoded-string-charset
  - _ = "0123456789"
2 + import string
3 + _ = string.digits
4 | # snapshot: hardcoded-string-charset
  |
```

```py
# snapshot: hardcoded-string-charset
_ = "01234567"
```

```snapshot
error[FURB156]: Use of hardcoded string charset
 --> src/mdtest_snippet.py:4:5
  |
4 | _ = "01234567"
  |     ^^^^^^^^^^
help: Replace hardcoded charset with `string.octdigits`
  |
1 | # snapshot: hardcoded-string-charset
2 + import string
3 | _ = "0123456789"
4 | # snapshot: hardcoded-string-charset
  - _ = "01234567"
5 + _ = string.octdigits
6 | # snapshot: hardcoded-string-charset
  |
```

```py
# snapshot: hardcoded-string-charset
_ = "0123456789abcdefABCDEF"
```

```snapshot
error[FURB156]: Use of hardcoded string charset
 --> src/mdtest_snippet.py:6:5
  |
6 | _ = "0123456789abcdefABCDEF"
  |     ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace hardcoded charset with `string.hexdigits`
  |
1 | # snapshot: hardcoded-string-charset
2 + import string
3 | _ = "0123456789"
4 | # snapshot: hardcoded-string-charset
5 | _ = "01234567"
6 | # snapshot: hardcoded-string-charset
  - _ = "0123456789abcdefABCDEF"
7 + _ = string.hexdigits
8 | # snapshot: hardcoded-string-charset
  |
```

```py
# snapshot: hardcoded-string-charset
_ = "abcdefghijklmnopqrstuvwxyz"
```

```snapshot
error[FURB156]: Use of hardcoded string charset
 --> src/mdtest_snippet.py:8:5
  |
8 | _ = "abcdefghijklmnopqrstuvwxyz"
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace hardcoded charset with `string.ascii_lowercase`
   |
1  | # snapshot: hardcoded-string-charset
2  + import string
3  | _ = "0123456789"
--------------------------------------------------------------------------------
8  | # snapshot: hardcoded-string-charset
   - _ = "abcdefghijklmnopqrstuvwxyz"
9  + _ = string.ascii_lowercase
10 | # snapshot: hardcoded-string-charset
   |
```

```py
# snapshot: hardcoded-string-charset
_ = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
```

```snapshot
error[FURB156]: Use of hardcoded string charset
  --> src/mdtest_snippet.py:10:5
   |
10 | _ = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace hardcoded charset with `string.ascii_uppercase`
   |
1  | # snapshot: hardcoded-string-charset
2  + import string
3  | _ = "0123456789"
--------------------------------------------------------------------------------
10 | # snapshot: hardcoded-string-charset
   - _ = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
11 + _ = string.ascii_uppercase
12 | # snapshot: hardcoded-string-charset
   |
```

```py
# snapshot: hardcoded-string-charset
_ = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"
```

```snapshot
error[FURB156]: Use of hardcoded string charset
  --> src/mdtest_snippet.py:12:5
   |
12 | _ = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace hardcoded charset with `string.ascii_letters`
   |
1  | # snapshot: hardcoded-string-charset
2  + import string
3  | _ = "0123456789"
--------------------------------------------------------------------------------
12 | # snapshot: hardcoded-string-charset
   - _ = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"
13 + _ = string.ascii_letters
14 | # snapshot: hardcoded-string-charset
   |
```

```py
# snapshot: hardcoded-string-charset
_ = r"""!"#$%&'()*+,-./:;<=>?@[\]^_`{|}~"""
```

```snapshot
error[FURB156]: Use of hardcoded string charset
  --> src/mdtest_snippet.py:14:5
   |
14 | _ = r"""!"#$%&'()*+,-./:;<=>?@[\]^_`{|}~"""
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace hardcoded charset with `string.punctuation`
   |
1  | # snapshot: hardcoded-string-charset
2  + import string
3  | _ = "0123456789"
--------------------------------------------------------------------------------
14 | # snapshot: hardcoded-string-charset
   - _ = r"""!"#$%&'()*+,-./:;<=>?@[\]^_`{|}~"""
15 + _ = string.punctuation
16 | # snapshot: hardcoded-string-charset
   |
```

```py
# snapshot: hardcoded-string-charset
_ = " \t\n\r\v\f"
```

```snapshot
error[FURB156]: Use of hardcoded string charset
  --> src/mdtest_snippet.py:16:5
   |
16 | _ = " \t\n\r\v\f"
   |     ^^^^^^^^^^^^^
help: Replace hardcoded charset with `string.whitespace`
   |
1  | # snapshot: hardcoded-string-charset
2  + import string
3  | _ = "0123456789"
--------------------------------------------------------------------------------
16 | # snapshot: hardcoded-string-charset
   - _ = " \t\n\r\v\f"
17 + _ = string.whitespace
18 | # snapshot: hardcoded-string-charset
   |
```

<!-- fmt:off -->

```py
# snapshot: hardcoded-string-charset
_ = id("0123"
       "4567"
       "89")
```

```snapshot
error[FURB156]: Use of hardcoded string charset
  --> src/mdtest_snippet.py:18:8
   |
18 |   _ = id("0123"
   |  ________^
19 | |        "4567"
20 | |        "89")
   | |___________^
help: Replace hardcoded charset with `string.digits`
   |
1  | # snapshot: hardcoded-string-charset
2  + import string
3  | _ = "0123456789"
--------------------------------------------------------------------------------
18 | # snapshot: hardcoded-string-charset
   - _ = id("0123"
   -        "4567"
   -        "89")
19 + _ = id(string.digits)
20 | _ = (
   |
```

<!-- fmt:on -->

```py
_ = (
    # snapshot: hardcoded-string-charset
    "0123456789"
).capitalize()
```

```snapshot
error[FURB156]: Use of hardcoded string charset
  --> src/mdtest_snippet.py:23:5
   |
23 |     "0123456789"
   |     ^^^^^^^^^^^^
help: Replace hardcoded charset with `string.digits`
   |
1  | # snapshot: hardcoded-string-charset
2  + import string
3  | _ = "0123456789"
--------------------------------------------------------------------------------
23 |     # snapshot: hardcoded-string-charset
   -     "0123456789"
24 +     string.digits
25 | ).capitalize()
   |
```

```py
_ = (
    # snapshot: hardcoded-string-charset
    "0123456789"
    # with comment
).capitalize()
```

```snapshot
error[FURB156]: Use of hardcoded string charset
  --> src/mdtest_snippet.py:27:5
   |
27 |     "0123456789"
   |     ^^^^^^^^^^^^
help: Replace hardcoded charset with `string.digits`
   |
1  | # snapshot: hardcoded-string-charset
2  + import string
3  | _ = "0123456789"
--------------------------------------------------------------------------------
27 |     # snapshot: hardcoded-string-charset
   -     "0123456789"
28 +     string.digits
29 |     # with comment
   |
```

```py
# snapshot: hardcoded-string-charset # example with augmented assignment
_ += "0123456789"
```

```snapshot
error[FURB156]: Use of hardcoded string charset
  --> src/mdtest_snippet.py:31:6
   |
31 | _ += "0123456789"
   |      ^^^^^^^^^^^^
help: Replace hardcoded charset with `string.digits`
   |
1  | # snapshot: hardcoded-string-charset
2  + import string
3  | _ = "0123456789"
--------------------------------------------------------------------------------
31 | # snapshot: hardcoded-string-charset # example with augmented assignment
   - _ += "0123456789"
32 + _ += string.digits
33 | # OK
   |
```

```py
# OK

_ = "1234567890"
_ = "1234"
_ = "12" in "12345670"


# No errors as the string is considered as a docstring
class C:
    "01234567"


class C:
    def method(self):
        "01234567"


def function():
    """01234567"""
```

## Printable characters

```toml
lint.preview = false
target-version = "py315"
lint.select = ["FURB156"]
```

Ruff replaces a hardcoded charset with the corresponding `string` constant and adds the import.

<!-- fmt:off -->

```py
# snapshot: hardcoded-string-charset
_ = '0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ!"#$%&\'()*+,-./:;<=>?@[\\]^_`{|}~ \t\n\r\x0b\x0c'
```

```snapshot
error[FURB156]: Use of hardcoded string charset
 --> src/mdtest_snippet.py:2:5
  |
2 | _ = '0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ!"#$%&\'()*+,-./:;<=>?@[\\]^_`{|}~ \t\n\r\x0b\x0c'
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace hardcoded charset with `string.printable`
  |
1 | # snapshot: hardcoded-string-charset
  - _ = '0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ!"#$%&\'()*+,-./:;<=>?@[\\]^_`{|}~ \t\n\r\x0b\x0c'
2 + import string
3 + _ = string.printable
4 | _ = (
  |
```

<!-- fmt:on -->

Implicitly concatenated literals are recognized too. The fix replaces both literals while keeping
the surrounding parentheses.

```py
_ = (
    # snapshot: hardcoded-string-charset
    '0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ!"#$%&'
    "'()*+,-./:;<=>?@[\\]^_`{|}~ \t\n\r\x0b\x0c"
)
```

```snapshot
error[FURB156]: Use of hardcoded string charset
 --> src/mdtest_snippet.py:5:5
  |
5 | /     '0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ!"#$%&'
6 | |     "'()*+,-./:;<=>?@[\\]^_`{|}~ \t\n\r\x0b\x0c"
  | |________________________________________________^
help: Replace hardcoded charset with `string.printable`
  |
1 | # snapshot: hardcoded-string-charset
2 + import string
3 | _ = '0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ!"#$%&\'()*+,-./:;<=>?@[\\]^_`{|}~ \t\n\r\x0b\x0c'
4 | _ = (
5 |     # snapshot: hardcoded-string-charset
  -     '0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ!"#$%&'
  -     "'()*+,-./:;<=>?@[\\]^_`{|}~ \t\n\r\x0b\x0c"
6 +     string.printable
7 | )
  |
```
