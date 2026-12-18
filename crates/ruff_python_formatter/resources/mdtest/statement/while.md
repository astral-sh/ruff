# While loops

A comment after the loop body can still belong to the body or introduce the `else` clause.

```py
while 34: # trailing test comment
    pass # trailing last statement comment

    # trailing while body comment

# leading else comment

else: # trailing else comment
    pass

    # trailing else body comment


while aVeryLongConditionThatSpillsOverToTheNextLineBecauseItIsExtremelyLongAndGoesOnAndOnAndOnAndOnAndOnAndOnAndOnAndOnAndOn: # trailing comment
    pass

else:
    pass
```

```snapshot
while 34:  # trailing test comment
    pass  # trailing last statement comment

    # trailing while body comment

# leading else comment

else:  # trailing else comment
    pass

    # trailing else body comment


while aVeryLongConditionThatSpillsOverToTheNextLineBecauseItIsExtremelyLongAndGoesOnAndOnAndOnAndOnAndOnAndOnAndOnAndOnAndOn:  # trailing comment
    pass

else:
    pass
```

```py
while (
    some_condition(unformatted, args) and anotherCondition or aThirdCondition
):  # comment
    print("Do something")


while (
    some_condition(unformatted, args) # trailing some condition
    and anotherCondition or aThirdCondition  # trailing third condition
):  # comment
    print("Do something")
```

```snapshot
while (
    some_condition(unformatted, args) and anotherCondition or aThirdCondition
):  # comment
    print("Do something")


while (
    some_condition(unformatted, args)  # trailing some condition
    and anotherCondition
    or aThirdCondition  # trailing third condition
):  # comment
    print("Do something")
```

```py
while True: pass
    # 1
else:
    pass

while True:
    pass
        # 2
else:
    pass

while True: pass
# 3
else:
    pass

while True: pass
    # 4
else:
    pass

def foo():
    while True:
        pass
# 5
    else:
        pass

while True:
    first;second
    # 6
else:
    pass
```

```snapshot
while True:
    pass
# 1
else:
    pass

while True:
    pass
    # 2
else:
    pass

while True:
    pass
# 3
else:
    pass

while True:
    pass
# 4
else:
    pass


def foo():
    while True:
        pass
    # 5
    else:
        pass


while True:
    first
    second
# 6
else:
    pass
```
