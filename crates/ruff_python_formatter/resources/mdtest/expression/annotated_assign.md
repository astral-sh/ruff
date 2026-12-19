# Annotations with and without a value

```py
a: string

b: string = "test"

b: list[
    string,
    int
] = [1, 2]
```

```snapshot
a: string

b: string = "test"

b: list[string, int] = [1, 2]
```

```py
b: list[
    string,
    int,
] = [1, 2]
```
