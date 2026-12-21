# An invisible character in a docstring

The first line of text contains U+0015. We need to preserve the following blank line even when
the character takes up no display width.

```py
# Regression test for https://github.com/astral-sh/ruff/issues/11724

'''


'''
```

```py {data-mdtest="snapshot"}
# Regression test for https://github.com/astral-sh/ruff/issues/11724

"""


"""
```
