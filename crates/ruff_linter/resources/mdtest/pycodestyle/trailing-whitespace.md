# `trailing-whitespace` (`W291`)

```toml
target-version = "py315"
lint.select = ["W291"]
lint.preview = false
```

<!-- fmt:off -->

## Multiline string contents

Removing a space from a string's contents changes its value, so the fix is unsafe. The same applies to a multiline f-string.

```py
# snapshot: trailing-whitespace
'''trailing whitespace 
inside a multiline string'''

```

```snapshot
error[W291]: Trailing whitespace
 --> src/mdtest_snippet.py:2:23
  |
2 | '''trailing whitespace 
  |                       ^
help: Remove trailing whitespace
  |
1 | # snapshot: trailing-whitespace
  - '''trailing whitespace 
2 + '''trailing whitespace
3 | inside a multiline string'''
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: trailing-whitespace
f'''trailing whitespace 
inside a multiline f-string'''

```

```snapshot
error[W291]: Trailing whitespace
 --> src/mdtest_snippet.py:6:24
  |
6 | f'''trailing whitespace 
  |                        ^
help: Remove trailing whitespace
  |
5 | # snapshot: trailing-whitespace
  - f'''trailing whitespace 
6 + f'''trailing whitespace
7 | inside a multiline f-string'''
  |
note: This is an unsafe fix and may change runtime behavior
```

## F-string replacement fields

Whitespace after the opening brace or within the expression is not part of the string's value; removing it is safe.

```py
# snapshot: trailing-whitespace
f'abc { 
    1 + 2
}'

```

```snapshot
error[W291]: Trailing whitespace
 --> src/mdtest_snippet.py:2:8
  |
2 | f'abc { 
  |        ^
help: Remove trailing whitespace
  |
1 | # snapshot: trailing-whitespace
  - f'abc { 
2 + f'abc {
3 |     1 + 2
  |
```

```py
f'abc {
    # snapshot: trailing-whitespace
    1 + 2 
}'

```

```snapshot
error[W291]: Trailing whitespace
 --> src/mdtest_snippet.py:8:10
  |
8 |     1 + 2 
  |          ^
help: Remove trailing whitespace
  |
7 |     # snapshot: trailing-whitespace
  -     1 + 2 
8 +     1 + 2
9 | }'
  |
```

<!-- fmt:on -->
