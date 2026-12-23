# Joining strings with `quote-style = "preserve"`

```toml
quote-style = "preserve"

[[case]]
name = "py311"

[[case]]
name = "py312"
target-version = "3.12"
```

We use the first literal's delimiter for the joined string, even when this means escaping more
quotes in the rest of the string.

```py
a = "different '" 'quote "are fine"'  # join

"one single'" "two 'single'" ' two "double"'

'one double"' 'two "double"' " two 'single'"
```

```py {data-mdtest="snapshot"}
a = "different 'quote \"are fine\""  # join

"one single'two 'single' two \"double\""

'one double"two "double" two \'single\''
```

The first pair of literals contains as many single quotes as double quotes. We still use the
first delimiter. The leading `...` keeps the string from becoming a module docstring.

Each replacement field already contains the outer quote character. Both f-strings therefore
require Python 3.12 even before we join them.

```py
...
'two "double"' " two 'single'"

f"{'Hy "User"'}" f'{"Hy 'User'"}'
```

```py {data-mdtest="snapshot"}
...
'two "double" two \'single\''

f"{'Hy "User"'}{"Hy 'User'"}"
```

Joining the first pair gives us a double-quoted f-string. On Python 3.11 we have to [change the
quotes around `mine`](https://github.com/astral-sh/ruff/issues/15514) to single quotes. Python
3.12 lets us keep the double quotes.

```py
params = {}
string = "this is my string with " f'"{params.get("mine")}"'
string = f'"{params.get("mine")} ' f"with {'nested single quoted string'}"
string = f"{'''inner ' '''}" f'{"""inner " """}'
string = f"{10 + len('bar')=}" f"{10 + len('bar')=}"
string = f"{10 + len('bar')=}" f'{10 + len("bar")=}'
```

```py {data-mdtest="snapshot"}
# --- py311
params = {}
string = f"this is my string with \"{params.get('mine')}\""
string = f'"{params.get("mine")} with {"nested single quoted string"}'
string = f"{'''inner ' '''}" f'{"""inner " """}'
string = f"{10 + len('bar')=}{10 + len('bar')=}"
string = f"{10 + len('bar')=}" f'{10 + len("bar")=}'

# --- py312
params = {}
string = f"this is my string with \"{params.get("mine")}\""
string = f'"{params.get("mine")} with {'nested single quoted string'}'
string = f"{'''inner ' '''}{"""inner " """}"
string = f"{10 + len('bar')=}{10 + len('bar')=}"
string = f"{10 + len('bar')=}{10 + len("bar")=}"
```
