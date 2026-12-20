# While loops

The indented comment stays in the loop body. The comment aligned with `else` stays above that
clause, with a blank line on either side.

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

```py {data-mdtest="snapshot"}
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

The condition fits on a single indented line until a comment follows the call. We then break
before both `and` and `or`, keeping the last comment inside the parentheses separate from the
one after the colon.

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

```py {data-mdtest="snapshot"}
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

When `pass` shares a line with the header, we align `# 1` with `else`. We do the same for `# 6`
after two statements on one line. When `pass` starts its own line, the more deeply indented
`# 2` stays inside the loop.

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

```py {data-mdtest="snapshot"}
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
