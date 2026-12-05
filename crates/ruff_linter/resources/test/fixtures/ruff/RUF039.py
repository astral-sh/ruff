import re
import regex

# Errors
re.findall('si\ngle')
re.finditer("dou\ble")
re.fullmatch('''t\riple single''')
re.match("""\triple double""")
re.subn(b"""ytes are""", f"\u006e")

regex.findall('si\ngle')
regex.finditer("dou\ble")
regex.fullmatch('''t\riple single''')
regex.match("""\triple double""")
regex.subn(b"""ytes are""", f"\u006e")





# https://github.com/astral-sh/ruff/issues/16713
re.compile("\a\f\n\r\t\u27F2\U0001F0A1\v\x41")  # with unsafe fix
re.compile("\"")  # without fix
re.compile('\"')  # without fix
re.compile("\\")  # without fix
re.compile("\101")  # without fix
