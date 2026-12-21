# Quotes on string literals

```toml
[[case]]
name = "single"
quote-style = "single"

[[case]]
name = "double"
quote-style = "double"

[[case]]
name = "preserve"
quote-style = "preserve"
```

With `single` or `double`, we use double quotes for docstrings and triple-quoted literals.
`preserve` keeps the original quote character, even when we normalize a string prefix.

## Single and double quotes

```py
'single' # this string is treated as a docstring
"double"
r'r single'
r"r double"
f'f single'
f"f double"
fr'fr single'
fr"fr double"
rf'rf single'
rf"rf double"
```

```py {data-mdtest="snapshot"}
# --- single
"single"  # this string is treated as a docstring

'double'
r'r single'
r'r double'
f'f single'
f'f double'
rf'fr single'
rf'fr double'
rf'rf single'
rf'rf double'

# --- double
"single"  # this string is treated as a docstring

"double"
r"r single"
r"r double"
f"f single"
f"f double"
rf"fr single"
rf"fr double"
rf"rf single"
rf"rf double"

# --- preserve
'single'  # this string is treated as a docstring

"double"
r'r single'
r"r double"
f'f single'
f"f double"
rf'fr single'
rf"fr double"
rf'rf single'
rf"rf double"
```

## Triple-quoted strings

Ordinary bytes literals follow the configured quote style. Triple-quoted strings use double
quotes in both `single` and `double` mode. All three settings put `r` before `b`.

```py
b'b single'
b"b double"
rb'rb single'
rb"rb double"
br'br single'
br"br double"

'''single triple'''
"""double triple"""
r'''r single triple'''
r"""r double triple"""
```

```py {data-mdtest="snapshot"}
# --- single
b'b single'
b'b double'
rb'rb single'
rb'rb double'
rb'br single'
rb'br double'

"""single triple"""
"""double triple"""
r"""r single triple"""
r"""r double triple"""

# --- double
b"b single"
b"b double"
rb"rb single"
rb"rb double"
rb"br single"
rb"br double"

"""single triple"""
"""double triple"""
r"""r single triple"""
r"""r double triple"""

# --- preserve
b'b single'
b"b double"
rb'rb single'
rb"rb double"
rb'br single'
rb"br double"

'''single triple'''
"""double triple"""
r'''r single triple'''
r"""r double triple"""
```

With `preserve` we keep the triple single quotes on the f-strings. We still change `fr` to `rf`,
just as we do with the other quote styles.

```py
f'''f single triple'''
f"""f double triple"""
fr'''fr single triple'''
fr"""fr double triple"""
rf'''rf single triple'''
rf"""rf double triple"""
```

```py {data-mdtest="snapshot"}
# --- single, double
f"""f single triple"""
f"""f double triple"""
rf"""fr single triple"""
rf"""fr double triple"""
rf"""rf single triple"""
rf"""rf double triple"""

# --- preserve
f'''f single triple'''
f"""f double triple"""
rf'''fr single triple'''
rf"""fr double triple"""
rf'''rf single triple'''
rf"""rf double triple"""
```

## Implicit concatenation

Even with `preserve`, we can join adjacent strings that use different delimiters. The first
literal determines which quotes surround the result.

```py
b'''b single triple'''
b"""b double triple"""
rb'''rb single triple'''
rb"""rb double triple"""
br'''br single triple'''
br"""br double triple"""

'single1' 'single2'
'single1' "double2"
"double1" 'single2'
"double1" "double2"
```

```py {data-mdtest="snapshot"}
# --- single
b"""b single triple"""
b"""b double triple"""
rb"""rb single triple"""
rb"""rb double triple"""
rb"""br single triple"""
rb"""br double triple"""

'single1single2'
'single1double2'
'double1single2'
'double1double2'

# --- double
b"""b single triple"""
b"""b double triple"""
rb"""rb single triple"""
rb"""rb double triple"""
rb"""br single triple"""
rb"""br double triple"""

"single1single2"
"single1double2"
"double1single2"
"double1double2"

# --- preserve
b'''b single triple'''
b"""b double triple"""
rb'''rb single triple'''
rb"""rb double triple"""
rb'''br single triple'''
rb"""br double triple"""

'single1single2'
'single1double2'
"double1single2"
"double1double2"
```

## Function docstrings

The `single` setting still uses double quotes for function docstrings, including those written
with just one quote at each end. Only `preserve` keeps all four original delimiters.

```py
def docstring_single_triple():
    '''single triple'''

def docstring_double_triple():
    """double triple"""

def docstring_double():
    "double triple"

def docstring_single():
    'single'
```

```py {data-mdtest="snapshot"}
# --- single, double
def docstring_single_triple():
    """single triple"""


def docstring_double_triple():
    """double triple"""


def docstring_double():
    "double triple"


def docstring_single():
    "single"

# --- preserve
def docstring_single_triple():
    '''single triple'''


def docstring_double_triple():
    """double triple"""


def docstring_double():
    "double triple"


def docstring_single():
    'single'
```
