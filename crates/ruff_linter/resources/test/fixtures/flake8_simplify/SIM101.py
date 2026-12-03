# Regression test for: https://github.com/astral-sh/ruff/issues/19601
# The fix must preserve the target's source verbatim — re-rendering through
# the AST mangles f-strings whose format spec contains escape sequences.
isinstance(f"{0:\x22}", int) or isinstance(f"{0:\x22}", str)
isinstance(f"{0:\x7b}", int) or isinstance(f"{0:\x7b}", str)
