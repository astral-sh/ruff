# `unnecessary-literal-set` (`C405`)

```toml
target-version = "py315"
lint.select = ["C405"]
```

## Set literals

A non-empty list or tuple literal passed to `set` can be rewritten as a set literal. Empty list and
tuple arguments simplify to `set()`; a standalone `set()` call is accepted.

```py
# snapshot: unnecessary-literal-set
set([1, 2])
# snapshot: unnecessary-literal-set
set((1, 2))
# snapshot: unnecessary-literal-set
set([])
# snapshot: unnecessary-literal-set
set(())
set()
```

```snapshot
error[C405]: Unnecessary list literal (rewrite as a set literal)
 --> src/mdtest_snippet.py:2:1
  |
2 | set([1, 2])
  | ^^^^^^^^^^^
help: Rewrite as a set literal
  |
1 | # snapshot: unnecessary-literal-set
  - set([1, 2])
2 + {1, 2}
3 | # snapshot: unnecessary-literal-set
  |
note: This is an unsafe fix and may change runtime behavior


error[C405]: Unnecessary tuple literal (rewrite as a set literal)
 --> src/mdtest_snippet.py:4:1
  |
4 | set((1, 2))
  | ^^^^^^^^^^^
help: Rewrite as a set literal
  |
3 | # snapshot: unnecessary-literal-set
  - set((1, 2))
4 + {1, 2}
5 | # snapshot: unnecessary-literal-set
  |
note: This is an unsafe fix and may change runtime behavior


error[C405]: Unnecessary list literal (rewrite as a set literal)
 --> src/mdtest_snippet.py:6:1
  |
6 | set([])
  | ^^^^^^^
help: Rewrite as a set literal
  |
5 | # snapshot: unnecessary-literal-set
  - set([])
6 + set()
7 | # snapshot: unnecessary-literal-set
  |
note: This is an unsafe fix and may change runtime behavior


error[C405]: Unnecessary tuple literal (rewrite as a set literal)
 --> src/mdtest_snippet.py:8:1
  |
8 | set(())
  | ^^^^^^^
help: Rewrite as a set literal
   |
7  | # snapshot: unnecessary-literal-set
   - set(())
8  | set()
9  + set()
10 | # snapshot: unnecessary-literal-set
   |
note: This is an unsafe fix and may change runtime behavior
```

Singleton and multiline literals preserve the required set syntax.

```py
# snapshot: unnecessary-literal-set
set((1,))
```

```snapshot
error[C405]: Unnecessary tuple literal (rewrite as a set literal)
  --> src/mdtest_snippet.py:11:1
   |
11 | set((1,))
   | ^^^^^^^^^
help: Rewrite as a set literal
   |
10 | # snapshot: unnecessary-literal-set
   - set((1,))
11 + {1}
12 | # snapshot: unnecessary-literal-set
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-set
set((
    1,
))
```

```snapshot
error[C405]: Unnecessary tuple literal (rewrite as a set literal)
  --> src/mdtest_snippet.py:13:1
   |
13 | / set((
14 | |     1,
15 | | ))
   | |__^
help: Rewrite as a set literal
   |
12 | # snapshot: unnecessary-literal-set
   - set((
13 + {
14 |     1,
   - ))
15 + }
16 | # snapshot: unnecessary-literal-set
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-set
set([
    1,
])
```

<!-- fmt:on -->

```snapshot
error[C405]: Unnecessary list literal (rewrite as a set literal)
  --> src/mdtest_snippet.py:17:1
   |
17 | / set([
18 | |     1,
19 | | ])
   | |__^
help: Rewrite as a set literal
   |
16 | # snapshot: unnecessary-literal-set
   - set([
17 + {
18 |     1,
   - ])
19 + }
20 | # snapshot: unnecessary-literal-set
   |
note: This is an unsafe fix and may change runtime behavior
```

A multiline outer call is rewritten too.

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-set
set(
    (1,)
)
```

```snapshot
error[C405]: Unnecessary tuple literal (rewrite as a set literal)
  --> src/mdtest_snippet.py:21:1
   |
21 | / set(
22 | |     (1,)
23 | | )
   | |_^
help: Rewrite as a set literal
   |
20 | # snapshot: unnecessary-literal-set
   - set(
   -     (1,)
   - )
21 + {1}
22 | # snapshot: unnecessary-literal-set
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-set
set(
    [1,]
)
```

<!-- fmt:on -->

```snapshot
error[C405]: Unnecessary list literal (rewrite as a set literal)
  --> src/mdtest_snippet.py:25:1
   |
