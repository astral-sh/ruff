# Form feeds

A form feed at the start of the line counts as whitespace. We indent the comment with the
assignment above it. Encountering the form feed while looking for `else` used to [cause a
panic](https://github.com/astral-sh/ruff/issues/7624).

```py
if symbol is not None:
    request["market"] = market["id"]
      #             "remaining_volume": "0.0",
else:
    pass
```

```py {data-mdtest="snapshot"}
if symbol is not None:
    request["market"] = market["id"]
    #             "remaining_volume": "0.0",
else:
    pass
```
