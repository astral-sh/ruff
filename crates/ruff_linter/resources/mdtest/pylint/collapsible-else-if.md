# `collapsible-else-if` (`PLR5501`)

```toml
target-version = "py315"
lint.select = ["PLR5501"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Collapsing an else-if branch

An ordinary `elif` branch is already flat and is accepted.

```py
def ok0():
    """Should not trigger on elif"""
    if 1:
        pass
    elif 2:
        pass
```

An `else` body with additional statements before or after its nested `if` cannot be collapsed.

```py
def ok1():
    """If the orelse has more than 1 item in it, shouldn't trigger"""
    if 1:
        pass
    else:
        print()
        if 1:
            pass


def ok2():
    """If the orelse has more than 1 item in it, shouldn't trigger"""
    if 1:
        pass
    else:
        if 1:
            pass
        print()
```

In this ordinary case, Ruff safely replaces an `else` containing only an `if` with `elif`.

```py
def not_ok0():
    if 1:
        pass
    # snapshot: collapsible-else-if
    else:
        if 2:
            pass
```

```snapshot
error[PLR5501]: Use `elif` instead of `else` then `if`, to reduce indentation
  --> src/mdtest_snippet.py:29:5
   |
29 | /     else:
30 | |         if 2:
   | |________^
help: Convert to `elif`
   |
28 |     # snapshot: collapsible-else-if
   -     else:
   -         if 2:
   -             pass
29 +     elif 2:
30 +         pass
31 | def not_ok1():
   |
```

A nested `else` can remain part of the resulting chain.

```py
def not_ok1():
    if 1:
        pass
    # snapshot: collapsible-else-if
    else:
        if 2:
            pass
        else:
            pass
```

```snapshot
error[PLR5501]: Use `elif` instead of `else` then `if`, to reduce indentation
  --> src/mdtest_snippet.py:36:5
   |
36 | /     else:
37 | |         if 2:
   | |________^
help: Convert to `elif`
   |
35 |     # snapshot: collapsible-else-if
36 +     elif 2:
37 +         pass
38 |     else:
   -         if 2:
   -             pass
   -         else:
   -             pass
39 +         pass
40 | def not_ok1_with_comments():
   |
```

Comments inside the nested branch are retained by the safe fix.

```py
def not_ok1_with_comments():
    if 1:
        pass
    # snapshot: collapsible-else-if
    else:
        # inner comment
        if 2:
            pass
        else:
            pass  # final pass comment
```

```snapshot
error[PLR5501]: Use `elif` instead of `else` then `if`, to reduce indentation
  --> src/mdtest_snippet.py:45:5
   |
45 | /     else:
46 | |         # inner comment
47 | |         if 2:
   | |________^
help: Convert to `elif`
   |
44 |     # snapshot: collapsible-else-if
45 +     # inner comment
46 +     elif 2:
47 +         pass
48 |     else:
   -         # inner comment
   -         if 2:
   -             pass
   -         else:
   -             pass  # final pass comment
49 +         pass  # final pass comment
50 | def not_ok2():
   |
```

An existing `elif` chain can also end with a collapsible nested `if` ([Airflow
example](https://github.com/apache/airflow/blob/f1e1cdcc3b2826e68ba133f350300b5065bbca33/airflow/models/dag.py#L1737)).

```py
def not_ok2():
    if True:
        print(1)
    elif True:
        print(2)
    # snapshot: collapsible-else-if
    else:
        if True:
            print(3)
        else:
            print(4)
```

```snapshot
error[PLR5501]: Use `elif` instead of `else` then `if`, to reduce indentation
  --> src/mdtest_snippet.py:57:5
   |
57 | /     else:
58 | |         if True:
   | |________^
help: Convert to `elif`
   |
56 |     # snapshot: collapsible-else-if
57 +     elif True:
58 +         print(3)
59 |     else:
   -         if True:
   -             print(3)
   -         else:
   -             print(4)
60 +         print(4)
61 | def not_ok3():
   |
