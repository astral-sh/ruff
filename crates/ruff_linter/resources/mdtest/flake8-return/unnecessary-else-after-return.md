# `unnecessary-else-after-return` (`RET505`)

```toml
lint.select = ["RET505"]
```

## Multiple leading comments

Removing the `else` dedents its body based on the first statement, regardless of the indentation of
leading comments. The second `return` stays outside the `if`, so `f(False)` still returns `2`.

```py
def f(condition):
    if condition:
        return 1
    else:  # snapshot: unnecessary-else-after-return
        # First comment.
          # Second comment.
        return 2
```

```snapshot
error[RET505]: Unnecessary `else` after `return` statement
 --> src/mdtest_snippet.py:4:5
  |
4 |     else:  # snapshot: unnecessary-else-after-return
  |     ^^^^
help: Remove unnecessary `else`
  |
3 |         return 1
  -     else:  # snapshot: unnecessary-else-after-return
  -         # First comment.
  -           # Second comment.
  -         return 2
4 +     # snapshot: unnecessary-else-after-return
5 +     # First comment.
6 +       # Second comment.
7 +     return 2
  |
```

## Return branches and source layout

```toml
target-version = "py315"
lint.select = ["RET505"]
```

### Redundant return branches

An `if` branch ending in `return` makes a following `elif` redundant; the fix changes it to `if`.

```py
def foo2(x, y, w, z):
    if x:
        a = 1
        return y
    # snapshot: unnecessary-else-after-return
    elif z:
        b = 2
        return w
    else:
        c = 3
        return z
```

```snapshot
error[RET505]: Unnecessary `elif` after `return` statement
 --> src/mdtest_snippet.py:6:5
  |
6 |     elif z:
  |     ^^^^
help: Remove unnecessary `elif`
  |
5 |     # snapshot: unnecessary-else-after-return
  -     elif z:
6 +     if z:
7 |         b = 2
  |
```

An earlier nested conditional does not change the fix.

```py
def foo5(x, y, z):
    if x:
        if y:
            a = 4
        else:
            b = 2
        return
    # snapshot: unnecessary-else-after-return
    elif z:
        c = 2
    else:
        c = 3
    return
```

```snapshot
error[RET505]: Unnecessary `elif` after `return` statement
  --> src/mdtest_snippet.py:20:5
   |
20 |     elif z:
   |     ^^^^
help: Remove unnecessary `elif`
   |
19 |     # snapshot: unnecessary-else-after-return
   -     elif z:
20 +     if z:
21 |         c = 2
   |
```

An earlier unrelated conditional does not affect the later redundant `elif`.

```py
def foo2(x, y, w, z):
    if x:
        a = 1
    elif z:
        b = 2
    else:
        c = 3

    if x:
        a = 1
        return y
    # snapshot: unnecessary-else-after-return
    elif z:
        b = 2
        return w
    else:
        c = 3
        return z
```

```snapshot
error[RET505]: Unnecessary `elif` after `return` statement
  --> src/mdtest_snippet.py:37:5
   |
37 |     elif z:
   |     ^^^^
help: Remove unnecessary `elif`
   |
36 |     # snapshot: unnecessary-else-after-return
   -     elif z:
37 +     if z:
38 |         b = 2
   |
```

An `else` following a return can be removed while dedenting its body.

```py
def foo1(x, y, z):
    if x:
        a = 1
        return y
    # snapshot: unnecessary-else-after-return
    else:
        b = 2
        return z
```

```snapshot
error[RET505]: Unnecessary `else` after `return` statement
  --> src/mdtest_snippet.py:48:5
   |
48 |     else:
   |     ^^^^
help: Remove unnecessary `else`
   |
47 |     # snapshot: unnecessary-else-after-return
   -     else:
   -         b = 2
   -         return z
48 +     b = 2
49 +     return z
50 | def foo3(x, y, z):
   |
```

The same fix applies inside a nested branch.

