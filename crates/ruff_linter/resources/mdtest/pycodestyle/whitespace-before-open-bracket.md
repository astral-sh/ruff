# `whitespace-before-open-bracket` (`E211`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["E211"]
```

Whitespace before a call or subscription bracket is reported. The fix removes only that whitespace.

<!-- fmt:off -->

## Calls and subscriptions

The messages distinguish parentheses from square brackets, and each occurrence is fixed independently.

```py
# snapshot: whitespace-before-open-bracket
spam (1)
# snapshot: whitespace-before-open-bracket
# snapshot: whitespace-before-open-bracket
dict ['key'] = list [index]
# error: 12 [whitespace-before-open-bracket] "Whitespace before '['"
dict['key'] ['subkey'] = list[index]
spam(1)
dict['key'] = list[index]
```

```snapshot
error[E211]: Whitespace before '('
 --> src/mdtest_snippet.py:2:5
  |
2 | spam (1)
  |     ^
help: Removed whitespace before '('
  |
1 | # snapshot: whitespace-before-open-bracket
  - spam (1)
2 + spam(1)
3 | # snapshot: whitespace-before-open-bracket
  |


error[E211]: Whitespace before '['
 --> src/mdtest_snippet.py:5:5
  |
5 | dict ['key'] = list [index]
  |     ^
help: Removed whitespace before '['
  |
4 | # snapshot: whitespace-before-open-bracket
  - dict ['key'] = list [index]
5 + dict['key'] = list [index]
6 | # error: 12 [whitespace-before-open-bracket] "Whitespace before '['"
  |


error[E211]: Whitespace before '['
 --> src/mdtest_snippet.py:5:20
  |
5 | dict ['key'] = list [index]
  |                    ^
help: Removed whitespace before '['
  |
4 | # snapshot: whitespace-before-open-bracket
  - dict ['key'] = list [index]
5 + dict ['key'] = list[index]
6 | # error: 12 [whitespace-before-open-bracket] "Whitespace before '['"
  |
```

## Definitions and nested calls

A space before class bases is accepted, while function signatures and calls within the body are checked.

```py
# This is not prohibited by PEP8, but avoid it.
class Foo (Bar, Baz):
    pass


# snapshot: whitespace-before-open-bracket
def fetch_name () -> Union[str, None]:
    """Fetch name from --person-name in sys.argv.

   Returns:
        name of the person if available, otherwise None
    """
    test = len(5)
    Logger.info(test)
    # test commented code
    # Logger.info("test code")
    # error: 19 [whitespace-before-open-bracket] "Whitespace before '('"
    # error: 27 [whitespace-before-open-bracket] "Whitespace before '('"
    for i in range (0, len (sys.argv)) :
        if sys.argv[i] == "--name" :
            return sys.argv[i + 1]
    return None
```

```snapshot
error[E211]: Whitespace before '('
 --> src/mdtest_snippet.py:7:15
  |
7 | def fetch_name () -> Union[str, None]:
  |               ^
help: Removed whitespace before '('
  |
6 | # snapshot: whitespace-before-open-bracket
  - def fetch_name () -> Union[str, None]:
7 + def fetch_name() -> Union[str, None]:
8 |     """Fetch name from --person-name in sys.argv.
  |
```

<!-- fmt:on -->
