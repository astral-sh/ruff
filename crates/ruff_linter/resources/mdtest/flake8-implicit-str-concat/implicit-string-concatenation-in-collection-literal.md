# `implicit-string-concatenation-in-collection-literal` (`ISC004`)

```toml
target-version = "py315"
lint.select = ["ISC004"]
```

## Collection elements

Adjacent string literals can accidentally merge two intended collection elements. The unsafe fix
wraps the concatenation in parentheses; adding a missing comma may be the intended correction.

```py
facts = (
    "Lobsters have blue blood.",
    "The liver is the only human organ that can fully regenerate itself.",
    # snapshot: implicit-string-concatenation-in-collection-literal
    "Clarinets are made almost entirely out of wood from the mpingo tree."
    "In 1971, astronaut Alan Shepard played golf on the moon.",
)
```

```snapshot
error[ISC004]: Unparenthesized implicit string concatenation in collection
 --> src/mdtest_snippet.py:5:5
  |
5 | /     "Clarinets are made almost entirely out of wood from the mpingo tree."
6 | |     "In 1971, astronaut Alan Shepard played golf on the moon.",
  | |______________________________________________________________^
help: Did you forget a comma?
help: Wrap implicitly concatenated strings in parentheses
  |
4 |     # snapshot: implicit-string-concatenation-in-collection-literal
  -     "Clarinets are made almost entirely out of wood from the mpingo tree."
  -     "In 1971, astronaut Alan Shepard played golf on the moon.",
5 +     ("Clarinets are made almost entirely out of wood from the mpingo tree."
6 +     "In 1971, astronaut Alan Shepard played golf on the moon."),
7 | )
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
facts = [
    "Lobsters have blue blood.",
    "The liver is the only human organ that can fully regenerate itself.",
    # snapshot: implicit-string-concatenation-in-collection-literal
    "Clarinets are made almost entirely out of wood from the mpingo tree."
    "In 1971, astronaut Alan Shepard played golf on the moon.",
]
```

```snapshot
error[ISC004]: Unparenthesized implicit string concatenation in collection
  --> src/mdtest_snippet.py:12:5
   |
12 | /     "Clarinets are made almost entirely out of wood from the mpingo tree."
13 | |     "In 1971, astronaut Alan Shepard played golf on the moon.",
   | |______________________________________________________________^
help: Did you forget a comma?
help: Wrap implicitly concatenated strings in parentheses
   |
11 |     # snapshot: implicit-string-concatenation-in-collection-literal
   -     "Clarinets are made almost entirely out of wood from the mpingo tree."
   -     "In 1971, astronaut Alan Shepard played golf on the moon.",
12 +     ("Clarinets are made almost entirely out of wood from the mpingo tree."
13 +     "In 1971, astronaut Alan Shepard played golf on the moon."),
14 | ]
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
facts = {
    "Lobsters have blue blood.",
    "The liver is the only human organ that can fully regenerate itself.",
    # snapshot: implicit-string-concatenation-in-collection-literal
    "Clarinets are made almost entirely out of wood from the mpingo tree."
    "In 1971, astronaut Alan Shepard played golf on the moon.",
}
```

```snapshot
error[ISC004]: Unparenthesized implicit string concatenation in collection
  --> src/mdtest_snippet.py:19:5
   |
19 | /     "Clarinets are made almost entirely out of wood from the mpingo tree."
20 | |     "In 1971, astronaut Alan Shepard played golf on the moon.",
   | |______________________________________________________________^
help: Did you forget a comma?
help: Wrap implicitly concatenated strings in parentheses
   |
18 |     # snapshot: implicit-string-concatenation-in-collection-literal
   -     "Clarinets are made almost entirely out of wood from the mpingo tree."
   -     "In 1971, astronaut Alan Shepard played golf on the moon.",
19 +     ("Clarinets are made almost entirely out of wood from the mpingo tree."
20 +     "In 1971, astronaut Alan Shepard played golf on the moon."),
21 | }
   |
note: This is an unsafe fix and may change runtime behavior
```

