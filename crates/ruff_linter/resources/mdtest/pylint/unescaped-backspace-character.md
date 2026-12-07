# `unescaped-backspace-character` (`PLE2510`)

## Before Python 3.12

```toml
target-version = "py39"

[lint]
select = ["PLE2510"]
```

### Replacement fields

Fixes are suppressed when replacing the backspace would introduce an escape sequence into an
f-string replacement field. A nested f-string's literal text is still part of an outer replacement
field.

```py
replacement_field = f"{''}"  # snapshot: unescaped-backspace-character
nested_f_string = f"{f'hello'}"  # snapshot: unescaped-backspace-character
```

```snapshot
error[PLE2510]: Invalid unescaped character backspace, use "\b" instead
 --> src/mdtest_snippet.py:1:25
  |
1 | replacement_field = f"{'␈'}"  # snapshot: unescaped-backspace-character
  |                         ^
help: Replace with escape sequence


error[PLE2510]: Invalid unescaped character backspace, use "\b" instead
 --> src/mdtest_snippet.py:2:29
  |
2 | nested_f_string = f"{f'hello␈'}"  # snapshot: unescaped-backspace-character
  |                             ^
help: Replace with escape sequence
```

### Format specs and literal parts

However, escapes are valid in format specs and literal f-string text:

```py
format_spec = f"{value:}"  # snapshot: unescaped-backspace-character
f_string_literal = f"hello"  # snapshot: unescaped-backspace-character
```

```snapshot
error[PLE2510]: Invalid unescaped character backspace, use "\b" instead
 --> src/mdtest_snippet.py:1:24
  |
1 | format_spec = f"{value:␈}"  # snapshot: unescaped-backspace-character
  |                        ^
help: Replace with escape sequence
  |
  - format_spec = f"{value:␈}"  # snapshot: unescaped-backspace-character
1 + format_spec = f"{value:\b}"  # snapshot: unescaped-backspace-character
2 | f_string_literal = f"hello␈"  # snapshot: unescaped-backspace-character
  |


error[PLE2510]: Invalid unescaped character backspace, use "\b" instead
 --> src/mdtest_snippet.py:2:27
  |
2 | f_string_literal = f"hello␈"  # snapshot: unescaped-backspace-character
  |                           ^
help: Replace with escape sequence
  |
1 | format_spec = f"{value:␈}"  # snapshot: unescaped-backspace-character
  - f_string_literal = f"hello␈"  # snapshot: unescaped-backspace-character
2 + f_string_literal = f"hello\b"  # snapshot: unescaped-backspace-character
  |
```

## Python 3.12 and later

```toml
target-version = "py312"

[lint]
select = ["PLE2510"]
```

PEP 701 permits escape sequences in replacement fields, so all of these fixes are available.

```py
replacement_field = f"{''}"  # snapshot: unescaped-backspace-character
format_spec = f"{value:}"  # snapshot: unescaped-backspace-character
f_string_literal = f"hello"  # snapshot: unescaped-backspace-character
nested_f_string = f"{f'hello'}"  # snapshot: unescaped-backspace-character
```

```snapshot
error[PLE2510]: Invalid unescaped character backspace, use "\b" instead
 --> src/mdtest_snippet.py:1:25
  |
1 | replacement_field = f"{'␈'}"  # snapshot: unescaped-backspace-character
  |                         ^
help: Replace with escape sequence
  |
  - replacement_field = f"{'␈'}"  # snapshot: unescaped-backspace-character
1 + replacement_field = f"{'\b'}"  # snapshot: unescaped-backspace-character
2 | format_spec = f"{value:␈}"  # snapshot: unescaped-backspace-character
  |


error[PLE2510]: Invalid unescaped character backspace, use "\b" instead
 --> src/mdtest_snippet.py:2:24
  |
2 | format_spec = f"{value:␈}"  # snapshot: unescaped-backspace-character
  |                        ^
help: Replace with escape sequence
  |
1 | replacement_field = f"{'␈'}"  # snapshot: unescaped-backspace-character
  - format_spec = f"{value:␈}"  # snapshot: unescaped-backspace-character
2 + format_spec = f"{value:\b}"  # snapshot: unescaped-backspace-character
3 | f_string_literal = f"hello␈"  # snapshot: unescaped-backspace-character
  |


error[PLE2510]: Invalid unescaped character backspace, use "\b" instead
 --> src/mdtest_snippet.py:3:27
  |
3 | f_string_literal = f"hello␈"  # snapshot: unescaped-backspace-character
  |                           ^
help: Replace with escape sequence
  |
2 | format_spec = f"{value:␈}"  # snapshot: unescaped-backspace-character
  - f_string_literal = f"hello␈"  # snapshot: unescaped-backspace-character
3 + f_string_literal = f"hello\b"  # snapshot: unescaped-backspace-character
4 | nested_f_string = f"{f'hello␈'}"  # snapshot: unescaped-backspace-character
  |


error[PLE2510]: Invalid unescaped character backspace, use "\b" instead
 --> src/mdtest_snippet.py:4:29
  |
4 | nested_f_string = f"{f'hello␈'}"  # snapshot: unescaped-backspace-character
  |                             ^
help: Replace with escape sequence
  |
3 | f_string_literal = f"hello␈"  # snapshot: unescaped-backspace-character
  - nested_f_string = f"{f'hello␈'}"  # snapshot: unescaped-backspace-character
4 + nested_f_string = f"{f'hello\b'}"  # snapshot: unescaped-backspace-character
  |
```

