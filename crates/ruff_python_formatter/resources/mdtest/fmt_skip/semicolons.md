# Skipping statements separated by semicolons

## Several statements on one line

A skip comment at the end of a line can cover more than one statement. The surrounding
assignments show where formatting resumes.

### Statements on the same logical line

```py
class Simple:
    x=1
    x=2 # fmt: skip
    x=3

class Semicolon:
    x=1
    x=2;x=3 # fmt: skip
    x=4
```

```snapshot
class Simple:
    x = 1
    x=2  # fmt: skip
    x = 3


class Semicolon:
    x = 1
    x=2;x=3  # fmt: skip
    x = 4
```

```py
class TrailingSemicolon:
    x=1
    x=2;x=3    ; # fmt: skip
    x=4

class SemicolonNewLogicalLine:
    x=1;
    x=2;x=3 # fmt: skip
    x=4
```

```snapshot
class TrailingSemicolon:
    x = 1
    x=2;x=3    ;  # fmt: skip
    x = 4


class SemicolonNewLogicalLine:
    x = 1
    x=2;x=3  # fmt: skip
    x = 4
```

```py
class ManySemicolonOneLine:
    x=1
    x=2;x=3;x=4 # fmt: skip
    x=5
```

```snapshot
class ManySemicolonOneLine:
    x = 1
    x=2;x=3;x=4  # fmt: skip
    x = 5
```

### Compound statements

```py
class CompoundInSuite:
    x=1
    def foo(): y=1 # fmt: skip
    x=2

class CompoundInSuiteNewline:
    x=1
    def foo():
        y=1 # fmt: skip
    x=2
```

```snapshot
class CompoundInSuite:
    x = 1

    def foo(): y=1  # fmt: skip

    x = 2


class CompoundInSuiteNewline:
    x = 1

    def foo():
        y=1  # fmt: skip

    x = 2
```

### Multiline expressions

```py
class MultiLineSkip:
    x=1
    x = [
        '1',
        '2',
    ] # fmt: skip

class MultiLineSemicolon:
    x=1
    x = [
        '1',
        '2',
    ]; x=2 # fmt: skip
```

```snapshot
class MultiLineSkip:
    x = 1
    x = [
        '1',
        '2',
    ]  # fmt: skip


class MultiLineSemicolon:
    x = 1
    x = [
        '1',
        '2',
    ]; x=2  # fmt: skip
```

### Explicit line continuations

A backslash can put a semicolon on a different physical line from the statement it terminates.

```py
class LineContinuationSemicolonAfter:
    x=1
    x = ['a']\
    ; y=1 # fmt: skip

class LineContinuationSemicolonBefore:
    x=1
    x = ['a']; \
    y=1 # fmt: skip
```

```snapshot
class LineContinuationSemicolonAfter:
    x = 1
    x = ['a']\
    ; y=1  # fmt: skip


class LineContinuationSemicolonBefore:
    x = 1
    x = ['a']; \
    y=1  # fmt: skip
```

An empty line or a comment after the backslash ends the logical line.

```py
class LineContinuationSemicolonAndNewline:
    x=1
    x = ['a']; \

    y=1 # fmt: skip

class LineContinuationSemicolonAndNewlineAndComment:
    x=1
    x = ['a']; \
    # 1
    y=1 # fmt: skip
```

```snapshot
class LineContinuationSemicolonAndNewline:
    x = 1
    x = ["a"]
    y=1  # fmt: skip


class LineContinuationSemicolonAndNewlineAndComment:
    x = 1
    x = ["a"]
    # 1
    y=1  # fmt: skip
```

```py
class RepeatedLineContinuation:
    x=1
    x = ['a']; \
    \
    \
    y=1 # fmt: skip
```

```snapshot
class RepeatedLineContinuation:
    x = 1
    x = ['a']; \
    \
    \
    y=1  # fmt: skip
```

