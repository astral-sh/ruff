# `redundant-open-modes` (`UP015`)

```toml
target-version = "py315"
lint.select = ["UP015"]
```

## File-opening modes

Ruff removes a redundant mode argument, or replaces it with the equivalent reduced mode. These
fixes are safe.

```py
# snapshot: redundant-open-modes
open("foo", "U")
# snapshot: redundant-open-modes
open("foo", "Ur")
```

```snapshot
error[UP015]: Unnecessary mode argument
 --> src/mdtest_snippet.py:2:13
  |
2 | open("foo", "U")
  |             ^^^
help: Remove mode argument
  |
1 | # snapshot: redundant-open-modes
  - open("foo", "U")
2 + open("foo")
3 | # snapshot: redundant-open-modes
  |


error[UP015]: Unnecessary mode argument
 --> src/mdtest_snippet.py:4:13
  |
4 | open("foo", "Ur")
  |             ^^^^
help: Remove mode argument
  |
3 | # snapshot: redundant-open-modes
  - open("foo", "Ur")
4 + open("foo")
5 | # snapshot: redundant-open-modes
  |
```

Binary universal-newline modes reduce to `rb`.

```py
# snapshot: redundant-open-modes
open("foo", "Ub")
# snapshot: redundant-open-modes
open("foo", "rUb")
```

```snapshot
error[UP015]: Unnecessary modes, use `rb`
 --> src/mdtest_snippet.py:6:13
  |
6 | open("foo", "Ub")
  |             ^^^^
help: Replace with `rb`
  |
5 | # snapshot: redundant-open-modes
  - open("foo", "Ub")
6 + open("foo", "rb")
7 | # snapshot: redundant-open-modes
  |


error[UP015]: Unnecessary modes, use `rb`
 --> src/mdtest_snippet.py:8:13
  |
8 | open("foo", "rUb")
  |             ^^^^^
help: Replace with `rb`
  |
7 | # snapshot: redundant-open-modes
  - open("foo", "rUb")
8 + open("foo", "rb")
9 | # snapshot: redundant-open-modes
  |
```

The default read and text modes can be omitted, including when another keyword follows.

```py
# snapshot: redundant-open-modes
open("foo", "r")
# snapshot: redundant-open-modes
open("foo", "rt")
# snapshot: redundant-open-modes
open("f", "r", encoding="UTF-8")
```

```snapshot
error[UP015]: Unnecessary mode argument
  --> src/mdtest_snippet.py:10:13
   |
10 | open("foo", "r")
   |             ^^^
help: Remove mode argument
   |
9  | # snapshot: redundant-open-modes
   - open("foo", "r")
10 + open("foo")
11 | # snapshot: redundant-open-modes
   |


error[UP015]: Unnecessary mode argument
  --> src/mdtest_snippet.py:12:13
   |
12 | open("foo", "rt")
   |             ^^^^
help: Remove mode argument
   |
11 | # snapshot: redundant-open-modes
   - open("foo", "rt")
12 + open("foo")
13 | # snapshot: redundant-open-modes
   |


error[UP015]: Unnecessary mode argument
  --> src/mdtest_snippet.py:14:11
   |
14 | open("f", "r", encoding="UTF-8")
   |           ^^^
help: Remove mode argument
   |
13 | # snapshot: redundant-open-modes
   - open("f", "r", encoding="UTF-8")
14 + open("f", encoding="UTF-8")
15 | # snapshot: redundant-open-modes
   |
```

Explicit text write modes reduce to `w`.

```py
# snapshot: redundant-open-modes
open("f", "wt")
# snapshot: redundant-open-modes
open("f", "tw")
```

```snapshot
error[UP015]: Unnecessary modes, use `w`
  --> src/mdtest_snippet.py:16:11
   |
16 | open("f", "wt")
   |           ^^^^
help: Replace with `w`
   |
15 | # snapshot: redundant-open-modes
   - open("f", "wt")
16 + open("f", "w")
17 | # snapshot: redundant-open-modes
   |


error[UP015]: Unnecessary modes, use `w`
  --> src/mdtest_snippet.py:18:11
   |
18 | open("f", "tw")
   |           ^^^^
help: Replace with `w`
   |
17 | # snapshot: redundant-open-modes
   - open("f", "tw")
18 + open("f", "w")
19 | # snapshot: redundant-open-modes
   |
```

The same reductions apply to `with` items.

```py
# snapshot: redundant-open-modes
with open("foo", "U") as f:
    pass
# error: 18 [redundant-open-modes] "Unnecessary mode argument"
with open("foo", "Ur") as f:
    pass
```

```snapshot
error[UP015]: Unnecessary mode argument
  --> src/mdtest_snippet.py:20:18
   |
20 | with open("foo", "U") as f:
   |                  ^^^
help: Remove mode argument
   |
19 | # snapshot: redundant-open-modes
   - with open("foo", "U") as f:
20 + with open("foo") as f:
21 |     pass
   |
```

