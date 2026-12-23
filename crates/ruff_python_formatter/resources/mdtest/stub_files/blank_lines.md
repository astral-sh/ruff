# Blank lines around comments in stubs

## Comments before a function

We preserve a single blank line on either side of a comment.

```pyi
x = 1

# comment

def f():
    pass
```

This also applies when the preceding statement is an `if` statement. After the function,
we reduce two blank lines to one.

```pyi
if True:
    x = 1

# comment

def f():
    pass


x = 1
```

```py {data-mdtest="snapshot"}
if True:
    x = 1

# comment

def f():
    pass

x = 1
```

We reduce a run of blank lines before the comment to a single blank line.

```pyi
x = 1



# comment

def f():
    pass
```

```py {data-mdtest="snapshot"}
x = 1

# comment

def f():
    pass
```

If the comment immediately precedes the function, we keep them together.

```pyi
x = 1



# comment
def f():
    pass
```

```py {data-mdtest="snapshot"}
x = 1

# comment
def f():
    pass
```

## Consecutive comments

We preserve an existing blank line between two comments or between the last comment and the
function. If the comments sit directly above the function, we leave them there.

```pyi
x = 1

# comment

# comment
def f():
    pass

x = 1

# comment
# comment

def f():
    pass

x = 1

# comment
# comment
def f():
    pass
```

Extra blank lines collapse to one in all three positions.

```pyi
x = 1


# comment



# comment



def f():
    pass
```

```py {data-mdtest="snapshot"}
x = 1

# comment

# comment

def f():
    pass
```

## Comments between functions

We insert a blank line before the first comment and reduce the two blank lines after it
to one. We also keep just one blank line before the final comment.

```pyi
def f():
    pass
# comment


def f():
    pass

# comment

def f():
    pass


# comment
```

```py {data-mdtest="snapshot"}
def f():
    pass

# comment

def f():
    pass

# comment

def f():
    pass

# comment
```

## Comments between imports

A comment directly above `import y` belongs to that import. We insert a blank line
before the comment to separate it from `import x`.

```pyi
def f():
    import x
    # comment
    import y
```

```py {data-mdtest="snapshot"}
def f():
    import x

    # comment
    import y
```

We preserve an existing blank line in the same position.

```pyi
def f():
    import x

    # comment
    import y
```

If there's a blank line after the comment, the comment stays with the first import.

```pyi
def f():
    import x
    # comment

    import y
```

We keep at most one blank line on either side of the comment, just as we do between
the functions themselves.

```pyi
def f():
    import x
    # comment


    import y


def f():
    import x


    # comment
    import y
```

```py {data-mdtest="snapshot"}
def f():
    import x
    # comment

    import y

def f():
    import x

    # comment
    import y
```

A comment can also stand on its own between two blank lines.

```pyi
def f():
    import x

    # comment

    import y
```

An end-of-line comment on the first import doesn't force a blank line before the next
comment.

```pyi
def f():
    import x  # comment
    # comment

    import y
```

## Comments after a function

When we expand a one-line function, its end-of-line comment stays with the body. The next
comment remains at module scope.

```pyi
def f(): pass  # comment
# comment

x = 1


def f():
    pass
```

```py {data-mdtest="snapshot"}
def f():
    pass  # comment

# comment

x = 1

def f():
    pass
```

## Function at the end of an `if` branch

In preview we add a blank line between a nested function and `else`. For a [nested
class](nested_classes.md#classes-at-the-end-of-a-branch) we already do this in stable mode.

```pyi
def f():
    pass


if True:
    def a():
        return 1
else:
    pass


# comment

x = 1

```

```py {data-mdtest="snapshot"}
# --- stable
def f():
    pass

if True:
    def a():
        return 1
else:
    pass

# comment

x = 1

# --- preview
def f():
    pass

if True:
    def a():
        return 1

else:
    pass

# comment

x = 1
```
