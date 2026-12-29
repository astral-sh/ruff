# Blank lines in Python files

## At the start and end of a file

We remove the blank lines before the first statement and after the last one, leaving a single
newline after the assignment.

```py

x = 1


```

```py {data-mdtest="snapshot"}
x = 1
```

## Comments around top-level functions

A blank line between a comment and `def` separates the comment from the function. We put the
two blank lines required before a top-level function after the comment. This holds whether
the previous statement is an assignment or an `if`.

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

```py {data-mdtest="snapshot"}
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

We keep at most two of the three blank lines before each comment. The second comment sits
directly above `def`, so we leave it there.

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

```py {data-mdtest="snapshot"}
x = 1


# comment


def f():
    pass


x = 1


# comment
def f():
    pass
```

With two comments, the position of the blank line tells us which ones introduce the function.
In the first example only the second comment does. In the next two, the comments stay together,
either separated from the function or directly above it.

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

```py {data-mdtest="snapshot"}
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

When a comment stands on its own between two top-level functions, we put two blank lines on
each side of it. This also applies when the comment immediately follows the first function's
body.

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

```py {data-mdtest="snapshot"}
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

```py {data-mdtest="snapshot"}
def f():
    import x

    # comment
    import y
```

If the blank line already separates the first import from the comment, we leave it there.

```py
def f():
    import x

    # comment
    import y
```

A blank line after the comment groups it with `import x` instead.

```py
def f():
    import x
    # comment

    import y
```

Inside a function, we reduce multiple blank lines after the comment to one.

```py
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

The same limit applies before the comment.

```py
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

A comment can also stand on its own, separated from both imports.

```py
def f():
    import x

    # comment

    import y
```

Here the first import has an end-of-line comment as well. We keep the two comments together.

```py
def f():
    import x  # comment
    # comment

    import y
```

## Comments after a function

An end-of-line comment moves with `pass` when the body expands. The comment at column zero
stays outside the function, separated from it by two blank lines. We insert those lines in
the first example and trim four down to two in the second.

```py
def f(): pass  # comment
# comment

x = 1


def f():
    pass




# comment

x = 1
```

```py {data-mdtest="snapshot"}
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

When the last statement in an `if` is a function or class definition, we still separate it
from the statement after the `if`. Inside `f` we need one blank line. If a comment follows
the definition at the same indentation, the blank line goes before the comment.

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

```py {data-mdtest="snapshot"}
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

Here `print` is back at module level, so we need two blank lines. The number of levels we
dedent doesn't matter.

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

```py {data-mdtest="snapshot"}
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

The comment introduces the decorated `open` method. We keep the blank line separating it from
`joinpath` above the comment, leaving the comment, decorator and method together.

```py
class Path:
    if sys.version_info >= (3, 11):
        def joinpath(self): ...

    # The .open method comes from pathlib.pyi and should be kept in sync.
    @overload
    def open(self): ...
```

```py {data-mdtest="snapshot"}
class Path:
    if sys.version_info >= (3, 11):

        def joinpath(self): ...

    # The .open method comes from pathlib.pyi and should be kept in sync.
    @overload
    def open(self): ...
```

The assignment is outside both the `if` and the class. We leave one blank line after `close`
because the assignment is still inside `fakehttp`.

```py
def fakehttp():

    class FakeHTTPConnection:
        if mock_close:
            def close(self):
                pass
    FakeHTTPConnection.fakedata = fakedata
```

```py {data-mdtest="snapshot"}
def fakehttp():

    class FakeHTTPConnection:
        if mock_close:

            def close(self):
                pass

    FakeHTTPConnection.fakedata = fakedata
```

The comment is inside the inner `if`, at the same indentation as `def x`. We put the blank
line before the comment. We don't add another one before `print()` when we leave the branch.

```py
if True:
    if False:
        def x():
            def y():
                pass
        #comment
    print()
```

```py {data-mdtest="snapshot"}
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

```py {data-mdtest="snapshot"}
# --- stable
if True:

    def a():
        return 1
else:
    pass

# --- preview
if True:

    def a():
        return 1

else:
    pass
```

The `# fmt: on` directive ends the suppressed region immediately before `else`. We leave the
spacing at that boundary alone in both modes.

```py
if True:
    # fmt: off
    def a():
        return 1
    # fmt: on
else:
    pass
```

In preview we also separate a nested function from the next `case`, `except`, `else` or
`finally` clause. In the last example the trailing comment belongs to the loop inside the
function.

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

```py {data-mdtest="snapshot"}
# --- stable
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

# --- preview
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

```py {data-mdtest="snapshot"}
if True:

    def nested_trailing_function():
        pass
```

## Overloads

We can group adjacent function definitions when the first body is just `...`. This keeps
overloads together even with an end-of-line comment. An existing blank line or a trailing
comment on its own line ends the group. We then separate the definitions with the usual
two blank lines.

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

```py {data-mdtest="snapshot"}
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

A blank line can separate the function signature from the body. We keep one if it's already
there, even before a `pass` or a nested definition.

```py
def preserved1():

    return 1

def preserved2():

    pass

def preserved3():

    def inner(): ...
```

```py {data-mdtest="snapshot"}
def preserved1():

    return 1


def preserved2():

    pass


def preserved3():

    def inner(): ...
```

The blank line before a nested function stays even when the nested function has a full body.
In `preserved5`, the trailing comment prevents us from moving `...` onto the header, so we
keep the blank line before it too.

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

```py {data-mdtest="snapshot"}
def preserved4():

    def inner():
        print("with a body")
        return 1

    return 2


def preserved5():

    ...
    # trailing comment prevents collapsing the stub
```

A comment can have a blank line on each side, even at the start of the function body.

```py
def preserved6():

    # Comment

    return 1
```

We treat consecutive comment lines as a group. A comment on the function header itself also
keeps a lone ellipsis on a separate line.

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

We remove the blank line before a docstring and keep the one after it. A lone `...` moves up
to the header, taking any end-of-line comment with it.

```py
def removed1():

    "Docstring"

    return 1


def removed2():

    ...


def removed3():

    ...  # trailing same-line comment does not prevent collapsing the stub
```

```py {data-mdtest="snapshot"}
def removed1():
    "Docstring"

    return 1


def removed2(): ...


def removed3(): ...  # trailing same-line comment does not prevent collapsing the stub
```

## Several blank lines

We reduce multiple blank lines after the header to one.

```py
def partially_preserved1():


    return 1
```

```py {data-mdtest="snapshot"}
def partially_preserved1():

    return 1
```

## No blank line after the header

A blank line after a leading comment stays below the comment. We don't add another one above
it.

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
