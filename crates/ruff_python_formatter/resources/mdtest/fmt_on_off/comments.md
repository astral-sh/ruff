# Comments in suppressed regions

## Comments at the boundaries of a suppressed region

We preserve the indentation of comments between the two directives.

```py
pass

# fmt: off
  # A comment that falls into the verbatim range
a +   b # a trailing comment

# in between comments

# function comment
def test():
    pass

  # under indent

    def nested():
        ...

        # trailing comment that falls into the verbatim range
      # trailing outer comment
  # fmt: on

a +   b
```

```snapshot
pass

# fmt: off
  # A comment that falls into the verbatim range
a +   b # a trailing comment

# in between comments

# function comment
def test():
    pass

  # under indent

    def nested():
        ...

        # trailing comment that falls into the verbatim range
      # trailing outer comment
  # fmt: on

a + b
```

```py
def test():
    pass
    # fmt: off
    # a trailing comment

```

```snapshot
def test():
    pass
    # fmt: off
    # a trailing comment
```

## Directives among trailing comments

The indentation of the comments makes it visible where formatting resumes.

```py
a = 10
# fmt: off

# more format

def test(): ...


# fmt: on
```

The last directive before the function is `# fmt: on`, so we format the definition.

```py
b =   20
#   formatted 1
# fmt: off
    # not formatted
# fmt: on
    # formatted comment
# fmt: off
    # not formatted 2
# fmt: on

    # formatted
def test2  ():
    ...
```

```snapshot
b = 20
#   formatted 1
# fmt: off
    # not formatted
# fmt: on
# formatted comment
# fmt: off
    # not formatted 2
# fmt: on


# formatted
def test2(): ...
```

Here the last directive before the function is `# fmt: off`. We leave the definition alone.

```py
a =   10

    # formatted 1
# fmt: off
    # not formatted
# fmt: on
    # formatted
# fmt: off

    # not formatted
def test3  ():
    ...

# fmt: on
```

```snapshot
a = 10

# formatted 1
# fmt: off
    # not formatted
# fmt: on
# formatted
# fmt: off

    # not formatted
def test3  ():
    ...

# fmt: on
```
