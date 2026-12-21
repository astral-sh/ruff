# Conditional statements

## Comments around clauses

```py
# 1 leading if comment
if x == y:  # 2 trailing if condition
    # 3 leading pass
    pass  # 4 end-of-line trailing `pass` comment
    # 5 Root `if` trailing comment

# 6 Leading elif comment
elif x < y:  # 7 trailing elif condition
    # 8 leading pass
    pass # 9 end-of-line trailing `pass` comment
    # 10 `elif` trailing comment

# 11 Leading else comment
else:  # 12 trailing else condition
    # 13 leading pass
    pass # 14 end-of-line trailing `pass` comment
    # 15 `else` trailing comment
```

```py {data-mdtest="snapshot"}
# 1 leading if comment
if x == y:  # 2 trailing if condition
    # 3 leading pass
    pass  # 4 end-of-line trailing `pass` comment
    # 5 Root `if` trailing comment

# 6 Leading elif comment
elif x < y:  # 7 trailing elif condition
    # 8 leading pass
    pass  # 9 end-of-line trailing `pass` comment
    # 10 `elif` trailing comment

# 11 Leading else comment
else:  # 12 trailing else condition
    # 13 leading pass
    pass  # 14 end-of-line trailing `pass` comment
    # 15 `else` trailing comment
```

The indented comment belongs to the inner `else`. The next comment introduces the outer `elif`,
where we can break inside the list and add the missing trailing comma.

```py
if x == y:
    if y == z:
        pass

    if a == b:
        pass
    else: # trailing comment
        pass

    # trailing else comment

# leading else if comment
elif aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + [
    11111111111111111111111111,
    2222222222222222222222,
    3333333333
    ]:
    pass


else:
    pass
```

```py {data-mdtest="snapshot"}
if x == y:
    if y == z:
        pass

    if a == b:
        pass
    else:  # trailing comment
        pass

    # trailing else comment

# leading else if comment
elif aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + [
    11111111111111111111111111,
    2222222222222222222222,
    3333333333,
]:
    pass


else:
    pass
```

## Trailing comments in the last branch

A comment after the last branch stays at the same indentation as the following assignment,
even when the `if` has both `elif` and `else`.

```py
if "if 1":
    pass
elif "elif 1":
    pass
# Don't drop this comment 1
x = 1

if "if 2":
    pass
elif "elif 2":
    pass
else:
    pass
# Don't drop this comment 2
x = 2

if "if 3":
    pass
else:
    pass
# Don't drop this comment 3
x = 3
```

## An `if` statement inside an `else` clause

The final `pass` belongs to the `else` body, outside the nested `if`. We keep the two clauses
separate and the comment beside `else`.

```py
if True:
    pass
else:  # Comment
    if False:
        pass
    pass
```

## Definitions inside a branch

Each comment at the end of a definition stays inside that function. In preview we also leave a
blank line before the following `elif` or `else`.

```py
def f():
    if True:
        pass
    else:
        pass

        # comment

if True:
    def f():
        pass
        # 1
elif True:
    def f():
        pass
        # 2
else:
    def f():
        pass
        # 3

if True: print("a") # 1
elif True: print("b") # 2
else: print("c") # 3
```

```py {data-mdtest="snapshot"}
# --- stable
def f():
    if True:
        pass
    else:
        pass

        # comment


if True:

    def f():
        pass
        # 1
elif True:

    def f():
        pass
        # 2
else:

    def f():
        pass
        # 3


if True:
    print("a")  # 1
elif True:
    print("b")  # 2
else:
    print("c")  # 3

# --- preview
def f():
    if True:
        pass
    else:
        pass

        # comment


if True:

    def f():
        pass
        # 1

elif True:

    def f():
        pass
        # 2

else:

    def f():
        pass
        # 3


if True:
    print("a")  # 1
elif True:
    print("b")  # 2
else:
    print("c")  # 3
```

## Comments between branches

