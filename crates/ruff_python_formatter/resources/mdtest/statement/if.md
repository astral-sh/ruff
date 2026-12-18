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

```snapshot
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

```snapshot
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

```py
if True:
    pass
else:  # Comment
    if False:
        pass
    pass
```

## Definitions inside a branch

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

```snapshot
--- stable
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

--- preview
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

```py
if True:
    pass

    # comment
else:
    pass
```

```py
if True:
    pass

    # comment

else:
    pass
```

```py
if True:
    pass
    # comment

else:
    pass
```

```py
if True:
    pass
    # comment
else:
    pass
```

```py
if True:
    pass  # comment
else:
    pass
```

```py
if True:
    pass

    # comment


else:
    pass
```

```py
if True:
    pass

    # comment



else:
    pass
```

```snapshot
if True:
    pass

    # comment


else:
    pass
```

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

```snapshot
if True:
    if True:
        pass
        # comment

    else:
        pass
else:
    pass
```

```py
if True:
    pass
# comment
else:
    pass
```

```py
if True:
    pass

# comment
else:
    pass
```

```py
if True:
    pass


# comment
else:
    pass
```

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

```snapshot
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

```snapshot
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

```snapshot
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

```py
if True:
    pass
        # 2
else:
    pass
```

```snapshot
if True:
    pass
    # 2
else:
    pass
```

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

```snapshot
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

```py
def foo():
    if True:
        pass
# 5
    else:
        pass
```

```snapshot
def foo():
    if True:
        pass
    # 5
    else:
        pass
```

```py
if True:
    first;second
    # 6
else:
    pass
```

```snapshot
if True:
    first
    second
# 6
else:
    pass
```
