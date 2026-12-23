# `hashlib-digest-hex` (`FURB181`)

```toml
target-version = "py315"
lint.select = ["FURB181"]
```

## Hexadecimal hash digests

A recognized hashlib constructor followed by `.digest().hex()` can use `.hexdigest()` directly.
The ordinary replacement is safe.

```py
import hashlib
from hashlib import (
    blake2b,
    blake2s,
    md5,
    sha1,
    sha3_224,
    sha3_256,
    sha3_384,
    sha3_512,
    sha224,
)
from hashlib import sha256
from hashlib import sha256 as hash_algo
from hashlib import sha384, sha512, shake_128, shake_256
```

```py
# snapshot: hashlib-digest-hex
blake2b().digest().hex()
# error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
blake2s().digest().hex()
# error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
md5().digest().hex()
# error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
sha1().digest().hex()
# error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
sha224().digest().hex()
# snapshot: hashlib-digest-hex
sha256().digest().hex()
# error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
sha384().digest().hex()
# error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
sha3_224().digest().hex()
# error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
sha3_256().digest().hex()
# error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
sha3_384().digest().hex()
# error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
sha3_512().digest().hex()
# error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
sha512().digest().hex()
# snapshot: hashlib-digest-hex
shake_128().digest(10).hex()
# snapshot: hashlib-digest-hex
shake_256().digest(10).hex()
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:17:1
   |
17 | blake2b().digest().hex()
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
   |
16 | # snapshot: hashlib-digest-hex
   - blake2b().digest().hex()
17 + blake2b().hexdigest()
18 | # error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
   |


error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:27:1
   |
27 | sha256().digest().hex()
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
   |
26 | # snapshot: hashlib-digest-hex
   - sha256().digest().hex()
27 + sha256().hexdigest()
28 | # error: [hashlib-digest-hex] "Use of hashlib's `.digest().hex()`"
   |


error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:41:1
   |
41 | shake_128().digest(10).hex()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`


error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:43:1
   |
43 | shake_256().digest(10).hex()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
```

`shake` digests require a length argument, so those calls are reported without a fix. Qualified
constructors, constructor arguments, and imported aliases receive the same safe rewrite.

```py
# snapshot: hashlib-digest-hex
hashlib.sha256().digest().hex()

# snapshot: hashlib-digest-hex
sha256(b"text").digest().hex()

# snapshot: hashlib-digest-hex
hash_algo().digest().hex()
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:45:1
   |
45 | hashlib.sha256().digest().hex()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
   |
44 | # snapshot: hashlib-digest-hex
   - hashlib.sha256().digest().hex()
45 + hashlib.sha256().hexdigest()
46 |
   |


error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:48:1
   |
48 | sha256(b"text").digest().hex()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
   |
47 | # snapshot: hashlib-digest-hex
   - sha256(b"text").digest().hex()
48 + sha256(b"text").hexdigest()
49 |
   |


error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:51:1
   |
51 | hash_algo().digest().hex()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
   |
50 | # snapshot: hashlib-digest-hex
   - hash_algo().digest().hex()
51 + hash_algo().hexdigest()
52 | h = sha256()
   |
```

A hash stored in a separate name is not yet recognized. Other uses of `digest`, `hex`, or a custom
hash class are left unchanged.

```py
h = sha256()
h.digest().hex()


# these will not

sha256().digest()
sha256().digest().hex("_")
sha256().digest().hex(bytes_per_sep=4)
sha256().hexdigest()


class Hash:
    def digest(self) -> bytes:
        return b""


Hash().digest().hex()
```

A comment inside the `.digest()` call is kept, so the fix stays safe.

```py
hashed = (
    # snapshot: hashlib-digest-hex
    sha512(b"some data")
    .digest(
        # text
    )
    .hex()
)
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:72:5
   |
72 | /     sha512(b"some data")
73 | |     .digest(
74 | |         # text
75 | |     )
76 | |     .hex()
   | |__________^
help: Replace with `.hexdigest()`
   |
72 |     sha512(b"some data")
   -     .digest(
73 +     .hexdigest(
74 |         # text
75 |     )
   -     .hex()
76 | )
   |
```

Parentheses around the `.digest()` call are kept, so the fix doesn't leave an unmatched
parenthesis behind.

```py
# snapshot: hashlib-digest-hex
(sha256(b"text").digest()).hex()

