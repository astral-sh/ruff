# Blank lines around comments in stubs

Ruff reduces runs of blank lines around functions and imports to at most one. A comment
immediately above a function stays attached to it.

In preview, Ruff also inserts a blank line before `else` when the preceding branch ends
with a function definition.

```pyi
###
# Blank lines around functions
###

x = 1

# comment

def f():
    pass


if True:
    x = 1

# comment

def f():
    pass


x = 1



# comment

def f():
    pass


x = 1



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
# comment


def f():
    pass

# comment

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


def f():
    import x

    # comment
    import y


def f():
    import x
    # comment

    import y


def f():
    import x
    # comment


    import y


def f():
    import x


    # comment
    import y


def f():
    import x

    # comment

    import y


def f():
    import x  # comment
    # comment

    import y


def f(): pass  # comment
# comment

x = 1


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
###
# Blank lines around functions
###

x = 1

# comment

def f():
    pass

if True:
    x = 1

# comment

def f():
    pass

x = 1

# comment

def f():
    pass

x = 1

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

# comment

def f():
    pass

# comment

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

def f():
    import x

    # comment
    import y

def f():
    import x
    # comment

    import y

def f():
    import x
    # comment

    import y

def f():
    import x

    # comment
    import y

def f():
    import x

    # comment

    import y

def f():
    import x  # comment
    # comment

    import y

def f():
    pass  # comment

# comment

x = 1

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
@@ -134,6 +134,7 @@
 if True:
     def a():
         return 1
+
 else:
     pass
 
```
