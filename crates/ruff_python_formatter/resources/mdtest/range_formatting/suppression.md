# Range formatting with suppression comments

## Selections across `fmt: off`

Both selections start in a suppressed region. Only the second extends past `# fmt: on`.

```py
class MyClass:

    # Range that falls entirely in a suppressed range
    # fmt: off<RANGE_START>
    def method(  self  ):
        print   ( "str" )
    <RANGE_END># fmt: on

    # This method is outside both selections.
    def not_in_formatting_range ( self): ...


    # Range that starts in a suppressed range and ends in a formatting range
    # fmt: off<RANGE_START>
    def other(  self):
        print   ( "str" )

    # fmt: on

    def formatted  ( self):
        pass
    <RANGE_END>
    def outside_formatting_range (self): pass

```

```py {data-mdtest="snapshot"}
class MyClass:

    # Range that falls entirely in a suppressed range
    # fmt: off
    def method(  self  ):
        print   ( "str" )
    # fmt: on

    # This method is outside both selections.
    def not_in_formatting_range ( self): ...


    # Range that starts in a suppressed range and ends in a formatting range
    # fmt: off
    def other(  self):
        print   ( "str" )

    # fmt: on

    def formatted(self):
        pass

    def outside_formatting_range (self): pass

```

## Selecting skipped statements

A skipped statement stays as written even when we select the statements around it.

### Selecting the whole statement

The selection includes the space before the directive. We can adjust the gap to two spaces while
leaving `x=2` unchanged.

```py
class Simple:
    # Range comprises skip range
    x=1
    <RANGE_START>x=2 <RANGE_END># fmt: skip
    x=3
```

```py {data-mdtest="snapshot"}
class Simple:
    # Range comprises skip range
    x=1
    x=2  # fmt: skip
    x=3
```

### Statements separated by semicolons

Selecting only `x=3` leaves the entire skipped line untouched, including the single space before
the directive.

```py
class Semicolon:
    # Range is part of skip range
    x=1
    x=2;<RANGE_START>x=3<RANGE_END> # fmt: skip
    x=4
```

```py {data-mdtest="snapshot"}
class Semicolon:
    # Range is part of skip range
    x=1
    x=2;x=3 # fmt: skip
    x=4
```

Selecting just the first or middle statement doesn't bypass `# fmt: skip` at the end of the
line.

```py
class FormatFirst:
    x=1
    <RANGE_START>x=2<RANGE_END>;x=3 # fmt: skip
    x=4

class FormatMiddle:
    x=1
    x=2;<RANGE_START>x=3<RANGE_END>;x=4 # fmt: skip
    x=5
```

```py {data-mdtest="snapshot"}
class FormatFirst:
    x=1
    x=2;x=3 # fmt: skip
    x=4

class FormatMiddle:
    x=1
    x=2;x=3;x=4 # fmt: skip
    x=5
```

A selection that ends inside the skipped line can still include a preceding statement. We format
that statement and drop its semicolon.

```py
class SemicolonNewLogicalLine:
    # Range overlaps on right side
    <RANGE_START>x=1;
    x=2<RANGE_END>;x=3 # fmt: skip
    x=4
```

```py {data-mdtest="snapshot"}
class SemicolonNewLogicalLine:
    # Range overlaps on right side
    x = 1
    x=2;x=3 # fmt: skip
    x=4
```

When the selection starts inside the skipped line, we leave `x=3` alone but add a second space
before `# fmt: skip`. We still format `x = 4` on the next line.

```py
class SemicolonNewLogicalLine:
    # Range overlaps on left side
    x=1;
    x=2;<RANGE_START>x=3 # fmt: skip
    x=4<RANGE_END>

class ManySemicolonOneLine:
    x=1
    x=2;x=3;x=4 # fmt: skip
    x=5
```

```py {data-mdtest="snapshot"}
class SemicolonNewLogicalLine:
    # Range overlaps on left side
    x=1;
    x=2;x=3  # fmt: skip
    x = 4

class ManySemicolonOneLine:
    x=1
    x=2;x=3;x=4 # fmt: skip
    x=5
```

### A skip comment inside a compound statement

We keep the selected method on one line but add a blank line before the following assignment.
The second class lies outside the selection.

```py
class CompoundInSuite:
    x=1
    <RANGE_START>def foo(): y=1 <RANGE_END># fmt: skip
    x=2

class CompoundInSuiteNewline:
    x=1
    def foo():
        y=1 # fmt: skip
    x=2
```

```py {data-mdtest="snapshot"}
class CompoundInSuite:
    x=1
    def foo(): y=1  # fmt: skip

    x=2

class CompoundInSuiteNewline:
    x=1
    def foo():
        y=1 # fmt: skip
    x=2
```

### Selections across lines

The range ends before the closing bracket. The directive after that bracket still protects both
selected strings, so they keep their single quotes.

```py
class MultiLineSkip:
    # Range inside statement
    x=1
    x = <RANGE_START>[
        '1',
        '2',<RANGE_END>
    ] # fmt: skip
```

```py {data-mdtest="snapshot"}
class MultiLineSkip:
    # Range inside statement
    x=1
    x = [
        '1',
        '2',
    ] # fmt: skip
```

The directive lies just beyond the end of the selection. It still protects the list and both
assignments after the semicolon. We can adjust the spacing before `# 4`.

```py
class LotsOfComments:
    # 1
    x=[ # 2
        '1', # 3<RANGE_START>
        '2',
        '3'
    ]    ;x=2;x=3 # 4<RANGE_END> # fmt: skip # 5
    # 6

```

```py {data-mdtest="snapshot"}
class LotsOfComments:
    # 1
    x=[ # 2
        '1', # 3
        '2',
        '3'
    ]    ;x=2;x=3  # 4 # fmt: skip # 5
    # 6

```
