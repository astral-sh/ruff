# `unnecessary-generator-dict` (`C402`)

```toml
target-version = "py315"
lint.select = ["C402"]
```

## Generators passed to dict

A generator yielding key-value pairs can be rewritten as a dictionary comprehension. Additional
keyword arguments are accepted.

```py
# snapshot: unnecessary-generator-dict
dict((x, x) for x in range(3))
```

```snapshot
error[C402]: Unnecessary generator (rewrite as a dict comprehension)
 --> src/mdtest_snippet.py:2:1
  |
2 | dict((x, x) for x in range(3))
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
  |
1 | # snapshot: unnecessary-generator-dict
  - dict((x, x) for x in range(3))
2 + {x: x for x in range(3)}
3 | # snapshot: unnecessary-generator-dict
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-dict
dict(
    (x, x) for x in range(3)
)
dict(((x, x) for x in range(3)), z=3)
```

<!-- fmt:on -->

```snapshot
error[C402]: Unnecessary generator (rewrite as a dict comprehension)
 --> src/mdtest_snippet.py:4:1
  |
4 | / dict(
5 | |     (x, x) for x in range(3)
6 | | )
  | |_^
help: Rewrite as a dict comprehension
  |
3 | # snapshot: unnecessary-generator-dict
  - dict(
  -     (x, x) for x in range(3)
  - )
4 + {
5 +     x: x for x in range(3)
6 + }
7 | dict(((x, x) for x in range(3)), z=3)
  |
note: This is an unsafe fix and may change runtime behavior
```

## Dictionary generators in f-strings

The fix preserves the outer quote style and pads the inserted dictionary comprehension at interpolation boundaries. Both sides of a larger expression are fixed independently.

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-dict
y = f'{dict((x, x) for x in range(3))}'
```

```snapshot
error[C402]: Unnecessary generator (rewrite as a dict comprehension)
 --> src/mdtest_snippet.py:2:8
  |
2 | y = f'{dict((x, x) for x in range(3))}'
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
  |
1 | # snapshot: unnecessary-generator-dict
  - y = f'{dict((x, x) for x in range(3))}'
2 + y = f'{ {x: x for x in range(3)} }'
3 | # snapshot: unnecessary-generator-dict
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-generator-dict
print(f'Hello {dict((x, x) for x in range(3))} World')
```

```snapshot
error[C402]: Unnecessary generator (rewrite as a dict comprehension)
 --> src/mdtest_snippet.py:4:16
  |
4 | print(f'Hello {dict((x, x) for x in range(3))} World')
  |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
  |
3 | # snapshot: unnecessary-generator-dict
  - print(f'Hello {dict((x, x) for x in range(3))} World')
4 + print(f'Hello { {x: x for x in range(3)} } World')
5 | # snapshot: unnecessary-generator-dict
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: unnecessary-generator-dict
print(f"Hello {dict((x, x) for x in 'abc')} World")
```

```snapshot
error[C402]: Unnecessary generator (rewrite as a dict comprehension)
 --> src/mdtest_snippet.py:6:16
  |
6 | print(f"Hello {dict((x, x) for x in 'abc')} World")
  |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
  |
5 | # snapshot: unnecessary-generator-dict
  - print(f"Hello {dict((x, x) for x in 'abc')} World")
6 + print(f"Hello { {x: x for x in 'abc'} } World")
7 | # snapshot: unnecessary-generator-dict
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-dict
print(f'Hello {dict((x, x) for x in "abc")} World')
```

```snapshot
error[C402]: Unnecessary generator (rewrite as a dict comprehension)
 --> src/mdtest_snippet.py:8:16
  |
8 | print(f'Hello {dict((x, x) for x in "abc")} World')
  |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
  |
7 | # snapshot: unnecessary-generator-dict
  - print(f'Hello {dict((x, x) for x in "abc")} World')
8 + print(f'Hello { {x: x for x in "abc"} } World')
9 | # snapshot: unnecessary-generator-dict
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-generator-dict
print(f'Hello {dict((x,x) for x in "abc")} World')
```

```snapshot
error[C402]: Unnecessary generator (rewrite as a dict comprehension)
  --> src/mdtest_snippet.py:10:16
   |
10 | print(f'Hello {dict((x,x) for x in "abc")} World')
   |                ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
   |
9  | # snapshot: unnecessary-generator-dict
   - print(f'Hello {dict((x,x) for x in "abc")} World')
