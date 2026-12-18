# Range formatting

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

```snapshot
def test ():
    if True:
        print("format")
    elif False:
        print("and this")
        print("not this"   )

    print("nor this" )
```