```

Single-line `if` and `else` suites are preserved.

<!-- fmt:off -->

```py
def not_ok3():
    if 1:
        pass
    # snapshot: collapsible-else-if
    else:
        if 2: pass
        else: pass


```

```snapshot
error[PLR5501]: Use `elif` instead of `else` then `if`, to reduce indentation
  --> src/mdtest_snippet.py:66:5
   |
66 | /     else:
67 | |         if 2: pass
   | |________^
help: Convert to `elif`
   |
65 |     # snapshot: collapsible-else-if
   -     else:
   -         if 2: pass
   -         else: pass
66 +     elif 2: pass
67 +     else: pass
68 |
   |
```

<!-- fmt:on -->

A single-line `if` can be followed by a multiline `else` suite.

<!-- fmt:off -->

```py
def not_ok4():
    if 1:
        pass
    # snapshot: collapsible-else-if
    else:
        if 2: pass
        else:
            pass


```

```snapshot
error[PLR5501]: Use `elif` instead of `else` then `if`, to reduce indentation
  --> src/mdtest_snippet.py:75:5
   |
75 | /     else:
76 | |         if 2: pass
   | |________^
help: Convert to `elif`
   |
74 |     # snapshot: collapsible-else-if
75 +     elif 2: pass
76 |     else:
   -         if 2: pass
   -         else:
   -             pass
77 +         pass
78 |
   |
```

<!-- fmt:on -->

A multiline `if` can be followed by a single-line `else` suite.

<!-- fmt:off -->

```py
def not_ok5():
    if 1:
        pass
    # snapshot: collapsible-else-if
    else:
        if 2:
            pass
        else: pass


```

```snapshot
error[PLR5501]: Use `elif` instead of `else` then `if`, to reduce indentation
  --> src/mdtest_snippet.py:85:5
   |
85 | /     else:
86 | |         if 2:
   | |________^
help: Convert to `elif`
   |
84 |     # snapshot: collapsible-else-if
   -     else:
   -         if 2:
   -             pass
   -         else: pass
85 +     elif 2:
86 +         pass
87 +     else: pass
88 |
   |
```

<!-- fmt:on -->

Several contiguous inner comments are retained.

```py
def not_ok1_with_multiline_comments():
    if 1:
        pass
    # snapshot: collapsible-else-if
    else:
        # inner comment which happens
        # to be longer than one line
        if 2:
            pass
        else:
            pass  # final pass comment
```

```snapshot
error[PLR5501]: Use `elif` instead of `else` then `if`, to reduce indentation
  --> src/mdtest_snippet.py:95:5
   |
95 | /     else:
96 | |         # inner comment which happens
97 | |         # to be longer than one line
98 | |         if 2:
   | |________^
help: Convert to `elif`
    |
94  |     # snapshot: collapsible-else-if
95  +     # inner comment which happens
96  +     # to be longer than one line
97  +     elif 2:
98  +         pass
99  |     else:
    -         # inner comment which happens
    -         # to be longer than one line
    -         if 2:
    -             pass
    -         else:
    -             pass  # final pass comment
100 +         pass  # final pass comment
101 | def not_ok1_with_deep_indented_comments():
    |
```

An over-indented inner comment is retained too.

<!-- fmt:off -->

```py
def not_ok1_with_deep_indented_comments():
    if 1:
        pass
    # snapshot: collapsible-else-if
    else:
            # inner comment which happens to be overly indented
        if 2:
            pass
        else:
            pass  # final pass comment


```

```snapshot
error[PLR5501]: Use `elif` instead of `else` then `if`, to reduce indentation
   --> src/mdtest_snippet.py:106:5
    |
106 | /     else:
107 | |             # inner comment which happens to be overly indented
108 | |         if 2:
    | |________^
help: Convert to `elif`
    |
105 |     # snapshot: collapsible-else-if
106 +     # inner comment which happens to be overly indented
107 +     elif 2:
108 +         pass
109 |     else:
    -             # inner comment which happens to be overly indented
    -         if 2:
    -             pass
    -         else:
    -             pass  # final pass comment
110 +         pass  # final pass comment
111 |
    |
