# Ellipsis bodies in stubs

## `if` statements

In a stub file, we put a lone ellipsis on the same line as the clause header. This applies
to each clause of an `if` statement.

```pyi
if True:
    ...
elif True:
    ...
else:
    ...
```

```py {data-mdtest="snapshot"}
if True: ...
elif True: ...
else: ...
```

We preserve blank lines between `if` statements, even after an end-of-line comment.

```pyi
if first: ...

if second: ...  # comment

if third: ...
```

A comment on its own line before the ellipsis keeps the body on a separate line.

```pyi
if True:
    # comment
    ...
elif True:
    # comment
    ...
else:
    # comment
    ...
```

An end-of-line comment moves with the ellipsis.

```pyi
if True:
    ... # comment
elif True:
    ... # comment
else:
    ... # comment
```

```py {data-mdtest="snapshot"}
if True: ...  # comment
elif True: ...  # comment
else: ...  # comment
```

## `for` and `while` loops

In both `for` and `while` loops, we move a lone `...` onto the header. The `else` clause can
collapse independently of the loop body.

```pyi
for i in []:
    ...
else:
    ...

while True:
    ...
else:
    ...
```

```py {data-mdtest="snapshot"}
for i in []: ...
else: ...

while True: ...
else: ...
```

A comment on its own line keeps the ellipsis below the header.

```pyi
for i in []:
    # comment
    ...
else:
    # comment
    ...

while True:
    # comment
    ...
else:
    # comment
    ...
```

An end-of-line comment moves to the header line along with the ellipsis.

```pyi
for i in []:
    ... # comment
else:
    ... # comment

while True:
    ... # comment
else:
    ... # comment
```

```py {data-mdtest="snapshot"}
for i in []: ...  # comment
else: ...  # comment

while True: ...  # comment
else: ...  # comment
```

## `with` statements

A `with` body consisting of just `...` also fits on the header line.

```pyi
with True:
    ...
```

```py {data-mdtest="snapshot"}
with True: ...
```

We keep the ellipsis on its own line if moving it to the header would leave a comment
as the only indented line in the body
([#8905](https://github.com/astral-sh/ruff/issues/8905)).

The first body ends with a comment. We preserve the blank line after it.

```pyi
with True:
    ...
    # comment

with True:
    # comment
    ...
```

A comment on the same line as the ellipsis moves with it.

```pyi
with True:
    ... # comment
```

```py {data-mdtest="snapshot"}
with True: ...  # comment
```

## `match` statements

We format each `case` independently. Only the second case has a comment on its own line.

```pyi
match x:
    case 1:
        ...
    case 2:
        # comment
        ...
    case 3:
        ... # comment
```

```py {data-mdtest="snapshot"}
match x:
    case 1: ...
    case 2:
        # comment
        ...
    case 3: ...  # comment
```

## `try` statements

Each of the `try`, `except`, and `finally` clauses can have a one-line body.

```pyi
try:
    ...
except:
    ...
finally:
    ...
```

```py {data-mdtest="snapshot"}
try: ...
except: ...
finally: ...
```

A comment before an ellipsis keeps that clause's body on a separate line.

```pyi
try:
    # comment
    ...
except:
    # comment
    ...
finally:
    # comment
    ...
```

A comment after the ellipsis can move up with it, even on the `except` and `finally` clauses.

```pyi
try:
    ...  # comment
except:
    ...  # comment
finally:
    ...  # comment
```

```py {data-mdtest="snapshot"}
try: ...  # comment
except: ...  # comment
finally: ...  # comment
```
