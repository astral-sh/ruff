# Skipping headers

## Skipping decorators

Each decorator can be skipped independently of the definition it decorates.

```py

@FormattedDecorator(a =b)
 # leading comment
@MyDecorator( # dangling comment
    list = [1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12], x = some_other_function_call({ "test": "value", "more": "other"})) # fmt: skip
  # leading class comment
class Test:
    pass
```

```py {data-mdtest="snapshot"}
@FormattedDecorator(a=b)
# leading comment
@MyDecorator( # dangling comment
    list = [1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12], x = some_other_function_call({ "test": "value", "more": "other"}))  # fmt: skip
# leading class comment
class Test:
    pass
```

The skipped decorator belongs to a function here. We still remove the space before `=` in the
decorator above it.

```py
@FormattedDecorator(a =b)
# leading comment
@MyDecorator( # dangling comment
    list = [1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12], x = some_other_function_call({ "test": "value", "more": "other"})) # fmt: skip
# leading class comment
def test():
    pass
```

```py {data-mdtest="snapshot"}
@FormattedDecorator(a=b)
# leading comment
@MyDecorator( # dangling comment
    list = [1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12], x = some_other_function_call({ "test": "value", "more": "other"}))  # fmt: skip
# leading class comment
def test():
    pass
```

The skipped header starts at `class` or `def`, after the last decorator. Starting at the first
`@` used to [cause a panic](https://github.com/astral-sh/ruff/issues/7735).

```py
@decorator1
@decorator2
class Foo:  # fmt: skip
    pass


@decorator1
@decorator2
def foo():  # fmt: skip
    pass
```

## Skipping `match` and `case` headers

We preserve the spaces before the colon on both `match status` and `case 400`. The space
after the colon falls outside the skipped header, so we still put two spaces before each
directive.

```py
def http_error(status):
    match status   : # fmt: skip
        case 400   : # fmt: skip
            return "Bad request"
        case 404:
            return "Not found"
        case 418:
            return "I'm a teapot"
        case _:
            return "Something's wrong with the internet"
```

```py {data-mdtest="snapshot"}
def http_error(status):
    match status   :  # fmt: skip
        case 400   :  # fmt: skip
            return "Bad request"
        case 404:
            return "Not found"
        case 418:
            return "I'm a teapot"
        case _:
            return "Something's wrong with the internet"
```

A skip directive on a single `case` keeps the extra spaces between the elements of `(0,   0)`.

```py
# point is an (x, y) tuple
match point:
    case (0,   0): # fmt: skip
        print("Origin")
    case (0, y):
        print(f"Y={y}")
    case (x, 0):
        print(f"X={x}")
    case (x, y):
        print(f"X={x}, Y={y}")
    case _:
        raise ValueError("Not a point")
```

```py {data-mdtest="snapshot"}
# point is an (x, y) tuple
match point:
    case (0,   0):  # fmt: skip
        print("Origin")
    case (0, y):
        print(f"Y={y}")
    case (x, 0):
        print(f"X={x}")
    case (x, y):
        print(f"X={x}, Y={y}")
    case _:
        raise ValueError("Not a point")
```

The skipped header can span several lines and includes any guard. In the last `match`, we keep
the extra spaces before `==` in the guard.

```py
class Point:
    x: int
    y: int

def location(point):
    match point:
        case Point(x=0, y =0  ) : # fmt: skip
            print("Origin is the point's location.")
        case Point(x=0, y=y):
            print(f"Y={y} and the point is on the y-axis.")
        case Point(x=x, y=0):
            print(f"X={x} and the point is on the x-axis.")
        case Point():
            print("The point is located somewhere else on the plane.")
        case _:
            print("Not a point")


match points:
    case []:
        print("No points in the list.")
    case [
        Point(0, 0)
    ]: # fmt: skip
        print("The origin is the only point in the list.")
    case [Point(x, y)]:
        print(f"A single point {x}, {y} is in the list.")
    case [Point(0, y1), Point(0, y2)]:
        print(f"Two points on the Y axis at {y1}, {y2} are in the list.")
    case _:
        print("Something else is found in the list.")


match test_variable:
    case (
            'warning',
            code,
            40
    ): # fmt: skip
        print("A warning has been received.")
    case ('error', code, _):
        print(f"An error {code} occurred.")


match point:
    case Point(x, y) if x   == y:  # fmt: skip
        print(f"The point is located on the diagonal Y=X at {x}.")
    case Point(x, y):
        print(f"Point is not on the diagonal.")
```

```py {data-mdtest="snapshot"}
class Point:
    x: int
    y: int


def location(point):
    match point:
        case Point(x=0, y =0  ) :  # fmt: skip
            print("Origin is the point's location.")
        case Point(x=0, y=y):
            print(f"Y={y} and the point is on the y-axis.")
        case Point(x=x, y=0):
            print(f"X={x} and the point is on the x-axis.")
        case Point():
            print("The point is located somewhere else on the plane.")
        case _:
            print("Not a point")


match points:
    case []:
        print("No points in the list.")
    case [
        Point(0, 0)
    ]:  # fmt: skip
        print("The origin is the only point in the list.")
    case [Point(x, y)]:
        print(f"A single point {x}, {y} is in the list.")
    case [Point(0, y1), Point(0, y2)]:
        print(f"Two points on the Y axis at {y1}, {y2} are in the list.")
    case _:
        print("Something else is found in the list.")


match test_variable:
    case (
            'warning',
            code,
            40
    ):  # fmt: skip
        print("A warning has been received.")
    case ("error", code, _):
        print(f"An error {code} occurred.")


match point:
    case Point(x, y) if x   == y:  # fmt: skip
        print(f"The point is located on the diagonal Y=X at {x}.")
    case Point(x, y):
        print(f"Point is not on the diagonal.")
```

## Skipping an `else` clause

Skipping the loop's `else` header preserves the spaces before the colon. We still align the
leading comment with `else` and normalize the skip directive.

```py
for item in container:
    if search_something(item):
        # Found it!
        process(item)
        break
  # leading comment
else   : #fmt: skip
    # Didn't find anything..
    not_found_in_container()
```

```py {data-mdtest="snapshot"}
for item in container:
    if search_something(item):
        # Found it!
        process(item)
        break
# leading comment
else   :  # fmt: skip
    # Didn't find anything..
    not_found_in_container()
```

In the `while` loop the comment already lines up with `else`. We preserve the blank line above
it and the spaces before the colon, but normalize the spacing in the skip directive.

```py
while i < 10:
    print(i)

# leading comment
else   : #fmt: skip
    # Didn't find anything..
    print("I was already larger than 9")
```

```py {data-mdtest="snapshot"}
while i < 10:
    print(i)

# leading comment
else   :  # fmt: skip
    # Didn't find anything..
    print("I was already larger than 9")
```

Each clause of a `try` statement can be skipped separately. We keep the different amounts of
space before the colons, including the one after the bare `except`.

```py
try  :  # fmt: skip
    some_call()
except Exception :  # fmt: skip
    pass
except :  # fmt: skip
    handle_exception()

else   : # fmt: skip
    pass
finally  :  # fmt: skip
    finally_call()
```

```py {data-mdtest="snapshot"}
try  :  # fmt: skip
    some_call()
except Exception :  # fmt: skip
    pass
except :  # fmt: skip
    handle_exception()

else   :  # fmt: skip
    pass
finally  :  # fmt: skip
    finally_call()
```

## Comments inside a parenthesized condition

We preserve the single space before the comment inside the condition. The skip directive comes
after the colon, so we still put two spaces before it.

```py
if (
    # a leading condition comment
    len([1,   23, 3, 4, 5]) > 2 # trailing condition comment
    # trailing own line comment
): # fmt: skip
    pass
```

```py {data-mdtest="snapshot"}
if (
    # a leading condition comment
    len([1,   23, 3, 4, 5]) > 2 # trailing condition comment
    # trailing own line comment
):  # fmt: skip
    pass
```

The skipped condition extends past the closing parenthesis. We keep the extra spaces before
`and` and all four pairs of parentheses around `y`.

```py
if ( # trailing open parentheses comment
    # a leading condition comment
    len([1, 23, 3, 4, 5]) > 2
)   and ((((y)))): # fmt: skip
    pass
```

```py {data-mdtest="snapshot"}
if ( # trailing open parentheses comment
    # a leading condition comment
    len([1, 23, 3, 4, 5]) > 2
)   and ((((y)))):  # fmt: skip
    pass
```

Here the extra spaces follow `and`. They still belong to the skipped header.

```py
if ( # trailing open parentheses comment
    # a leading condition comment
    len([1, 23, 3, 4, 5]) > 2
) and   y: # fmt: skip
    pass
```

```py {data-mdtest="snapshot"}
if ( # trailing open parentheses comment
    # a leading condition comment
    len([1, 23, 3, 4, 5]) > 2
) and   y:  # fmt: skip
    pass
```

## Definitions with type parameters

Skipping a class header preserves the spaces in `[ T ]`, even across multiple lines. We still
insert the missing blank line between the classes.

```py
class TestTypeParam[ T ]: # fmt: skip
    pass

class TestTypeParam [ # trailing open paren comment
    # leading comment
    T # trailing type param comment
    # trailing type param own line comment
]: # fmt: skip
    pass
```

```py {data-mdtest="snapshot"}
class TestTypeParam[ T ]:  # fmt: skip
    pass


class TestTypeParam [ # trailing open paren comment
    # leading comment
    T # trailing type param comment
    # trailing type param own line comment
]:  # fmt: skip
    pass
```

The header continues past the type parameters into the base list. We preserve the gap between
`]` and `(` as well as the comments inside the parentheses.

```py
class TestTrailingComment4[
    T
]  ( # trailing arguments open parenthesis comment
    # leading argument comment
    A # trailing argument comment
    # trailing argument own line comment
): # fmt: skip
    pass
```

```py {data-mdtest="snapshot"}
class TestTrailingComment4[
    T
]  ( # trailing arguments open parenthesis comment
    # leading argument comment
    A # trailing argument comment
    # trailing argument own line comment
):  # fmt: skip
    pass
```

For a generic function the extra spaces before `[` and `()` survive, along with the blank lines
inside the type parameter list.

```py
def test  [
    # comment
    A,

    # another

    B,
]  (): # fmt: skip
    ...
```

```py {data-mdtest="snapshot"}
def test  [
    # comment
    A,

    # another

    B,
]  ():  # fmt: skip
    ...
```

Adding a return annotation extends the skipped header through `-> str`. We still normalize the
space before the directive.

```py
def test  [
    # comment
    A,

    # another

    B,
]  () -> str: # fmt: skip
    ...
```

```py {data-mdtest="snapshot"}
def test  [
    # comment
    A,

    # another

    B,
]  () -> str:  # fmt: skip
    ...
```
