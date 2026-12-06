# `unnecessary-paren-on-raise-exception` (`RSE102`) fix whitespace

```toml
target-version = "py315"
lint.select = ["RSE102"]
```

## Removing parentheses after a space

The closing parenthesis immediately precedes a newline. Removing the call leaves exactly the original space between the exception and its parentheses.

<!-- fmt:off -->

```py
# snapshot: unnecessary-paren-on-raise-exception
raise TypeError ()

```

```snapshot
error[RSE102]: Unnecessary parentheses on raised exception
 --> src/mdtest_snippet.py:2:17
  |
2 | raise TypeError ()
  |                 ^^
help: Remove unnecessary parentheses
  |
1 | # snapshot: unnecessary-paren-on-raise-exception
  - raise TypeError ()
2 + raise TypeError 
  |
```

<!-- fmt:on -->

## Multiline parentheses

The same space remains when the parentheses span multiple lines.

<!-- fmt:off -->

```py
# snapshot: unnecessary-paren-on-raise-exception
raise (TypeError) (

)

```

```snapshot
error[RSE102]: Unnecessary parentheses on raised exception
 --> src/mdtest_snippet.py:2:19
  |
2 |   raise (TypeError) (
  |  ___________________^
3 | |
4 | | )
  | |_^
help: Remove unnecessary parentheses
  |
1 | # snapshot: unnecessary-paren-on-raise-exception
  - raise (TypeError) (
  -
  - )
2 + raise (TypeError) 
  |
```

<!-- fmt:on -->
