# `indented-form-feed` (`RUF054`)

```toml
target-version = "py315"
lint.select = ["RUF054"]
lint.preview = true
```

## Indentation and accepted form feeds

Ruff reports a form feed after spaces or tabs in indentation, even on an otherwise blank line.
Form feeds at the start of a line or after a statement are accepted.

<!-- markdownlint-disable MD010 -->

<!-- fmt:off -->

```py
############# Warning ############
# This file contains form feeds. #
############# Warning ############


# Errors

# snapshot: indented-form-feed
 

# snapshot: indented-form-feed
		

def _():
	# snapshot: indented-form-feed
		pass

if False:
    print('F')
    # snapshot: indented-form-feed
    print('T')


# No errors





  

def _():
    pass

def f():
	pass 

```

```snapshot
error[RUF054]: Indented form feed
 --> src/mdtest_snippet.py:9:2
  |
9 |  ␌
  |  ^
help: Remove form feed


error[RUF054]: Indented form feed
  --> src/mdtest_snippet.py:12:3
   |
12 |         ␌
   |         ^
help: Remove form feed


error[RUF054]: Indented form feed
  --> src/mdtest_snippet.py:16:2
   |
16 |     ␌    pass
   |     ^
help: Remove form feed


error[RUF054]: Indented form feed
  --> src/mdtest_snippet.py:21:5
   |
21 |     ␌print('T')
   |     ^
help: Remove form feed
```

<!-- fmt:on -->

<!-- markdownlint-enable MD010 -->
