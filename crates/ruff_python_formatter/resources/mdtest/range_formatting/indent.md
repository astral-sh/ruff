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

```snapshot
--- four-spaces
def test  ():
    print("before")
    1 + 2
    if True:
        pass
    print("Done")

    print("formatted")

print("not formatted" )

--- tabs
def test  ():
	print("before")
	1 + 2
	if True:
		pass
	print("Done")

	print("formatted")

print("not formatted" )

--- two-spaces
def test  ():
  print("before" )
  1 + 2
  if True:
    pass
  print("Done")

  print("formatted" )

print("not formatted" )
```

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

```snapshot
--- four-spaces
def test2  ():
    print("before")
    1 + 2
    (3 + 2)
    print("Done")

    print("formatted")

print("not formatted" )

--- tabs
def test2  ():
	print("before")
	1 + 2
	(3 + 2)
	print("Done")

	print("formatted")

print("not formatted" )

--- two-spaces
def test2  ():
  print("before" )
  1 + 2
  (3 + 2)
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

```snapshot
--- four-spaces
def test3  ():
    print("before")
    1 + 2
    """A Multiline string
that starts at the beginning of the line and we need to preserve the leading spaces"""

    """A Multiline string
  that has some indentation on the second line and we need to preserve the leading spaces"""

    print("Done")

--- tabs
def test3  ():
	print("before")
	1 + 2
	"""A Multiline string
that starts at the beginning of the line and we need to preserve the leading spaces"""

	"""A Multiline string
  that has some indentation on the second line and we need to preserve the leading spaces"""

	print("Done")

--- two-spaces
def test3  ():
  print("before" )
  1 + 2
  """A Multiline string
that starts at the beginning of the line and we need to preserve the leading spaces"""

  """A Multiline string
  that has some indentation on the second line and we need to preserve the leading spaces"""

  print("Done")
```

```py
def test4  ():
  print("before" )
  <RANGE_START>1 +  2
  """A Multiline string
    that uses the same indentation as the formatted code will. This should not be dedented."""

  print("Done" )<RANGE_END>
```

```snapshot
--- four-spaces
def test4  ():
    print("before")
    1 + 2
    """A Multiline string
    that uses the same indentation as the formatted code will. This should not be dedented."""

    print("Done")

--- tabs
def test4  ():
	print("before")
	1 + 2
	"""A Multiline string
    that uses the same indentation as the formatted code will. This should not be dedented."""

	print("Done")

--- two-spaces
def test4  ():
  print("before" )
  1 + 2
  """A Multiline string
    that uses the same indentation as the formatted code will. This should not be dedented."""

  print("Done")
```

## Selections across branches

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

```snapshot
--- four-spaces
def test5 ():
    print("before")
    if True:
        print("Format to fix indentation")
        print(1 + 2)

    else:
        print(3 + 4)
        print("Format to fix indentation")

    pass

--- tabs
def test5 ():
	print("before")
	if True:
		print("Format to fix indentation")
		print(1 + 2)

	else:
		print(3 + 4)
		print("Format to fix indentation")

	pass

--- two-spaces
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

```snapshot
--- four-spaces
def test6 ():

    print("Format")
    print(3 + 4)
    print("Format to fix indentation" )


def test7 ():
    print("Format")
    print(3 + 4)
    print("Format to fix indentation" )

--- tabs
def test6 ():

	print("Format")
	print(3 + 4)
	print("Format to fix indentation")


def test7 ():
	print("Format")
	print(3 + 4)
	print("Format to fix indentation")

--- two-spaces
def test6 ():

  print("Format")
  print(3 + 4)
  print("Format to fix indentation")


def test7 ():
  print("Format")
  print(3 + 4)
  print("Format to fix indentation")
```
