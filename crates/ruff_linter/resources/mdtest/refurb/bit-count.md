# `bit-count` (`FURB161`)

```toml
target-version = "py315"
lint.select = ["FURB161"]
```

## Count set bits directly

Counting `"1"` in the binary representation of an integer can be replaced with `int.bit_count`.
The fix is safe when Ruff can infer a suitable integer argument; otherwise it is unsafe.

```py
x = 10


def ten() -> int:
    return 10


count = bin(x).count("1")  # snapshot: bit-count
count = bin(10).count("1")  # snapshot: bit-count
count = bin(0b1010).count("1")  # snapshot: bit-count
```

```snapshot
error[FURB161]: Use of `bin(x).count('1')`
 --> src/mdtest_snippet.py:8:9
  |
8 | count = bin(x).count("1")  # snapshot: bit-count
  |         ^^^^^^^^^^^^^^^^^
help: Replace with `(x).bit_count()`
  |
7 |
  - count = bin(x).count("1")  # snapshot: bit-count
8 + count = (x).bit_count()  # snapshot: bit-count
9 | count = bin(10).count("1")  # snapshot: bit-count
  |
note: This is an unsafe fix and may change runtime behavior


error[FURB161]: Use of `bin(10).count('1')`
 --> src/mdtest_snippet.py:9:9
  |
9 | count = bin(10).count("1")  # snapshot: bit-count
  |         ^^^^^^^^^^^^^^^^^^
help: Replace with `(10).bit_count()`
   |
8  | count = bin(x).count("1")  # snapshot: bit-count
   - count = bin(10).count("1")  # snapshot: bit-count
9  + count = (10).bit_count()  # snapshot: bit-count
10 | count = bin(0b1010).count("1")  # snapshot: bit-count
   |


error[FURB161]: Use of `bin(0b1010).count('1')`
  --> src/mdtest_snippet.py:10:9
   |
10 | count = bin(0b1010).count("1")  # snapshot: bit-count
   |         ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `0b1010.bit_count()`
   |
9  | count = bin(10).count("1")  # snapshot: bit-count
   - count = bin(0b1010).count("1")  # snapshot: bit-count
10 + count = 0b1010.bit_count()  # snapshot: bit-count
11 | count = bin(0xA).count("1")  # snapshot: bit-count
   |
```

Hexadecimal and octal integer literals use the same method-call form as binary literals.

```py
count = bin(0xA).count("1")  # snapshot: bit-count
count = bin(0o12).count("1")  # snapshot: bit-count
```

```snapshot
error[FURB161]: Use of `bin(0xA).count('1')`
  --> src/mdtest_snippet.py:11:9
   |
11 | count = bin(0xA).count("1")  # snapshot: bit-count
   |         ^^^^^^^^^^^^^^^^^^^
help: Replace with `0xA.bit_count()`
   |
10 | count = bin(0b1010).count("1")  # snapshot: bit-count
   - count = bin(0xA).count("1")  # snapshot: bit-count
11 + count = 0xA.bit_count()  # snapshot: bit-count
12 | count = bin(0o12).count("1")  # snapshot: bit-count
   |


error[FURB161]: Use of `bin(0o12).count('1')`
  --> src/mdtest_snippet.py:12:9
   |
12 | count = bin(0o12).count("1")  # snapshot: bit-count
   |         ^^^^^^^^^^^^^^^^^^^^
help: Replace with `0o12.bit_count()`
   |
11 | count = bin(0xA).count("1")  # snapshot: bit-count
   - count = bin(0o12).count("1")  # snapshot: bit-count
12 + count = 0o12.bit_count()  # snapshot: bit-count
13 | count = bin(0x10 + 0x1000).count("1")  # snapshot: bit-count
   |
```

Compound expressions, calls, parenthesized integers, and string arguments require different edits
or fix applicability.

<!-- fmt:off -->

```py
count = bin(0x10 + 0x1000).count("1")  # snapshot: bit-count
count = bin(ten()).count("1")  # snapshot: bit-count
count = bin((10)).count("1")  # snapshot: bit-count
count = bin("10" "15").count("1")  # snapshot: bit-count
count = bin("123").count("1") # snapshot: bit-count

```

<!-- fmt:on -->

```snapshot
error[FURB161]: Use of `bin(0x10 + 0x1000).count('1')`
  --> src/mdtest_snippet.py:13:9
   |
13 | count = bin(0x10 + 0x1000).count("1")  # snapshot: bit-count
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `(0x10 + 0x1000).bit_count()`
   |
12 | count = bin(0o12).count("1")  # snapshot: bit-count
   - count = bin(0x10 + 0x1000).count("1")  # snapshot: bit-count
13 + count = (0x10 + 0x1000).bit_count()  # snapshot: bit-count
14 | count = bin(ten()).count("1")  # snapshot: bit-count
   |


error[FURB161]: Use of `bin(ten()).count('1')`
  --> src/mdtest_snippet.py:14:9
   |
14 | count = bin(ten()).count("1")  # snapshot: bit-count
   |         ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `ten().bit_count()`
   |
13 | count = bin(0x10 + 0x1000).count("1")  # snapshot: bit-count
   - count = bin(ten()).count("1")  # snapshot: bit-count
14 + count = ten().bit_count()  # snapshot: bit-count
15 | count = bin((10)).count("1")  # snapshot: bit-count
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB161]: Use of `bin(10).count('1')`
  --> src/mdtest_snippet.py:15:9
   |
15 | count = bin((10)).count("1")  # snapshot: bit-count
   |         ^^^^^^^^^^^^^^^^^^^^
help: Replace with `(10).bit_count()`
   |
14 | count = bin(ten()).count("1")  # snapshot: bit-count
   - count = bin((10)).count("1")  # snapshot: bit-count
15 + count = (10).bit_count()  # snapshot: bit-count
16 | count = bin("10" "15").count("1")  # snapshot: bit-count
   |


error[FURB161]: Use of `bin("10" "15").count('1')`
  --> src/mdtest_snippet.py:16:9
   |
16 | count = bin("10" "15").count("1")  # snapshot: bit-count
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `("10" "15").bit_count()`
   |
15 | count = bin((10)).count("1")  # snapshot: bit-count
   - count = bin("10" "15").count("1")  # snapshot: bit-count
16 + count = ("10" "15").bit_count()  # snapshot: bit-count
17 | count = bin("123").count("1") # snapshot: bit-count
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB161]: Use of `bin("123").count('1')`
  --> src/mdtest_snippet.py:17:9
   |
17 | count = bin("123").count("1") # snapshot: bit-count
   |         ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `"123".bit_count()`
   |
16 | count = bin("10" "15").count("1")  # snapshot: bit-count
   - count = bin("123").count("1") # snapshot: bit-count
17 + count = "123".bit_count() # snapshot: bit-count
18 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Existing `bit_count` calls and starred arguments are not reported.

```py
count = x.bit_count()  # OK
count = (10).bit_count()  # OK
count = 0b1010.bit_count()  # OK
count = 0xA.bit_count()  # OK
count = 0o12.bit_count()  # OK
count = (0x10 + 0x1000).bit_count()  # OK
count = ten().bit_count()  # OK
count = bin(*[123]).count("1")  # OK
count = bin(*(123)).count("1")  # OK
```
