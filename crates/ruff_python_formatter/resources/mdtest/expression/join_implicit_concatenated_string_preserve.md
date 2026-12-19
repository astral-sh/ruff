# Joining strings with `quote-style = "preserve"`

```toml
quote-style = "preserve"

[[case]]
name = "py311"

[[case]]
name = "py312"
target-version = "3.12"
```

The quote characters of the individual literals can differ. Joining them would leave only one
pair of delimiters.

A leading `...` keeps the following string from being treated as a module docstring.

```py
a = "different '" 'quote "are fine"'  # join

# More single quotes
"one single'" "two 'single'" ' two "double"'

# More double quotes
'one double"' 'two "double"' " two 'single'"
```

```snapshot
a = "different 'quote \"are fine\""  # join

# More single quotes
"one single'two 'single' two \"double\""

# More double quotes
'one double"two "double" two \'single\''
```

```py
...
# Equal number of single and double quotes
'two "double"' " two 'single'"

# Already invalid Pre Python 312
f"{'Hy "User"'}" f'{"Hy 'User'"}'
```

```snapshot
...
# Equal number of single and double quotes
'two "double" two \'single\''

# Already invalid Pre Python 312
f"{'Hy "User"'}{"Hy 'User'"}"
```

Regression test for [#15514](https://github.com/astral-sh/ruff/issues/15514).

```py
params = {}
string = "this is my string with " f'"{params.get("mine")}"'
string = f'"{params.get("mine")} ' f"with {'nested single quoted string'}"
string = f"{'''inner ' '''}" f'{"""inner " """}'
string = f"{10 + len('bar')=}" f"{10 + len('bar')=}"
string = f"{10 + len('bar')=}" f'{10 + len("bar")=}'
```

```snapshot
--- py311
params = {}
string = f"this is my string with \"{params.get('mine')}\""
string = f'"{params.get("mine")} with {"nested single quoted string"}'
string = f"{'''inner ' '''}" f'{"""inner " """}'
string = f"{10 + len('bar')=}{10 + len('bar')=}"
string = f"{10 + len('bar')=}" f'{10 + len("bar")=}'

--- py312
params = {}
string = f"this is my string with \"{params.get("mine")}\""
string = f'"{params.get("mine")} with {'nested single quoted string'}'
string = f"{'''inner ' '''}{"""inner " """}"
string = f"{10 + len('bar')=}{10 + len('bar')=}"
string = f"{10 + len('bar')=}{10 + len("bar")=}"
```
