# Invalid calls; errors expected.

"{0}" "{1}" "{2}".format(1, 2, 3)

"a {3} complicated {1} string with {0} {2}".format(
    "first", "second", "third", "fourth"
)

'{0}'.format(1)

'{0:x}'.format(30)

x = '{0}'.format(1)

'''{0}\n{1}\n'''.format(1, 2)

x = "foo {0}" \
    "bar {1}".format(1, 2)

("{0}").format(1)

"\N{snowman} {0}".format(1)

print(
    'foo{0}'
    'bar{1}'.format(1, 2)
)

print(
    'foo{0}'  # ohai\n"
    'bar{1}'.format(1, 2)
)

'{' '0}'.format(1)

args = list(range(10))
kwargs = {x: x for x in range(10)}

"{0}".format(*args)

"{0}".format(**kwargs)

"{0}_{1}".format(*args)

"{0}_{1}".format(1, *args)

"{0}_{1}".format(1, 2, *args)

"{0}_{1}".format(*args, 1, 2)

"{0}_{1}_{2}".format(1, **kwargs)

"{0}_{1}_{2}".format(1, 2, **kwargs)

"{0}_{1}_{2}".format(1, 2, 3, **kwargs)

"{0}_{1}_{2}".format(1, 2, 3, *args, **kwargs)

"{1}_{0}".format(1, 2, *args)

"{1}_{0}".format(1, 2)

r"\d{{1,2}} {0}".format(42)

"{{{0}}}".format(123)

# Adjacent fields, including conversions, format specs, and field access.
r"{0}{1}".format(x, y)
"{0}{1}{2}".format(a, b, c)
"{0!r}{1:.2f}".format(x, y)
"{0[0]}{1.attr}".format(x, y)
"{1}{0}".format(a, b)
"""{0:
>5}{1}""".format(a, b)

# Escaped braces next to fields must stay literal.
"{{{0}}}{{{1}}}".format(x, y)
"{{0}}{0}{1}".format(x, y)
"{0}{{1}}{1}".format(x, y)

# Preserve implicit concatenation, and don't partially fix split fields.
"{0}" "{1}".format(a, b)
"{0}{1}" "{2}{3}".format(a, b, c, d)
"{0}{" "1}".format(a, b)
"{1}{" "0}".format(a, b)
"{{0}" "}{0}{1}".format(a, b)

# The braces can also come from Python string escapes.
"\x7b0}{1}".format(a, b)
"\x7b{1}}{0}".format(a)
