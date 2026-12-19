# Comments at module scope

## A final comment after a blank line

There’s no following statement for the comment to introduce.

```py
__all__ = ["X", "XK", "Xatom", "Xcursorfont", "Xutil", "display", "error", "rdb"]

# Shared types throughout the stub
```

## A final comment without a blank line

```py
__all__ = ["X", "XK", "Xatom", "Xcursorfont", "Xutil", "display", "error", "rdb"]
# Shared types throughout the stub
```

## Blank lines around comments

The position of a comment relative to the statements around it determines where we insert
blank lines.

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

```snapshot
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

```py
while a == 10:
    print(a)

    # trailing comment with one line before

# one line before this leading comment

d = 40
```

```py
while b == 20:
    print(b)
    # no empty line before

e = 50  # one empty line before
```
