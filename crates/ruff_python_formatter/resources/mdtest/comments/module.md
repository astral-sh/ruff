# Comments at module scope

## A final comment after a blank line

There’s no following statement for the comment to introduce.

```py
__all__ = ["X", "XK", "Xatom", "Xcursorfont", "Xutil", "display", "error", "rdb"]

# Shared types throughout the stub
```

## A final comment without a blank line

If the last comment immediately follows the assignment, we leave it there.

```py
__all__ = ["X", "XK", "Xatom", "Xcursorfont", "Xutil", "display", "error", "rdb"]
# Shared types throughout the stub
```

## Blank lines around comments

We drop the blank line at the start of the file and keep the blank lines on either side of
the comment between `a = 10` and `b = 20`.

The comment just above `class Test` stays with the class. The two blank lines separating
`b = 20` from the class go before that comment. Counting only the lines immediately before
`class Test` would miss that space ([#4895](https://github.com/astral-sh/ruff/pull/4895)).
After the class we leave two blank lines above the next module-level comment and one below it.

```py

# Removes the line above

a = 10  # Keeps the line above

# Separated by one line from `a` and `b`

b = 20
# Adds two lines after `b`
class Test:
    def a(self):
        pass
        # trailing comment

# two lines before, one line after

c = 30
```

```py {data-mdtest="snapshot"}
# Removes the line above

a = 10  # Keeps the line above

# Separated by one line from `a` and `b`

b = 20


# Adds two lines after `b`
class Test:
    def a(self):
        pass
        # trailing comment


# two lines before, one line after

c = 30
```

The indented comment is still inside the loop. The next comment is at module scope. We preserve
the blank line between the two comments and the one before `d = 40`.

```py
while a == 10:
    print(a)

    # trailing comment with one line before

# one line before this leading comment

d = 40
```

Here there's no blank line between `print(b)` and the trailing comment. Counting from `print(b)`
would miss the blank line after the loop, so we look at the space before `e = 50`.

```py
while b == 20:
    print(b)
    # no empty line before

e = 50  # one empty line before
```
