# `useless-else-on-loop` (`PLW0120`)

```toml
target-version = "py315"
lint.select = ["PLW0120"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Loop exits and else suites

A `return` does not make a loop `else` useful: without a `break` for that loop, Ruff reports the
clause. Removing the trailing annotation on the `else` line makes this fix unsafe.

```py
def test_return_for():
    """else + return is not acceptable."""
    for i in range(10):
        if i % 2:
            return i
    # snapshot: useless-else-on-loop
    else:  # [useless-else-on-loop]
        print("math is broken")
    return None
```

```snapshot
error[PLW0120]: `else` clause on loop without a `break` statement; remove the `else` and dedent its contents
 --> src/mdtest_snippet.py:7:5
  |
7 |     else:  # [useless-else-on-loop]
  |     ^^^^
help: Remove `else`
  |
6 |     # snapshot: useless-else-on-loop
  -     else:  # [useless-else-on-loop]
  -         print("math is broken")
7 +     print("math is broken")
8 |     return None
  |
note: This is an unsafe fix and may change runtime behavior
```

The same applies to a `while` loop.

```py
def test_return_while():
    """else + return is not acceptable."""
    while True:
        return 1
    # snapshot: useless-else-on-loop
    else:  # [useless-else-on-loop]
        print("math is broken")
    return None
```

```snapshot
error[PLW0120]: `else` clause on loop without a `break` statement; remove the `else` and dedent its contents
  --> src/mdtest_snippet.py:15:5
   |
15 |     else:  # [useless-else-on-loop]
   |     ^^^^
help: Remove `else`
   |
14 |     # snapshot: useless-else-on-loop
   -     else:  # [useless-else-on-loop]
   -         print("math is broken")
15 +     print("math is broken")
16 |     return None
   |
note: This is an unsafe fix and may change runtime behavior
```

A `break` inside a nested function does not belong to the outer loop.

```py
while True:

    def short_fun():
        """A function with a loop."""
        for _ in range(10):
            break

# snapshot: useless-else-on-loop
else:  # [useless-else-on-loop]
    print("or else!")
```

```snapshot
error[PLW0120]: `else` clause on loop without a `break` statement; remove the `else` and dedent its contents
  --> src/mdtest_snippet.py:26:1
   |
26 | else:  # [useless-else-on-loop]
   | ^^^^
help: Remove `else`
   |
25 | # snapshot: useless-else-on-loop
   - else:  # [useless-else-on-loop]
   -     print("or else!")
26 + print("or else!")
27 | while True:
   |
note: This is an unsafe fix and may change runtime behavior
```

Neither does a `break` belonging to an inner loop.

```py
while True:
    while False:
        break
# snapshot: useless-else-on-loop
else:  # [useless-else-on-loop]
    print("or else!")
```

```snapshot
error[PLW0120]: `else` clause on loop without a `break` statement; remove the `else` and dedent its contents
  --> src/mdtest_snippet.py:32:1
   |
32 | else:  # [useless-else-on-loop]
   | ^^^^
help: Remove `else`
   |
31 | # snapshot: useless-else-on-loop
   - else:  # [useless-else-on-loop]
   -     print("or else!")
32 + print("or else!")
33 | for j in range(10):
   |
note: This is an unsafe fix and may change runtime behavior
```

A `break` inside the `else` suite cannot make the preceding loop exit early.

```py
for j in range(10):
    pass
# snapshot: useless-else-on-loop
else:  # [useless-else-on-loop]
    print("fat chance")
    for j in range(10):
        break
```

```snapshot
error[PLW0120]: `else` clause on loop without a `break` statement; remove the `else` and dedent its contents
  --> src/mdtest_snippet.py:37:1
   |
37 | else:  # [useless-else-on-loop]
   | ^^^^
help: Remove `else`
   |
36 | # snapshot: useless-else-on-loop
   - else:  # [useless-else-on-loop]
   -     print("fat chance")
   -     for j in range(10):
   -         break
37 + print("fat chance")
38 + for j in range(10):
39 +     break
40 | def test_return_for2():
   |
note: This is an unsafe fix and may change runtime behavior
```

A `break` executed from an inner loop’s `else` can target the outer loop, so the outer `else` is
accepted.

```py
def test_return_for2():
    """no false positive for break in else

    https://bitbucket.org/logilab/pylint/issue/117/useless-else-on-loop-false-positives
    """
    for i in range(10):
        for _ in range(i):
            if i % 2:
                break
        else:
            break
    else:
        print("great math")
```

That remains true when the inner loop is nested in a conditional.

```py
def test_break_in_orelse_deep():
    """no false positive for break in else deeply nested"""
    for _ in range(10):
        if 1 < 2:  # pylint: disable=comparison-of-constants
            for _ in range(3):
                if 3 < 2:  # pylint: disable=comparison-of-constants
                    break
            else:
                break
    else:
        return True
    return False
```

If the only `break` targets the inner loop, the outer loop’s `else` is still reported.

```py
def test_break_in_orelse_deep2():
    """should raise a useless-else-on-loop message, as the break statement is only
    for the inner for loop
    """
    for _ in range(10):
        if 1 < 2:  # pylint: disable=comparison-of-constants
            for _ in range(3):
                if 3 < 2:  # pylint: disable=comparison-of-constants
                    break
            else:
                print("all right")
    # snapshot: useless-else-on-loop
    else:  # [useless-else-on-loop]
        return True
    return False