```py
def foo3(x, y, z):
    if x:
        a = 1
        if y:
            b = 2
            return y
        # snapshot: unnecessary-else-after-return
        else:
            c = 3
            return x
    else:
        d = 4
        return z
```

```snapshot
error[RET505]: Unnecessary `else` after `return` statement
  --> src/mdtest_snippet.py:58:9
   |
58 |         else:
   |         ^^^^
help: Remove unnecessary `else`
   |
57 |         # snapshot: unnecessary-else-after-return
   -         else:
   -             c = 3
   -             return x
58 +         c = 3
59 +         return x
60 |     else:
   |
```

The function can continue after the redundant `else`.

```py
def foo4(x, y):
    if x:
        if y:
            a = 4
        else:
            b = 2
        return
    # snapshot: unnecessary-else-after-return
    else:
        c = 3
    return
```

```snapshot
error[RET505]: Unnecessary `else` after `return` statement
  --> src/mdtest_snippet.py:72:5
   |
72 |     else:
   |     ^^^^
help: Remove unnecessary `else`
   |
71 |     # snapshot: unnecessary-else-after-return
   -     else:
   -         c = 3
72 +     c = 3
73 |     return
   |
```

A nested `else` is removed without changing an enclosing `else`.

```py
def foo6(x, y):
    if x:
        if y:
            a = 4
            return
        # snapshot: unnecessary-else-after-return
        else:
            b = 2
    else:
        c = 3
    return
```

```snapshot
error[RET505]: Unnecessary `else` after `return` statement
  --> src/mdtest_snippet.py:81:9
   |
81 |         else:
   |         ^^^^
help: Remove unnecessary `else`
   |
80 |         # snapshot: unnecessary-else-after-return
   -         else:
   -             b = 2
81 +         b = 2
82 |     else:
   |
```

The redundant body can contain a `try` statement.

```py
def bar4(x):
    if x:
        return True
    # snapshot: unnecessary-else-after-return
    else:
        try:
            return False
        except ValueError:
            return None
```

```snapshot
error[RET505]: Unnecessary `else` after `return` statement
  --> src/mdtest_snippet.py:90:5
   |
90 |     else:
   |     ^^^^
help: Remove unnecessary `else`
   |
89 |     # snapshot: unnecessary-else-after-return
   -     else:
   -         try:
   -             return False
   -         except ValueError:
   -             return None
90 +     try:
91 +         return False
92 +     except ValueError:
93 +         return None
94 | def bar1(x, y, z):
   |
```

A branch without a following `else`, or one with only a conditional return, is accepted.

```py
def bar1(x, y, z):
    if x:
        return y
    return z

def bar2(w, x, y, z):
    if x:
        return y
    if z:
        a = 1
    else:
        return w
    return None

def bar3(x, y, z):
    if x:
        if z:
            return y
    else:
        return z
    return None
```

A leading comment in the `else` body is retained.

```py
def bar4(x):
    if True:
        return
    # snapshot: unnecessary-else-after-return
    else:
        # comment
        pass
```

```snapshot
error[RET505]: Unnecessary `else` after `return` statement
   --> src/mdtest_snippet.py:120:5
    |
120 |     else:
    |     ^^^^
help: Remove unnecessary `else`
    |
119 |     # snapshot: unnecessary-else-after-return
    -     else:
    -         # comment
    -         pass
120 +     # comment
121 +     pass
122 | def bar5():
    |
```

A comment on the `else` line is retained.

```py
def bar5():
    if True:
        return
    # snapshot: unnecessary-else-after-return
    else:  # comment
        pass
```

```snapshot
error[RET505]: Unnecessary `else` after `return` statement
   --> src/mdtest_snippet.py:127:5
    |
127 |     else:  # comment
    |     ^^^^
help: Remove unnecessary `else`
    |
126 |     # snapshot: unnecessary-else-after-return
    -     else:  # comment
    -         pass
127 +     # comment
128 +     pass
129 | def bar8():
    |
```

A one-line `else` can be removed too.

<!-- fmt:off -->

```py
def bar8():
    if True:
        return
    # snapshot: unnecessary-else-after-return
    else: pass
```

