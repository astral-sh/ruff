# CRLF in string literals

## Line endings inside strings

We convert CRLF to LF even inside a string. The backslash still escapes the first line break,
and the triple-quoted string keeps both of its line breaks.

```py
'This string will not include \
backslashes or newline characters.'

"""Multiline
String \"
"""
```

```py {data-mdtest="snapshot"}
"This string will not include \
backslashes or newline characters."

"""Multiline
String \"
"""
```

## Line endings in replacement fields

A debug expression preserves the whitespace around `1=` because it appears in the result. We
still normalize the line endings on either side of `1=` in both f-strings and t-strings.

```py
# Regression test for https://github.com/astral-sh/ruff/issues/18667
f"{
1=
}"

t"{
1=
}"
```

```py {data-mdtest="snapshot"}
# Regression test for https://github.com/astral-sh/ruff/issues/18667
f"{
1=
}"

t"{
1=
}"
```
