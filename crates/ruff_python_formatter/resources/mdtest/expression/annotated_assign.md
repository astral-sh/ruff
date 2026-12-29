# Annotations with and without a value

An annotation can stand alone or share a line with a value. With no trailing comma after `int`,
the last annotation and its value fit together on one line.

```py
a: string

b: string = "test"

b: list[
    string,
    int
] = [1, 2]
```

```py {data-mdtest="snapshot"}
a: string

b: string = "test"

b: list[string, int] = [1, 2]
```

A trailing comma after `int` keeps the type arguments on separate lines even though
`list[string, int]` fits.

```py
b: list[
    string,
    int,
] = [1, 2]
```
