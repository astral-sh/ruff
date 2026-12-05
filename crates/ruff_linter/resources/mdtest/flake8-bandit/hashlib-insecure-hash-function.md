# `hashlib-insecure-hash-function` (`S324`)

```toml
target-version = "py315"
lint.select = ["S324"]
```

## Insecure hashes

Weak `hashlib` algorithms are reported by name, including constructor calls and imported aliases.

```py
import crypt
import hashlib
from hashlib import new as hashlib_new
from hashlib import sha1 as hashlib_sha1

# snapshot: hashlib-insecure-hash-function
hashlib.new("md5")
# snapshot: hashlib-insecure-hash-function
hashlib.new("md4", b"test")
# error: [hashlib-insecure-hash-function] "Probable use of insecure hash functions in `hashlib`: `md5`"
hashlib.new(name="md5", data=b"test")
# snapshot: hashlib-insecure-hash-function
hashlib.new("MD4", data=b"test")
# snapshot: hashlib-insecure-hash-function
hashlib.new("sha1")
# error: [hashlib-insecure-hash-function] "Probable use of insecure hash functions in `hashlib`: `sha1`"
hashlib.new("sha1", data=b"test")
# snapshot: hashlib-insecure-hash-function
hashlib.new("sha", data=b"test")
# snapshot: hashlib-insecure-hash-function
hashlib.new(name="SHA", data=b"test")
# snapshot: hashlib-insecure-hash-function
hashlib.sha(data=b"test")
# snapshot: hashlib-insecure-hash-function
hashlib.md5()
# error: [hashlib-insecure-hash-function] "Probable use of insecure hash functions in `hashlib`: `sha1`"
hashlib_new("sha1")
# snapshot: hashlib-insecure-hash-function
hashlib_sha1("sha1")
```

```snapshot
error[S324]: Probable use of insecure hash functions in `hashlib`: `md5`
 --> src/mdtest_snippet.py:7:13
  |
7 | hashlib.new("md5")
  |             ^^^^^


error[S324]: Probable use of insecure hash functions in `hashlib`: `md4`
 --> src/mdtest_snippet.py:9:13
  |
9 | hashlib.new("md4", b"test")
  |             ^^^^^


error[S324]: Probable use of insecure hash functions in `hashlib`: `MD4`
  --> src/mdtest_snippet.py:13:13
   |
13 | hashlib.new("MD4", data=b"test")
   |             ^^^^^


error[S324]: Probable use of insecure hash functions in `hashlib`: `sha1`
  --> src/mdtest_snippet.py:15:13
   |
15 | hashlib.new("sha1")
   |             ^^^^^^


error[S324]: Probable use of insecure hash functions in `hashlib`: `sha`
  --> src/mdtest_snippet.py:19:13
   |
19 | hashlib.new("sha", data=b"test")
   |             ^^^^^


error[S324]: Probable use of insecure hash functions in `hashlib`: `SHA`
  --> src/mdtest_snippet.py:21:18
   |
21 | hashlib.new(name="SHA", data=b"test")
   |                  ^^^^^


error[S324]: Probable use of insecure hash functions in `hashlib`: `sha`
  --> src/mdtest_snippet.py:23:1
   |
23 | hashlib.sha(data=b"test")
   | ^^^^^^^^^^^


error[S324]: Probable use of insecure hash functions in `hashlib`: `md5`
  --> src/mdtest_snippet.py:25:1
   |
25 | hashlib.md5()
   | ^^^^^^^^^^^


error[S324]: Probable use of insecure hash functions in `hashlib`: `sha1`
  --> src/mdtest_snippet.py:29:1
   |
29 | hashlib_sha1("sha1")
   | ^^^^^^^^^^^^
```

Explicitly requesting security use does not exempt an insecure hash.

```py
# error: [hashlib-insecure-hash-function] "Probable use of insecure hash functions in `hashlib`: `sha1`"
hashlib.new("sha1", usedforsecurity=True)
```

Weak `crypt` hashing methods are reported for both `crypt` and `mksalt`.

```py
# snapshot: hashlib-insecure-hash-function
crypt.crypt("test", salt=crypt.METHOD_CRYPT)
# snapshot: hashlib-insecure-hash-function
crypt.crypt("test", salt=crypt.METHOD_MD5)
# snapshot: hashlib-insecure-hash-function
crypt.crypt("test", salt=crypt.METHOD_BLOWFISH)
# error: [hashlib-insecure-hash-function] "Probable use of insecure hash functions in `crypt`: `crypt.METHOD_BLOWFISH`"
crypt.crypt("test", crypt.METHOD_BLOWFISH)

# error: [hashlib-insecure-hash-function] "Probable use of insecure hash functions in `crypt`: `crypt.METHOD_CRYPT`"
crypt.mksalt(crypt.METHOD_CRYPT)
# error: [hashlib-insecure-hash-function] "Probable use of insecure hash functions in `crypt`: `crypt.METHOD_MD5`"
crypt.mksalt(crypt.METHOD_MD5)
# error: [hashlib-insecure-hash-function] "Probable use of insecure hash functions in `crypt`: `crypt.METHOD_BLOWFISH`"
crypt.mksalt(crypt.METHOD_BLOWFISH)
```

```snapshot
error[S324]: Probable use of insecure hash functions in `crypt`: `crypt.METHOD_CRYPT`
  --> src/mdtest_snippet.py:33:26
   |
33 | crypt.crypt("test", salt=crypt.METHOD_CRYPT)
   |                          ^^^^^^^^^^^^^^^^^^


error[S324]: Probable use of insecure hash functions in `crypt`: `crypt.METHOD_MD5`
  --> src/mdtest_snippet.py:35:26
   |
35 | crypt.crypt("test", salt=crypt.METHOD_MD5)
   |                          ^^^^^^^^^^^^^^^^


error[S324]: Probable use of insecure hash functions in `crypt`: `crypt.METHOD_BLOWFISH`
  --> src/mdtest_snippet.py:37:26
   |
37 | crypt.crypt("test", salt=crypt.METHOD_BLOWFISH)
   |                          ^^^^^^^^^^^^^^^^^^^^^
```

Secure algorithms, an explicit `usedforsecurity=False`, and secure or omitted `crypt` methods are
accepted.

```py
hashlib.new("sha256")
hashlib.new("SHA512")
hashlib.sha256(data=b"test")
# usedforsecurity arg only available in Python 3.9+
hashlib_new(name="sha1", usedforsecurity=False)
hashlib_sha1(name="sha1", usedforsecurity=False)
hashlib.md4(usedforsecurity=False)
hashlib.new(name="sha256", usedforsecurity=False)

crypt.crypt("test")
crypt.crypt("test", salt=crypt.METHOD_SHA256)
crypt.crypt("test", salt=crypt.METHOD_SHA512)

crypt.mksalt()
crypt.mksalt(crypt.METHOD_SHA256)
crypt.mksalt(crypt.METHOD_SHA512)
```

Algorithm-name matching is case insensitive.

```py
# snapshot: hashlib-insecure-hash-function
hashlib.new("Md5")

hashlib.new("Sha256")
```

```snapshot
error[S324]: Probable use of insecure hash functions in `hashlib`: `Md5`
  --> src/mdtest_snippet.py:64:13
   |
64 | hashlib.new("Md5")
   |             ^^^^^
```