<!-- fmt:on -->

```snapshot
error[RET505]: Unnecessary `else` after `return` statement
   --> src/mdtest_snippet.py:133:5
    |
133 |     else: pass
    |     ^^^^
help: Remove unnecessary `else`
    |
132 |     # snapshot: unnecessary-else-after-return
    -     else: pass
133 +     pass
134 | x = 0
    |
```

A module-level conditional is outside the function-specific check.

```py
x = 0

if x == 1:
    y = "a"
elif x == 2:
    y = "b"
else:
    y = "c"
```

Blank lines before the first statement are handled when removing the `else`.

```py
def indent(x, y, w, z):
    if x:
        a = 1
        return y
    # snapshot: unnecessary-else-after-return
    else:

        c = 3
        return z
```

```snapshot
error[RET505]: Unnecessary `else` after `return` statement
   --> src/mdtest_snippet.py:147:5
    |
147 |     else:
    |     ^^^^
help: Remove unnecessary `else`
    |
146 |     # snapshot: unnecessary-else-after-return
    -     else:
147 |
    -         c = 3
    -         return z
148 +     c = 3
149 +     return z
150 | def indent(x, y, w, z):
    |
```

A leading comment before the first statement is dedented with the body.

```py
def indent(x, y, w, z):
    if x:
        a = 1
        return y
    # snapshot: unnecessary-else-after-return
    else:
        # comment
        c = 3
        return z

```

```snapshot
error[RET505]: Unnecessary `else` after `return` statement
   --> src/mdtest_snippet.py:156:5
    |
156 |     else:
    |     ^^^^
help: Remove unnecessary `else`
    |
155 |     # snapshot: unnecessary-else-after-return
    -     else:
    -         # comment
    -         c = 3
    -         return z
156 +     # comment
157 +     c = 3
158 +     return z
    |
```

### Semicolon-terminated statements

Removing the `else` preserves the semicolons on its statements.

<!-- fmt:off -->

```py
def fibo(n):
    if n<2:
        return n;
    # snapshot: unnecessary-else-after-return
    else:
        last = 1;
        last2 = 0;
```

```snapshot
error[RET505]: Unnecessary `else` after `return` statement
 --> src/mdtest_snippet.py:5:5
  |
5 |     else:
  |     ^^^^
help: Remove unnecessary `else`
  |
4 |     # snapshot: unnecessary-else-after-return
  -     else:
  -         last = 1;
  -         last2 = 0;
5 +     last = 1;
6 +     last2 = 0;
  |
```

<!-- fmt:on -->

### Continued `else` headers

An explicit continuation can separate `else` from its colon or continue the colon line. Removing the header preserves comments in the body.

<!-- fmt:off -->

```py
def bar6():
    if True:
        return
    # snapshot: unnecessary-else-after-return
    else\
        :\
        # comment
        pass
```

```snapshot
error[RET505]: Unnecessary `else` after `return` statement
 --> src/mdtest_snippet.py:5:5
  |
5 |     else\
  |     ^^^^
help: Remove unnecessary `else`
  |
4 |     # snapshot: unnecessary-else-after-return
  -     else\
  -         :\
  -         # comment
  -         pass
5 +     # comment
6 +     pass
7 | def bar7():
  |
```

A comment following the continued colon is retained as its own line.

```py
def bar7():
    if True:
        return
    # snapshot: unnecessary-else-after-return
    else\
        :  # comment
        pass
```

```snapshot
error[RET505]: Unnecessary `else` after `return` statement
  --> src/mdtest_snippet.py:13:5
   |
13 |     else\
   |     ^^^^
help: Remove unnecessary `else`
   |
12 |     # snapshot: unnecessary-else-after-return
   -     else\
   -         :  # comment
   -         pass
13 +     # comment
14 +     pass
15 | def bar9():
   |
```

The same rewrite handles a continuation immediately after the colon.

```py
def bar9():
    if True:
        return
    # snapshot: unnecessary-else-after-return
    else:\
        pass
```

