# Slices

## Comments around the bounds

Even when both bounds are missing, we keep the comments on their respective sides of the colon
and line them up with it.

```py
a1 = "a"[
    # a
    1  # b
    :  # c
    2  # d
]
a2 = "a"[
    # a
      # b
    :  # c
      # d
]
```

```py {data-mdtest="snapshot"}
a1 = "a"[
    # a
    1  # b
    :  # c
    2  # d
]
a2 = "a"[
    # a
    # b
    :  # c
    # d
]
```

With comments on both sides of each colon, both separators need lines of their own between the
lower bound, upper bound and step.

```py
b1 = "b"[ # a
    # b
    1 # c
    # d
    : # e
    # f
    2 # g
    # h
    : # i
    # j
    3 # k
    # l
]
```

```py {data-mdtest="snapshot"}
b1 = "b"[  # a
    # b
    1  # c
    # d
    :  # e
    # f
    2  # g
    # h
    :  # i
    # j
    3  # k
    # l
]
```

## Comments before the upper bound

A comment after the colon can move up with it to the line containing `1`. The separate comment
in `c1` stays above the upper bound.

```py
c1 = "c"[
    1
    :  # e
    # f
    2
]
c2 = "c"[
    1
    :  # e
    2
]
```

```py {data-mdtest="snapshot"}
c1 = "c"[
    1:  # e
    # f
    2
]
c2 = "c"[
    1:  # e
    2
]
```

The colon can move up beside the lower bound in both slices. An end-of-line comment follows it
there, while a comment on its own line stays above the upper bound.

```py
c3 = "c"[
    1
    :
    # f
    2
]
c4 = "c"[
    1
    : # f
    2
]
```

```py {data-mdtest="snapshot"}
c3 = "c"[
    1:
    # f
    2
]
c4 = "c"[
    1:  # f
    2
]
```

## End-of-line comments

A comment on the opening bracket leaves room to write `1` and the colon together on the next
line. A comment after `1` forces the colon onto a line of its own.

```py
d1 = "d"[ # comment
    :
]
d2 = "d"[  # comment
    1:
]
d3 = "d"[
    1  # comment
    :
]
```

```py {data-mdtest="snapshot"}
d1 = "d"[  # comment
    :
]
d2 = "d"[  # comment
    1:
]
d3 = "d"[
    1  # comment
    :
]
```

## Spacing around colons

We write `1:-1` without spaces. A call in either bound gives us `1 : a()` or `a() : 1`. In a
slice with one colon, we omit the space on the side where the bound is missing.

```py
def a():
    pass

e00 = "e"[:]
e01 = "e"[:1]
e02 = "e"[: a()]
e03 = "e"[:-1]
e10 = "e"[1:]
e11 = "e"[1:1]
e12 = "e"[1 : a()]
e13 = "e"[1:-1]
e20 = "e"[a() :]
e21 = "e"[a() : 1]
e22 = "e"[a() : a()]
e23 = "e"[a() : -1]
```

```py {data-mdtest="snapshot"}
def a():
    pass


e00 = "e"[:]
e01 = "e"[:1]
e02 = "e"[: a()]
e03 = "e"[:-1]
e10 = "e"[1:]
e11 = "e"[1:1]
e12 = "e"[1 : a()]
e13 = "e"[1:-1]
e20 = "e"[a() :]
e21 = "e"[a() : 1]
e22 = "e"[a() : a()]
e23 = "e"[a() : -1]
```

With a call as the lower bound and no upper bound, the colons stay together when a step follows.
Omitting the step too leaves a space between the colons.

```py
e200 = "e"[a() :: ]
e201 = "e"[a() :: 1]
e202 = "e"[a() :: a()]
e210 = "e"[a() : 1 :]
```

```py {data-mdtest="snapshot"}
e200 = "e"[a() : :]
e201 = "e"[a() :: 1]
e202 = "e"[a() :: a()]
e210 = "e"[a() : 1 :]
```

Regression test for [#5605](https://github.com/astral-sh/ruff/issues/5605).

```py
f = "f"[:,]
```

Regression test for [#5733](https://github.com/astral-sh/ruff/issues/5733).

```py
g1 = "g"[(1):(2)]
g2 = "g"[(1):(2):(3)]
```

## Parentheses around subscripts

Regression test for [#7319](https://github.com/astral-sh/ruff/issues/7319).

```py
def f():
    return (
        package_version is not None
        and package_version.split(".")[:2] == package_info.version.split(".")[:2]
    )
```

## Subscripts in argument lists

The arguments are too long to fit together. After we split them, the chain of calls and
subscripts fits on one line.

```py
self.assertEqual(
    houses.all()[0].occupants.all()[0].houses.all()[1].rooms.all()[0],
    self.room2_1,
)
```

The first argument here ends with an index into the result of `split`. We keep the index
attached to the call even though the enclosing argument list is expanded.

```py
self.assertEqual(
    suite._tests[0].id().split(".")[0],
    os.path.basename(os.getcwd()),
)
```

## Starred expressions in subscripts

A comma after a single starred index stays in place but doesn't force the subscript to expand.
Comments can still keep the index on a separate line.

```py
data[*x]
data[*x,]
data[
    *x,
]
data[  # comment 1
     *x,  # comment 2
]  # comment 3
```

```py {data-mdtest="snapshot"}
data[*x]
data[*x,]
data[*x,]
data[  # comment 1
    *x,  # comment 2
]  # comment 3
```
