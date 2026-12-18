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

```snapshot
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

```snapshot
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

```snapshot
x = 1

# comment
def f():
    pass
```

## Consecutive comments

We preserve a blank line between comments.

```pyi
x = 1

# comment

# comment
def f():
    pass

x = 1
```

A blank line between a group of comments and the function is optional. We preserve it
if it's present.

```pyi
x = 1

# comment
# comment

def f():
    pass
```

```pyi
x = 1

# comment
# comment
def f():
    pass
```

We keep at most one blank line before, between, and after the comments.

```pyi
x = 1


# comment



# comment



def f():
    pass
```

```snapshot
x = 1

# comment

# comment

def f():
    pass
```

## Comments between functions

If a comment immediately follows a function but is separated from the next function, we
insert a blank line before the comment.

```pyi
def f():
    pass
# comment


def f():
    pass

# comment

def f():
    pass
```

```snapshot
def f():
    pass

# comment

def f():
    pass

# comment

def f():
    pass
```

## Comments between imports

A comment directly above `import y` belongs to that import. We insert a blank line
before the comment to separate it from `import x`.

```pyi
def f():
    pass


# comment

###
# Blank lines around imports.
###

def f():
    import x
    # comment
    import y
```

```snapshot
def f():
    pass

# comment

###
# Blank lines around imports.
###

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

```snapshot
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

```snapshot
def f():
    pass  # comment

# comment

x = 1

def f():
    pass
```

## Function at the end of an `if` branch

In preview, we add a blank line between the nested function and the `else` clause.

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

```snapshot
def f():
    pass

if True:
    def a():
        return 1
else:
    pass

# comment

x = 1

--- Stable
+++ Preview
@@ -4,6 +4,7 @@
 if True:
     def a():
         return 1
+
 else:
     pass
 
```
