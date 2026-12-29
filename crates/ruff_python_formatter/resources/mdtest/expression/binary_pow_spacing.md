# Spaces around exponentiation

We treat `True`, `False` and `None` like numbers when deciding whether to put spaces around
`**`.

```py
5 ** 5
5.0 ** 5.0
1e5 ** 2e5
True ** True
False ** False
None ** None
```

```py {data-mdtest="snapshot"}
5**5
5.0**5.0
1e5**2e5
True**True
False**False
None**None
```

When the operands are strings, we keep the spaces around `**`.

```py
"a" ** "b"
```
