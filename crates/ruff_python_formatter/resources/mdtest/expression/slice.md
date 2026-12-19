# Slices

The spacing around a colon depends on the expressions used for the bounds and step.

## Comments around the bounds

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

```snapshot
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

```snapshot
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

```snapshot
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

```snapshot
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

```snapshot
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

```snapshot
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

```py
e200 = "e"[a() :: ]
e201 = "e"[a() :: 1]
e202 = "e"[a() :: a()]
e210 = "e"[a() : 1 :]
```

```snapshot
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

```py
self.assertEqual(
    houses.all()[0].occupants.all()[0].houses.all()[1].rooms.all()[0],
    self.room2_1,
)
```

```py
self.assertEqual(
    suite._tests[0].id().split(".")[0],
    os.path.basename(os.getcwd()),
)
```

## Starred expressions in subscripts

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

```snapshot
data[*x]
data[*x,]
data[*x,]
data[  # comment 1
    *x,  # comment 2
]  # comment 3
```
