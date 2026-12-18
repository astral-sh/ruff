# CRLF in string literals

## Line endings inside strings

Both the escaped newline and the line breaks in the triple-quoted string use CRLF in the
input.

```py
'This string will not include \
backslashes or newline characters.'

"""Multiline
String \"
"""
```

```snapshot
"This string will not include \
backslashes or newline characters."

"""Multiline
String \"
"""
```

## Line endings in replacement fields

The replacement fields in both strings span multiple lines. Each line in the input ends with
CRLF.

```py
# Regression test for https://github.com/astral-sh/ruff/issues/18667
f"{
1=
}"

t"{
1=
}"
```

```snapshot
# Regression test for https://github.com/astral-sh/ruff/issues/18667
f"{
1=
}"

t"{
1=
}"
```