Regression test for [#7465](https://github.com/astral-sh/ruff/issues/7465).

The comment is indented like `pass`, so it belongs to the `if` body. A blank line before the
comment doesn't imply one after it.

```py
if True:
    pass

    # comment
else:
    pass
```

A blank line on each side of the comment separates it from both `pass` and `else`.

```py
if True:
    pass

    # comment

else:
    pass
```

If the only blank line follows the comment, we keep it just before `else`.

```py
if True:
    pass
    # comment

else:
    pass
```

We don't insert a blank line on either side when the three lines are adjacent.

```py
if True:
    pass
    # comment
else:
    pass
```

An end-of-line comment on `pass` also leaves `else` directly below it.

```py
if True:
    pass  # comment
else:
    pass
```

At module scope we preserve up to two blank lines before `else`.

```py
if True:
    pass

    # comment


else:
    pass
```

A third blank line exceeds that limit.

```py
if True:
    pass

    # comment



else:
    pass
```

```py {data-mdtest="snapshot"}
if True:
    pass

    # comment


else:
    pass
```

The inner `else` is indented. A single blank line before it is still fine.

```py
if True:
    if True:
        pass
        # comment

    else:
        pass
else:
    pass
```

Inside the outer `if` we reduce two blank lines to one.

```py
if True:
    if True:
        pass
        # comment


    else:
        pass
else:
    pass
```

```py {data-mdtest="snapshot"}
if True:
    if True:
        pass
        # comment

    else:
        pass
else:
    pass
```

A comment aligned with `else` introduces the clause. We keep it at the same indentation as
`else`.

```py
if True:
    pass
# comment
else:
    pass
```

A blank line above the comment separates it from the preceding body.

```py
if True:
    pass

# comment
else:
    pass
```

Here the comment is at module scope, so we can keep two blank lines above it.

```py
if True:
    pass


# comment
else:
    pass
```

All three comments are inside the inner `else`. We keep the blank line between the two groups as
well as the one before the outer `else`.

```py
if True:
    if True:
        pass
    else:
        pass
        # a

        # b
        # c

else:
    pass
```

Without the first comment, the blank line separates `pass` from the remaining group.

```py
if True:
    if True:
        pass
    else:
        pass

        # b
        # c

else:
    pass
```

## Indentation

Regression test for [#7602](https://github.com/astral-sh/ruff/issues/7602).

```py
if True:
    if True:
        if True:
            pass

        #a
            #b
        #c
else:
    pass
```

```py {data-mdtest="snapshot"}
if True:
    if True:
        if True:
            pass

        # a
        # b
        # c
else:
    pass
```

When `# b` immediately follows `pass`, it stays in the innermost body. The blank line separates
it from the less indented pair of comments.

```py
if True:
    if True:
        if True:
            pass
            # b

        # a
        # c

else:
    pass
```

## Comments at the same indentation

The three comments line up with the innermost `if`. We keep them together at that indentation
even though the next clause belongs to the outermost `if`.

```py
if True:
    if True:
        if True:
            pass

        #a
        #b
        #c
else:
    pass
```

```py {data-mdtest="snapshot"}
if True:
    if True:
        if True:
            pass

        # a
        # b
        # c
else:
    pass
```

We also keep a blank line after the group of comments, just before the outer `else`.

```py
if True:
    if True:
        if True:
            pass

        # a
        # b
        # c

else:
    pass
```

## Comments at different levels of nesting

Regression test for [#5337](https://github.com/astral-sh/ruff/issues/5337).

```py
if parent_body:
    if current_body:
        child_in_body()
        last_child_in_current_body()  # may or may not have children on its own
# a
  # b
    # c
      # d
        # e
          #f

# Compare behavior with `while`/`else` comment placement

if True: pass
    # 1
else:
    pass
```

```py {data-mdtest="snapshot"}
if parent_body:
    if current_body:
        child_in_body()
        last_child_in_current_body()  # may or may not have children on its own
# a
# b
# c
# d
# e
# f

# Compare behavior with `while`/`else` comment placement

if True:
    pass
# 1
else:
    pass
```

## Single-line bodies

The comment is indented further than `pass`. We align it with the body of the first branch,
above `else`.

```py
if True:
    pass
        # 2
else:
    pass
```

```py {data-mdtest="snapshot"}
if True:
    pass
    # 2
else:
    pass
```

After a one-line `if` body, we align the comment with `else` even when it was indented in the
input.

```py
if True: pass
# 3
else:
    pass

if True: pass
    # 4
else:
    pass
```

```py {data-mdtest="snapshot"}
if True:
    pass
# 3
else:
    pass

if True:
    pass
# 4
else:
    pass
```

Inside a function we indent `# 5` to match the `else` it introduces.

```py
def foo():
    if True:
        pass
# 5
    else:
        pass
```

```py {data-mdtest="snapshot"}
def foo():
    if True:
        pass
    # 5
    else:
        pass
```

The second statement shares a line with the first. Even after we put each statement on its own
line, the comment introduces `else`.

```py
if True:
    first;second
    # 6
else:
    pass
```

```py {data-mdtest="snapshot"}
if True:
    first
    second
# 6
else:
    pass
```
