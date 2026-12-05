from datetime import datetime

date = ""

# Escapes in adjacent literals decode to a zero offset.
datetime.fromisoformat(date.rstrip("Z") + "+\x30\60" '\u0030\N{DIGIT ZERO}')
