# `unnecessary-type-union` (`PYI055`)

```toml
target-version = "py315"
lint.select = ["PYI055"]
```

## Combining type members

Multiple `type[...]` members in a union can be combined into one `type` applied to the union of
their arguments. Qualified `builtins.type` references are normalized to `type`.

```pyi
import builtins
from typing import Union

# snapshot: unnecessary-type-union
s: builtins.type[int] | builtins.type[str] | builtins.type[complex]
```

```snapshot
error[PYI055]: Multiple `type` members in a union. Combine them into one, e.g., `type[int | str | complex]`.
 --> src/mdtest_snippet.pyi:5:4
  |
5 | s: builtins.type[int] | builtins.type[str] | builtins.type[complex]
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Combine multiple `type` members
  |
4 | # snapshot: unnecessary-type-union
  - s: builtins.type[int] | builtins.type[str] | builtins.type[complex]
5 + s: type[int | str | complex]
6 | # error: [unnecessary-type-union] "type[int | str | float]"
  |
```

```pyi
# error: [unnecessary-type-union] "type[int | str | float]"
t: type[int] | type[str] | type[float]
# error: [unnecessary-type-union] "type[int | str | complex]"
u: builtins.type[int] | type[str] | builtins.type[complex]
# snapshot: unnecessary-type-union
v: Union[type[float], type[complex]]
```

```snapshot
error[PYI055]: Multiple `type` members in a union. Combine them into one, e.g., `type[Union[float, complex]]`.
  --> src/mdtest_snippet.pyi:11:4
   |
11 | v: Union[type[float], type[complex]]
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Combine multiple `type` members
   |
10 | # snapshot: unnecessary-type-union
   - v: Union[type[float], type[complex]]
11 + v: type[Union[float, complex]]
12 | # snapshot: unnecessary-type-union
   |
```

Nested `Union` expressions are flattened while preserving the order of their type arguments.

```pyi
# snapshot: unnecessary-type-union
w: Union[type[Union[float, int]], type[complex]]
```

```snapshot
error[PYI055]: Multiple `type` members in a union. Combine them into one, e.g., `type[Union[Union[float, int], complex]]`.
  --> src/mdtest_snippet.pyi:13:4
   |
13 | w: Union[type[Union[float, int]], type[complex]]
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Combine multiple `type` members
   |
12 | # snapshot: unnecessary-type-union
   - w: Union[type[Union[float, int]], type[complex]]
13 + w: type[Union[Union[float, int], complex]]
14 | # error: [unnecessary-type-union] "type[Union[Union[float, int], complex]]"
   |
```

```pyi
# error: [unnecessary-type-union] "type[Union[Union[float, int], complex]]"
x: Union[Union[type[Union[float, int]], type[complex]]]
# error: [unnecessary-type-union] "type[Union[Union[float, int], complex]]"
y: Union[Union[Union[type[Union[float, int]], type[complex]]]]
# snapshot: unnecessary-type-union
z: Union[type[complex], Union[Union[type[Union[float, int]]]]]
```

```snapshot
error[PYI055]: Multiple `type` members in a union. Combine them into one, e.g., `type[Union[complex, Union[float, int]]]`.
  --> src/mdtest_snippet.pyi:19:4
   |
19 | z: Union[type[complex], Union[Union[type[Union[float, int]]]]]
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Combine multiple `type` members
   |
18 | # snapshot: unnecessary-type-union
   - z: Union[type[complex], Union[Union[type[Union[float, int]]]]]
19 + z: type[Union[complex, Union[float, int]]]
20 | # snapshot: unnecessary-type-union
   |
```

Other union members remain in place when type members are combined.

```pyi
# snapshot: unnecessary-type-union
def func(arg: type[int] | str | type[float]) -> None: ...
```

```snapshot
error[PYI055]: Multiple `type` members in a union. Combine them into one, e.g., `type[int | float]`.
  --> src/mdtest_snippet.pyi:21:15
   |
21 | def func(arg: type[int] | str | type[float]) -> None: ...
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Combine multiple `type` members
   |
20 | # snapshot: unnecessary-type-union
   - def func(arg: type[int] | str | type[float]) -> None: ...
21 + def func(arg: type[int | float] | str) -> None: ...
22 | x: type[int | str | float]
   |
```

