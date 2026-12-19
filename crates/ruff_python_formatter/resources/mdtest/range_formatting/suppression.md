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

```snapshot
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

```py
class Simple:
    # Range comprises skip range
    x=1
    <RANGE_START>x=2 <RANGE_END># fmt: skip
    x=3
```

```snapshot
class Simple:
    # Range comprises skip range
    x=1
    x=2  # fmt: skip
    x=3
```

### Statements separated by semicolons

```py
class Semicolon:
    # Range is part of skip range
    x=1
    x=2;<RANGE_START>x=3<RANGE_END> # fmt: skip
    x=4
```

```snapshot
class Semicolon:
    # Range is part of skip range
    x=1
    x=2;x=3 # fmt: skip
    x=4
```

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

```snapshot
class FormatFirst:
    x=1
    x=2;x=3 # fmt: skip
    x=4

class FormatMiddle:
    x=1
    x=2;x=3;x=4 # fmt: skip
    x=5
```

```py
class SemicolonNewLogicalLine:
    # Range overlaps on right side
    <RANGE_START>x=1;
    x=2<RANGE_END>;x=3 # fmt: skip
    x=4
```

```snapshot
class SemicolonNewLogicalLine:
    # Range overlaps on right side
    x = 1
    x=2;x=3 # fmt: skip
    x=4
```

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

```snapshot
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

```snapshot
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

```py
class MultiLineSkip:
    # Range inside statement
    x=1
    x = <RANGE_START>[
        '1',
        '2',<RANGE_END>
    ] # fmt: skip
```

```snapshot
class MultiLineSkip:
    # Range inside statement
    x=1
    x = [
        '1',
        '2',
    ] # fmt: skip
```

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

```snapshot
class LotsOfComments:
    # 1
    x=[ # 2
        '1', # 3
        '2',
        '3'
    ]    ;x=2;x=3  # 4 # fmt: skip # 5
    # 6

```