25 | / set(
26 | |     [1,]
27 | | )
   | |_^
help: Rewrite as a set literal
   |
24 | # snapshot: unnecessary-literal-set
   - set(
   -     [1,]
   - )
25 + {1,}
   |
note: This is an unsafe fix and may change runtime behavior
```

## Set literals in f-strings

The fix preserves the spelling of the literal elements and adds spaces where the new set braces touch interpolation braces.

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-set
f"{set([1,2,3])}"
```

```snapshot
error[C405]: Unnecessary list literal (rewrite as a set literal)
 --> src/mdtest_snippet.py:2:4
  |
2 | f"{set([1,2,3])}"
  |    ^^^^^^^^^^^^
help: Rewrite as a set literal
  |
1 | # snapshot: unnecessary-literal-set
  - f"{set([1,2,3])}"
2 + f"{ {1,2,3} }"
3 | # snapshot: unnecessary-literal-set
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: unnecessary-literal-set
f"{set(['a', 'b'])}"
```

```snapshot
error[C405]: Unnecessary list literal (rewrite as a set literal)
 --> src/mdtest_snippet.py:4:4
  |
4 | f"{set(['a', 'b'])}"
  |    ^^^^^^^^^^^^^^^
help: Rewrite as a set literal
  |
3 | # snapshot: unnecessary-literal-set
  - f"{set(['a', 'b'])}"
4 + f"{ {'a', 'b'} }"
5 | # snapshot: unnecessary-literal-set
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-set
f'{set(["a", "b"])}'
```

```snapshot
error[C405]: Unnecessary list literal (rewrite as a set literal)
 --> src/mdtest_snippet.py:6:4
  |
6 | f'{set(["a", "b"])}'
  |    ^^^^^^^^^^^^^^^
help: Rewrite as a set literal
  |
5 | # snapshot: unnecessary-literal-set
  - f'{set(["a", "b"])}'
6 + f'{ {"a", "b"} }'
7 | # snapshot: unnecessary-literal-set
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: unnecessary-literal-set
# snapshot: unnecessary-literal-set
f"{set(['a', 'b']) - set(['a'])}"
```

```snapshot
error[C405]: Unnecessary list literal (rewrite as a set literal)
 --> src/mdtest_snippet.py:9:4
  |
9 | f"{set(['a', 'b']) - set(['a'])}"
  |    ^^^^^^^^^^^^^^^
help: Rewrite as a set literal
   |
8  | # snapshot: unnecessary-literal-set
   - f"{set(['a', 'b']) - set(['a'])}"
9  + f"{ {'a', 'b'} - set(['a'])}"
10 | # snapshot: unnecessary-literal-set
   |
note: This is an unsafe fix and may change runtime behavior


error[C405]: Unnecessary list literal (rewrite as a set literal)
 --> src/mdtest_snippet.py:9:22
  |
9 | f"{set(['a', 'b']) - set(['a'])}"
  |                      ^^^^^^^^^^
help: Rewrite as a set literal
   |
8  | # snapshot: unnecessary-literal-set
   - f"{set(['a', 'b']) - set(['a'])}"
9  + f"{set(['a', 'b']) - {'a'} }"
10 | # snapshot: unnecessary-literal-set
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-set
# snapshot: unnecessary-literal-set
f"{ set(['a', 'b']) - set(['a']) }"
```

```snapshot
error[C405]: Unnecessary list literal (rewrite as a set literal)
  --> src/mdtest_snippet.py:12:5
   |
12 | f"{ set(['a', 'b']) - set(['a']) }"
   |     ^^^^^^^^^^^^^^^
help: Rewrite as a set literal
   |
11 | # snapshot: unnecessary-literal-set
   - f"{ set(['a', 'b']) - set(['a']) }"
12 + f"{ {'a', 'b'} - set(['a']) }"
13 | # snapshot: unnecessary-literal-set
   |
note: This is an unsafe fix and may change runtime behavior


error[C405]: Unnecessary list literal (rewrite as a set literal)
  --> src/mdtest_snippet.py:12:23
   |
12 | f"{ set(['a', 'b']) - set(['a']) }"
   |                       ^^^^^^^^^^
help: Rewrite as a set literal
   |
11 | # snapshot: unnecessary-literal-set
   - f"{ set(['a', 'b']) - set(['a']) }"
12 + f"{ set(['a', 'b']) - {'a'} }"
13 | # snapshot: unnecessary-literal-set
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: unnecessary-literal-set
# snapshot: unnecessary-literal-set
f"a {set(['a', 'b']) - set(['a'])} b"
```