10 + print(f'Hello { {x: x for x in "abc"} } World')
11 | # snapshot: unnecessary-generator-dict
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-generator-dict
# snapshot: unnecessary-generator-dict
f'{dict((x, x) for x in range(3)) | dict((x, x) for x in range(3))}'
```

```snapshot
error[C402]: Unnecessary generator (rewrite as a dict comprehension)
  --> src/mdtest_snippet.py:13:4
   |
13 | f'{dict((x, x) for x in range(3)) | dict((x, x) for x in range(3))}'
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
   |
12 | # snapshot: unnecessary-generator-dict
   - f'{dict((x, x) for x in range(3)) | dict((x, x) for x in range(3))}'
13 + f'{ {x: x for x in range(3)} | dict((x, x) for x in range(3))}'
14 | # snapshot: unnecessary-generator-dict
   |
note: This is an unsafe fix and may change runtime behavior


error[C402]: Unnecessary generator (rewrite as a dict comprehension)
  --> src/mdtest_snippet.py:13:37
   |
13 | f'{dict((x, x) for x in range(3)) | dict((x, x) for x in range(3))}'
   |                                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
   |
12 | # snapshot: unnecessary-generator-dict
   - f'{dict((x, x) for x in range(3)) | dict((x, x) for x in range(3))}'
13 + f'{dict((x, x) for x in range(3)) | {x: x for x in range(3)} }'
14 | # snapshot: unnecessary-generator-dict
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: unnecessary-generator-dict
# snapshot: unnecessary-generator-dict
f'{ dict((x, x) for x in range(3)) | dict((x, x) for x in range(3)) }'
```

```snapshot
error[C402]: Unnecessary generator (rewrite as a dict comprehension)
  --> src/mdtest_snippet.py:16:5
   |
16 | f'{ dict((x, x) for x in range(3)) | dict((x, x) for x in range(3)) }'
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
   |
15 | # snapshot: unnecessary-generator-dict
   - f'{ dict((x, x) for x in range(3)) | dict((x, x) for x in range(3)) }'
16 + f'{ {x: x for x in range(3)} | dict((x, x) for x in range(3)) }'
17 | def f(x):
   |
note: This is an unsafe fix and may change runtime behavior


error[C402]: Unnecessary generator (rewrite as a dict comprehension)
  --> src/mdtest_snippet.py:16:38
   |
16 | f'{ dict((x, x) for x in range(3)) | dict((x, x) for x in range(3)) }'
   |                                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
   |
15 | # snapshot: unnecessary-generator-dict
   - f'{ dict((x, x) for x in range(3)) | dict((x, x) for x in range(3)) }'
16 + f'{ dict((x, x) for x in range(3)) | {x: x for x in range(3)} }'
17 | def f(x):
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
def f(x):
    return x
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-dict
print(f'Hello {dict((x,f(x)) for x in "abc")} World')
```

```snapshot
error[C402]: Unnecessary generator (rewrite as a dict comprehension)
  --> src/mdtest_snippet.py:20:16
   |
20 | print(f'Hello {dict((x,f(x)) for x in "abc")} World')
   |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
   |
19 | # snapshot: unnecessary-generator-dict
   - print(f'Hello {dict((x,f(x)) for x in "abc")} World')
20 + print(f'Hello { {x: f(x) for x in "abc"} } World')
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Compact generator syntax

The fix inserts the key-value separator without changing the spacing in the generator target ([#7086](https://github.com/astral-sh/ruff/issues/7086)).

<!-- fmt:off -->

```py
# snapshot: unnecessary-generator-dict
dict((k,v)for k,v in d.iteritems() if k in only_args)
```

```snapshot
error[C402]: Unnecessary generator (rewrite as a dict comprehension)
 --> src/mdtest_snippet.py:2:1
  |
2 | dict((k,v)for k,v in d.iteritems() if k in only_args)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Rewrite as a dict comprehension
  |
1 | # snapshot: unnecessary-generator-dict
  - dict((k,v)for k,v in d.iteritems() if k in only_args)
2 + {k: v for k,v in d.iteritems() if k in only_args}
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Unpacked tuple elements

A generator with an unpacked tuple element is accepted ([#7455](https://github.com/astral-sh/ruff/issues/7455#issuecomment-1722458940)).

```py
dict((*v, k) for k, v in enumerate(calendar.month_abbr))
```
