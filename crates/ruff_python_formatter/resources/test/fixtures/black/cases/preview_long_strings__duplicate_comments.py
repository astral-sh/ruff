# Regression test for https://github.com/psf/black/issues/3665.
a = b.c(
    d,  # comment
    ("e")
)

x = "aaa\
bbb" + y  # comment
