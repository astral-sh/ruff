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

```snapshot
@FormattedDecorator(a=b)
# leading comment
@MyDecorator( # dangling comment
    list = [1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12], x = some_other_function_call({ "test": "value", "more": "other"}))  # fmt: skip
# leading class comment
class Test:
    pass
```

```py
@FormattedDecorator(a =b)
# leading comment
@MyDecorator( # dangling comment
    list = [1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12], x = some_other_function_call({ "test": "value", "more": "other"})) # fmt: skip
# leading class comment
def test():
    pass
```

```snapshot
@FormattedDecorator(a=b)
# leading comment
@MyDecorator( # dangling comment
    list = [1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12], x = some_other_function_call({ "test": "value", "more": "other"}))  # fmt: skip
# leading class comment
def test():
    pass
```

A class or function can have several decorators before the skipped header
([#7735](https://github.com/astral-sh/ruff/issues/7735)).

```py
@decorator1
@decorator2
class Foo:  # fmt: skip
    pass
```

```py
@decorator1
@decorator2
def foo():  # fmt: skip
    pass
```

## Skipping `match` and `case` headers

The placement of the skip comment determines which header we leave alone.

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

```snapshot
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

```snapshot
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

```snapshot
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

The `else` clause has its own header, even when it belongs to a loop.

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

```snapshot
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

```py
while i < 10:
    print(i)

# leading comment
else   : #fmt: skip
    # Didn't find anything..
    print("I was already larger than 9")
```

```snapshot
while i < 10:
    print(i)

# leading comment
else   :  # fmt: skip
    # Didn't find anything..
    print("I was already larger than 9")
```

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

```snapshot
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

A comment inside the condition and a comment after the colon belong to different parts of the
statement.

```py
if (
    # a leading condition comment
    len([1,   23, 3, 4, 5]) > 2 # trailing condition comment
    # trailing own line comment
): # fmt: skip
    pass
```

```snapshot
if (
    # a leading condition comment
    len([1,   23, 3, 4, 5]) > 2 # trailing condition comment
    # trailing own line comment
):  # fmt: skip
    pass
```

```py
if ( # trailing open parentheses comment
    # a leading condition comment
    len([1, 23, 3, 4, 5]) > 2
)   and ((((y)))): # fmt: skip
    pass
```

```snapshot
if ( # trailing open parentheses comment
    # a leading condition comment
    len([1, 23, 3, 4, 5]) > 2
)   and ((((y)))):  # fmt: skip
    pass
```

```py
if ( # trailing open parentheses comment
    # a leading condition comment
    len([1, 23, 3, 4, 5]) > 2
) and   y: # fmt: skip
    pass
```

```snapshot
if ( # trailing open parentheses comment
    # a leading condition comment
    len([1, 23, 3, 4, 5]) > 2
) and   y:  # fmt: skip
    pass
```

## Definitions with type parameters

The type parameter list is part of the header.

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

```snapshot
class TestTypeParam[ T ]:  # fmt: skip
    pass


class TestTypeParam [ # trailing open paren comment
    # leading comment
    T # trailing type param comment
    # trailing type param own line comment
]:  # fmt: skip
    pass
```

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

```snapshot
class TestTrailingComment4[
    T
]  ( # trailing arguments open parenthesis comment
    # leading argument comment
    A # trailing argument comment
    # trailing argument own line comment
):  # fmt: skip
    pass
```

```py
def test  [
    # comment
    A,

    # another

    B,
]  (): # fmt: skip
    ...
```

```snapshot
def test  [
    # comment
    A,

    # another

    B,
]  ():  # fmt: skip
    ...
```

```py
def test  [
    # comment
    A,

    # another

    B,
]  () -> str: # fmt: skip
    ...
```

```snapshot
def test  [
    # comment
    A,

    # another

    B,
]  () -> str:  # fmt: skip
    ...
```
