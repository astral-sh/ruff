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

```py {data-mdtest="snapshot"}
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

```py {data-mdtest="snapshot"}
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

```py {data-mdtest="snapshot"}
print("Before range start" )


if a + b:
    print("formatted")

print("still in range")


print("After range end"  )
```

## Selections that change parentheses

Selecting just the last two comparisons is enough to wrap the whole `return` value. The edit
has to include both parentheses, even though the first comparison is outside the selection.

```py
def needs_parentheses( ) -> bool:
    return item.sizing_mode is None and <RANGE_START>item.width_policy == "auto" and item.height_policy == "automatic"<RANGE_END>
```

```py {data-mdtest="snapshot"}
def needs_parentheses( ) -> bool:
    return (
        item.sizing_mode is None
        and item.width_policy == "auto"
        and item.height_policy == "automatic"
    )
```

When the two comparisons fit on one line, we can remove the surrounding parentheses even though
both fall outside the selection.

```py
def no_longer_needs_parentheses( ) -> bool:
    return (
        <RANGE_START>item.width_policy == "auto"
        and item.height_policy == "automatic"<RANGE_END>
    )
```

```py {data-mdtest="snapshot"}
def no_longer_needs_parentheses( ) -> bool:
    return item.width_policy == "auto" and item.height_policy == "automatic"
```

The selection starts immediately after a long expression. Formatting that expression would add
parentheses, but neither parenthesis belongs in the edit to `print`.

```py
def format_range_after_inserted_parens   ():
    a and item.sizing_mode is None and item.width_policy == "auto" and item.height_policy == "automatic"<RANGE_START>
    print("Format this" ) <RANGE_END>
```

```py {data-mdtest="snapshot"}
def format_range_after_inserted_parens   ():
    a and item.sizing_mode is None and item.width_policy == "auto" and item.height_policy == "automatic"
    print("Format this")
```

## Selecting blank lines

We can fix the spacing between the functions without touching either definition. Both keep the
extra space after `def`.

```py
def  test():
    pass  <RANGE_START>

<RANGE_END>

def  test_formatted(): pass
```

```py {data-mdtest="snapshot"}
def  test():
    pass


def  test_formatted(): pass
```
