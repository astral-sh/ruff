# try:
#     do_something()
# except Exception:  # noqa: BLE001
#     pass

# A leading comment that is genuinely too long: E501 is a physical-lines
# rule, so an unused E501 suppression in a leading comment is still
# reported by RUF100.
# xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx  # noqa: F401

# Real trailing directive on code: still reported when unused.
x = 1  # noqa: F401
