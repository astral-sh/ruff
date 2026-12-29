# Mixing spaces and tabs

```toml
[[case]]
name = "four-spaces"
indent-style = "space"
indent-width = 4

[[case]]
name = "two-spaces"
indent-style = "space"
indent-width = 2

[[case]]
name = "tabs"
indent-style = "tab"
```

The first suppressed statement starts with a space and a tab. We replace the first two
indentation characters on each logical line, so `pass` and `more` keep the same extra tab and
space. The continuation line `not_fixed` stays at column zero.

```py
def test():
 # fmt: off
 	a_very_small_indent
 	(
not_fixed
 )

 	if True:
# Fun tab, space, tab, space. Followed by space, tab, tab, space
	 	 pass
 		 more
 	else:
  	   other
 # fmt: on

```

```py {data-mdtest="snapshot"}
# --- four-spaces
def test():
    # fmt: off
    a_very_small_indent
    (
not_fixed
 )

    if True:
    # Fun tab, space, tab, space. Followed by space, tab, tab, space
    	 pass
    	 more
    else:
    	   other


# fmt: on

# --- two-spaces
def test():
  # fmt: off
  a_very_small_indent
  (
not_fixed
 )

  if True:
  # Fun tab, space, tab, space. Followed by space, tab, tab, space
  	 pass
  	 more
  else:
  	   other


# fmt: on

# --- tabs
def test():
	# fmt: off
	a_very_small_indent
	(
not_fixed
 )

	if True:
	# Fun tab, space, tab, space. Followed by space, tab, tab, space
		 pass
		 more
	else:
		   other


# fmt: on
```
