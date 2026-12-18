# Files without a final newline

## An empty file

We leave an empty file empty.

```py
```

## Spaces without a newline

The input contains four spaces. Removing them leaves an empty file.

```py {data-mdtest-trailing-newline="false"}
    
```

```snapshot
```

## An empty selection in an empty file

Removing the selection markers leaves a zero-length file.

```py {data-mdtest-trailing-newline="false"}
<RANGE_START><RANGE_END>
```

```snapshot
```

## An empty selection at the end of a line

The selection is at the end of the file, immediately after `b`. We leave the line
unterminated.

```py {data-mdtest-trailing-newline="false"}
a + b<RANGE_START><RANGE_END>
```

```snapshot {data-mdtest-trailing-newline="false"}
a + b
```
