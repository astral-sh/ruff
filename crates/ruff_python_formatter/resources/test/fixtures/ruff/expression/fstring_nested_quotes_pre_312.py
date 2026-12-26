# Regression tests for https://github.com/astral-sh/ruff/issues/31708
#
# Before Python 3.12, a string can't contain the quote character of any of its enclosing
# f-strings (unless the enclosing f-string is triple quoted and the string isn't).

# The reproducer. The output must stay valid on Python 3.11.
result = f"""{f'{task_label} ({row.get("task_id", "null")})'}"""

# Prefer the configured quote style for the middle f-string if the strings inside of it can
# use the other quote.
f"""{f'{row["key"]}'}"""
f"""{f'{row[f"{key}"]}'}"""
f"""{f"{row['key']}"}"""

# Preserve the quotes of the middle f-string if it has a debug expression.
f"""{f'{row["key"]=}'}"""

# A debug expression in a deeper f-string
f"""{f'{f"{x=}"}'}"""

# Preserve the quotes if triple quotes don't allow changing them.
f'''{f'"""{row["key"]}"""'}'''
f'''{f'{"""x"""}'}'''

# Nested strings that don't contain any quotes
f"""{f'{x}'}"""
f"""{f'{x} {y!r:>{width}}'}"""

# Format specs
f"""{f'{value:{row["width"]}}'}"""
f"""{f'{value:{row["width"]}.{row["prec"]}}'}"""

# Bytes
f"""{f'{row[b"key"]}'}"""

# Single quoted outer f-strings are unchanged
f"{f'{x}'}"
f'{x["key"]}'
f"{row['key']}"
