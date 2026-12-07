# `iteration-over-set` (`PLC0208`)

```toml
target-version = "py315"
lint.select = ["PLC0208"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Iterating over literal values

When iterating over a set literal containing distinct literal values, Ruff offers a safe conversion
to a tuple. A singleton tuple needs a comma.

```py
# snapshot: iteration-over-set
for item in {1}:
    print(f"I can count to {item}!")
```

```snapshot
error[PLC0208]: Use a sequence type instead of a `set` when iterating over values
 --> src/mdtest_snippet.py:2:13
  |
2 | for item in {1}:
  |             ^^^
help: Convert to `tuple`
  |
1 | # snapshot: iteration-over-set
  - for item in {1}:
2 + for item in (1,):
3 |     print(f"I can count to {item}!")
  |
```

A set containing several literal values becomes a tuple with the same elements.

```py
# snapshot: iteration-over-set
for item in {"apples", "lemons", "water"}:  # flags in-line set literals
    print(f"I like {item}.")
```

```snapshot
error[PLC0208]: Use a sequence type instead of a `set` when iterating over values
 --> src/mdtest_snippet.py:5:13
  |
5 | for item in {"apples", "lemons", "water"}:  # flags in-line set literals
  |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to `tuple`
  |
4 | # snapshot: iteration-over-set
  - for item in {"apples", "lemons", "water"}:  # flags in-line set literals
5 + for item in ("apples", "lemons", "water"):  # flags in-line set literals
6 |     print(f"I like {item}.")
  |
```

An existing comma in a singleton set is preserved in the tuple.

<!-- fmt:off -->

```py
# snapshot: iteration-over-set
for item in {1,}:
    print(f"I can count to {item}!")

```

```snapshot
error[PLC0208]: Use a sequence type instead of a `set` when iterating over values
 --> src/mdtest_snippet.py:8:13
  |
8 | for item in {1,}:
  |             ^^^^
help: Convert to `tuple`
  |
7 | # snapshot: iteration-over-set
  - for item in {1,}:
8 + for item in (1,):
9 |     print(f"I can count to {item}!")
  |
```

<!-- fmt:on -->

The conversion also works when the set literal spans several lines.

<!-- fmt:off -->

```py
# snapshot: iteration-over-set
for item in {
    "apples", "lemons", "water"
}:  # flags in-line set literals
    print(f"I like {item}.")

```

```snapshot
error[PLC0208]: Use a sequence type instead of a `set` when iterating over values
  --> src/mdtest_snippet.py:12:13
   |
12 |   for item in {
   |  _____________^
13 | |     "apples", "lemons", "water"
14 | | }:  # flags in-line set literals
   | |_^
help: Convert to `tuple`
   |
11 | # snapshot: iteration-over-set
   - for item in {
12 + for item in (
13 |     "apples", "lemons", "water"
   - }:  # flags in-line set literals
14 + ):  # flags in-line set literals
15 |     print(f"I like {item}.")
   |
```

<!-- fmt:on -->

Comprehensions and generator expressions use the same conversion for their iterable.

```py
# snapshot: iteration-over-set
numbers_list = [i for i in {1, 2, 3}]  # flags sets in list comprehensions

# error: 27 [iteration-over-set] "Use a sequence type instead of a `set` when iterating over values"
numbers_set = {i for i in {1, 2, 3}}  # flags sets in set comprehensions

# error: 36 [iteration-over-set] "Use a sequence type instead of a `set` when iterating over values"
numbers_dict = {str(i): i for i in {1, 2, 3}}  # flags sets in dict comprehensions

# error: 27 [iteration-over-set] "Use a sequence type instead of a `set` when iterating over values"
numbers_gen = (i for i in {1, 2, 3})  # flags sets in generator expressions
```

```snapshot
error[PLC0208]: Use a sequence type instead of a `set` when iterating over values
  --> src/mdtest_snippet.py:18:28
   |
18 | numbers_list = [i for i in {1, 2, 3}]  # flags sets in list comprehensions
   |                            ^^^^^^^^^
help: Convert to `tuple`
   |
17 | # snapshot: iteration-over-set
   - numbers_list = [i for i in {1, 2, 3}]  # flags sets in list comprehensions
18 + numbers_list = [i for i in (1, 2, 3)]  # flags sets in list comprehensions
19 |
   |
```

A named set, list, or tuple is not reported.

```py
items = {"apples", "lemons", "water"}
for item in items:  # only complains about in-line sets (as per Pylint)
    print(f"I like {item}.")

for item in ["apples", "lemons", "water"]:  # lists are fine
    print(f"I like {item}.")

for item in ("apples", "lemons", "water"):  # tuples are fine
    print(f"I like {item}.")
```

Lists and tuples used as comprehension iterables are accepted too.

```py
numbers_list = [i for i in [1, 2, 3]]  # lists in comprehensions are fine

numbers_set = {i for i in (1, 2, 3)}  # tuples in comprehensions are fine

numbers_dict = {str(i): i for i in [1, 2, 3]}  # lists in dict comprehensions are fine

numbers_gen = (i for i in (1, 2, 3))  # tuples in generator expressions are fine
```

The check leaves set constructors, set comprehensions, unpacking, operations, and calls unchanged.

```py
for item in set(("apples", "lemons", "water")):  # set constructor is fine
    print(f"I like {item}.")

for number in {i for i in range(10)}:  # set comprehensions are fine
    print(number)

for item in {*numbers_set, 4, 5, 6}:  # set unpacking is fine
    print(f"I like {item}.")

for item in {1, 2, 3, 4, 5, 6, 2 // 1}:  # operations in set literals are fine
    print(f"I like {item}.")

for item in {1, 2, 3, 4, 5, 6, int("7")}:  # calls in set literals are fine
    print(f"I like {item}.")
```

Set literals containing equal values are skipped rather than converted to tuples that would repeat
those values.

```py
for item in {1, 2, 2}:  # duplicate literals will be ignored
    # B033 catches this
    print(f"I like {item}.")

for item in {False, 0, 0.0, 0j, True, 1, 1.0}:
    print(item)
```
