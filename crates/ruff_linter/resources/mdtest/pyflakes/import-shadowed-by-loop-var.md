# `import-shadowed-by-loop-var` (`F402`)

```toml
target-version = "py315"
lint.select = ["F402"]
```

## Imported names and loop targets

A loop target that shadows an imported name is reported, including imports with aliases and
imports used from a nested function. The diagnostic identifies the original import line.

```py
import os
import os.path as path


for os in range(3):  # snapshot: import-shadowed-by-loop-var
    pass

for path in range(3):  # snapshot: import-shadowed-by-loop-var
    pass

from os import sep


def f(xs, c):
    if c:
        for sep in xs:  # snapshot: import-shadowed-by-loop-var
            pass
```

```snapshot
error[F402]: Import `os` from line 1 shadowed by loop variable
 --> src/mdtest_snippet.py:5:5
  |
5 | for os in range(3):  # snapshot: import-shadowed-by-loop-var
  |     ^^


error[F402]: Import `path` from line 2 shadowed by loop variable
 --> src/mdtest_snippet.py:8:5
  |
8 | for path in range(3):  # snapshot: import-shadowed-by-loop-var
  |     ^^^^


error[F402]: Import `sep` from line 11 shadowed by loop variable
  --> src/mdtest_snippet.py:16:13
   |
16 |         for sep in xs:  # snapshot: import-shadowed-by-loop-var
   |             ^^^
```

## Unused import

```toml
target-version = "py315"
lint.select = ["F"]
```

A loop target is reported even if the imported name has not been used.

```py
import fu

# error: [import-shadowed-by-loop-var] "Import `fu` from line 1 shadowed by loop variable"
for fu in range(2):
    pass
```

## Previously used import

```toml
target-version = "py315"
lint.select = ["F"]
```

Using the import before the loop does not make the later shadowing acceptable.

```py
import fu

fu.bar()
for fu in ():  # error: [import-shadowed-by-loop-var] "Import `fu` from line 1 shadowed by loop variable"
    pass
```

## Nested tuple target

```toml
target-version = "py315"
lint.select = ["F"]
```

A name nested inside tuple unpacking is still a loop target.

```py
import fu

fu.bar()
```

<!-- fmt:off -->

```py
for (x, y, z, (a, b, c, (fu,))) in ():  # snapshot: import-shadowed-by-loop-var
    pass
```

```snapshot
error[F402]: Import `fu` from line 1 shadowed by loop variable
 --> src/mdtest_snippet.py:4:26
  |
4 | for (x, y, z, (a, b, c, (fu,))) in ():  # snapshot: import-shadowed-by-loop-var
  |                          ^^
```

<!-- fmt:on -->

## Nested list target

```toml
target-version = "py315"
lint.select = ["F"]
```

The same check follows nested targets in list unpacking.

```py
import fu

fu.bar()
for [x, y, z, (a, b, c, (fu,))] in ():  # snapshot: import-shadowed-by-loop-var
    pass
```

```snapshot
error[F402]: Import `fu` from line 1 shadowed by loop variable
 --> src/mdtest_snippet.py:4:26
  |
4 | for [x, y, z, (a, b, c, (fu,))] in ():  # snapshot: import-shadowed-by-loop-var
  |                          ^^
```

## Loop in a branch

```toml
target-version = "py315"
lint.select = ["F"]
```

A loop inside a conditional can shadow an import from the enclosing scope.

```py
import fu

fu.bar()
if fu.baz:
    for fu in ():  # error: [import-shadowed-by-loop-var] "Import `fu` from line 1 shadowed by loop variable"
        pass
```

## Loop in a function branch

```toml
target-version = "py315"
lint.select = ["F"]
```

The check also follows a loop inside a function and a conditional.

```py
import fu

fu.bar()


def f(xs, c):
    if c:
        for fu in xs:  # error: [import-shadowed-by-loop-var] "Import `fu` from line 1 shadowed by loop variable"
            pass
```

## Import and loop in nested branches

```toml
target-version = "py315"
lint.select = ["F"]
```

An import from an enclosing branch is still visible to a nested loop.

```py
import os

if os.name:
    import fu

    fu.bar()
    if fu.baz:
        for fu in ():  # error: [import-shadowed-by-loop-var] "Import `fu` from line 4 shadowed by loop variable"
            pass
```

## Loop after a conditional import

```toml
target-version = "py315"
lint.select = ["F"]
```

A loop outside the conditional can shadow a name imported inside it.

```py
import os

if os.name:
    import fu

    fu.bar()
for fu in ():  # error: [import-shadowed-by-loop-var] "Import `fu` from line 4 shadowed by loop variable"
    pass
```

## Separate branches

```toml
target-version = "py315"
lint.select = ["F"]
```

A loop in the other branch of the conditional does not shadow the import.

```py
import os

if os.name:
    import fu

    fu.bar()
else:
    for fu in ():
        pass
```

## Imports shadowed across notebook cells

Loop variables in later cells can shadow imports from an earlier cell. The diagnostic identifies
the original import by its cell and line, including when the import has an alias.

`F402.ipynb`:

```ipynb
{
 "cells": [
  {
   "cell_type": "code",
   "execution_count": null,
   "id": "33faf7ad-a3fd-4ac4-a0c3-52e507ed49df",
   "metadata": {},
   "outputs": [],
   "source": [
    "import os\n",
    "import os.path as path"
   ]
  },
  {
   "cell_type": "code",
   "execution_count": null,
   "id": "481fb4bf-c1b9-47da-927f-3cfdfe4b49ec",
   "metadata": {},
   "outputs": [],
   "source": [
    "for os in range(3):  # snapshot: import-shadowed-by-loop-var\n",
    "    pass"
   ]
  },
  {
   "cell_type": "code",
   "execution_count": null,
   "outputs": [],
   "source": [
    "for path in range(3):  # snapshot: import-shadowed-by-loop-var\n",
    "    pass"
   ],
   "metadata": {
    "collapsed": false
   },
   "id": "2f0c65a5-0a0e-4080-afce-5a8ed0d706df"
  }
 ],
 "metadata": {
  "kernelspec": {
   "display_name": "Python (ruff-playground)",
   "language": "python",
   "name": "ruff-playground"
  },
  "language_info": {
   "codemirror_mode": {
    "name": "ipython",
    "version": 3
   },
   "file_extension": ".py",
   "mimetype": "text/x-python",
   "name": "python",
   "nbconvert_exporter": "python",
   "pygments_lexer": "ipython3",
   "version": "3.11.3"
  }
 },
 "nbformat": 4,
 "nbformat_minor": 5
}
```

```snapshot
error[F402]: Import `os` from cell 1, line 1 shadowed by loop variable
 --> src/F402.ipynb:cell 2:1:5
  |
1 | for os in range(3):  # snapshot: import-shadowed-by-loop-var
  |     ^^


error[F402]: Import `path` from cell 1, line 2 shadowed by loop variable
 --> src/F402.ipynb:cell 3:1:5
  |
1 | for path in range(3):  # snapshot: import-shadowed-by-loop-var
  |     ^^^^
```