```snapshot
error[C405]: Unnecessary list literal (rewrite as a set literal)
  --> src/mdtest_snippet.py:15:6
   |
15 | f"a {set(['a', 'b']) - set(['a'])} b"
   |      ^^^^^^^^^^^^^^^
help: Rewrite as a set literal
   |
14 | # snapshot: unnecessary-literal-set
   - f"a {set(['a', 'b']) - set(['a'])} b"
15 + f"a { {'a', 'b'} - set(['a'])} b"
16 | # snapshot: unnecessary-literal-set
   |
note: This is an unsafe fix and may change runtime behavior


error[C405]: Unnecessary list literal (rewrite as a set literal)
  --> src/mdtest_snippet.py:15:24
   |
15 | f"a {set(['a', 'b']) - set(['a'])} b"
   |                        ^^^^^^^^^^
help: Rewrite as a set literal
   |
14 | # snapshot: unnecessary-literal-set
   - f"a {set(['a', 'b']) - set(['a'])} b"
15 + f"a {set(['a', 'b']) - {'a'} } b"
16 | # snapshot: unnecessary-literal-set
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-set
# snapshot: unnecessary-literal-set
f"a { set(['a', 'b']) - set(['a']) } b"
```

```snapshot
error[C405]: Unnecessary list literal (rewrite as a set literal)
  --> src/mdtest_snippet.py:18:7
   |
18 | f"a { set(['a', 'b']) - set(['a']) } b"
   |       ^^^^^^^^^^^^^^^
help: Rewrite as a set literal
   |
17 | # snapshot: unnecessary-literal-set
   - f"a { set(['a', 'b']) - set(['a']) } b"
18 + f"a { {'a', 'b'} - set(['a']) } b"
   |
note: This is an unsafe fix and may change runtime behavior


error[C405]: Unnecessary list literal (rewrite as a set literal)
  --> src/mdtest_snippet.py:18:25
   |
18 | f"a { set(['a', 'b']) - set(['a']) } b"
   |                         ^^^^^^^^^^
help: Rewrite as a set literal
   |
17 | # snapshot: unnecessary-literal-set
   - f"a { set(['a', 'b']) - set(['a']) } b"
18 + f"a { set(['a', 'b']) - {'a'} } b"
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Set literals in template strings

The same left- and right-boundary padding applies to template strings.

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-set
t"{set([1,2,3])}"
```

```snapshot
error[C405]: Unnecessary list literal (rewrite as a set literal)
 --> src/mdtest_snippet.py:2:4
  |
2 | t"{set([1,2,3])}"
  |    ^^^^^^^^^^^^
help: Rewrite as a set literal
  |
1 | # snapshot: unnecessary-literal-set
  - t"{set([1,2,3])}"
2 + t"{ {1,2,3} }"
3 | # snapshot: unnecessary-literal-set
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: unnecessary-literal-set
t"{set(['a', 'b'])}"
```

```snapshot
error[C405]: Unnecessary list literal (rewrite as a set literal)
 --> src/mdtest_snippet.py:4:4
  |
4 | t"{set(['a', 'b'])}"
  |    ^^^^^^^^^^^^^^^
help: Rewrite as a set literal
  |
3 | # snapshot: unnecessary-literal-set
  - t"{set(['a', 'b'])}"
4 + t"{ {'a', 'b'} }"
5 | # snapshot: unnecessary-literal-set
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-set
t'{set(["a", "b"])}'
```

```snapshot
error[C405]: Unnecessary list literal (rewrite as a set literal)
 --> src/mdtest_snippet.py:6:4
  |
6 | t'{set(["a", "b"])}'
  |    ^^^^^^^^^^^^^^^
help: Rewrite as a set literal
  |
5 | # snapshot: unnecessary-literal-set
  - t'{set(["a", "b"])}'
6 + t'{ {"a", "b"} }'
7 | # snapshot: unnecessary-literal-set
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: unnecessary-literal-set
# snapshot: unnecessary-literal-set
t"{set(['a', 'b']) - set(['a'])}"
```

