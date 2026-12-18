# `dict-index-missing-items` (`PLC0206`)

```toml
target-version = "py315"
lint.select = ["PLC0206"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Iterating over dictionary values

When a loop iterates over dictionary keys and then indexes the same dictionary, Ruff recommends
iterating over `.items()`.

```py
ORCHESTRA = {
    "violin": "strings",
    "oboe": "woodwind",
    "tuba": "brass",
    "gong": "percussion",
}

# snapshot: dict-index-missing-items
for instrument in ORCHESTRA:
    print(f"{instrument}: {ORCHESTRA[instrument]}")
```

```snapshot
error[PLC0206]: Extracting value from dictionary without calling `.items()`
  --> src/mdtest_snippet.py:9:5
   |
 9 | for instrument in ORCHESTRA:
   |     ^^^^^^^^^^^^^^^^^^^^^^^
10 |     print(f"{instrument}: {ORCHESTRA[instrument]}")
   |                            ---------------------
help: Use `for instrument, value in ORCHESTRA.items()` instead
```

A direct subscript expression is reported too.

```py
# snapshot: dict-index-missing-items
for instrument in ORCHESTRA:
    ORCHESTRA[instrument]
```

```snapshot
error[PLC0206]: Extracting value from dictionary without calling `.items()`
  --> src/mdtest_snippet.py:12:5
   |
12 | for instrument in ORCHESTRA:
   |     ^^^^^^^^^^^^^^^^^^^^^^^
13 |     ORCHESTRA[instrument]
   |     ---------------------
help: Use `for instrument, value in ORCHESTRA.items()` instead
```

Calling `.keys()` explicitly does not change the result.

```py
# snapshot: dict-index-missing-items
for instrument in ORCHESTRA.keys():
    print(f"{instrument}: {ORCHESTRA[instrument]}")

# snapshot: dict-index-missing-items
for instrument in ORCHESTRA.keys():
    ORCHESTRA[instrument]
```

```snapshot
error[PLC0206]: Extracting value from dictionary without calling `.items()`
  --> src/mdtest_snippet.py:15:5
   |
15 | for instrument in ORCHESTRA.keys():
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
16 |     print(f"{instrument}: {ORCHESTRA[instrument]}")
   |                            ---------------------
help: Use `for instrument, value in ORCHESTRA.items()` instead


error[PLC0206]: Extracting value from dictionary without calling `.items()`
  --> src/mdtest_snippet.py:19:5
   |
19 | for instrument in ORCHESTRA.keys():
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
20 |     ORCHESTRA[instrument]
   |     ---------------------
help: Use `for instrument, value in ORCHESTRA.items()` instead
```

A dictionary assigned by a named expression in the iterable is recognized.

```py
# snapshot: dict-index-missing-items
for instrument in (temp_orchestra := {"violin": "strings", "oboe": "woodwind"}):
    print(f"{instrument}: {temp_orchestra[instrument]}")

# snapshot: dict-index-missing-items
for instrument in (temp_orchestra := {"violin": "strings", "oboe": "woodwind"}):
    temp_orchestra[instrument]
```

```snapshot
error[PLC0206]: Extracting value from dictionary without calling `.items()`
  --> src/mdtest_snippet.py:22:5
   |
22 | for instrument in (temp_orchestra := {"violin": "strings", "oboe": "woodwind"}):
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
23 |     print(f"{instrument}: {temp_orchestra[instrument]}")
   |                            --------------------------
help: Use `for instrument, value in temp_orchestra.items()` instead


error[PLC0206]: Extracting value from dictionary without calling `.items()`
  --> src/mdtest_snippet.py:26:5
   |
26 | for instrument in (temp_orchestra := {"violin": "strings", "oboe": "woodwind"}):
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
27 |     temp_orchestra[instrument]
   |     --------------------------
help: Use `for instrument, value in temp_orchestra.items()` instead
```

Iterating over `.items()` avoids the repeated lookup, including when the dictionary is assigned in
the iterable.

```py
for instrument, section in ORCHESTRA.items():
    print(f"{instrument}: {section}")

for instrument, section in ORCHESTRA.items():
    section

for instrument, section in (
    temp_orchestra := {"violin": "strings", "oboe": "woodwind"}
).items():
    print(f"{instrument}: {section}")

for instrument, section in (
    temp_orchestra := {"violin": "strings", "oboe": "woodwind"}
).items():
    section
```

Writing through a dictionary subscript is not treated as extracting a value.

```py
for instrument in ORCHESTRA:
    ORCHESTRA[instrument] = 3
```

A set or list is not treated as a dictionary for this check.

```py
items = {1, 2, 3, 4}
for i in items:
    items[i]

items = [1, 2, 3, 4]
for i in items:
    items[i]
```

When the value is read repeatedly, the diagnostic labels each lookup in addition to the loop target.

```py
# snapshot: dict-index-missing-items
for instrument in ORCHESTRA:
    data = json.dumps(
        {
            "instrument": instrument,
            "section": ORCHESTRA[instrument],
        }
    )

    print(f"saving data for {instrument} in {ORCHESTRA[instrument]}")

    with open(f"{instrument}/{ORCHESTRA[instrument]}.txt", "w") as f:
        f.write(data)
```

```snapshot
error[PLC0206]: Extracting value from dictionary without calling `.items()`
  --> src/mdtest_snippet.py:53:5
   |
53 | for instrument in ORCHESTRA:
   |     ^^^^^^^^^^^^^^^^^^^^^^^
54 |     data = json.dumps(
55 |         {
56 |             "instrument": instrument,
57 |             "section": ORCHESTRA[instrument],
   |                        ---------------------
58 |         }
59 |     )
60 |
61 |     print(f"saving data for {instrument} in {ORCHESTRA[instrument]}")
   |                                              ---------------------
62 |
63 |     with open(f"{instrument}/{ORCHESTRA[instrument]}.txt", "w") as f:
   |                               ---------------------
help: Use `for instrument, value in ORCHESTRA.items()` instead
```

A suppression on the opening `for` line still suppresses the diagnostic.

```py
for (  # noqa: PLC0206
    instrument
) in ORCHESTRA:
    print(f"{instrument}: {ORCHESTRA[instrument]}")
```
