# `too-many-nested-blocks` (`PLR1702`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["PLR1702"]
```

## Nesting depth

A function that exceeds the default nesting limit is reported.

```py
def correct_fruits(fruits) -> bool:
    # snapshot: too-many-nested-blocks
    if len(fruits) > 1:  # PLR1702
        if "apple" in fruits:
            if "orange" in fruits:
                count = fruits["orange"]
                if count % 2:
                    if "kiwi" in fruits:
                        if count == 2:
                            return True
    return False
```

```snapshot
error[PLR1702]: Too many nested blocks (6 > 5)
  --> src/mdtest_snippet.py:3:5
   |
 3 | /     if len(fruits) > 1:  # PLR1702
 4 | |         if "apple" in fruits:
 5 | |             if "orange" in fruits:
 6 | |                 count = fruits["orange"]
 7 | |                 if count % 2:
 8 | |                     if "kiwi" in fruits:
 9 | |                         if count == 2:
10 | |                             return True
   | |_______________________________________^
```

A function within the limit is accepted.

```py
# Ok
def correct_fruits(fruits) -> bool:
    if len(fruits) > 1:
        if "apple" in fruits:
            if "orange" in fruits:
                count = fruits["orange"]
                if count % 2:
                    if "kiwi" in fruits:
                        return True
    return False
```