```py
# snapshot: redundant-open-modes
with open("foo", "Ub") as f:
    pass
# error: 18 [redundant-open-modes] "Unnecessary modes, use `rb`"
with open("foo", "rUb") as f:
    pass
# error: 18 [redundant-open-modes] "Unnecessary mode argument"
with open("foo", "r") as f:
    pass
# error: 18 [redundant-open-modes] "Unnecessary mode argument"
with open("foo", "rt") as f:
    pass
# error: 18 [redundant-open-modes] "Unnecessary mode argument"
with open("foo", "r", encoding="UTF-8") as f:
    pass
# error: 18 [redundant-open-modes] "Unnecessary modes, use `w`"
with open("foo", "wt") as f:
    pass
```

```snapshot
error[UP015]: Unnecessary modes, use `rb`
  --> src/mdtest_snippet.py:26:18
   |
26 | with open("foo", "Ub") as f:
   |                  ^^^^
help: Replace with `rb`
   |
25 | # snapshot: redundant-open-modes
   - with open("foo", "Ub") as f:
26 + with open("foo", "rb") as f:
27 |     pass
   |
```

A nested call in the filename argument does not affect mode handling.

```py
# snapshot: redundant-open-modes
open(f("a", "b", "c"), "U")
# snapshot: redundant-open-modes
open(f("a", "b", "c"), "Ub")
```

```snapshot
error[UP015]: Unnecessary mode argument
  --> src/mdtest_snippet.py:44:24
   |
44 | open(f("a", "b", "c"), "U")
   |                        ^^^
help: Remove mode argument
   |
43 | # snapshot: redundant-open-modes
   - open(f("a", "b", "c"), "U")
44 + open(f("a", "b", "c"))
45 | # snapshot: redundant-open-modes
   |


error[UP015]: Unnecessary modes, use `rb`
  --> src/mdtest_snippet.py:46:24
   |
46 | open(f("a", "b", "c"), "Ub")
   |                        ^^^^
help: Replace with `rb`
   |
45 | # snapshot: redundant-open-modes
   - open(f("a", "b", "c"), "Ub")
46 + open(f("a", "b", "c"), "rb")
47 | # error: 29 [redundant-open-modes] "Unnecessary mode argument"
   |
```

```py
# error: 29 [redundant-open-modes] "Unnecessary mode argument"
with open(f("a", "b", "c"), "U") as f:
    pass
# error: 29 [redundant-open-modes] "Unnecessary modes, use `rb`"
with open(f("a", "b", "c"), "Ub") as f:
    pass
```

Each opening call in a multi-item `with` statement is checked separately.

```py
# snapshot: redundant-open-modes
# snapshot: redundant-open-modes
with open("foo", "U") as fa, open("bar", "U") as fb:
    pass
```

```snapshot
error[UP015]: Unnecessary mode argument
  --> src/mdtest_snippet.py:55:18
   |
55 | with open("foo", "U") as fa, open("bar", "U") as fb:
   |                  ^^^
help: Remove mode argument
   |
54 | # snapshot: redundant-open-modes
   - with open("foo", "U") as fa, open("bar", "U") as fb:
55 + with open("foo") as fa, open("bar", "U") as fb:
56 |     pass
   |


error[UP015]: Unnecessary mode argument
  --> src/mdtest_snippet.py:55:42
   |
55 | with open("foo", "U") as fa, open("bar", "U") as fb:
   |                                          ^^^
help: Remove mode argument
   |
54 | # snapshot: redundant-open-modes
   - with open("foo", "U") as fa, open("bar", "U") as fb:
55 + with open("foo", "U") as fa, open("bar") as fb:
56 |     pass
   |
```

```py
# snapshot: redundant-open-modes
# snapshot: redundant-open-modes
with open("foo", "Ub") as fa, open("bar", "Ub") as fb:
    pass
```

```snapshot
error[UP015]: Unnecessary modes, use `rb`
  --> src/mdtest_snippet.py:59:18
   |
59 | with open("foo", "Ub") as fa, open("bar", "Ub") as fb:
   |                  ^^^^
help: Replace with `rb`
   |
58 | # snapshot: redundant-open-modes
   - with open("foo", "Ub") as fa, open("bar", "Ub") as fb:
59 + with open("foo", "rb") as fa, open("bar", "Ub") as fb:
60 |     pass
   |


error[UP015]: Unnecessary modes, use `rb`
  --> src/mdtest_snippet.py:59:43
   |
59 | with open("foo", "Ub") as fa, open("bar", "Ub") as fb:
   |                                           ^^^^
help: Replace with `rb`
   |
58 | # snapshot: redundant-open-modes
   - with open("foo", "Ub") as fa, open("bar", "Ub") as fb:
59 + with open("foo", "Ub") as fa, open("bar", "rb") as fb:
60 |     pass
   |
```

