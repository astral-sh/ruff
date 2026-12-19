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

In Python 3.11, a string inside an f-string can’t reuse the enclosing delimiter. A
single-quoted string can still appear inside a triple-quoted f-string. In Python 3.14 we can
reuse the delimiter, too.

## Strings inside replacement fields

```py
f'{ "nested" }'
t'{ "nested" }'
```

```snapshot
--- alternating-py314, alternating-py311, preferred-py311
f"{'nested'}"
t"{'nested'}"

--- preferred-py314
f"{"nested"}"
t"{"nested"}"
```

## Nested interpolated strings

```py
f'level 1 {f"level 2"}'
t'level 1 {f"level 2"}'
f'''level 1 {f"level 2 {f'level 3'}"}'''
t'''level 1 {f"level 2 {f'level 3'}"}'''
f'level 1 {f"level 2 {f'level 3'}"}'  # syntax error pre-3.12
f'level 1 {f"level 2 {f'level 3 {f"level 4"}'}"}'  # syntax error pre-3.12
```

```snapshot
--- alternating-py314
f"level 1 {f'level 2'}"
t"level 1 {f'level 2'}"
f"""level 1 {f"level 2 {f'level 3'}"}"""
t"""level 1 {f"level 2 {f'level 3'}"}"""
f"level 1 {f'level 2 {f"level 3"}'}"  # syntax error pre-3.12
f"level 1 {f'level 2 {f"level 3 {f'level 4'}"}'}"  # syntax error pre-3.12

--- preferred-py314
f"level 1 {f"level 2"}"
t"level 1 {f"level 2"}"
f"""level 1 {f"level 2 {f"level 3"}"}"""
t"""level 1 {f"level 2 {f"level 3"}"}"""
f"level 1 {f"level 2 {f"level 3"}"}"  # syntax error pre-3.12
f"level 1 {f"level 2 {f"level 3 {f"level 4"}"}"}"  # syntax error pre-3.12

--- alternating-py311, preferred-py311
f"level 1 {f'level 2'}"
t"level 1 {f'level 2'}"
f"""level 1 {f"level 2 {f'level 3'}"}"""
t"""level 1 {f"level 2 {f'level 3'}"}"""
f"level 1 {f'level 2 {f'level 3'}'}"  # syntax error pre-3.12
f"level 1 {f'level 2 {f'level 3 {f"level 4"}'}'}"  # syntax error pre-3.12
```

## Debug expressions

```py
f'{ "nested" = }'
t'{ "nested" = }'
f"{10 + len('bar')=}"
t"{10 + len('bar')=}"
```

```snapshot
--- alternating-py314, preferred-py314
f"{ "nested" = }"
t"{ "nested" = }"
f"{10 + len('bar')=}"
t"{10 + len('bar')=}"

--- alternating-py311, preferred-py311
f'{ "nested" = }'
t"{ "nested" = }"
f"{10 + len('bar')=}"
t"{10 + len('bar')=}"
```

## Avoiding escapes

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
--- alternating-py314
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

--- preferred-py314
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

--- alternating-py311, preferred-py311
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

```py
f'{ ["1", "2"] }'
t'{ ["1", "2"] }'
f'{ {"key": [{"inner": "value"}]} }'
t'{ {"key": [{"inner": "value"}]} }'
```

```snapshot
--- alternating-py314, alternating-py311, preferred-py311
f"{['1', '2']}"
t"{['1', '2']}"
f"{ {'key': [{'inner': 'value'}]} }"
t"{ {'key': [{'inner': 'value'}]} }"

--- preferred-py314
f"{["1", "2"]}"
t"{["1", "2"]}"
f"{ {"key": [{"inner": "value"}]} }"
t"{ {"key": [{"inner": "value"}]} }"
```

## Triple quotes and escaped quotes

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

```snapshot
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

```py
f"{f'''{'nested'} inner'''} outer"
t"{t'''{'nested'} inner'''} outer"
```

```snapshot
--- alternating-py314
f"{f'''{"nested"} inner'''} outer"
t"{t'''{"nested"} inner'''} outer"

--- preferred-py314
f"{f"""{"nested"} inner"""} outer"
t"{t"""{"nested"} inner"""} outer"
```

## Implicit concatenation outside the field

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

```snapshot
--- alternating-py314, alternating-py311, preferred-py311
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

--- preferred-py314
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

```py
f'{ ("implicit " "concatenation", ["more", "strings"]) }'
t'{ ("implicit " "concatenation", ["more", "strings"]) }'

f'{ ("implicit " "concatenation", ["'single'", "\"double\""]) }'
t'{ ("implicit " "concatenation", ["'single'", "\"double\""]) }'
```

```snapshot
--- alternating-py314, alternating-py311, preferred-py311
f"{('implicit concatenation', ['more', 'strings'])}"
t"{('implicit concatenation', ['more', 'strings'])}"

f"{('implicit concatenation', ["'single'", '"double"'])}"
t"{('implicit concatenation', ["'single'", '"double"'])}"

--- preferred-py314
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

```snapshot
--- alternating-py314, alternating-py311, preferred-py311
f"{v:{d['n']}}"
t"{v:{d['n']}}"

--- preferred-py314
f"{v:{d["n"]}}"
t"{v:{d["n"]}}"
```

```py
f'''{v:{f"{d['n']}"}}'''
```

```snapshot
--- alternating-py314, alternating-py311, preferred-py311
f"""{v:{f"{d['n']}"}}"""

--- preferred-py314
f"""{v:{f"{d["n"]}"}}"""
```
