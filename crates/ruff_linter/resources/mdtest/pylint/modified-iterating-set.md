# `modified-iterating-set` (`PLE4703`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["PLE4703"]
```

## Mutation during iteration

Modifying a set while iterating over it is reported. The unsafe fix iterates over a copy.

```py
nums = {1, 2, 3}
# snapshot: modified-iterating-set
for num in nums:
    nums.add(num + 1)
```

```snapshot
error[PLE4703]: Iterated set `nums` is modified within the `for` loop
 --> src/mdtest_snippet.py:3:1
  |
3 | / for num in nums:
4 | |     nums.add(num + 1)
  | |_____________________^
help: Iterate over a copy of `nums`
  |
2 | # snapshot: modified-iterating-set
  - for num in nums:
3 + for num in nums.copy():
4 |     nums.add(num + 1)
  |
note: This is an unsafe fix and may change runtime behavior
```

The same check covers other mutating set methods.

```py
animals = {"dog", "cat", "cow"}
# error: 1 [modified-iterating-set]
for animal in animals:
    animals.pop("cow")

fruits = {"apple", "orange", "grape"}
# error: 1 [modified-iterating-set]
for fruit in fruits:
    fruits.clear()

planets = {"mercury", "venus", "earth"}
# error: 1 [modified-iterating-set]
for planet in planets:
    planets.discard("mercury")

colors = {"red", "green", "blue"}
# error: 1 [modified-iterating-set]
for color in colors:
    colors.remove("red")
```

A mutation nested beneath a conditional is also reported.

```py
odds = {1, 3, 5}
# snapshot: modified-iterating-set
for num in odds:
    if num > 1:
        odds.add(num + 1)
```

```snapshot
error[PLE4703]: Iterated set `odds` is modified within the `for` loop
  --> src/mdtest_snippet.py:26:1
   |
26 | / for num in odds:
27 | |     if num > 1:
28 | |         odds.add(num + 1)
   | |_________________________^
help: Iterate over a copy of `odds`
   |
25 | # snapshot: modified-iterating-set
   - for num in odds:
26 + for num in odds.copy():
27 |     if num > 1:
   |
note: This is an unsafe fix and may change runtime behavior
```

Iterating over a copy and mutating a different set are accepted. In the nested-function example,
`add_color` modifies the global `colors`, not the local set being iterated.

```py
nums = {1, 2, 3}
for num in nums.copy():
    nums.add(nums + 3)

animals = {"dog", "cat", "cow"}
for animal in animals:
    print(animals - {animal})

fruits = {"apple", "orange", "grape"}
temp_fruits = set()
for fruit in fruits:
    temp_fruits.add(fruit)
    temp_fruits.remove(fruit)
    temp_fruits.clear(fruit)

colors = {"red", "green", "blue"}


def add_colors():
    colors = {"cyan", "magenta", "yellow"}
    for color in colors:

        def add_color():
            global colors
            colors.add(color)

        add_color()


add_colors()
print(colors)
```
