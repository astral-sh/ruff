# `blank-line-with-whitespace` (`W293`)

```toml
target-version = "py315"
lint.select = ["W293"]
lint.preview = false
```

## Whitespace inside multiline strings

Removing whitespace from a blank line inside a string changes the string value, so the fix is unsafe. This also applies to a class docstring with non-ASCII text ([#9323](https://github.com/astral-sh/ruff/issues/9323)).

<!-- fmt:off -->

```py
class Chassis(RobotModuleTemplate):
    # snapshot: blank-line-with-whitespace
    """底盘信息推送控制
    
    """\



```

```snapshot
error[W293]: Blank line contains whitespace
 --> src/mdtest_snippet.py:4:1
  |
4 |     
  | ^^^^
help: Remove whitespace from blank line
  |
3 |     """底盘信息推送控制
  -     
4 +
5 |     """\
  |
note: This is an unsafe fix and may change runtime behavior
```

A standalone multiline string receives the same unsafe fix.

```py
# snapshot: blank-line-with-whitespace
'''blank line with whitespace
 
inside a multiline string'''

```

```snapshot
error[W293]: Blank line contains whitespace
  --> src/mdtest_snippet.py:11:1
   |
11 |  
   | ^
help: Remove whitespace from blank line
   |
10 | '''blank line with whitespace
   -  
11 +
12 | inside a multiline string'''
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