# snapshot: hashlib-digest-hex
digest = (
    sha256(b"text")
    .digest()
).hex()
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:79:1
   |
79 | (sha256(b"text").digest()).hex()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
   |
78 | # snapshot: hashlib-digest-hex
   - (sha256(b"text").digest()).hex()
79 + (sha256(b"text").hexdigest())
80 |
   |


error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:82:10
   |
82 |   digest = (
   |  __________^
83 | |     sha256(b"text")
84 | |     .digest()
85 | | ).hex()
   | |_______^
help: Replace with `.hexdigest()`
   |
83 |     sha256(b"text")
   -     .digest()
   - ).hex()
84 +     .hexdigest()
85 + )
86 | # snapshot: hashlib-digest-hex
   |
```

Parentheses around the `.hex` attribute are kept as well.

```py
# snapshot: hashlib-digest-hex
(sha256().digest().hex)()
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:87:1
   |
87 | (sha256().digest().hex)()
   | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
   |
86 | # snapshot: hashlib-digest-hex
   - (sha256().digest().hex)()
87 + (sha256().hexdigest())
88 | hashed = (
   |
```

A comment between `.digest()` and `.hex()` would be removed, so that fix is unsafe.

```py
hashed = (
    # snapshot: hashlib-digest-hex
    sha512(b"some data")
    .digest()
    # text
    .hex()
)
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:90:5
   |
90 | /     sha512(b"some data")
91 | |     .digest()
92 | |     # text
93 | |     .hex()
   | |__________^
help: Replace with `.hexdigest()`
   |
90 |     sha512(b"some data")
   -     .digest()
   -     # text
   -     .hex()
91 +     .hexdigest()
92 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

A line continuation between `.hex` and `()` is removed together with the call, so it doesn't
leave a dangling backslash.

```py
# snapshot: hashlib-digest-hex
sha256().digest().hex \
()
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
  --> src/mdtest_snippet.py:96:1
   |
96 | / sha256().digest().hex \
97 | | ()
   | |__^
help: Replace with `.hexdigest()`
   |
95 | # snapshot: hashlib-digest-hex
   - sha256().digest().hex \
   - ()
96 + sha256().hexdigest()
97 | from typing import Annotated
   |
```

The fix also applies inside a string annotation.

```py
from typing import Annotated

# snapshot: hashlib-digest-hex
annotated: "Annotated[str, hashlib.sha256().digest().hex()]"
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
   --> src/mdtest_snippet.py:101:28
    |
101 | annotated: "Annotated[str, hashlib.sha256().digest().hex()]"
    |                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
    |
100 | # snapshot: hashlib-digest-hex
    - annotated: "Annotated[str, hashlib.sha256().digest().hex()]"
101 + annotated: "Annotated[str, hashlib.sha256().hexdigest()]"
102 | # snapshot: hashlib-digest-hex
    |
```

A comment inside a string annotation would be removed as well, so that fix is unsafe.

```py
# snapshot: hashlib-digest-hex
commented: """Annotated[str, hashlib.sha256().digest().hex(
    # Keep me
)]"""
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
   --> src/mdtest_snippet.py:103:30
    |
103 |   commented: """Annotated[str, hashlib.sha256().digest().hex(
    |  ______________________________^
104 | |     # Keep me
105 | | )]"""
    | |_^
help: Replace with `.hexdigest()`
    |
102 | # snapshot: hashlib-digest-hex
    - commented: """Annotated[str, hashlib.sha256().digest().hex(
    -     # Keep me
    - )]"""
103 + commented: """Annotated[str, hashlib.sha256().hexdigest()]"""
104 | # snapshot: hashlib-digest-hex
    |
note: This is an unsafe fix and may change runtime behavior
```

A string annotation with escape sequences is reported without a fix, because its source positions
can't be recovered.

```py
# snapshot: hashlib-digest-hex
escaped: "Annotated[str, hashlib.sha256(b\"hello\").digest().hex()]"
```

```snapshot
error[FURB181]: Use of hashlib's `.digest().hex()`
   --> src/mdtest_snippet.py:107:10
    |
107 | escaped: "Annotated[str, hashlib.sha256(b\"hello\").digest().hex()]"
    |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `.hexdigest()`
```
