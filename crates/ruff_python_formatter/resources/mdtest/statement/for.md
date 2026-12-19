# For loops

The target, the iterable and the loop body can each have their own comments.

## Comments around the `else` clause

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

```snapshot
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

```py
for (
    x,
    y,
    ) in z: # comment
    pass


for (x, y) in (z, w):
    pass
```

```snapshot
for (
    x,
    y,
) in z:  # comment
    pass


for x, y in (z, w):
    pass
```

## Parentheses around the iterable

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

```snapshot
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

```snapshot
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