```snapshot
error[RET505]: Unnecessary `else` after `return` statement
  --> src/mdtest_snippet.py:20:5
   |
20 |     else:\
   |     ^^^^
help: Remove unnecessary `else`
   |
19 |     # snapshot: unnecessary-else-after-return
   -     else:\
   -         pass
20 +     pass
   |
```

<!-- fmt:on -->

### Irregular comment indentation

A comment indented more than the first statement is dedented with the body. A comment outside the suite's indentation remains in place.

<!-- fmt:off -->

```py
def indent(x, y, w, z):
    if x:  # [no-else-return]
        a = 1
        return y
    # snapshot: unnecessary-else-after-return
    else:
          # comment
        c = 3
        return z
```

```snapshot
error[RET505]: Unnecessary `else` after `return` statement
 --> src/mdtest_snippet.py:6:5
  |
6 |     else:
  |     ^^^^
help: Remove unnecessary `else`
  |
5 |     # snapshot: unnecessary-else-after-return
  -     else:
  -           # comment
  -         c = 3
  -         return z
6 +       # comment
7 +     c = 3
8 +     return z
9 | def indent(x, y, w, z):
  |
```

```py
def indent(x, y, w, z):
    if x:  # [no-else-return]
        a = 1
        return y
    # snapshot: unnecessary-else-after-return
    else:
  # comment
        c = 3
        return z
```

```snapshot
error[RET505]: Unnecessary `else` after `return` statement
  --> src/mdtest_snippet.py:15:5
   |
15 |     else:
   |     ^^^^
help: Remove unnecessary `else`
   |
14 |     # snapshot: unnecessary-else-after-return
   -     else:
15 |   # comment
   -         c = 3
   -         return z
16 +     c = 3
17 +     return z
   |
```

<!-- fmt:on -->

### Tab indentation

Dedenting a tab-indented suite preserves the tab in the resulting statement.

<!-- markdownlint-disable MD010 -->

<!-- fmt:off -->

```py
def f():
	if True:
	 return True
	# snapshot: unnecessary-else-after-return
	else:
	 return False
```

```snapshot
error[RET505]: Unnecessary `else` after `return` statement
 --> src/mdtest_snippet.py:5:2
  |
5 |     else:
  |     ^^^^
help: Remove unnecessary `else`
  |
4 | 	# snapshot: unnecessary-else-after-return
  - 	else:
  - 	 return False
5 + 	return False
  |
```

<!-- fmt:on -->

<!-- markdownlint-enable MD010 -->

### Continued `else` body

A standalone line continuation in the body prevents Ruff from offering a fix.

<!-- fmt:off -->

```py
def has_untracted_files():
    if b'Untracked files' in result.stdout:
        return True
    # snapshot: unnecessary-else-after-return
    else:
\
        return False
```

```snapshot
error[RET505]: Unnecessary `else` after `return` statement
 --> src/mdtest_snippet.py:5:5
  |
5 |     else:
  |     ^^^^
help: Remove unnecessary `else`
```

<!-- fmt:on -->

### Escaped strings in an inline branch

Removing an inline `else` preserves the source spelling of octal escapes and both semicolon-separated assignments ([#9732](https://github.com/astral-sh/ruff/issues/9732)).

<!-- fmt:off -->

```py
def sb(self):
    if self._sb is not None: return self._sb
    # snapshot: unnecessary-else-after-return
    else: self._sb = '\033[01;%dm'; self._sa = '\033[0;0m';
```

```snapshot
error[RET505]: Unnecessary `else` after `return` statement
 --> src/mdtest_snippet.py:4:5
  |
4 |     else: self._sb = '\033[01;%dm'; self._sa = '\033[0;0m';
  |     ^^^^
help: Remove unnecessary `else`
  |
3 |     # snapshot: unnecessary-else-after-return
  -     else: self._sb = '\033[01;%dm'; self._sa = '\033[0;0m';
4 +     self._sb = '\033[01;%dm'; self._sa = '\033[0;0m';
  |
```

<!-- fmt:on -->
