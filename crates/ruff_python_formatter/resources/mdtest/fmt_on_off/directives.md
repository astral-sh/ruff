# Formatting directives

## A file containing only comments

There’s no statement for the directives to attach to.

```py
# fmt: off

    # this does not work because there are no statements

# fmt: on
```

```py {data-mdtest="snapshot"}
# fmt: off

# this does not work because there are no statements

# fmt: on
```

## A form feed in a suppressed region

The apparently empty line contains a form feed.

```py
# fmt: off
# DB layer  (form feed at the start of the next line)

# fmt: on

def test():
    pass
```

```py {data-mdtest="snapshot"}
# fmt: off
# DB layer  (form feed at the start of the next line)

# fmt: on


def test():
    pass
```

## Consecutive formatting directives

Several directives can appear between the same two statements. The last one determines whether
we format the next statement.

```py
# Formatted
a +   b

# fmt: off
    # not formatted 1
# fmt: on
a   + b
    # formatted
```

```py {data-mdtest="snapshot"}
# Formatted
a + b

# fmt: off
    # not formatted 1
# fmt: on
a + b
# formatted
```

An entire suppressed region can fall between two statements.

```py
# fmt: off
    # not formatted 1
# fmt: on
    # between directives
# fmt: off
a   + b
# fmt: on


# fmt: off
    # not formatted 1
# fmt: on
    # formatted 1
# fmt: off
    # not formatted 2
a   + b
# fmt: on
    # formatted
b   + c
```

```py {data-mdtest="snapshot"}
# fmt: off
    # not formatted 1
# fmt: on
# between directives
# fmt: off
a   + b
# fmt: on


# fmt: off
    # not formatted 1
# fmt: on
# formatted 1
# fmt: off
    # not formatted 2
a   + b
# fmt: on
# formatted
b + c
```

The comments on either side of `# fmt: on` start in the same column. Only the second moves back
to column zero.

```py
# fmt: off
a   + b

    # not formatted
# fmt: on
    # formatted
a   + b
```

```py {data-mdtest="snapshot"}
# fmt: off
a   + b

    # not formatted
# fmt: on
# formatted
a + b
```

Here we turn formatting off again before the next statement.

```py
# fmt: off
a   + b

    # not formatted 1
# fmt: on
    # formatted
# fmt: off
    # not formatted 2
a   + b


# fmt: off
a   + b

    # not formatted 1
# fmt: on
    # formatted

# leading
a    + b
# fmt: off

    # leading unformatted
def test  ():
    pass

 # fmt: on

a   + b
```

```py {data-mdtest="snapshot"}
# fmt: off
a   + b

    # not formatted 1
# fmt: on
# formatted
# fmt: off
    # not formatted 2
a   + b


# fmt: off
a   + b

    # not formatted 1
# fmt: on
# formatted

# leading
a + b
# fmt: off

    # leading unformatted
def test  ():
    pass

 # fmt: on

a + b
```

## Turning formatting off and back on

We format the expressions on either side of the suppressed region.

```py
# Gets formatted
a +   b

# fmt: off
a + [1, 2, 3, 4, 5  ]
# fmt: on

# Gets formatted again
a +  b
```

```py {data-mdtest="snapshot"}
# Gets formatted
a + b

# fmt: off
a + [1, 2, 3, 4, 5  ]
# fmt: on

# Gets formatted again
a + b
```

## YAPF directives

We also recognize `yapf: disable` and `yapf: enable`.

```py
# Gets formatted
a +   b

# yapf: disable
a + [1, 2, 3, 4, 5  ]
# yapf: enable

# Gets formatted again
a +  b


# yapf: disable
a + [1, 2, 3, 4, 5   ]
# fmt: on

# Gets formatted again
a +  b
```

```py {data-mdtest="snapshot"}
# Gets formatted
a + b

# yapf: disable
a + [1, 2, 3, 4, 5  ]
# yapf: enable

# Gets formatted again
a + b


# yapf: disable
a + [1, 2, 3, 4, 5   ]
# fmt: on

# Gets formatted again
a + b
```