A redundant keyword mode is removed whether it follows a positional argument, follows another
keyword, or comes first.

```py
# snapshot: redundant-open-modes
open("foo", mode="U")
# snapshot: redundant-open-modes
open(name="foo", mode="U")
# snapshot: redundant-open-modes
open(mode="U", name="foo")
```

```snapshot
error[UP015]: Unnecessary mode argument
  --> src/mdtest_snippet.py:62:18
   |
62 | open("foo", mode="U")
   |                  ^^^
help: Remove mode argument
   |
61 | # snapshot: redundant-open-modes
   - open("foo", mode="U")
62 + open("foo")
63 | # snapshot: redundant-open-modes
   |


error[UP015]: Unnecessary mode argument
  --> src/mdtest_snippet.py:64:23
   |
64 | open(name="foo", mode="U")
   |                       ^^^
help: Remove mode argument
   |
63 | # snapshot: redundant-open-modes
   - open(name="foo", mode="U")
64 + open(name="foo")
65 | # snapshot: redundant-open-modes
   |


error[UP015]: Unnecessary mode argument
  --> src/mdtest_snippet.py:66:11
   |
66 | open(mode="U", name="foo")
   |           ^^^
help: Remove mode argument
   |
65 | # snapshot: redundant-open-modes
   - open(mode="U", name="foo")
66 + open(name="foo")
67 | # error: 23 [redundant-open-modes] "Unnecessary mode argument"
   |
```

```py
# error: 23 [redundant-open-modes] "Unnecessary mode argument"
with open("foo", mode="U") as f:
    pass
# error: 28 [redundant-open-modes] "Unnecessary mode argument"
with open(name="foo", mode="U") as f:
    pass
# error: 16 [redundant-open-modes] "Unnecessary mode argument"
with open(mode="U", name="foo") as f:
    pass
```

A binary keyword mode is replaced without removing the keyword.

```py
# snapshot: redundant-open-modes
open("foo", mode="Ub")
# snapshot: redundant-open-modes
open(name="foo", mode="Ub")
# snapshot: redundant-open-modes
open(mode="Ub", name="foo")
```

```snapshot
error[UP015]: Unnecessary modes, use `rb`
  --> src/mdtest_snippet.py:77:18
   |
77 | open("foo", mode="Ub")
   |                  ^^^^
help: Replace with `rb`
   |
76 | # snapshot: redundant-open-modes
   - open("foo", mode="Ub")
77 + open("foo", mode="rb")
78 | # snapshot: redundant-open-modes
   |


error[UP015]: Unnecessary modes, use `rb`
  --> src/mdtest_snippet.py:79:23
   |
79 | open(name="foo", mode="Ub")
   |                       ^^^^
help: Replace with `rb`
   |
78 | # snapshot: redundant-open-modes
   - open(name="foo", mode="Ub")
79 + open(name="foo", mode="rb")
80 | # snapshot: redundant-open-modes
   |


error[UP015]: Unnecessary modes, use `rb`
  --> src/mdtest_snippet.py:81:11
   |
81 | open(mode="Ub", name="foo")
   |           ^^^^
help: Replace with `rb`
   |
80 | # snapshot: redundant-open-modes
   - open(mode="Ub", name="foo")
81 + open(mode="rb", name="foo")
82 | # error: 23 [redundant-open-modes] "Unnecessary modes, use `rb`"
   |
```

```py
# error: 23 [redundant-open-modes] "Unnecessary modes, use `rb`"
with open("foo", mode="Ub") as f:
    pass
# error: 28 [redundant-open-modes] "Unnecessary modes, use `rb`"
with open(name="foo", mode="Ub") as f:
    pass
# error: 16 [redundant-open-modes] "Unnecessary modes, use `rb`"
with open(mode="Ub", name="foo") as f:
    pass
```

Deletion preserves the other keyword arguments when `mode` appears near the beginning or end.

<!-- fmt:off -->

```py
# snapshot: redundant-open-modes
open(file="foo", mode='U', buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None)
# snapshot: redundant-open-modes
open(file="foo", buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None, mode='U')
```

```snapshot
error[UP015]: Unnecessary mode argument
  --> src/mdtest_snippet.py:92:23
   |
92 | open(file="foo", mode='U', buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None)
   |                       ^^^
help: Remove mode argument
   |
91 | # snapshot: redundant-open-modes
   - open(file="foo", mode='U', buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None)
92 + open(file="foo", buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None)
93 | # snapshot: redundant-open-modes
   |


error[UP015]: Unnecessary mode argument
  --> src/mdtest_snippet.py:94:106
   |
94 | open(file="foo", buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None, mode='U')
   |                                                                                                          ^^^
help: Remove mode argument
   |
93 | # snapshot: redundant-open-modes
   - open(file="foo", buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None, mode='U')
94 + open(file="foo", buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None)
95 | # snapshot: redundant-open-modes
   |
```

