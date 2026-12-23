# Selecting part of a compound statement

## Clause headers

Selecting part of a header can reformat the rest of the header. The spacing inside the body
shows whether the selection also includes the first statement.

```py
def  test(<RANGE_START>a, b, c:    str<RANGE_END>, d):
    print ( "Don't format the body when only making changes to the clause header")


print( "Should not get formatted")
```

```py {data-mdtest="snapshot"}
def test(a, b, c: str, d):
    print ( "Don't format the body when only making changes to the clause header")


print( "Should not get formatted")
```

The selection ends before the closing parenthesis of the base list. We still bring the colon
back onto the class header and leave the spacing in `__init__` alone.

```py
class <RANGE_START>  Test(OtherClass<RANGE_END>)\
    : # comment

    # Should not get formatted
    def __init__( self):
        print("hello")

print( "don't format this")
```

```py {data-mdtest="snapshot"}
class Test(OtherClass): # comment

    # Should not get formatted
    def __init__( self):
        print("hello")

print( "don't format this")
```

Selecting through the colon fixes both the spacing around `c: str` and the extra space after
`def`. The first `print` is outside the edit.

```py
def  test2(<RANGE_START>a, b, c:    str, d):<RANGE_END>
    print ( "Don't format the body when only making changes to the clause header")


print( "Should not get formatted")
```

```py {data-mdtest="snapshot"}
def test2(a, b, c: str, d):
    print ( "Don't format the body when only making changes to the clause header")


print( "Should not get formatted")
```

A `# fmt: skip` after the colon still applies when the selection ends at the colon.

```py
def  test3(<RANGE_START>a, b, c:    str, d):<RANGE_END> # fmt: skip
    print ( "Don't format the body when only making changes to the clause header")
```

```py {data-mdtest="snapshot"}
def  test3(a, b, c:    str, d): # fmt: skip
    print ( "Don't format the body when only making changes to the clause header")
```

Extending the selection into the body includes the nested `if` statement.

```py
def  test4(<RANGE_START>   a):
    print("Format this"  )

    if True:
        print( "and this")<RANGE_END>

    print("Not this" )
```

```py {data-mdtest="snapshot"}
def test4(a):
    print("Format this")

    if True:
        print("and this")

    print("Not this" )
```

The end of the selection determines whether we adjust the spacing before the comment.

```py
<RANGE_START>if a   + b :              # trailing clause header comment<RANGE_END>
    print("Not formatted"  )


<RANGE_START>if b   + c :<RANGE_END>              # trailing clause header comment
    print("Not formatted"  )
```

```py {data-mdtest="snapshot"}
if a + b:  # trailing clause header comment
    print("Not formatted"  )


if b + c:              # trailing clause header comment
    print("Not formatted"  )
```

We need to find the `finally` clause even when the preceding statement ends with a semicolon
([#21065](https://github.com/astral-sh/ruff/issues/21065)).

```py
def test5():
    x    =     1
    <RANGE_START>try:
        a;
    finally:
        b
    <RANGE_END>
```

```py {data-mdtest="snapshot"}
def test5():
    x    =     1
    try:
        a
    finally:
        b
```

Selecting just the header of an `except*` clause must preserve the star. Removing it would
change how Python handles exception groups.

```py
try:
    work(  )
<RANGE_START>except*   ValueError:<RANGE_END>
    recover(  )
```

```py {data-mdtest="snapshot"}
try:
    work(  )
except* ValueError:
    recover(  )
```

## Decorators

A selection can include a decorator alone or extend into the decorated function's signature.

```py
def  test():

    print("before" )

    @<RANGE_START> decorator( aa)

    <RANGE_END>def  func ():
        print("Do not format this" )
```

```py {data-mdtest="snapshot"}
def  test():

    print("before" )

    @decorator(aa)
    def func():
        print("Do not format this" )
```

Selecting the decorator and signature through the colon lets us format both while preserving the
spaces inside `print` in the body.

```py
<RANGE_START>@ decorator(  a)
def  test(   a):<RANGE_END>
    print(  "body")

print("after" )
```

```py {data-mdtest="snapshot"}
@decorator(a)
def test(a):
    print(  "body")

print("after" )
```

Ending the selection after the decorator leaves the extra spaces in the function header alone.

```py
<RANGE_START>@ decorator(  a)<RANGE_END>
def  test(   a):
    print(  "body")

print("after" )

```

```py {data-mdtest="snapshot"}
@decorator(a)
def  test(   a):
    print(  "body")

print("after" )

```

## A body on the same line as the header

The selection starts in the parameter list and extends past the colon. We reformat the header
and move `print` onto its own line.

```py
def  test(<RANGE_START>a ): <RANGE_END>print("body" )
```

```py {data-mdtest="snapshot"}
def test(a):
    print("body")
```

Starting the selection at `print` still moves the body onto its own line, but leaves the extra
spaces in the header alone.

```py
def  test2(  a):    <RANGE_START>print("body"  )<RANGE_END>
```

```py {data-mdtest="snapshot"}
def  test2(  a):
    print("body")
```

The selection starts in the body and extends past the end of the function.

```py
def  test3(  a):    <RANGE_START>print("body"  )

print("more"   )<RANGE_END>
print("after"  )
```

```py {data-mdtest="snapshot"}
def  test3(  a):
    print("body")


print("more")
print("after"  )
```

The first call fits when we move it to its own line. The second call also needs to break
across lines.

```py
if aaaaaaaaaaaa + bbbbbbbbbbbbbb + cccccccccccccccccc + ddd:   <RANGE_START>print("aaaa long body, should wrap or be indented"  )<RANGE_END>

if aaaaaaaaaaaa + bbbbbbbbbbbbbb + cccccccccccccccccc + ddd: <RANGE_START>print("aaaa long body, should wrap or be indented", "more content to make it exceed the 88 chars limit")<RANGE_END>
```

```py {data-mdtest="snapshot"}
if aaaaaaaaaaaa + bbbbbbbbbbbbbb + cccccccccccccccccc + ddd:
    print("aaaa long body, should wrap or be indented")

if aaaaaaaaaaaa + bbbbbbbbbbbbbb + cccccccccccccccccc + ddd:
    print(
        "aaaa long body, should wrap or be indented",
        "more content to make it exceed the 88 chars limit",
    )
```