Already combined members, ordinary unions, and malformed multi-argument `type` subscriptions are
accepted.

```pyi
x: type[int | str | float]
y: builtins.type[int | str | complex]
z: Union[float, complex]

def func(arg: type[int, float] | str) -> None: ...
```

## Assigned annotations and comments

The same fix applies to annotated assignments, including local variables. Removing comments within
the union makes the fix unsafe.

```pyi
from typing import Union

# snapshot: unnecessary-type-union
item: type[requests_mock.Mocker] | type[httpretty] = requests_mock.Mocker
```

```snapshot
error[PYI055]: Multiple `type` members in a union. Combine them into one, e.g., `type[requests_mock.Mocker | httpretty]`.
 --> src/mdtest_snippet.pyi:4:7
  |
4 | item: type[requests_mock.Mocker] | type[httpretty] = requests_mock.Mocker
  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Combine multiple `type` members
  |
3 | # snapshot: unnecessary-type-union
  - item: type[requests_mock.Mocker] | type[httpretty] = requests_mock.Mocker
4 + item: type[requests_mock.Mocker | httpretty] = requests_mock.Mocker
5 | def func():
  |
```

<!-- fmt:off -->

```pyi
def func():
    # snapshot: unnecessary-type-union
    item: type[requests_mock.Mocker] | type[httpretty] | type[str] = requests_mock.Mocker
    # snapshot: unnecessary-type-union
    item2: Union[type[requests_mock.Mocker], type[httpretty], type[str]] = requests_mock.Mocker
    # snapshot: unnecessary-type-union
    item3: Union[  # comment
        type[requests_mock.Mocker], # another comment
        type[httpretty], type[str]] = requests_mock.Mocker
```

```snapshot
error[PYI055]: Multiple `type` members in a union. Combine them into one, e.g., `type[requests_mock.Mocker | httpretty | str]`.
 --> src/mdtest_snippet.pyi:7:11
  |
7 |     item: type[requests_mock.Mocker] | type[httpretty] | type[str] = requests_mock.Mocker
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Combine multiple `type` members
  |
6 |     # snapshot: unnecessary-type-union
  -     item: type[requests_mock.Mocker] | type[httpretty] | type[str] = requests_mock.Mocker
7 +     item: type[requests_mock.Mocker | httpretty | str] = requests_mock.Mocker
8 |     # snapshot: unnecessary-type-union
  |


error[PYI055]: Multiple `type` members in a union. Combine them into one, e.g., `type[Union[requests_mock.Mocker, httpretty, str]]`.
 --> src/mdtest_snippet.pyi:9:12
  |
9 |     item2: Union[type[requests_mock.Mocker], type[httpretty], type[str]] = requests_mock.Mocker
  |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Combine multiple `type` members
   |
8  |     # snapshot: unnecessary-type-union
   -     item2: Union[type[requests_mock.Mocker], type[httpretty], type[str]] = requests_mock.Mocker
9  +     item2: type[Union[requests_mock.Mocker, httpretty, str]] = requests_mock.Mocker
10 |     # snapshot: unnecessary-type-union
   |


error[PYI055]: Multiple `type` members in a union. Combine them into one, e.g., `type[Union[requests_mock.Mocker, httpretty, str]]`.
  --> src/mdtest_snippet.pyi:11:12
   |
11 |       item3: Union[  # comment
   |  ____________^
12 | |         type[requests_mock.Mocker], # another comment
13 | |         type[httpretty], type[str]] = requests_mock.Mocker
   | |___________________________________^
help: Combine multiple `type` members
   |
10 |     # snapshot: unnecessary-type-union
   -     item3: Union[  # comment
   -         type[requests_mock.Mocker], # another comment
   -         type[httpretty], type[str]] = requests_mock.Mocker
11 +     item3: type[Union[requests_mock.Mocker, httpretty, str]] = requests_mock.Mocker
12 | w: Union[type[float, int], type[complex]]
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Malformed `type` subscriptions remain accepted even when they are nested inside `Union`.

```pyi
w: Union[type[float, int], type[complex]]
x: Union[Union[type[float, int], type[complex]]]
y: Union[Union[Union[type[float, int], type[complex]]]]
z: Union[type[complex], Union[Union[type[float, int]]]]
```
