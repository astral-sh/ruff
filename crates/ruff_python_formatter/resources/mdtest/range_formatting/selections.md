# Selecting part of a file

## Selections across branches

A selection that starts in the `if` body and ends in the `else` body spans both clauses. The
call after the `if` statement is outside the selection.

```py
def test ():
    if True:
        print(<RANGE_START>1 + 2)

    else:
        print(3 + 4)<RANGE_END>

    print(" Do not format this")



def test_empty_lines ():
    if True:
        print(<RANGE_START>1 + 2)


    else:
        print(3 + 4)<RANGE_END>

    print(" Do not format this")
```

```snapshot
def test ():
    if True:
        print(1 + 2)

    else:
        print(3 + 4)

    print(" Do not format this")



def test_empty_lines ():
    if True:
        print(1 + 2)

    else:
        print(3 + 4)

    print(" Do not format this")
```

## An empty selection

An empty selection at the start of a statement leaves the statement unchanged.

```py
def  test():
    <RANGE_START><RANGE_END>print( "test" )
```

```snapshot
def  test():
    print( "test" )
```

## Selecting top-level statements

We leave the calls outside the selection alone.

```py
print("Before range start" )

<RANGE_START>
if a   + b :
    print("formatted"  )

print("still in range"  )
<RANGE_END>

print("After range end"  )
```

```snapshot
print("Before range start" )


if a + b:
    print("formatted")

print("still in range")


print("After range end"  )
```

## Selections that change parentheses

Adding or removing parentheses changes where the selected expression ends in the formatted
code.

```py
def needs_parentheses( ) -> bool:
    return item.sizing_mode is None and <RANGE_START>item.width_policy == "auto" and item.height_policy == "automatic"<RANGE_END>
```

```snapshot
def needs_parentheses( ) -> bool:
    return (
        item.sizing_mode is None
        and item.width_policy == "auto"
        and item.height_policy == "automatic"
    )
```

```py
def no_longer_needs_parentheses( ) -> bool:
    return (
        <RANGE_START>item.width_policy == "auto"
        and item.height_policy == "automatic"<RANGE_END>
    )
```

```snapshot
def no_longer_needs_parentheses( ) -> bool:
    return item.width_policy == "auto" and item.height_policy == "automatic"
```

Formatting the preceding expression would introduce parentheses. The selection starts after
that expression.

```py
def format_range_after_inserted_parens   ():
    a and item.sizing_mode is None and item.width_policy == "auto" and item.height_policy == "automatic"<RANGE_START>
    print("Format this" ) <RANGE_END>
```

```snapshot
def format_range_after_inserted_parens   ():
    a and item.sizing_mode is None and item.width_policy == "auto" and item.height_policy == "automatic"
    print("Format this")
```

## Selecting blank lines

The selection lies entirely between two functions.

```py
def  test():
    pass  <RANGE_START>

<RANGE_END>

def  test_formatted(): pass
```

```snapshot
def  test():
    pass


def  test_formatted(): pass
```