```

<!-- fmt:on -->

A shallow-indented comment still belongs to the source being rearranged.

<!-- fmt:off -->

```py
def not_ok1_with_shallow_indented_comments():
    if 1:
        pass
    # snapshot: collapsible-else-if
    else:
    # inner comment which happens to be under indented
        if 2:
            pass
        else:
            pass  # final pass comment


```

```snapshot
error[PLR5501]: Use `elif` instead of `else` then `if`, to reduce indentation
   --> src/mdtest_snippet.py:118:5
    |
118 | /     else:
119 | |     # inner comment which happens to be under indented
120 | |         if 2:
    | |________^
help: Convert to `elif`
    |
117 |     # snapshot: collapsible-else-if
    -     else:
118 |     # inner comment which happens to be under indented
    -         if 2:
    -             pass
    -         else:
    -             pass  # final pass comment
119 +     elif 2:
120 +         pass
121 +     else:
122 +         pass  # final pass comment
123 |
    |
```

<!-- fmt:on -->

Mixed comment indentation is handled without dropping the comments.

<!-- fmt:off -->

```py
def not_ok1_with_mixed_indented_comments():
    if 1:
        pass
    # snapshot: collapsible-else-if
    else:
            # inner comment which has mixed
        # indentation levels
                # which is pretty weird
        if 2:
            pass
        else:
            pass  # final pass comment


```

```snapshot
error[PLR5501]: Use `elif` instead of `else` then `if`, to reduce indentation
   --> src/mdtest_snippet.py:130:5
    |
130 | /     else:
131 | |             # inner comment which has mixed
132 | |         # indentation levels
133 | |                 # which is pretty weird
134 | |         if 2:
    | |________^
help: Convert to `elif`
    |
129 |     # snapshot: collapsible-else-if
    -     else:
    -             # inner comment which has mixed
130 +     # inner comment which has mixed
131 |         # indentation levels
    -                 # which is pretty weird
    -         if 2:
    -             pass
    -         else:
    -             pass  # final pass comment
132 +         # which is pretty weird
133 +     elif 2:
134 +         pass
135 +     else:
136 +         pass  # final pass comment
137 |
    |
```

<!-- fmt:on -->

A comment attached to the removed outer `else:` makes the fix unsafe.

```py
def not_ok1_with_else_line_comment(a, b):
    if a:
        return 1
    # snapshot: collapsible-else-if
    else:  # explain the fallback
        if b:
            return 2
        else:
            return 3
```

```snapshot
error[PLR5501]: Use `elif` instead of `else` then `if`, to reduce indentation
   --> src/mdtest_snippet.py:144:5
    |
144 | /     else:  # explain the fallback
145 | |         if b:
    | |________^
help: Convert to `elif`
    |
143 |     # snapshot: collapsible-else-if
    -     else:  # explain the fallback
    -         if b:
    -             return 2
    -         else:
    -             return 3
144 +     elif b:
145 +         return 2
146 +     else:
147 +         return 3
148 | def not_ok1_with_else_line_and_inner_comments():
    |
note: This is an unsafe fix and may change runtime behavior
```

The unsafe case can also include a separate inner comment.

```py
def not_ok1_with_else_line_and_inner_comments():
    if 1:
        pass
    # snapshot: collapsible-else-if
    else:  # else line comment
        # inner comment
        if 2:
            pass
        else:
            pass  # final pass comment
```

```snapshot
error[PLR5501]: Use `elif` instead of `else` then `if`, to reduce indentation
   --> src/mdtest_snippet.py:153:5
    |
153 | /     else:  # else line comment
154 | |         # inner comment
155 | |         if 2:
    | |________^
help: Convert to `elif`
    |
152 |     # snapshot: collapsible-else-if
    -     else:  # else line comment
    -         # inner comment
    -         if 2:
    -             pass
    -         else:
    -             pass  # final pass comment
153 +     # inner comment
154 +     elif 2:
155 +         pass
156 +     else:
157 +         pass  # final pass comment
    |
note: This is an unsafe fix and may change runtime behavior
```
