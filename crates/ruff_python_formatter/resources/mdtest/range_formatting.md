# Range formatting

## Selection ending inside an `elif` clause

The selection ends after the first call in the `elif` suite. Ruff formats the two selected
calls and leaves the function header and the two calls outside the selection untouched.

```py
def test ():
    <RANGE_START>if True:
        print(  "format")
    elif False:
        print (   "and this")<RANGE_END>
        print("not this"   )

    print("nor this" )
```

```py {data-mdtest="snapshot"}
def test ():
    if True:
        print("format")
    elif False:
        print("and this")
        print("not this"   )

    print("nor this" )
```

## Two selections in one statement

Both selections expand to the same assignment. We apply the edit once and leave the
next statement untouched.

```py
x = [<RANGE_START>1+2<RANGE_END>, <RANGE_START>3+4<RANGE_END>]
y=5
```

```py {data-mdtest="snapshot"}
x = [1 + 2, 3 + 4]
y=5
```

## Selecting an ellipsis in a stub

If we select only the ellipsis, it stays on its own line.

```pyi
class Test:
    <RANGE_START>...<RANGE_END>
```

```py {data-mdtest="snapshot"}
class Test:
    ...
```

Here the first selection leaves the surrounding comments in place. The second includes
the indentation, so we can move the ellipsis onto the class header. The two blank lines
between the classes are outside both selections.

```pyi
class Test4:
    # leading comment
    <RANGE_START>...<RANGE_END>
    # trailing comment


class Test4:
<RANGE_START>    ...<RANGE_END>
```

```py {data-mdtest="snapshot"}
class Test4:
    # leading comment
    ...
    # trailing comment


class Test4: ...
```

## Single-line class definitions in stubs

When the body is already on the header line, we expand `pass` onto the next line and
leave an ellipsis on the header line.

```pyi
class Test2: <RANGE_START>pass<RANGE_END>

class Test3:    <RANGE_START>...<RANGE_END>
```

```py {data-mdtest="snapshot"}
class Test2:
    pass

class Test3: ...
```
