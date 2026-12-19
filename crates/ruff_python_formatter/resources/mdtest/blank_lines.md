# Blank lines in Python files

## Comments around top-level functions

We separate a top-level function from the surrounding statements with two blank lines. A
comment directly above the function stays with it.

```py
import sys

x = 1

# comment

def f():
    pass


if True:
    x = 1

# comment

def f():
    pass
```

```snapshot
import sys

x = 1

# comment


def f():
    pass


if True:
    x = 1

# comment


def f():
    pass
```

```py
x = 1



# comment

def f():
    pass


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


x = 1


# comment
def f():
    pass
```

```py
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

```snapshot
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

## Comments between definitions

```py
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
```

```snapshot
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
```

## Comments between imports

A comment can separate groups of imports even when there’s no blank line before it.

```py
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
```

```py
def f():
    import x

    # comment
    import y
```

```py
def f():
    import x
    # comment

    import y
```

```py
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
```

```py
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
```

```py
def f():
    import x

    # comment

    import y
```

```py
def f():
    import x  # comment
    # comment

    import y
```

## Comments after a function

```py
def f(): pass  # comment
# comment

x = 1


def f():
    pass




# comment

x = 1
```

```snapshot
def f():
    pass  # comment


# comment

x = 1


def f():
    pass


# comment

x = 1
```

## Nested definitions

The next statement can be outside the block containing the definition.

```py
def f():
    if True:

        def double(s):
            return s + s
    print("below function")
    if True:

        class A:
            x = 1
    print("below class")
    if True:

        def double(s):
            return s + s
        #
    print("below comment function")
    if True:

        class A:
            x = 1
        #
    print("below comment class")
    if True:

        def double(s):
            return s + s
    #
    print("below comment function 2")
    if True:

        def double(s):
            return s + s
            #
    def outer():
        def inner():
            pass
    print("below nested functions")
```

```snapshot
def f():
    if True:

        def double(s):
            return s + s

    print("below function")
    if True:

        class A:
            x = 1

    print("below class")
    if True:

        def double(s):
            return s + s

        #
    print("below comment function")
    if True:

        class A:
            x = 1

        #
    print("below comment class")
    if True:

        def double(s):
            return s + s

    #
    print("below comment function 2")
    if True:

        def double(s):
            return s + s
            #

    def outer():
        def inner():
            pass

    print("below nested functions")
```

```py
if True:

    def double(s):
        return s + s
print("below function")
if True:

    class A:
        x = 1
print("below class")
def outer():
    def inner():
        pass
print("below nested functions")
```

```snapshot
if True:

    def double(s):
        return s + s


print("below function")
if True:

    class A:
        x = 1


print("below class")


def outer():
    def inner():
        pass


print("below nested functions")
```

## A definition at the end of a branch

```py
class Path:
    if sys.version_info >= (3, 11):
        def joinpath(self): ...

    # The .open method comes from pathlib.pyi and should be kept in sync.
    @overload
    def open(self): ...
```

```snapshot
class Path:
    if sys.version_info >= (3, 11):

        def joinpath(self): ...

    # The .open method comes from pathlib.pyi and should be kept in sync.
    @overload
    def open(self): ...
```

```py
def fakehttp():

    class FakeHTTPConnection:
        if mock_close:
            def close(self):
                pass
    FakeHTTPConnection.fakedata = fakedata
```

```snapshot
def fakehttp():

    class FakeHTTPConnection:
        if mock_close:

            def close(self):
                pass

    FakeHTTPConnection.fakedata = fakedata
```

```py
if True:
    if False:
        def x():
            def y():
                pass
        #comment
    print()
```

```snapshot
if True:
    if False:

        def x():
            def y():
                pass

        # comment
    print()
```

## Before the next clause

In preview we separate a nested definition from the following clause with a blank line.

```py
if True:
    def a():
        return 1
else:
    pass
```

```snapshot
--- stable
if True:

    def a():
        return 1
else:
    pass

--- preview
if True:

    def a():
        return 1

else:
    pass
```

```py
if True:
    # fmt: off
    def a():
        return 1
    # fmt: on
else:
    pass
```

