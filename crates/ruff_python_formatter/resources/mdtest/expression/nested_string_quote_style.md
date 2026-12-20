# Quotes inside interpolated strings

```toml
quote-style = "double"

[[case]]
name = "alternating-py314"
target-version = "3.14"
nested-string-quote-style = "alternating"

[[case]]
name = "preferred-py314"
target-version = "3.14"
nested-string-quote-style = "preferred"

[[case]]
name = "alternating-py311"
target-version = "3.11"
nested-string-quote-style = "alternating"

[[case]]
name = "preferred-py311"
target-version = "3.11"
nested-string-quote-style = "preferred"
```

On Python 3.11 both settings use single quotes around `nested` to avoid reusing the outer
double quotes. On Python 3.14 `preferred` can use double quotes for both strings, while
`alternating` still uses single quotes inside.

## Strings inside replacement fields

```py
f'{ "nested" }'
t'{ "nested" }'
```

```py {data-mdtest="snapshot"}
# --- alternating-py314, alternating-py311, preferred-py311
f"{'nested'}"
t"{'nested'}"

# --- preferred-py314
f"{"nested"}"
t"{"nested"}"
```

## Nested interpolated strings

On Python 3.14, `preferred` can reuse double quotes at every level. Even in `alternating` mode,
triple double quotes on the outside allow ordinary double quotes one level in.

```py
f'level 1 {f"level 2"}'
t'level 1 {f"level 2"}'
f'''level 1 {f"level 2 {f'level 3'}"}'''
t'''level 1 {f"level 2 {f'level 3'}"}'''
f'level 1 {f"level 2 {f'level 3'}"}'  # syntax error pre-3.12
f'level 1 {f"level 2 {f'level 3 {f"level 4"}'}"}'  # syntax error pre-3.12
```

```py {data-mdtest="snapshot"}
# --- alternating-py314
f"level 1 {f'level 2'}"
t"level 1 {f'level 2'}"
f"""level 1 {f"level 2 {f'level 3'}"}"""
t"""level 1 {f"level 2 {f'level 3'}"}"""
f"level 1 {f'level 2 {f"level 3"}'}"  # syntax error pre-3.12
f"level 1 {f'level 2 {f"level 3 {f'level 4'}"}'}"  # syntax error pre-3.12

# --- preferred-py314
f"level 1 {f"level 2"}"
t"level 1 {f"level 2"}"
f"""level 1 {f"level 2 {f"level 3"}"}"""
t"""level 1 {f"level 2 {f"level 3"}"}"""
f"level 1 {f"level 2 {f"level 3"}"}"  # syntax error pre-3.12
f"level 1 {f"level 2 {f"level 3 {f"level 4"}"}"}"  # syntax error pre-3.12

# --- alternating-py311, preferred-py311
f"level 1 {f'level 2'}"
t"level 1 {f'level 2'}"
f"""level 1 {f"level 2 {f'level 3'}"}"""
t"""level 1 {f"level 2 {f'level 3'}"}"""
f"level 1 {f'level 2 {f'level 3'}'}"  # syntax error pre-3.12
f"level 1 {f'level 2 {f'level 3 {f"level 4"}'}'}"  # syntax error pre-3.12
```

## Debug expressions

A debug expression includes the spelling of its inner strings in the result. With a Python 3.11
target the first f-string must keep single quotes on the outside to preserve the double quotes
inside.

```py
f'{ "nested" = }'
t'{ "nested" = }'
f"{10 + len('bar')=}"
t"{10 + len('bar')=}"
```

```py {data-mdtest="snapshot"}
# --- alternating-py314, preferred-py314
f"{ "nested" = }"
t"{ "nested" = }"
f"{10 + len('bar')=}"
t"{10 + len('bar')=}"

# --- alternating-py311, preferred-py311
f'{ "nested" = }'
t"{ "nested" = }"
f"{10 + len('bar')=}"
t"{10 + len('bar')=}"
```

## Avoiding escapes

We choose the outer and inner quotes independently to avoid escapes. Removing the backslashes in
two f-strings makes the inner strings reuse the outer quotes. Python 3.11 rejects the result,
but it already rejects the backslashes in the original fields.