```snapshot
error[C405]: Unnecessary list literal (rewrite as a set literal)
 --> src/mdtest_snippet.py:9:4
  |
9 | t"{set(['a', 'b']) - set(['a'])}"
  |    ^^^^^^^^^^^^^^^
help: Rewrite as a set literal
   |
8  | # snapshot: unnecessary-literal-set
   - t"{set(['a', 'b']) - set(['a'])}"
9  + t"{ {'a', 'b'} - set(['a'])}"
10 | # snapshot: unnecessary-literal-set
   |
note: This is an unsafe fix and may change runtime behavior


error[C405]: Unnecessary list literal (rewrite as a set literal)
 --> src/mdtest_snippet.py:9:22
  |
9 | t"{set(['a', 'b']) - set(['a'])}"
  |                      ^^^^^^^^^^
help: Rewrite as a set literal
   |
8  | # snapshot: unnecessary-literal-set
   - t"{set(['a', 'b']) - set(['a'])}"
9  + t"{set(['a', 'b']) - {'a'} }"
10 | # snapshot: unnecessary-literal-set
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-set
# snapshot: unnecessary-literal-set
t"{ set(['a', 'b']) - set(['a']) }"
```

```snapshot
error[C405]: Unnecessary list literal (rewrite as a set literal)
  --> src/mdtest_snippet.py:12:5
   |
12 | t"{ set(['a', 'b']) - set(['a']) }"
   |     ^^^^^^^^^^^^^^^
help: Rewrite as a set literal
   |
11 | # snapshot: unnecessary-literal-set
   - t"{ set(['a', 'b']) - set(['a']) }"
12 + t"{ {'a', 'b'} - set(['a']) }"
13 | # snapshot: unnecessary-literal-set
   |
note: This is an unsafe fix and may change runtime behavior


error[C405]: Unnecessary list literal (rewrite as a set literal)
  --> src/mdtest_snippet.py:12:23
   |
12 | t"{ set(['a', 'b']) - set(['a']) }"
   |                       ^^^^^^^^^^
help: Rewrite as a set literal
   |
11 | # snapshot: unnecessary-literal-set
   - t"{ set(['a', 'b']) - set(['a']) }"
12 + t"{ set(['a', 'b']) - {'a'} }"
13 | # snapshot: unnecessary-literal-set
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: unnecessary-literal-set
# snapshot: unnecessary-literal-set
t"a {set(['a', 'b']) - set(['a'])} b"
```

```snapshot
error[C405]: Unnecessary list literal (rewrite as a set literal)
  --> src/mdtest_snippet.py:15:6
   |
15 | t"a {set(['a', 'b']) - set(['a'])} b"
   |      ^^^^^^^^^^^^^^^
help: Rewrite as a set literal
   |
14 | # snapshot: unnecessary-literal-set
   - t"a {set(['a', 'b']) - set(['a'])} b"
15 + t"a { {'a', 'b'} - set(['a'])} b"
16 | # snapshot: unnecessary-literal-set
   |
note: This is an unsafe fix and may change runtime behavior


error[C405]: Unnecessary list literal (rewrite as a set literal)
  --> src/mdtest_snippet.py:15:24
   |
15 | t"a {set(['a', 'b']) - set(['a'])} b"
   |                        ^^^^^^^^^^
help: Rewrite as a set literal
   |
14 | # snapshot: unnecessary-literal-set
   - t"a {set(['a', 'b']) - set(['a'])} b"
15 + t"a {set(['a', 'b']) - {'a'} } b"
16 | # snapshot: unnecessary-literal-set
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-literal-set
# snapshot: unnecessary-literal-set
t"a { set(['a', 'b']) - set(['a']) } b"
```

```snapshot
error[C405]: Unnecessary list literal (rewrite as a set literal)
  --> src/mdtest_snippet.py:18:7
   |
18 | t"a { set(['a', 'b']) - set(['a']) } b"
   |       ^^^^^^^^^^^^^^^
help: Rewrite as a set literal
   |
17 | # snapshot: unnecessary-literal-set
   - t"a { set(['a', 'b']) - set(['a']) } b"
18 + t"a { {'a', 'b'} - set(['a']) } b"
   |
note: This is an unsafe fix and may change runtime behavior


error[C405]: Unnecessary list literal (rewrite as a set literal)
  --> src/mdtest_snippet.py:18:25
   |
18 | t"a { set(['a', 'b']) - set(['a']) } b"
   |                         ^^^^^^^^^^
help: Rewrite as a set literal
   |
17 | # snapshot: unnecessary-literal-set
   - t"a { set(['a', 'b']) - set(['a']) } b"
18 + t"a { set(['a', 'b']) - {'a'} } b"
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