```py
match True:
    case 1:
        def a():
            return 1
    case 1:
        def a():
            return 1

try:
    def a():
        return 1
except RuntimeError:
    def a():
        return 1

try:
    def a():
        return 1
finally:
    def a():
        return 1

try:
    def a():
        return 1
except RuntimeError:
    def a():
        return 1
except ZeroDivisionError:
    def a():
        return 1
else:
    def a():
        return 1
finally:
    def a():
        return 1

if raw:
    def show_file(lines):
        for line in lines:
            pass
            # Trailing comment not on function or class

else:
    pass
```

```snapshot
--- stable
match True:
    case 1:

        def a():
            return 1
    case 1:

        def a():
            return 1


try:

    def a():
        return 1
except RuntimeError:

    def a():
        return 1


try:

    def a():
        return 1
finally:

    def a():
        return 1


try:

    def a():
        return 1
except RuntimeError:

    def a():
        return 1
except ZeroDivisionError:

    def a():
        return 1
else:

    def a():
        return 1
finally:

    def a():
        return 1


if raw:

    def show_file(lines):
        for line in lines:
            pass
            # Trailing comment not on function or class

else:
    pass

--- preview
match True:
    case 1:

        def a():
            return 1

    case 1:

        def a():
            return 1


try:

    def a():
        return 1

except RuntimeError:

    def a():
        return 1


try:

    def a():
        return 1

finally:

    def a():
        return 1


try:

    def a():
        return 1

except RuntimeError:

    def a():
        return 1

except ZeroDivisionError:

    def a():
        return 1

else:

    def a():
        return 1

finally:

    def a():
        return 1


if raw:

    def show_file(lines):
        for line in lines:
            pass
            # Trailing comment not on function or class

else:
    pass
```

## A nested function at the end of the file

There’s no following statement to separate from the function.

```py
if True:
    def nested_trailing_function():
        pass
```

```snapshot
if True:

    def nested_trailing_function():
        pass
```

## Overloads

```py
def overload1(): ...  # trailing comment
def overload1(a: int): ...

def overload2(): ...  # trailing comment

def overload2(a: int): ...

def overload3():
    ...
    # trailing comment
def overload3(a: int): ...

def overload4():
    ...
    # trailing comment

def overload4(a: int): ...
```

```snapshot
def overload1(): ...  # trailing comment
def overload1(a: int): ...


def overload2(): ...  # trailing comment


def overload2(a: int): ...


def overload3():
    ...
    # trailing comment


def overload3(a: int): ...


def overload4():
    ...
    # trailing comment


def overload4(a: int): ...
```

## At the start of a function

We can keep a blank line between the header and the first statement.

```py
def preserved1():

    return 1

def preserved2():

    pass

def preserved3():

    def inner(): ...
```

```snapshot
def preserved1():

    return 1


def preserved2():

    pass


def preserved3():

    def inner(): ...
```

```py
def preserved4():

    def inner():
        print("with a body")
        return 1

    return 2

def preserved5():

    ...
    # trailing comment prevents collapsing the stub
```

```snapshot
def preserved4():

    def inner():
        print("with a body")
        return 1

    return 2


def preserved5():

    ...
    # trailing comment prevents collapsing the stub
```

```py
def preserved6():

    # Comment

    return 1
```

```py
def preserved7():

    # comment
    # another line
    # and a third

    return 0


def preserved8():  # this also prevents collapsing the stub

    ...
```

## Docstrings and empty bodies

```py
def removed1():

    "Docstring"

    return 1


def removed2():

    ...


def removed3():

    ...  # trailing same-line comment does not prevent collapsing the stub
```

```snapshot
def removed1():
    "Docstring"

    return 1


def removed2(): ...


def removed3(): ...  # trailing same-line comment does not prevent collapsing the stub
```

## Several blank lines

We keep at most one.

```py
def partially_preserved1():


    return 1
```

```snapshot
def partially_preserved1():

    return 1
```

## No blank line after the header

We don’t insert a blank line if there wasn’t one in the input.

```py
def untouched1():
    # comment

    return 0


def untouched2():
    # comment
    return 0


def untouched3():
    # comment
    # another line
    # and a third

    return 0
```
