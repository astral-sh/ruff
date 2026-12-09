# `typing-text-str-alias` (`UP019`)

```toml
target-version = "py315"
lint.select = ["UP019"]
```

## Deprecated text annotations

`typing.Text` is deprecated in favor of the builtin `str`. The fix replaces imported and qualified
references with `str`.

```py
import typing
import typing as Hello
from typing import Text
from typing import Text as Goodbye


# snapshot: typing-text-str-alias
def print_word(word: Text) -> None:
    print(word)
```

```snapshot
error[UP019]: `typing.Text` is deprecated, use `str`
 --> src/mdtest_snippet.py:8:22
  |
8 | def print_word(word: Text) -> None:
  |                      ^^^^
help: Replace with `str`
  |
7 | # snapshot: typing-text-str-alias
  - def print_word(word: Text) -> None:
8 + def print_word(word: str) -> None:
9 |     print(word)
  |
```

```py
# snapshot: typing-text-str-alias
def print_second_word(word: typing.Text) -> None:
    print(word)
```

```snapshot
error[UP019]: `typing.Text` is deprecated, use `str`
  --> src/mdtest_snippet.py:11:29
   |
11 | def print_second_word(word: typing.Text) -> None:
   |                             ^^^^^^^^^^^
help: Replace with `str`
   |
10 | # snapshot: typing-text-str-alias
   - def print_second_word(word: typing.Text) -> None:
11 + def print_second_word(word: str) -> None:
12 |     print(word)
   |
```

```py
# snapshot: typing-text-str-alias
def print_third_word(word: Hello.Text) -> None:
    print(word)
```

```snapshot
error[UP019]: `typing.Text` is deprecated, use `str`
  --> src/mdtest_snippet.py:14:28
   |
14 | def print_third_word(word: Hello.Text) -> None:
   |                            ^^^^^^^^^^
help: Replace with `str`
   |
13 | # snapshot: typing-text-str-alias
   - def print_third_word(word: Hello.Text) -> None:
14 + def print_third_word(word: str) -> None:
15 |     print(word)
   |
```

```py
# snapshot: typing-text-str-alias
def print_fourth_word(word: Goodbye) -> None:
    print(word)
```

```snapshot
error[UP019]: `typing.Text` is deprecated, use `str`
  --> src/mdtest_snippet.py:17:29
   |
17 | def print_fourth_word(word: Goodbye) -> None:
   |                             ^^^^^^^
help: Replace with `str`
   |
16 | # snapshot: typing-text-str-alias
   - def print_fourth_word(word: Goodbye) -> None:
17 + def print_fourth_word(word: str) -> None:
18 |     print(word)
   |
```

`typing_extensions.Text` has the same replacement, including module and imported aliases.

```py
import typing_extensions
import typing_extensions as TypingExt
from typing_extensions import Text as TextAlias


# snapshot: typing-text-str-alias
def print_fifth_word(word: typing_extensions.Text) -> None:
    print(word)
```

```snapshot
error[UP019]: `typing_extensions.Text` is deprecated, use `str`
  --> src/mdtest_snippet.py:25:28
   |
25 | def print_fifth_word(word: typing_extensions.Text) -> None:
   |                            ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `str`
   |
24 | # snapshot: typing-text-str-alias
   - def print_fifth_word(word: typing_extensions.Text) -> None:
25 + def print_fifth_word(word: str) -> None:
26 |     print(word)
   |
```

```py
# snapshot: typing-text-str-alias
def print_sixth_word(word: TypingExt.Text) -> None:
    print(word)
```

```snapshot
error[UP019]: `typing_extensions.Text` is deprecated, use `str`
  --> src/mdtest_snippet.py:28:28
   |
28 | def print_sixth_word(word: TypingExt.Text) -> None:
   |                            ^^^^^^^^^^^^^^
help: Replace with `str`
   |
27 | # snapshot: typing-text-str-alias
   - def print_sixth_word(word: TypingExt.Text) -> None:
28 + def print_sixth_word(word: str) -> None:
29 |     print(word)
   |
```

```py
# snapshot: typing-text-str-alias
def print_seventh_word(word: TextAlias) -> None:
    print(word)
```

```snapshot
error[UP019]: `typing_extensions.Text` is deprecated, use `str`
  --> src/mdtest_snippet.py:31:30
   |
31 | def print_seventh_word(word: TextAlias) -> None:
   |                              ^^^^^^^^^
help: Replace with `str`
   |
30 | # snapshot: typing-text-str-alias
   - def print_seventh_word(word: TextAlias) -> None:
31 + def print_seventh_word(word: str) -> None:
32 |     print(word)
   |
```