```py
f'"double" quotes and {"nested string"}'
t'"double" quotes and {"nested string"}'
f"'single' quotes and {'nested string'}"
t"'single' quotes and {'nested string'}"
f'"double" quotes and {"nested string with \"double\" quotes"}'  # syntax error pre-3.12
t'"double" quotes and {"nested string with \"double\" quotes"}'
f"'single' quotes and {'nested string with \'single\' quotes'}'"  # syntax error pre-3.12
t"'single' quotes and {'nested string with \'single\' quotes'}'"
f'"double" quotes and {"nested string with 'single' quotes"}'  # syntax error pre-3.12
t'"double" quotes and {"nested string with 'single' quotes"}'
f"'single' quotes and {'nested string with "double" quotes'}'"  # syntax error pre-3.12
t"'single' quotes and {'nested string with "double" quotes'}'"
```

```snapshot
# --- alternating-py314
f'"double" quotes and {"nested string"}'
t'"double" quotes and {"nested string"}'
f"'single' quotes and {'nested string'}"
t"'single' quotes and {'nested string'}"
f'"double" quotes and {'nested string with "double" quotes'}'  # syntax error pre-3.12
t'"double" quotes and {'nested string with "double" quotes'}'
f"'single' quotes and {"nested string with 'single' quotes"}'"  # syntax error pre-3.12
t"'single' quotes and {"nested string with 'single' quotes"}'"
f'"double" quotes and {"nested string with 'single' quotes"}'  # syntax error pre-3.12
t'"double" quotes and {"nested string with 'single' quotes"}'
f"'single' quotes and {'nested string with "double" quotes'}'"  # syntax error pre-3.12
t"'single' quotes and {'nested string with "double" quotes'}'"

# --- preferred-py314
f'"double" quotes and {"nested string"}'
t'"double" quotes and {"nested string"}'
f"'single' quotes and {"nested string"}"
t"'single' quotes and {"nested string"}"
f'"double" quotes and {'nested string with "double" quotes'}'  # syntax error pre-3.12
t'"double" quotes and {'nested string with "double" quotes'}'
f"'single' quotes and {"nested string with 'single' quotes"}'"  # syntax error pre-3.12
t"'single' quotes and {"nested string with 'single' quotes"}'"
f'"double" quotes and {"nested string with 'single' quotes"}'  # syntax error pre-3.12
t'"double" quotes and {"nested string with 'single' quotes"}'
f"'single' quotes and {'nested string with "double" quotes'}'"  # syntax error pre-3.12
t"'single' quotes and {'nested string with "double" quotes'}'"

# --- alternating-py311, preferred-py311
f'"double" quotes and {"nested string"}'
t'"double" quotes and {"nested string"}'
f"'single' quotes and {'nested string'}"
t"'single' quotes and {'nested string'}"
f'"double" quotes and {'nested string with "double" quotes'}'  # syntax error pre-3.12
t'"double" quotes and {'nested string with "double" quotes'}'
f"'single' quotes and {"nested string with 'single' quotes"}'"  # syntax error pre-3.12
t"'single' quotes and {"nested string with 'single' quotes"}'"
f'"double" quotes and {"nested string with 'single' quotes"}'  # syntax error pre-3.12
t'"double" quotes and {"nested string with 'single' quotes"}'
f"'single' quotes and {'nested string with "double" quotes'}'"  # syntax error pre-3.12
t"'single' quotes and {'nested string with "double" quotes'}'"

New unsupported syntax errors
error[invalid-syntax]: Cannot reuse outer quote character in f-strings on Python 3.11 (syntax was added in Python 3.12)
 --> nested_string_quote_style.md:5:24
  |
3 | f"'single' quotes and {'nested string'}"
4 | t"'single' quotes and {'nested string'}"
5 | f'"double" quotes and {'nested string with "double" quotes'}'  # syntax error pre-3.12
  |                        ^
6 | t'"double" quotes and {'nested string with "double" quotes'}'
7 | f"'single' quotes and {"nested string with 'single' quotes"}'"  # syntax error pre-3.12
  |
warning: Only accept new syntax errors if they are also present in the input. The formatter should not introduce syntax errors.

error[invalid-syntax]: Cannot reuse outer quote character in f-strings on Python 3.11 (syntax was added in Python 3.12)
 --> nested_string_quote_style.md:7:24
  |
5 | f'"double" quotes and {'nested string with "double" quotes'}'  # syntax error pre-3.12
6 | t'"double" quotes and {'nested string with "double" quotes'}'
7 | f"'single' quotes and {"nested string with 'single' quotes"}'"  # syntax error pre-3.12
  |                        ^
8 | t"'single' quotes and {"nested string with 'single' quotes"}'"
9 | f'"double" quotes and {"nested string with 'single' quotes"}'  # syntax error pre-3.12
  |
warning: Only accept new syntax errors if they are also present in the input. The formatter should not introduce syntax errors.

```

