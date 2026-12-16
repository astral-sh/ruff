# `zip-dict-keys-and-values` (`SIM911`)

```toml
target-version = "py315"
lint.select = ["SIM911"]
```

## Iterate over dictionary items

In calls without comments, zipping the keys and values of the same dictionary can be replaced
safely with `dict.items()`. A `strict=True` argument does not prevent the replacement; an unknown
keyword does.

```py
def foo(d: dict[str, str]) -> None:
    for k, v in zip(d.keys(), d.values()):  # snapshot: zip-dict-keys-and-values
        ...

    # snapshot: zip-dict-keys-and-values
    for k, v in zip(d.keys(), d.values(), strict=True):
        ...

    for k, v in zip(d.keys(), d.values(), struct=True):  # OK
        ...
```

```snapshot
error[SIM911]: Use `d.items()` instead of `zip(d.keys(), d.values())`
 --> src/mdtest_snippet.py:2:17
  |
2 |     for k, v in zip(d.keys(), d.values()):  # snapshot: zip-dict-keys-and-values
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `zip(d.keys(), d.values())` with `d.items()`
  |
1 | def foo(d: dict[str, str]) -> None:
  -     for k, v in zip(d.keys(), d.values()):  # snapshot: zip-dict-keys-and-values
2 +     for k, v in d.items():  # snapshot: zip-dict-keys-and-values
3 |         ...
  |


error[SIM911]: Use `d.items()` instead of `zip(d.keys(), d.values(), strict=True)`
 --> src/mdtest_snippet.py:6:17
  |
6 |     for k, v in zip(d.keys(), d.values(), strict=True):
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `zip(d.keys(), d.values(), strict=True)` with `d.items()`
  |
5 |     # snapshot: zip-dict-keys-and-values
  -     for k, v in zip(d.keys(), d.values(), strict=True):
6 +     for k, v in d.items():
7 |         ...
  |
```

The rule requires matching dictionary receivers and an iteration context. Other receiver
combinations and assigned zip results are accepted.

```py
d1 = d2 = {}

for k, v in zip(d1.keys(), d2.values()):  # OK
    ...

for k, v in zip(d1.items(), d2.values()):  # OK
    ...

for k, v in zip(d2.keys(), d2.values()):  # snapshot: zip-dict-keys-and-values
    ...

items = zip(x.keys(), x.values())  # OK

items.bar = zip(x.keys(), x.values())  # OK
```

```snapshot
error[SIM911]: Use `d2.items()` instead of `zip(d2.keys(), d2.values())`
  --> src/mdtest_snippet.py:19:13
   |
19 | for k, v in zip(d2.keys(), d2.values()):  # snapshot: zip-dict-keys-and-values
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `zip(d2.keys(), d2.values())` with `d2.items()`
   |
18 |
   - for k, v in zip(d2.keys(), d2.values()):  # snapshot: zip-dict-keys-and-values
19 + for k, v in d2.items():  # snapshot: zip-dict-keys-and-values
20 |     ...
   |
```

A dictionary named `dict` is still recognized
([#18777](https://github.com/astral-sh/ruff/issues/18777)).

```py
def foo():
    dict = {}
    # snapshot: zip-dict-keys-and-values
    for country, stars in zip(dict.keys(), dict.values()):
        ...
```

```snapshot
error[SIM911]: Use `dict.items()` instead of `zip(dict.keys(), dict.values())`
  --> src/mdtest_snippet.py:28:27
   |
28 |     for country, stars in zip(dict.keys(), dict.values()):
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `zip(dict.keys(), dict.values())` with `dict.items()`
   |
27 |     # snapshot: zip-dict-keys-and-values
   -     for country, stars in zip(dict.keys(), dict.values()):
28 +     for country, stars in dict.items():
29 |         ...
   |
```

The fix adds the missing space before a parenthesized `zip` call
([#18776](https://github.com/astral-sh/ruff/issues/18776)).

<!-- fmt:off -->

```py
flag_stars = {}
# snapshot: zip-dict-keys-and-values
for country, stars in(zip)(flag_stars.keys(), flag_stars.values()):...

```

<!-- fmt:on -->

```snapshot
error[SIM911]: Use ` flag_stars.items()` instead of `(zip)(flag_stars.keys(), flag_stars.values())`
  --> src/mdtest_snippet.py:32:22
   |
32 | for country, stars in(zip)(flag_stars.keys(), flag_stars.values()):...
   |                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `(zip)(flag_stars.keys(), flag_stars.values())` with ` flag_stars.items()`
   |
31 | # snapshot: zip-dict-keys-and-values
   - for country, stars in(zip)(flag_stars.keys(), flag_stars.values()):...
32 + for country, stars in flag_stars.items():...
33 |
   |
```

Arguments passed to `keys` or `values` prevent the replacement
([#18778](https://github.com/astral-sh/ruff/issues/18778)).

```py
d = {}
for country, stars in zip(d.keys(*x), d.values("hello")):
    ...
```

Removing a comment inside a multiline call makes the fix unsafe.

```py
flag_stars = {"USA": 50, "Slovenia": 3, "Panama": 2, "Australia": 6}

# snapshot: zip-dict-keys-and-values
for country, stars in zip(
    flag_stars.keys(),
    # text
    flag_stars.values(),
):
    print(f"{country}'s flag has {stars} stars.")
```

```snapshot
error[SIM911]: Use `dict.items()` instead of `zip(dict.keys(), dict.values())`
  --> src/mdtest_snippet.py:40:23
   |
40 |   for country, stars in zip(
   |  _______________________^
41 | |     flag_stars.keys(),
42 | |     # text
43 | |     flag_stars.values(),
44 | | ):
   | |_^
help: Replace `zip(dict.keys(), dict.values())` with `dict.items()`
   |
39 | # snapshot: zip-dict-keys-and-values
   - for country, stars in zip(
   -     flag_stars.keys(),
   -     # text
   -     flag_stars.values(),
   - ):
40 + for country, stars in flag_stars.items():
41 |     print(f"{country}'s flag has {stars} stars.")
   |
note: This is an unsafe fix and may change runtime behavior
```
