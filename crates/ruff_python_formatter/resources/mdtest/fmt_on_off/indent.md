# Indentation inside a suppressed region

```toml
[[case]]
name = "four-spaces"
indent-style = "space"
indent-width = 4

[[case]]
name = "one-space"
indent-style = "space"
indent-width = 1

[[case]]
name = "tabs"
indent-style = "tab"
```

When the surrounding indentation changes, we need to move the suppressed statements with their
suite.

## Indentation relative to the enclosing suite

We move the under-indented comment into the nested function. Inside the suppressed parentheses,
`not_fixed` and `expressions` both stay in the first column.

```py
def test():
 # fmt: off
 a_very_small_indent
 (
not_fixed
 )

 if True:
  pass
  more
 # fmt: on

 formatted

 def test():
  a_small_indent
  # fmt: off
# fix under-indented comments
  (or_the_inner_expression +
expressions
   )

  if True:
   pass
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
     pass
     more
    # fmt: on

    formatted

    def test():
        a_small_indent
        # fmt: off
        # fix under-indented comments
        (or_the_inner_expression +
expressions
   )

        if True:
         pass
        # fmt: on

# --- one-space
def test():
 # fmt: off
 a_very_small_indent
 (
not_fixed
 )

 if True:
  pass
  more
 # fmt: on

 formatted

 def test():
  a_small_indent
  # fmt: off
  # fix under-indented comments
  (or_the_inner_expression +
expressions
   )

  if True:
   pass
  # fmt: on

# --- tabs
def test():
	# fmt: off
	a_very_small_indent
	(
not_fixed
 )

	if True:
	 pass
	 more
	# fmt: on

	formatted

	def test():
		a_small_indent
		# fmt: off
		# fix under-indented comments
		(or_the_inner_expression +
expressions
   )

		if True:
		 pass
		# fmt: on
```

## A directive in a nested suite

A `# fmt: on` inside the function doesn’t end a suppressed region that started at module
scope.

```py
# fmt: off
def test():
  pass

  # It is necessary to indent comments because the following fmt: on comment because it otherwise becomes a trailing comment
  # of the `test` function if the "proper" indentation is larger than 2 spaces.
  # fmt: on

disabled +  formatting;

# fmt: on

formatted;
```

```py {data-mdtest="snapshot"}
# fmt: off
def test():
  pass

  # It is necessary to indent comments because the following fmt: on comment because it otherwise becomes a trailing comment
  # of the `test` function if the "proper" indentation is larger than 2 spaces.
  # fmt: on

disabled +  formatting;

# fmt: on

formatted
```

## Multiline strings

Only the indentation outside the string can change without affecting the value.

```py
def test():
  pass
  # fmt: off
  """A multiline strings
      that should not get formatted"""

  "A single quoted multiline \
       string"

  disabled +  formatting;

# fmt: on

formatted;
```

```py {data-mdtest="snapshot"}
# --- four-spaces
def test():
    pass
    # fmt: off
    """A multiline strings
      that should not get formatted"""

    "A single quoted multiline \
       string"

    disabled +  formatting;


# fmt: on

formatted

# --- one-space
def test():
 pass
 # fmt: off
 """A multiline strings
      that should not get formatted"""

 "A single quoted multiline \
       string"

 disabled +  formatting;


# fmt: on

formatted

# --- tabs
def test():
	pass
	# fmt: off
	"""A multiline strings
      that should not get formatted"""

	"A single quoted multiline \
       string"

	disabled +  formatting;


# fmt: on

formatted
```