## Comments between literals

A comment between adjacent literals does not prevent implicit concatenation. The fix preserves the
comment while parenthesizing the combined expression.

```py
facts = (
    # snapshot: implicit-string-concatenation-in-collection-literal
    "Octopuses have three hearts."
    # Missing comma here.
    "Honey never spoils.",
)
```

```snapshot
error[ISC004]: Unparenthesized implicit string concatenation in collection
 --> src/mdtest_snippet.py:3:5
  |
3 | /     "Octopuses have three hearts."
4 | |     # Missing comma here.
5 | |     "Honey never spoils.",
  | |_________________________^
help: Did you forget a comma?
help: Wrap implicitly concatenated strings in parentheses
  |
2 |     # snapshot: implicit-string-concatenation-in-collection-literal
  -     "Octopuses have three hearts."
3 +     ("Octopuses have three hearts."
4 |     # Missing comma here.
  -     "Honey never spoils.",
5 +     "Honey never spoils."),
6 | )
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
facts = [
    # snapshot: implicit-string-concatenation-in-collection-literal
    "Octopuses have three hearts."
    # Missing comma here.
    "Honey never spoils.",
]
```

```snapshot
error[ISC004]: Unparenthesized implicit string concatenation in collection
  --> src/mdtest_snippet.py:9:5
   |
 9 | /     "Octopuses have three hearts."
10 | |     # Missing comma here.
11 | |     "Honey never spoils.",
   | |_________________________^
help: Did you forget a comma?
help: Wrap implicitly concatenated strings in parentheses
   |
8  |     # snapshot: implicit-string-concatenation-in-collection-literal
   -     "Octopuses have three hearts."
9  +     ("Octopuses have three hearts."
10 |     # Missing comma here.
   -     "Honey never spoils.",
11 +     "Honey never spoils."),
12 | ]
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
facts = {
    # snapshot: implicit-string-concatenation-in-collection-literal
    "Octopuses have three hearts."
    # Missing comma here.
    "Honey never spoils.",
}
```

```snapshot
error[ISC004]: Unparenthesized implicit string concatenation in collection
  --> src/mdtest_snippet.py:15:5
   |
15 | /     "Octopuses have three hearts."
16 | |     # Missing comma here.
17 | |     "Honey never spoils.",
   | |_________________________^
help: Did you forget a comma?
help: Wrap implicitly concatenated strings in parentheses
   |
14 |     # snapshot: implicit-string-concatenation-in-collection-literal
   -     "Octopuses have three hearts."
15 +     ("Octopuses have three hearts."
16 |     # Missing comma here.
   -     "Honey never spoils.",
17 +     "Honey never spoils."),
18 | }
   |
note: This is an unsafe fix and may change runtime behavior
```

## Intentional concatenation

A parenthesized concatenation inside a collection is accepted. Parentheses around a single string
expression also do not make it a collection.

```py
facts = {
    (
        "Clarinets are made almost entirely out of wood from the mpingo tree."
        "In 1971, astronaut Alan Shepard played golf on the moon."
    ),
}
```

```py
facts = (
    (
        "Clarinets are made almost entirely out of wood from the mpingo tree."
        "In 1971, astronaut Alan Shepard played golf on the moon."
    ),
)
```

```py
facts = [
    (
        "Clarinets are made almost entirely out of wood from the mpingo tree."
        "In 1971, astronaut Alan Shepard played golf on the moon."
    ),
]
```

```py
facts = (
    "Lobsters have blue blood.\n"
    "The liver is the only human organ that can fully regenerate itself.\n"
    "Clarinets are made almost entirely out of wood from the mpingo tree.\n"
    "In 1971, astronaut Alan Shepard played golf on the moon.\n"
)
```
