# `bad-file-permissions` (`S103`)

```toml
target-version = "py315"
lint.select = ["S103"]
```

## Permission masks

Ruff reports permission masks that grant excessive access.

```py
import os
import stat

keyfile = "foo"

# snapshot: bad-file-permissions
os.chmod("/etc/passwd", 0o227)
```

```snapshot
error[S103]: `os.chmod` setting a permissive mask `0o227` on file or directory
 --> src/mdtest_snippet.py:7:25
  |
7 | os.chmod("/etc/passwd", 0o227)
  |                         ^^^^^
```

Preview mode also reports group-writable masks.

```py
# error: 25 [bad-file-permissions] "`os.chmod` setting a permissive mask `0o7` on file or directory"
os.chmod("/etc/passwd", 0o7)
# snapshot(preview): bad-file-permissions
os.chmod("/etc/passwd", 0o664)
```

```snapshot
error[S103]: `os.chmod` setting a permissive mask `0o664` on file or directory
  --> src/mdtest_snippet.py:11:25
   |
11 | os.chmod("/etc/passwd", 0o664)
   |                         ^^^^^
```

Numeric masks, composed `stat` constants, and invalid bits are checked on the mask argument.

```py
# error: 25 [bad-file-permissions] "`os.chmod` setting a permissive mask `0o777` on file or directory"
os.chmod("/etc/passwd", 0o777)
# error: 25 [bad-file-permissions] "`os.chmod` setting a permissive mask `0o770` on file or directory"
os.chmod("/etc/passwd", 0o770)
# error: 25 [bad-file-permissions] "`os.chmod` setting a permissive mask `0o776` on file or directory"
os.chmod("/etc/passwd", 0o776)
# error(preview): 25 [bad-file-permissions] "`os.chmod` setting a permissive mask `0o760` on file or directory"
os.chmod("/etc/passwd", 0o760)
# error: 23 [bad-file-permissions] "`os.chmod` setting a permissive mask `0o777` on file or directory"
os.chmod("~/.bashrc", 511)
# error: 24 [bad-file-permissions] "`os.chmod` setting a permissive mask `0o777` on file or directory"
os.chmod("/etc/hosts", 0o777)
# error: 25 [bad-file-permissions] "`os.chmod` setting a permissive mask `0o777` on file or directory"
os.chmod("/tmp/oh_hai", 0x1FF)
os.chmod("/etc/passwd", stat.S_IRWXU)
# error: 19 [bad-file-permissions] "`os.chmod` setting a permissive mask `0o777` on file or directory"
os.chmod(keyfile, 0o777)
# error: 19 [bad-file-permissions] "`os.chmod` setting a permissive mask `0o777` on file or directory"
os.chmod(keyfile, 0o7 | 0o70 | 0o700)
# snapshot: bad-file-permissions
os.chmod(keyfile, stat.S_IRWXO | stat.S_IRWXG | stat.S_IRWXU)
```

```snapshot
error[S103]: `os.chmod` setting a permissive mask `0o777` on file or directory
  --> src/mdtest_snippet.py:32:19
   |
32 | os.chmod(keyfile, stat.S_IRWXO | stat.S_IRWXG | stat.S_IRWXU)
   |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
# error: 27 [bad-file-permissions] "`os.chmod` setting a permissive mask `0o10` on file or directory"
os.chmod("~/hidden_exec", stat.S_IXGRP)
# error(preview): 27 [bad-file-permissions] "`os.chmod` setting a permissive mask `0o1` on file or directory"
os.chmod("~/hidden_exec", stat.S_IXOTH)
# error: 25 [bad-file-permissions] "`os.chmod` setting a permissive mask `0o2` on file or directory"
os.chmod("/etc/passwd", stat.S_IWOTH)
# snapshot: bad-file-permissions
os.chmod("/etc/passwd", 0o100000000)
```

```snapshot
error[S103]: `os.chmod` setting an invalid mask on file or directory
  --> src/mdtest_snippet.py:40:25
   |
40 | os.chmod("/etc/passwd", 0o100000000)
   |                         ^^^^^^^^^^^
```

Group execute permission is reported in stable mode; preview additionally reports group write permission.

```py
# https://github.com/astral-sh/ruff/issues/18863
# error(preview): 30 [bad-file-permissions] "`os.chmod` setting a permissive mask `0o21` on file or directory"
os.chmod("/etc/secrets.txt", 0o21)
# error: 30 [bad-file-permissions] "`os.chmod` setting a permissive mask `0o11` on file or directory"
os.chmod("/etc/secrets.txt", 0o11)
```

For partially known masks, Ruff reports dangerous bits known to be set.

```py
def f(path, mode):
    # snapshot: bad-file-permissions
    os.chmod(path, mode | 0o777)
    os.chmod(path, mode | 0o700)
    os.chmod(path, mode & 0o700)
```

```snapshot
error[S103]: `os.chmod` setting a permissive mask `0o777` on file or directory
  --> src/mdtest_snippet.py:48:20
   |
48 |     os.chmod(path, mode | 0o777)
   |                    ^^^^^^^^^^^^
```

Bitwise operations can restrict an otherwise invalid mask. Oversized masks are invalid unless the known result is restricted.

```py
os.chmod("/etc/secrets.txt", 0o777777 & 0o700)
# snapshot: bad-file-permissions
os.chmod("/etc/secrets.txt", 0o777777 & 0o777)
```

```snapshot
error[S103]: `os.chmod` setting a permissive mask `0o777` on file or directory
  --> src/mdtest_snippet.py:53:30
   |
53 | os.chmod("/etc/secrets.txt", 0o777777 & 0o777)
   |                              ^^^^^^^^^^^^^^^^
```

```py
# error: 25 [bad-file-permissions] "`os.chmod` setting an invalid mask on file or directory"
os.chmod("/etc/passwd", 0o200000)

# error: 25 [bad-file-permissions] "`os.chmod` setting an invalid mask on file or directory"
os.chmod("/etc/passwd", 99999999999999999999999)
os.chmod("/etc/passwd", 99999999999999999999999 & 0o200000)
# snapshot: bad-file-permissions
os.chmod("/etc/passwd", 99999999999999999999999 | 0o777)
```

```snapshot
error[S103]: `os.chmod` setting an invalid mask on file or directory
  --> src/mdtest_snippet.py:61:25
   |
61 | os.chmod("/etc/passwd", 99999999999999999999999 | 0o777)
   |                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
os.chmod("/tmp/x", 18446744073709551616 ^ 18446744073709551616)
```
