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

```py {data-mdtest="snapshot"}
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

Even without a matching `# fmt: on`, we keep the comment after `pass` and remove the extra blank
line at the end of the file.

```py
def test():
    pass
    # fmt: off
    # a trailing comment

```

```py {data-mdtest="snapshot"}
def test():
    pass
    # fmt: off
    # a trailing comment
```

## Directives among trailing comments

The blank line before `b` makes `# fmt: on` a trailing comment on `test`. We keep that blank
line and resume formatting with the assignment.

```py
a = 10
# fmt: off

# more format

def test(): ...


# fmt: on

b =   20
```

```py {data-mdtest="snapshot"}
a = 10
# fmt: off

# more format

def test(): ...


# fmt: on

b = 20
```

Each `# fmt: on` brings the next comment back to column zero. The last one also turns
formatting back on for the function definition.

```py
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
def test2  ():
    ...
```

```py {data-mdtest="snapshot"}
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

```py {data-mdtest="snapshot"}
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