```

```snapshot
error[PLW0120]: `else` clause on loop without a `break` statement; remove the `else` and dedent its contents
  --> src/mdtest_snippet.py:78:5
   |
78 |     else:  # [useless-else-on-loop]
   |     ^^^^
help: Remove `else`
   |
77 |     # snapshot: useless-else-on-loop
   -     else:  # [useless-else-on-loop]
   -         return True
78 +     return True
79 |     return False
   |
note: This is an unsafe fix and may change runtime behavior
```

An inner loop with no `break` has a redundant `else`; the `break` nested in that `else` still makes
the outer clause valid.

```py
def test_break_in_orelse_deep3():
    """no false positive for break deeply nested in else"""
    for _ in range(10):
        for _ in range(3):
            pass
        # snapshot: useless-else-on-loop
        else:
            if 1 < 2:  # pylint: disable=comparison-of-constants
                break
    else:
        return True
    return False
```

```snapshot
error[PLW0120]: `else` clause on loop without a `break` statement; remove the `else` and dedent its contents
  --> src/mdtest_snippet.py:87:9
   |
87 |         else:
   |         ^^^^
help: Remove `else`
   |
86 |         # snapshot: useless-else-on-loop
   -         else:
   -             if 1 < 2:  # pylint: disable=comparison-of-constants
   -                 break
87 +         if 1 < 2:  # pylint: disable=comparison-of-constants
88 +             break
89 |     else:
   |
```

A `break` inside a conditional `else` belongs to the enclosing loop and is accepted.

```py
def test_break_in_if_orelse():
    """A break in a conditional else targets the enclosing loop."""
    for _ in range(10):
        if 1 < 2:  # pylint: disable=comparison-of-constants
            pass
        else:
            break
    else:
        return True
    return False
```

A `break` inside a `with` statement or `match` case likewise belongs to the enclosing loop.

```py
def test_break_in_with():
    """no false positive for break in with"""
    for name in ["demo"]:
        with open(__file__) as f:
            if name in f.read():
                break
    else:
        return True
    return False


def test_break_in_match():
    """no false positive for break in match"""
    for name in ["demo"]:
        match name:
            case "demo":
                break
    else:
        return True
    return False
```

A comment within the `else` suite is preserved by the safe dedenting fix.

```py
def test_retain_comment():
    """Retain the comment within the `else` block"""
    for j in range(10):
        pass
    # snapshot: useless-else-on-loop
    else:
        # [useless-else-on-loop]
        print("fat chance")
        for j in range(10):
            break
```

```snapshot
error[PLW0120]: `else` clause on loop without a `break` statement; remove the `else` and dedent its contents
   --> src/mdtest_snippet.py:128:5
    |
128 |     else:
    |     ^^^^
help: Remove `else`
    |
127 |     # snapshot: useless-else-on-loop
    -     else:
    -         # [useless-else-on-loop]
    -         print("fat chance")
    -         for j in range(10):
    -             break
128 +     # [useless-else-on-loop]
129 +     print("fat chance")
130 +     for j in range(10):
131 +         break
132 | def test_delete_else_line_comment_retain_block_comment():
    |
```

A trailing comment on the `else` line is deleted, so that fix is unsafe even though the body
comment is retained.

```py
def test_delete_else_line_comment_retain_block_comment():
    """Delete the comment on the `else` line, but retain the comment within the `else` block"""
    for j in range(10):
        pass
    # snapshot: useless-else-on-loop
    else:  # comment on the `else` line
        # comment within the `else` block
        print("fat chance")
```

```snapshot
error[PLW0120]: `else` clause on loop without a `break` statement; remove the `else` and dedent its contents
   --> src/mdtest_snippet.py:138:5
    |
138 |     else:  # comment on the `else` line
    |     ^^^^
help: Remove `else`
    |
137 |     # snapshot: useless-else-on-loop
    -     else:  # comment on the `else` line
    -         # comment within the `else` block
    -         print("fat chance")
138 +     # comment within the `else` block
139 +     print("fat chance")
140 | def test_retain_inline_else_body_comment():
    |
note: This is an unsafe fix and may change runtime behavior
```

For an inline suite, the safe fix removes only `else:` and retains the statement’s trailing
comment.

<!-- fmt:off -->

```py
def test_retain_inline_else_body_comment():
    """The comment trailing an inline `else` body belongs to its statement"""
    for j in range(10):
        pass
    # snapshot: useless-else-on-loop
    else: print("fat chance")  # comment on the statement

```

```snapshot
error[PLW0120]: `else` clause on loop without a `break` statement; remove the `else` and dedent its contents
   --> src/mdtest_snippet.py:146:5
    |
146 |     else: print("fat chance")  # comment on the statement
    |     ^^^^
help: Remove `else`
    |
145 |     # snapshot: useless-else-on-loop
    -     else: print("fat chance")  # comment on the statement
146 +     print("fat chance")  # comment on the statement
    |
```

<!-- fmt:on -->
