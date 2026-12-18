# `static-key-dict-comprehension` (`B035`)

```toml
target-version = "py315"
lint.select = ["B035"]
```

## Keys that depend on the iteration

A dictionary-comprehension key normally depends on a loop variable or on a name bound by its
condition. Other expressions that incorporate the loop variable are not static either.

```py
data = ["some", "Data"]
constant = 5

# OK
{value: value.upper() for value in data}
{value.lower(): value.upper() for value in data}
{v: v * v for v in range(10)}
{(0, "a", v): v * v for v in range(10)}  # Tuple with variable
{constant: value.upper() for value in data for constant in data}
{value.attribute: value.upper() for value in data for constant in data}
{constant[value]: value.upper() for value in data for constant in data}
{value[constant]: value.upper() for value in data for constant in data}
{
    local_id: token
    for token in tokens
    if (local_id := _extract_local_id(token)) is not None
}
{key: kwargs.get(key) for key in kwargs.keys() if not params.get(key)}
```

Ruff reports keys that do not depend on the comprehension’s loop variables, including literals
and names unrelated to the iteration. It highlights the complete key, including compound,
attribute, and subscript expressions.

```py
# snapshot: static-key-dict-comprehension
{"key": value.upper() for value in data}
# snapshot: static-key-dict-comprehension
{True: value.upper() for value in data}
# snapshot: static-key-dict-comprehension
{0: value.upper() for value in data}
# snapshot: static-key-dict-comprehension
{(1, "a"): value.upper() for value in data}  # Constant tuple
# snapshot: static-key-dict-comprehension
{constant: value.upper() for value in data}
# snapshot: static-key-dict-comprehension
{constant + constant: value.upper() for value in data}
# snapshot: static-key-dict-comprehension
{constant.attribute: value.upper() for value in data}
# snapshot: static-key-dict-comprehension
{constant[0]: value.upper() for value in data}
# snapshot: static-key-dict-comprehension
{tokens: token for token in tokens}
```

```snapshot
error[B035]: Dictionary comprehension uses static key: `"key"`
  --> src/mdtest_snippet.py:20:2
   |
20 | {"key": value.upper() for value in data}
   |  ^^^^^


error[B035]: Dictionary comprehension uses static key: `True`
  --> src/mdtest_snippet.py:22:2
   |
22 | {True: value.upper() for value in data}
   |  ^^^^


error[B035]: Dictionary comprehension uses static key: `0`
  --> src/mdtest_snippet.py:24:2
   |
24 | {0: value.upper() for value in data}
   |  ^


error[B035]: Dictionary comprehension uses static key: `(1, "a")`
  --> src/mdtest_snippet.py:26:2
   |
26 | {(1, "a"): value.upper() for value in data}  # Constant tuple
   |  ^^^^^^^^


error[B035]: Dictionary comprehension uses static key: `constant`
  --> src/mdtest_snippet.py:28:2
   |
28 | {constant: value.upper() for value in data}
   |  ^^^^^^^^


error[B035]: Dictionary comprehension uses static key: `constant + constant`
  --> src/mdtest_snippet.py:30:2
   |
30 | {constant + constant: value.upper() for value in data}
   |  ^^^^^^^^^^^^^^^^^^^


error[B035]: Dictionary comprehension uses static key: `constant.attribute`
  --> src/mdtest_snippet.py:32:2
   |
32 | {constant.attribute: value.upper() for value in data}
   |  ^^^^^^^^^^^^^^^^^^


error[B035]: Dictionary comprehension uses static key: `constant[0]`
  --> src/mdtest_snippet.py:34:2
   |
34 | {constant[0]: value.upper() for value in data}
   |  ^^^^^^^^^^^


error[B035]: Dictionary comprehension uses static key: `tokens`
  --> src/mdtest_snippet.py:36:2
   |
36 | {tokens: token for token in tokens}
   |  ^^^^^^
```

## Python 3.15 dictionary unpacking

Unpacking each dictionary in a Python 3.15 dictionary comprehension does not use a static key.

```py
dicts = [{"key": "value"}]

# OK
{**dictionary for dictionary in dicts}
```
