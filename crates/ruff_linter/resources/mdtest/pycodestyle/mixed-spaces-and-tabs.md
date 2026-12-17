# `mixed-spaces-and-tabs` (`E101`)

```toml
target-version = "py315"
lint.select = ["E101"]
```

## Consistent indentation

Indentation containing only spaces or only tabs is accepted.

```py
def func_all_spaces():
    # No error
    print("spaces")
```

<!-- markdownlint-disable MD010 -->

<!-- fmt:off -->

```py
def func_tabs():
    # No error
	print("tabs")
```

## Mixed indentation

Ruff highlights the complete indentation when spaces and tabs are mixed, whether the indentation starts with a tab or a space.

```py
def func_mixed_start_with_tab():
    # snapshot: mixed-spaces-and-tabs
	  print("mixed starts with tab")
```

```snapshot
error[E101]: Indentation contains mixed spaces and tabs
 --> src/mdtest_snippet.py:3:1
  |
3 |       print("mixed starts with tab")
  | ^^^^^^
```

```py
def func_mixed_start_with_space():
    # snapshot: mixed-spaces-and-tabs
 	  	  	   print("mixed starts with space")
```

```snapshot
error[E101]: Indentation contains mixed spaces and tabs
 --> src/mdtest_snippet.py:6:1
  |
6 |                     print("mixed starts with space")
  | ^^^^^^^^^^^^^^^^^^^^
```

```py
def xyz():
    # snapshot: mixed-spaces-and-tabs
   	print("xyz");
```

```snapshot
error[E101]: Indentation contains mixed spaces and tabs
 --> src/mdtest_snippet.py:9:1
  |
9 |        print("xyz");
  | ^^^^^^^
```

<!-- fmt:on -->

<!-- markdownlint-enable MD010 -->