## Lists and dictionaries

A list or dictionary inside a field uses the same nested quote style for all its strings. The
space before a dictionary keeps the two opening braces from being read as a literal brace.

```py
f'{ ["1", "2"] }'
t'{ ["1", "2"] }'
f'{ {"key": [{"inner": "value"}]} }'
t'{ {"key": [{"inner": "value"}]} }'
```

```py {data-mdtest="snapshot"}
# --- alternating-py314, alternating-py311, preferred-py311
f"{['1', '2']}"
t"{['1', '2']}"
f"{ {'key': [{'inner': 'value'}]} }"
t"{ {'key': [{'inner': 'value'}]} }"

# --- preferred-py314
f"{["1", "2"]}"
t"{["1", "2"]}"
f"{ {"key": [{"inner": "value"}]} }"
t"{ {"key": [{"inner": "value"}]} }"
```

## Triple quotes and escaped quotes

Triple quotes on the outside leave both kinds of single-character delimiter available inside. We
can choose whichever avoids escaping the quotes in the inner string.

```py
f'''{ "'single'" }'''
t'''{ "'single'" }'''
f'''{ '"double"' }'''
t'''{ '"double"' }'''
f''''single' { "'single'" }'''
t''''single' { "'single'" }'''
f'''"double" { '"double"' }'''
t'''"double" { '"double"' }'''
f''''single' { '"double"' }'''
t''''single' { '"double"' }'''
f'''"double" { "'single'" }'''
t'''"double" { "'single'" }'''
```

```py {data-mdtest="snapshot"}
f"""{"'single'"}"""
t"""{"'single'"}"""
f"""{'"double"'}"""
t"""{'"double"'}"""
f"""'single' {"'single'"}"""
t"""'single' {"'single'"}"""
f""""double" {'"double"'}"""
t""""double" {'"double"'}"""
f"""'single' {'"double"'}"""
t"""'single' {'"double"'}"""
f""""double" {"'single'"}"""
t""""double" {"'single'"}"""
```

## Triple quotes and nested f-strings

With a Python 3.14 target, `alternating` uses triple single quotes for the middle string, while
`preferred` uses triple double quotes. Both use double quotes around `nested`.

```py
f"{f'''{'nested'} inner'''} outer"
t"{t'''{'nested'} inner'''} outer"
```

```py {data-mdtest="snapshot"}
# --- alternating-py314
f"{f'''{"nested"} inner'''} outer"
t"{t'''{"nested"} inner'''} outer"

# --- preferred-py314
f"{f"""{"nested"} inner"""} outer"
t"{t"""{"nested"} inner"""} outer"
```

## Implicit concatenation outside the field

When we join two interpolated strings, both fields share the same outer delimiter. Quotes in
either literal part can affect that choice.

```py
f'{ "implicit " }' f'{ "concatenation" }'
t'{ "implicit " }' t'{ "concatenation" }'

f'"double" quotes and { "implicit " }' f'{ "concatenation" } with "double" quotes'
t'"double" quotes and { "implicit " }' t'{ "concatenation" } with "double" quotes'
f'\'single\' quotes and { "implicit " }' f'{ "concatenation" } with "double" quotes'
t'\'single\' quotes and { "implicit " }' t'{ "concatenation" } with "double" quotes'
f'"double" quotes and { "implicit " }' f'{ "concatenation" } with \'single\' quotes'
t'"double" quotes and { "implicit " }' t'{ "concatenation" } with \'single\' quotes'
f'\'single\' quotes and { "implicit " }' f'{ "concatenation" } with \'single\' quotes'
t'\'single\' quotes and { "implicit " }' t'{ "concatenation" } with \'single\' quotes'
```

