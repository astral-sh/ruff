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

```py {data-mdtest="snapshot"}
class Simple:
    x = 1
    x=2  # fmt: skip
    x = 3


class Semicolon:
    x = 1
    x=2;x=3  # fmt: skip
    x = 4
```

We keep the trailing semicolon and the spaces before it on the skipped line. In the second class
the semicolon ends the previous logical line, so we remove it.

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

```py {data-mdtest="snapshot"}
class TrailingSemicolon:
    x = 1
    x=2;x=3    ;  # fmt: skip
    x = 4


class SemicolonNewLogicalLine:
    x = 1
    x=2;x=3  # fmt: skip
    x = 4
```

The directive on the third assignment also covers the first two assignments on that line. The
assignments on the surrounding lines are formatted normally.

```py
class ManySemicolonOneLine:
    x=1
    x=2;x=3;x=4 # fmt: skip
    x=5
```

```py {data-mdtest="snapshot"}
class ManySemicolonOneLine:
    x = 1
    x=2;x=3;x=4  # fmt: skip
    x = 5
```

### Compound statements

When the method and its body share a line, the directive preserves that whole line. With a
separate body it covers only `y=1`. In both cases we add blank lines around the method.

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

```py {data-mdtest="snapshot"}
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

The single quotes inside the list show that the whole assignment is skipped, even when the
directive follows a second assignment after a semicolon.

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

```py {data-mdtest="snapshot"}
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

```py {data-mdtest="snapshot"}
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

```py {data-mdtest="snapshot"}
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

Several consecutive backslashes can continue the same logical line. The directive after `y=1`
still covers the assignment before the semicolon.

```py
class RepeatedLineContinuation:
    x=1
    x = ['a']; \
    \
    \
    y=1 # fmt: skip
```

```py {data-mdtest="snapshot"}
class RepeatedLineContinuation:
    x = 1
    x = ['a']; \
    \
    \
    y=1  # fmt: skip
```

We reindent `# 1` with the assignment but preserve the indentation of `# 4` inside the list. The
directive after `x=2` applies to both assignments.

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

```py {data-mdtest="snapshot"}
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

The skipped docstring keeps its triple single quotes and any internal line breaks. We still
separate the next assignment from it with a blank line.

```py
class DocstringSkipped:
    '''This is a docstring''' # fmt: skip
    x=1

class MultilineDocstringSkipped:
    '''This is a docstring
    ''' # fmt: skip
    x=1
```

```py {data-mdtest="snapshot"}
class DocstringSkipped:
    '''This is a docstring'''  # fmt: skip

    x = 1


class MultilineDocstringSkipped:
    '''This is a docstring
    '''  # fmt: skip

    x = 1
```

### Leading blank lines and comments

The blank lines before the first assignment fall outside the skipped statement. We remove those
lines but keep `x=1` together.

```py
class FirstStatementNewlines:




    x=1 # fmt: skip
```

```py {data-mdtest="snapshot"}
class FirstStatementNewlines:
    x=1  # fmt: skip
```

The two lists span multiple lines, but semicolons connect all five assignments. The final
directive covers both lists.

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

```py {data-mdtest="snapshot"}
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

The spaces before the first semicolon belong to the skipped statement. The space before `# 4` is
outside it, so we add a second one.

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

### Several statements in a one-line body

The directive after the import covers the preceding call and the method header too. All three
stay on one line.

```py
class MixingCompound:
    def foo(): bar(); import zoo # fmt: skip
```

```py {data-mdtest="snapshot"}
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

```py {data-mdtest="snapshot"}
def main() -> None:
    import ipdb; ipdb.set_trace()  # noqa: E402,E702,I001 # fmt: skip


print(); print()  # noqa # fmt: skip
```

## Semicolons at module scope

The skip directive after `# 4` applies all the way back to `x=[`. We keep the spacing before
`# 2` and `# 3` inside the list. The separate comments `# 1` and `# 6` move back to column
zero.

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

```py {data-mdtest="snapshot"}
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

```py {data-mdtest="snapshot"}
x = 1;  # fmt: skip

x = 1   ;  # fmt: skip

x = 1 \
    ;  # fmt: skip

x = 1  # ; # fmt: skip

_  # unrelated semicolon
```