## Recovery after unterminated strings

```toml
target-version = "py315"
lint.select = ["PLE2510"]
```

Ruff reports literal backspace characters in both complete and unterminated strings, including after earlier syntax errors. Parser errors are reported separately, and no fix is offered in this malformed module.

<!-- fmt:off -->

```py
# Before any syntax error
# snapshot: unescaped-backspace-character
b = ''
# Unterminated string
# snapshot: invalid-syntax
# snapshot: unescaped-backspace-character
b = '
# snapshot: unescaped-backspace-character
b = ''
# Unterminated f-string
# snapshot: invalid-syntax
# snapshot: unescaped-backspace-character
# snapshot: invalid-syntax
b = f'
# snapshot: unescaped-backspace-character
b = f''
# Implicitly concatenated
# snapshot: unescaped-backspace-character
# snapshot: unescaped-backspace-character
# snapshot: invalid-syntax
# snapshot: unescaped-backspace-character
b = '' f'' '

```

```snapshot
error[PLE2510]: Invalid unescaped character backspace, use "\b" instead
 --> src/mdtest_snippet.py:3:6
  |
3 | b = '␈'
  |      ^
help: Replace with escape sequence


error[invalid-syntax]: missing closing quote in string literal
 --> src/mdtest_snippet.py:7:5
  |
7 | b = '␈
  |     ^^


error[PLE2510]: Invalid unescaped character backspace, use "\b" instead
 --> src/mdtest_snippet.py:7:6
  |
7 | b = '␈
  |      ^
help: Replace with escape sequence


error[PLE2510]: Invalid unescaped character backspace, use "\b" instead
 --> src/mdtest_snippet.py:9:6
  |
9 | b = '␈'
  |      ^
help: Replace with escape sequence


error[invalid-syntax]: f-string: unterminated string
  --> src/mdtest_snippet.py:14:7
   |
14 | b = f'␈
   |       ^


error[PLE2510]: Invalid unescaped character backspace, use "\b" instead
  --> src/mdtest_snippet.py:14:7
   |
14 | b = f'␈
   |       ^
help: Replace with escape sequence


error[invalid-syntax]: Expected FStringEnd, found newline
  --> src/mdtest_snippet.py:14:8
   |
14 | b = f'␈
   |        ^


error[PLE2510]: Invalid unescaped character backspace, use "\b" instead
  --> src/mdtest_snippet.py:16:7
   |
16 | b = f'␈'
   |       ^
help: Replace with escape sequence


error[PLE2510]: Invalid unescaped character backspace, use "\b" instead
  --> src/mdtest_snippet.py:22:6
   |
22 | b = '␈' f'␈' '␈
   |      ^
help: Replace with escape sequence


error[PLE2510]: Invalid unescaped character backspace, use "\b" instead
  --> src/mdtest_snippet.py:22:11
   |
22 | b = '␈' f'␈' '␈
   |           ^
help: Replace with escape sequence


error[invalid-syntax]: missing closing quote in string literal
  --> src/mdtest_snippet.py:22:14
   |
22 | b = '␈' f'␈' '␈
   |              ^^


error[PLE2510]: Invalid unescaped character backspace, use "\b" instead
  --> src/mdtest_snippet.py:22:15
   |
22 | b = '␈' f'␈' '␈
   |               ^
help: Replace with escape sequence
```

<!-- fmt:on -->
