# `tab-indentation` (`W191`)

```toml
target-version = "py315"
lint.select = ["W191"]
```

<!-- markdownlint-disable MD010 -->

<!-- fmt:off -->

## Indented suites

A tab in indentation is reported for ordinary suites, multiline conditions, and function bodies.

```py
if False:
    # snapshot: tab-indentation
	print  # indented with 1 tab
```

```snapshot
error[W191]: Indentation contains tabs
 --> src/mdtest_snippet.py:3:1
  |
3 |     print  # indented with 1 tab
  | ^^^^
```

```py
if (
        x == (
            3
        ) or
        y == 4):
    # error: 1 [tab-indentation] "Indentation contains tabs"
	pass
if x == 2 \
    or y > 1 \
        or x == 3:
    # error: 1 [tab-indentation] "Indentation contains tabs"
	pass
if x == 2 \
        or y > 1 \
        or x == 3:
    # error: 1 [tab-indentation] "Indentation contains tabs"
	pass
```

```py
if (foo == bar and
        baz == bop):
    # error: 1 [tab-indentation] "Indentation contains tabs"
	pass
if (
    foo == bar and
    baz == bop
):
    # error: 1 [tab-indentation] "Indentation contains tabs"
	pass
```

```py
def long_function_name(
        var_one, var_two, var_three,
        var_four):
    # error: 1 [tab-indentation] "Indentation contains tabs"
	print(var_one)
if ((row < 0 or self.moduleCount <= row or
     col < 0 or self.moduleCount <= col)):
    # error: 1 [tab-indentation] "Indentation contains tabs"
	raise Exception("%s,%s - %s" % (row, col, self.moduleCount))
```

```py
# you want vertical alignment, so use a parens
if ((foo.bar("baz") and
     foo.bar("bop")
     )):
    # error: 1 [tab-indentation] "Indentation contains tabs"
	print("yes")
# also ok, but starting to look like LISP
if ((foo.bar("baz") and
     foo.bar("bop"))):
    # error: 1 [tab-indentation] "Indentation contains tabs"
	print("yes")
if (a == 2 or
    b == "abc def ghi"
         "jkl mno"):
    # error: 1 [tab-indentation] "Indentation contains tabs"
	return True
if (a == 2 or
    b == """abc def ghi
jkl mno"""):
    # error: 1 [tab-indentation] "Indentation contains tabs"
	return True
```

```py
if foo is None and bar is "bop" and \
        blah == 'yeah':
    # error: 1 [tab-indentation] "Indentation contains tabs"
	blah = 'yeahnah'
```

## Continued expressions

Tabs used to align explicit or implicit continuation lines count as indentation too. Ruff highlights the entire leading whitespace, including spaces after a tab.

```py
y = x == 2 \
	or x == 3  # error: 1 [tab-indentation] "Indentation contains tabs"
```

```py
if start[1] > end_col and not (
        over_indent == 4 and indent_next):
    # error: 1 [tab-indentation] "Indentation contains tabs"
	return (0, "E121 continuation line over-"  # snapshot: tab-indentation
	        "indented for visual indent")
```

```snapshot
error[W191]: Indentation contains tabs
 --> src/mdtest_snippet.py:7:1
  |
7 |             "indented for visual indent")
  | ^^^^^^^^^^^^
```

```py
if bar:
    # error: 1 [tab-indentation] "Indentation contains tabs"
	return (  # error: 1 [tab-indentation] "Indentation contains tabs"
	    start, 'E121 lines starting with a '  # error: 1 [tab-indentation] "Indentation contains tabs"
	    'closing bracket should be indented '  # error: 1 [tab-indentation] "Indentation contains tabs"
	    "to match that of the opening "  # error: 1 [tab-indentation] "Indentation contains tabs"
	    "bracket's line"  # error: 1 [tab-indentation] "Indentation contains tabs"
	)
```

```py
if length > options.max_line_length:
    # error: 1 [tab-indentation] "Indentation contains tabs"
	return options.max_line_length, \
	    "E501 line too long (%d characters)" % length  # error: 1 [tab-indentation] "Indentation contains tabs"
```

```py
if os.path.exists(os.path.join(path, PEP8_BIN)):
    # error: 1 [tab-indentation] "Indentation contains tabs"
	cmd = ([os.path.join(path, PEP8_BIN)] +  # error: 1 [tab-indentation] "Indentation contains tabs"
	       self._pep8_options(targetfile))
```

```py
if True:
    # error: 1 [tab-indentation] "Indentation contains tabs"
	foo(  # error: 1 [tab-indentation] "Indentation contains tabs"
		1,  # error: 1 [tab-indentation] "Indentation contains tabs"
		2)
```

```py
x = [  # error: 1 [tab-indentation] "Indentation contains tabs"
	'abc'
]
```

## Tabs in string contents

Tabs inside string literal contents are accepted, including multiline strings and strings followed by a suppression comment.

```py
'''
	multiline string with tab in it'''
'''multiline string
	with tabs
   and spaces
'''
'''sometimes, you just need to go nuts in a multiline string
	and allow all sorts of crap
  like mixed tabs and spaces

or trailing whitespace
or long long long long long long long long long long long long long long long long long lines
'''  # nopep8
'''this one
	will get no warning
even though the noqa comment is not immediately after the string
''' + foo  # noqa
```

```py
'''	multiline string with tab in it, same lines'''
"""	here we're using '''different delimiters'''"""
'''
	multiline string with tab in it, different lines
'''
"	single line string with tab in it"
```

## Nested indentation and replacement fields

Each tab-indented line is checked separately, including nested literal elements and code inside f-string replacement fields. Tabs in the surrounding literal text are accepted.

```py
def test_keys(self):
    # error: 1 [tab-indentation] "Indentation contains tabs"
	"""areas.json - All regions are accounted for."""  # error: 1 [tab-indentation] "Indentation contains tabs"
	expected = set([  # snapshot: tab-indentation
		u'Norrbotten',  # error: 1 [tab-indentation] "Indentation contains tabs"
		u'V\xe4sterbotten',  # error: 1 [tab-indentation] "Indentation contains tabs"
	])
```

```snapshot
error[W191]: Indentation contains tabs
 --> src/mdtest_snippet.py:5:1
  |
5 |         u'Norrbotten',  # error: 1 [tab-indentation] "Indentation contains tabs"
  | ^^^^^^^^
```

```py
# error: 1 [tab-indentation] "Indentation contains tabs"
f"test{
	tab_indented_should_be_flagged
}	<- this tab is fine"

# error: 1 [tab-indentation] "Indentation contains tabs"
f"""test{
	tab_indented_should_be_flagged
}	<- this tab is fine"""
```

<!-- fmt:on -->

<!-- markdownlint-enable MD010 -->
