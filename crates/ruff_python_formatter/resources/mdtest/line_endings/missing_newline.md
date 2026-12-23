# Files without a final newline

## An empty file

We leave an empty file empty.

```py
```

## Spaces without a newline

The input contains four spaces. Removing them leaves an empty file.

```py {data-mdtest-trailing-newline="false"}
    
```

```py {data-mdtest="snapshot"}
```

## An empty selection in an empty file

Removing the selection markers leaves a zero-length file.

```py {data-mdtest-trailing-newline="false"}
<RANGE_START><RANGE_END>
```

```py {data-mdtest="snapshot"}
```

## An empty selection at the end of a line

The selection is at the end of the file, immediately after `b`. We leave the line
unterminated.

```py {data-mdtest-trailing-newline="false"}
a + b<RANGE_START><RANGE_END>
```

```py {data-mdtest="snapshot" data-mdtest-trailing-newline="false"}
a + b
```
