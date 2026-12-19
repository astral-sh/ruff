# Form feeds

A form feed starts the comment line between the assignment and the `else` clause
([#7624](https://github.com/astral-sh/ruff/issues/7624)).

```py
if symbol is not None:
    request["market"] = market["id"]
      #             "remaining_volume": "0.0",
else:
    pass
```

```snapshot
if symbol is not None:
    request["market"] = market["id"]
    #             "remaining_volume": "0.0",
else:
    pass
```
