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

```snapshot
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

```snapshot
if True: ...  # comment
elif True: ...  # comment
else: ...  # comment
```

## `for` and `while` loops

The same rules apply to the loop body and the optional `else` clause.

```pyi
for i in []:
    ...
else:
    ...
```

```snapshot
for i in []: ...
else: ...
```

```pyi
while True:
    ...
else:
    ...
```

```snapshot
while True: ...
else: ...
```

With a leading comment, the body stays on separate lines.

```pyi
for i in []:
    # comment
    ...
else:
    # comment
    ...
```

```pyi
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
```

```snapshot
for i in []: ...  # comment
else: ...  # comment
```

```pyi
while True:
    ... # comment
else:
    ... # comment
```

```snapshot
while True: ...  # comment
else: ...  # comment
```

## `with` statements

```pyi
with True:
    ...
```

```snapshot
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

```snapshot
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

```snapshot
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

```snapshot
try: ...
except: ...
finally: ...
```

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

```pyi
try:
    ...  # comment
except:
    ...  # comment
finally:
    ...  # comment
```

```snapshot
try: ...  # comment
except: ...  # comment
finally: ...  # comment
```