```py {data-mdtest="snapshot"}
# --- alternating-py314, alternating-py311, preferred-py311
f"{'implicit '}{'concatenation'}"
t"{'implicit '}{'concatenation'}"

f'"double" quotes and {"implicit "}{"concatenation"} with "double" quotes'
t'"double" quotes and {"implicit "}{"concatenation"} with "double" quotes'
f"'single' quotes and {'implicit '}{'concatenation'} with \"double\" quotes"
t"'single' quotes and {'implicit '}{'concatenation'} with \"double\" quotes"
f"\"double\" quotes and {'implicit '}{'concatenation'} with 'single' quotes"
t"\"double\" quotes and {'implicit '}{'concatenation'} with 'single' quotes"
f"'single' quotes and {'implicit '}{'concatenation'} with 'single' quotes"
t"'single' quotes and {'implicit '}{'concatenation'} with 'single' quotes"

# --- preferred-py314
f"{"implicit "}{"concatenation"}"
t"{"implicit "}{"concatenation"}"

f'"double" quotes and {"implicit "}{"concatenation"} with "double" quotes'
t'"double" quotes and {"implicit "}{"concatenation"} with "double" quotes'
f"'single' quotes and {"implicit "}{"concatenation"} with \"double\" quotes"
t"'single' quotes and {"implicit "}{"concatenation"} with \"double\" quotes"
f"\"double\" quotes and {"implicit "}{"concatenation"} with 'single' quotes"
t"\"double\" quotes and {"implicit "}{"concatenation"} with 'single' quotes"
f"'single' quotes and {"implicit "}{"concatenation"} with 'single' quotes"
t"'single' quotes and {"implicit "}{"concatenation"} with 'single' quotes"
```

## Implicit concatenation inside the field

The two literals inside the field join into a single string that follows the nested quote style.
In the second pair, the list elements use different delimiters to avoid escaping the quotes they
contain.

```py
f'{ ("implicit " "concatenation", ["more", "strings"]) }'
t'{ ("implicit " "concatenation", ["more", "strings"]) }'

f'{ ("implicit " "concatenation", ["'single'", "\"double\""]) }'
t'{ ("implicit " "concatenation", ["'single'", "\"double\""]) }'
```

```py {data-mdtest="snapshot"}
# --- alternating-py314, alternating-py311, preferred-py311
f"{('implicit concatenation', ['more', 'strings'])}"
t"{('implicit concatenation', ['more', 'strings'])}"

f"{('implicit concatenation', ["'single'", '"double"'])}"
t"{('implicit concatenation', ["'single'", '"double"'])}"

# --- preferred-py314
f"{("implicit concatenation", ["more", "strings"])}"
t"{("implicit concatenation", ["more", "strings"])}"

f"{("implicit concatenation", ["'single'", '"double"'])}"
t"{("implicit concatenation", ["'single'", '"double"'])}"
```

## Format specifiers

A replacement field in a format specifier belongs to the same string as its enclosing field
([#28218](https://github.com/astral-sh/ruff/issues/28218)). A nested f-string introduces
another level of nesting.

```py
f'{v:{d["n"]}}'
t'{v:{d["n"]}}'
```

```py {data-mdtest="snapshot"}
# --- alternating-py314, alternating-py311, preferred-py311
f"{v:{d['n']}}"
t"{v:{d['n']}}"

# --- preferred-py314
f"{v:{d["n"]}}"
t"{v:{d["n"]}}"
```

The format specifier now contains an f-string of its own. With alternating quotes the key `n`
uses single quotes inside that f-string. With preferred quotes on Python 3.14 it can reuse the
double quotes.

```py
f'''{v:{f"{d['n']}"}}'''
```

```py {data-mdtest="snapshot"}
# --- alternating-py314, alternating-py311, preferred-py311
f"""{v:{f"{d['n']}"}}"""

# --- preferred-py314
f"""{v:{f"{d["n"]}"}}"""
```