```py
class MultiLineSemicolonComments:
    x=1
          # 1
    x = [     # 2
        '1',    # 3
        '2',
            # 4
    ]; x=2    # 5   # fmt: skip    # 6
```

```snapshot
class MultiLineSemicolonComments:
    x = 1
    # 1
    x = [     # 2
        '1',    # 3
        '2',
            # 4
    ]; x=2  # 5   # fmt: skip    # 6
```

### Docstrings

```py
class DocstringSkipped:
    '''This is a docstring''' # fmt: skip
    x=1

class MultilineDocstringSkipped:
    '''This is a docstring
    ''' # fmt: skip
    x=1
```

```snapshot
class DocstringSkipped:
    '''This is a docstring'''  # fmt: skip

    x = 1


class MultilineDocstringSkipped:
    '''This is a docstring
    '''  # fmt: skip

    x = 1
```

### Leading blank lines and comments

```py
class FirstStatementNewlines:




    x=1 # fmt: skip
```

```snapshot
class FirstStatementNewlines:
    x=1  # fmt: skip
```

```py
class ChainingSemicolons:
    x=[
        '1',
        '2',
        '3',
    ];x=1;x=[
        '1',
        '2',
        '3'
    ];x=1;x=1 # fmt: skip
```

```snapshot
class ChainingSemicolons:
    x=[
        '1',
        '2',
        '3',
    ];x=1;x=[
        '1',
        '2',
        '3'
    ];x=1;x=1  # fmt: skip
```

```py
class LotsOfComments:
    # 1
    x=[ # 2
        '1', # 3
        '2',
        '3'
    ]    ;x=2;x=3 # 4 # fmt: skip # 5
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

### Several statements in a one-line body

```py
class MixingCompound:
    def foo(): bar(); import zoo # fmt: skip
```

```snapshot
class MixingCompound:
    def foo(): bar(); import zoo  # fmt: skip
```

### Combining `noqa` and `fmt: skip`

Regression tests for [#17331](https://github.com/astral-sh/ruff/issues/17331) and
[#11430](https://github.com/astral-sh/ruff/issues/11430).

```py
def main() -> None:
    import ipdb; ipdb.set_trace()  # noqa: E402,E702,I001 # fmt: skip

print(); print() # noqa # fmt: skip
```

```snapshot
def main() -> None:
    import ipdb; ipdb.set_trace()  # noqa: E402,E702,I001 # fmt: skip


print(); print()  # noqa # fmt: skip
```

## Semicolons at module scope

The numbered comments make it easier to see which statements and comments stay together.

```py
    # 0
'''Module docstring
multiple lines'''      # 1 # fmt: skip # 2

import a;import b; from c import (
        x,y,z
    ); import f # fmt: skip

x=1;x=2;x=3;x=4 # fmt: skip

   # 1
x=[     # 2
    '1',       # 3
    '2',
    '3'
];x=1;x=1 # 4 # fmt: skip # 5
   # 6

def foo(): x=[
    '1',
    '2',
];x=1 # fmt: skip
```

```snapshot
# 0
'''Module docstring
multiple lines'''  # 1 # fmt: skip # 2

import a;import b; from c import (
        x,y,z
    ); import f  # fmt: skip

x=1;x=2;x=3;x=4  # fmt: skip

# 1
x=[     # 2
    '1',       # 3
    '2',
    '3'
];x=1;x=1  # 4 # fmt: skip # 5
# 6


def foo():
    x=[
    '1',
    '2',
];x=1  # fmt: skip
```

## A trailing semicolon

We keep the semicolon and the whitespace before it on a skipped line.

```py
x = 1;  # fmt: skip

x = 1   ; # fmt: skip

x = 1 \
    ;   # fmt: skip

x = 1 # ; # fmt: skip

_;  #unrelated semicolon
```

```snapshot
x = 1;  # fmt: skip

x = 1   ;  # fmt: skip

x = 1 \
    ;  # fmt: skip

x = 1  # ; # fmt: skip

_  # unrelated semicolon
```