<!-- fmt:on -->

It also handles a mode between other keywords or as the first keyword.

<!-- fmt:off -->

```py
# snapshot: redundant-open-modes
open(file="foo", buffering=-1, encoding=None, errors=None, mode='U', newline=None, closefd=True, opener=None)
# snapshot: redundant-open-modes
open(mode='U', file="foo", buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None)

```

```snapshot
error[UP015]: Unnecessary mode argument
  --> src/mdtest_snippet.py:96:65
   |
96 | open(file="foo", buffering=-1, encoding=None, errors=None, mode='U', newline=None, closefd=True, opener=None)
   |                                                                 ^^^
help: Remove mode argument
   |
95 | # snapshot: redundant-open-modes
   - open(file="foo", buffering=-1, encoding=None, errors=None, mode='U', newline=None, closefd=True, opener=None)
96 + open(file="foo", buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None)
97 | # snapshot: redundant-open-modes
   |


error[UP015]: Unnecessary mode argument
  --> src/mdtest_snippet.py:98:11
   |
98 | open(mode='U', file="foo", buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None)
   |           ^^^
help: Remove mode argument
   |
97 | # snapshot: redundant-open-modes
   - open(mode='U', file="foo", buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None)
98 + open(file="foo", buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None)
99 |
   |
```

<!-- fmt:on -->

A nondefault reduced mode keeps the keyword in each position.

<!-- fmt:off -->

```py
# snapshot: redundant-open-modes
open(file="foo", mode='Ub', buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None)
# error: 106 [redundant-open-modes] "Unnecessary modes, use `rb`"
open(file="foo", buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None, mode='Ub')
# error: 65 [redundant-open-modes] "Unnecessary modes, use `rb`"
open(file="foo", buffering=-1, encoding=None, errors=None, mode='Ub', newline=None, closefd=True, opener=None)
# error: 11 [redundant-open-modes] "Unnecessary modes, use `rb`"
open(mode='Ub', file="foo", buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None)

```

```snapshot
error[UP015]: Unnecessary modes, use `rb`
   --> src/mdtest_snippet.py:101:23
    |
101 | open(file="foo", mode='Ub', buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None)
    |                       ^^^^
help: Replace with `rb`
    |
100 | # snapshot: redundant-open-modes
    - open(file="foo", mode='Ub', buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None)
101 + open(file="foo", mode="rb", buffering=-1, encoding=None, errors=None, newline=None, closefd=True, opener=None)
102 | # error: 106 [redundant-open-modes] "Unnecessary modes, use `rb`"
    |
```

<!-- fmt:on -->

`aiofiles.open` is checked as well.

```py
import aiofiles

# snapshot: redundant-open-modes
aiofiles.open("foo", "U")
# error: 22 [redundant-open-modes] "Unnecessary mode argument"
aiofiles.open("foo", "r")
# snapshot: redundant-open-modes
aiofiles.open("foo", mode="r")
```

```snapshot
error[UP015]: Unnecessary mode argument
   --> src/mdtest_snippet.py:112:22
    |
112 | aiofiles.open("foo", "U")
    |                      ^^^
help: Remove mode argument
    |
111 | # snapshot: redundant-open-modes
    - aiofiles.open("foo", "U")
112 + aiofiles.open("foo")
113 | # error: 22 [redundant-open-modes] "Unnecessary mode argument"
    |


error[UP015]: Unnecessary mode argument
   --> src/mdtest_snippet.py:116:27
    |
116 | aiofiles.open("foo", mode="r")
    |                           ^^^
help: Remove mode argument
    |
115 | # snapshot: redundant-open-modes
    - aiofiles.open("foo", mode="r")
116 + aiofiles.open("foo")
117 | open("foo", "r+")
    |
```

Nonredundant and invalid modes are not reported.

```py
open("foo", "r+")
open("foo", "rb")
open("foo", "r+b")
open("foo", "UU")
open("foo", "wtt")
```

## Quoted invalid annotation

A call embedded in a quoted annotation is still checked without panicking
([#11736](https://github.com/astral-sh/ruff/issues/11736)).

```py
# snapshot: redundant-open-modes
x: 'open("foo", "r")'
```

```snapshot
error[UP015]: Unnecessary mode argument
 --> src/mdtest_snippet.py:2:17
  |
2 | x: 'open("foo", "r")'
  |                 ^^^
help: Remove mode argument
  |
1 | # snapshot: redundant-open-modes
  - x: 'open("foo", "r")'
2 + x: 'open("foo")'
  |
```
