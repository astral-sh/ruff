# `loop-variable-overrides-iterator` (`B020`)

```toml
target-version = "py315"
lint.select = ["B020"]
```

## Loop targets and the iterable

Ruff reports a loop target that rebinds a name used by its iterable expression. This includes a
name inside a destructured target; a distinct loop variable is not reported.

```py
items = [1, 2, 3]

# snapshot: loop-variable-overrides-iterator
for items in items:
    print(items)
```

```snapshot
error[B020]: Loop control variable `items` overrides iterable it iterates
 --> src/mdtest_snippet.py:4:5
  |
4 | for items in items:
  |     ^^^^^
```

```py
items = [1, 2, 3]

for item in items:
    print(item)

values = {"secret": 123}

for key, value in values.items():
    print(f"{key}, {value}")

# snapshot: loop-variable-overrides-iterator
for key, values in values.items():
    print(f"{key}, {values}")
```

```snapshot
error[B020]: Loop control variable `values` overrides iterable it iterates
  --> src/mdtest_snippet.py:17:10
   |
17 | for key, values in values.items():
   |          ^^^^^^
```

Variables bound by a comprehension are local to that comprehension, so they can also be used as
the outer loop target. A reference to the outer iterable from inside the comprehension still
conflicts with the loop target.

```py
for var in [var for var in range(10)]:
    print(var)

for var in (var for var in range(10)):
    print(var)

for k, v in {k: v for k, v in zip(range(10), range(10, 20))}.items():
    print(k, v)
```

```py
# snapshot: loop-variable-overrides-iterator
for vars in [i for i in vars]:
    print(vars)

for var in sorted(range(10), key=lambda var: var.real):
    print(var)
```

```snapshot
error[B020]: Loop control variable `vars` overrides iterable it iterates
  --> src/mdtest_snippet.py:28:5
   |
28 | for vars in [i for i in vars]:
   |     ^^^^
```
