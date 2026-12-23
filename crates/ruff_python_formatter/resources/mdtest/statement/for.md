# For loops

## Comments around the `else` clause

The indented comment stays with `pass`. The comment aligned with `else` introduces that clause,
and we preserve the blank lines around it.

```py
for x in y: # trailing test comment
    pass # trailing last statement comment

    # trailing for body comment

# leading else comment

else: # trailing else comment
    pass

    # trailing else body comment


for aVeryLongNameThatSpillsOverToTheNextLineBecauseItIsExtremelyLongAndGoesOnAndOnAndOnAndOnAndOnAndOnAndOnAndOnAndOn in anotherVeryLongNameThatSpillsOverToTheNextLineBecauseItIsExtremelyLongAndGoesOnAndOnAndOnAndOnAndOnAndOnAndOnAndOnAndOn: # trailing comment
    pass

else:
    pass
```

```py {data-mdtest="snapshot"}
for x in y:  # trailing test comment
    pass  # trailing last statement comment

    # trailing for body comment

# leading else comment

else:  # trailing else comment
    pass

    # trailing else body comment


for aVeryLongNameThatSpillsOverToTheNextLineBecauseItIsExtremelyLongAndGoesOnAndOnAndOnAndOnAndOnAndOnAndOnAndOnAndOn in anotherVeryLongNameThatSpillsOverToTheNextLineBecauseItIsExtremelyLongAndGoesOnAndOnAndOnAndOnAndOnAndOnAndOnAndOnAndOn:  # trailing comment
    pass

else:
    pass
```

## Parentheses around the target

A trailing comma keeps the first target expanded. Without it we can remove the parentheses
around the target `x, y`. We keep the ones around the iterable `(z, w)`.

```py
for (
    x,
    y,
    ) in z: # comment
    pass


for (x, y) in (z, w):
    pass
```

```py {data-mdtest="snapshot"}
for (
    x,
    y,
) in z:  # comment
    pass


for x, y in (z, w):
    pass
```

## Parentheses around the iterable

A tuple iterable can keep or omit its parentheses. A trailing comma after the last of several
items makes us add parentheses and put each item on its own line.

```py
# type comment
for x in (): # type: int
    pass

for x in 1, 2, 3:
    pass

for x in (1, 2, 3):
    pass

for x in 1, 2, 3,:
    pass
```

```py {data-mdtest="snapshot"}
# type comment
for x in ():  # type: int
    pass

for x in 1, 2, 3:
    pass

for x in (1, 2, 3):
    pass

for x in (
    1,
    2,
    3,
):
    pass
```

## Breaking a nested target across lines

The comma inside the nested target expands just that tuple or list. A comma after the list or a
leading comment on the outer target makes us expand the whole target.

```py
for column_name, (
    referenced_column_name,
    referenced_table_name,
) in relations.items():
    pass

for column_name, [
    referenced_column_name,
    referenced_table_name,
] in relations.items():
    pass

for column_name, [
    referenced_column_name,
    referenced_table_name,
], in relations.items():
    pass

for (
    # leading comment
    column_name, [
    referenced_column_name,
    referenced_table_name,
]) in relations.items():
    pass

```

```py {data-mdtest="snapshot"}
for column_name, (
    referenced_column_name,
    referenced_table_name,
) in relations.items():
    pass

for column_name, [
    referenced_column_name,
    referenced_table_name,
] in relations.items():
    pass

for (
    column_name,
    [
        referenced_column_name,
        referenced_table_name,
    ],
) in relations.items():
    pass

for (
    # leading comment
    column_name,
    [
        referenced_column_name,
        referenced_table_name,
    ],
) in relations.items():
    pass
```
