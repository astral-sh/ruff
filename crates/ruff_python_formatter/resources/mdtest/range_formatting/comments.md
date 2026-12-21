# Selecting comments

## Selecting only comments

The selection ends before the statement that follows the comments.

```py
def test  ():
    <RANGE_START># Some leading comment
    # that spans multiple lines
    <RANGE_END>
    print("Do not format this" )

```

```py {data-mdtest="snapshot"}
def test  ():
    # Some leading comment
    # that spans multiple lines

    print("Do not format this" )

```

## Starting a selection in a comment

Compare a selection that starts inside a group of comments with one that includes the
preceding statement.

```py
def test ():
    print( "hello" )
    <RANGE_START># leading comment
    1  + 2

    print( "world" )<RANGE_END>

    print( "unformatted" )


print( "Hy" )
```

```py {data-mdtest="snapshot"}
def test ():
    print( "hello" )
    # leading comment
    1 + 2

    print("world")

    print( "unformatted" )


print( "Hy" )
```

Starting at the end of the first numbered comment lets us realign the second one. The call above
both comments stays untouched.

```py
def test2 ():
    print( "hello" )
    # The selection starts at the end of the first numbered comment.
    # Only the second numbered comment is indented too far.
    # leading comment 1<RANGE_START>
        # leading comment 2
    1  + 2

    print( "world" )<RANGE_END>

    print( "unformatted" )
```

```py {data-mdtest="snapshot"}
def test2 ():
    print( "hello" )
    # The selection starts at the end of the first numbered comment.
    # Only the second numbered comment is indented too far.
    # leading comment 1
    # leading comment 2
    1 + 2

    print("world")

    print( "unformatted" )
```

Moving the start of the selection up to the first call includes `print("hello")` in the edit.
The last call is still outside it.

```py
def test3 ():
    <RANGE_START>print( "hello" )
    # leading comment 1
        # leading comment 2
    1  + 2

    print( "world" )<RANGE_END>

    print( "unformatted" )
```

```py {data-mdtest="snapshot"}
def test3 ():
    print("hello")
    # leading comment 1
    # leading comment 2
    1 + 2

    print("world")

    print( "unformatted" )
```

## Comments around the selection

The comments before and after the selected call should each appear exactly once.

```py
def test  ():
    # Leading comments before the statements that should be formatted
    # Don't duplicate the comments
    <RANGE_START>print( "format this")<RANGE_END>  # trailing end of line comment
    # here's some trailing comment as well

print("Do not format this" )
```

```py {data-mdtest="snapshot"}
def test  ():
    # Leading comments before the statements that should be formatted
    # Don't duplicate the comments
    print("format this")  # trailing end of line comment
    # here's some trailing comment as well

print("Do not format this" )
```

Here the selection includes the trailing comment. We insert the missing blank line before the
next top-level statement without duplicating the comments above the selection.

```py
def test  ():
    # Leading comments before the statements that should be formatted
    # Don't duplicate the comments
    <RANGE_START>print( "format this")
    # here's some trailing comment as well
<RANGE_END>

print("Do not format this 2" )
```

```py {data-mdtest="snapshot"}
def test  ():
    # Leading comments before the statements that should be formatted
    # Don't duplicate the comments
    print("format this")
    # here's some trailing comment as well


print("Do not format this 2" )
```

## Ending a selection at a comment

If the selection ends before the comment, we leave its spacing alone. Including the comment
lets us put two spaces before it.

```py
def test1 ():
    print("hello" )

    <RANGE_START>1  + 2<RANGE_END> # trailing comment
    print ("world" )
```

```py {data-mdtest="snapshot"}
def test1 ():
    print("hello" )

    1 + 2 # trailing comment
    print ("world" )
```

Including the comment in the selection lets us add the second space before `#`.

```py
def test2 ():
    print("hello" )
    # This time the selection includes the trailing comment.
    # The input has only one space before the comment.
    <RANGE_START>1  + 2 # trailing comment<RANGE_END>
    print ("world" )
```

```py {data-mdtest="snapshot"}
def test2 ():
    print("hello" )
    # This time the selection includes the trailing comment.
    # The input has only one space before the comment.
    1 + 2  # trailing comment
    print ("world" )
```

The selection can also end after a comment on its own line.

```py
def test3 ():
    print("hellO" )

    <RANGE_START>1  + 2 # trailing comment

    # trailing section comment
    <RANGE_END>

def test3 ():
    print("hellO" )

    <RANGE_START>1  + 2 # trailing comment
    print("more" ) # trailing comment 2
    # trailing section comment
    <RANGE_END>

print( "world" )
```

```py {data-mdtest="snapshot"}
def test3 ():
    print("hellO" )

    1 + 2  # trailing comment

    # trailing section comment


def test3 ():
    print("hellO" )

    1 + 2  # trailing comment
    print("more")  # trailing comment 2
    # trailing section comment


print( "world" )
```
