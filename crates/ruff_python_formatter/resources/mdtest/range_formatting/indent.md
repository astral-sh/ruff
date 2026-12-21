# Indentation of selected lines

```toml
[[case]]
name = "four-spaces"
indent-style = "space"

[[case]]
name = "tabs"
indent-style = "tab"

[[case]]
name = "two-spaces"
indent-style = "space"
indent-width = 2
```

When the indentation doesn’t match the configured style, we can expand the selection to cover
the rest of the body and leave the header alone.

## A two-space indent

With two-space indentation the calls on either side of the selection keep their extra spaces.
Four spaces or tabs extend formatting to both calls and leave the header alone.

```py
def test  ():
  print("before" )
  <RANGE_START>1 +  2
  if   True:
      pass
  print("Done" )<RANGE_END>

  print("formatted" )

print("not formatted" )
```

```py {data-mdtest="snapshot"}
# --- four-spaces
def test  ():
    print("before")
    1 + 2
    if True:
        pass
    print("Done")

    print("formatted")

print("not formatted" )

# --- tabs
def test  ():
	print("before")
	1 + 2
	if True:
		pass
	print("Done")

	print("formatted")

print("not formatted" )

# --- two-spaces
def test  ():
  print("before" )
  1 + 2
  if True:
    pass
  print("Done")

  print("formatted" )

print("not formatted" )
```

The line containing `3 + 2` starts in column zero, but it belongs to a parenthesized expression
in the function body. All three styles put the expression back on one indented line. In preview,
we also drop the parentheses.

```py
def test2  ():
  print("before" )
  <RANGE_START>1 +  2
  (
3 + 2
  )
  print("Done" )<RANGE_END>

  print("formatted" )

print("not formatted" )
```

```py {data-mdtest="snapshot"}
# --- four-spaces (stable)
def test2  ():
    print("before")
    1 + 2
    (3 + 2)
    print("Done")

    print("formatted")

print("not formatted" )

# --- four-spaces (preview)
def test2  ():
    print("before")
    1 + 2
    3 + 2
    print("Done")

    print("formatted")

print("not formatted" )

# --- tabs (stable)
def test2  ():
	print("before")
	1 + 2
	(3 + 2)
	print("Done")

	print("formatted")

print("not formatted" )

# --- tabs (preview)
def test2  ():
	print("before")
	1 + 2
	3 + 2
	print("Done")

	print("formatted")

print("not formatted" )

# --- two-spaces (stable)
def test2  ():
  print("before" )
  1 + 2
  (3 + 2)
  print("Done")

  print("formatted" )

print("not formatted" )

# --- two-spaces (preview)
def test2  ():
  print("before" )
  1 + 2
  3 + 2
  print("Done")

  print("formatted" )

print("not formatted" )
```

## Multiline strings

Changing the indentation of the suite must preserve the whitespace inside each string.

```py
def test3  ():
  print("before" )
  <RANGE_START>1 +  2
  """A Multiline string
that starts at the beginning of the line and we need to preserve the leading spaces"""

  """A Multiline string
  that has some indentation on the second line and we need to preserve the leading spaces"""

  print("Done" )<RANGE_END>
```

```py {data-mdtest="snapshot"}
# --- four-spaces
def test3  ():
    print("before")
    1 + 2
    """A Multiline string
that starts at the beginning of the line and we need to preserve the leading spaces"""

    """A Multiline string
  that has some indentation on the second line and we need to preserve the leading spaces"""

    print("Done")

# --- tabs
def test3  ():
	print("before")
	1 + 2
	"""A Multiline string
that starts at the beginning of the line and we need to preserve the leading spaces"""

	"""A Multiline string
  that has some indentation on the second line and we need to preserve the leading spaces"""

	print("Done")

# --- two-spaces
def test3  ():
  print("before" )
  1 + 2
  """A Multiline string
that starts at the beginning of the line and we need to preserve the leading spaces"""

  """A Multiline string
  that has some indentation on the second line and we need to preserve the leading spaces"""

  print("Done")
```

The four spaces at the start of the second line are part of the string. They stay there even
when we indent the rest of the body with tabs.

```py
def test4  ():
  print("before" )
  <RANGE_START>1 +  2
  """A Multiline string
    that uses the same indentation as the formatted code will. This should not be dedented."""

  print("Done" )<RANGE_END>
```

```py {data-mdtest="snapshot"}
# --- four-spaces
def test4  ():
    print("before")
    1 + 2
    """A Multiline string
    that uses the same indentation as the formatted code will. This should not be dedented."""

    print("Done")

# --- tabs
def test4  ():
	print("before")
	1 + 2
	"""A Multiline string
    that uses the same indentation as the formatted code will. This should not be dedented."""

	print("Done")

# --- two-spaces
def test4  ():
  print("before" )
  1 + 2
  """A Multiline string
    that uses the same indentation as the formatted code will. This should not be dedented."""

  print("Done")
```

## Selections across branches

The selection crosses from the `if` body to the `else` body. Even with two-space indentation we
need to reindent both branches, including the calls on either side of the selection.

```py
def test5 ():
  print("before" )
  if True:
      print("Format to fix indentation" )
      print(<RANGE_START>1 +  2)

  else:
      print(3 +  4)<RANGE_END>
      print("Format to fix indentation" )

  pass
```

```py {data-mdtest="snapshot"}
# --- four-spaces
def test5 ():
    print("before")
    if True:
        print("Format to fix indentation")
        print(1 + 2)

    else:
        print(3 + 4)
        print("Format to fix indentation")

    pass

# --- tabs
def test5 ():
	print("before")
	if True:
		print("Format to fix indentation")
		print(1 + 2)

	else:
		print(3 + 4)
		print("Format to fix indentation")

	pass

# --- two-spaces
def test5 ():
  print("before" )
  if True:
    print("Format to fix indentation")
    print(1 + 2)

  else:
    print(3 + 4)
    print("Format to fix indentation")

  pass
```

## Starting on a blank line

Starting on the preceding blank line keeps that line in the result. In both functions, the final
call changes only if we have to reindent the whole body.

```py
def test6 ():
    <RANGE_START>
    print("Format" )
    print(3 +  4)<RANGE_END>
    print("Format to fix indentation" )


def test7 ():
    <RANGE_START>print("Format" )
    print(3 +  4)<RANGE_END>
    print("Format to fix indentation" )
```

```py {data-mdtest="snapshot"}
# --- four-spaces
def test6 ():

    print("Format")
    print(3 + 4)
    print("Format to fix indentation" )


def test7 ():
    print("Format")
    print(3 + 4)
    print("Format to fix indentation" )

# --- tabs
def test6 ():

	print("Format")
	print(3 + 4)
	print("Format to fix indentation")


def test7 ():
	print("Format")
	print(3 + 4)
	print("Format to fix indentation")

# --- two-spaces
def test6 ():

  print("Format")
  print(3 + 4)
  print("Format to fix indentation")


def test7 ():
  print("Format")
  print(3 + 4)
  print("Format to fix indentation")
```
