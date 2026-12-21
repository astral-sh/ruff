# Docstrings in a suppressed region

```toml
indent-style = "space"

[[case]]
name = "four-spaces"
indent-width = 4

[[case]]
name = "two-spaces"
indent-width = 2
```

We can adjust the indentation of the surrounding suite without reformatting the contents of
the string.

```py
def test():
    # fmt: off
    """ This docstring does not
        get formatted
    """

    # fmt: on

    but + this  + does

def test():
    # fmt: off
        # just for fun
    # fmt: on
        # leading comment
    """   This docstring gets formatted
    """ # trailing comment

    and_this +  gets + formatted + too
```

```py {data-mdtest="snapshot"}
# --- four-spaces
def test():
    # fmt: off
    """ This docstring does not
        get formatted
    """

    # fmt: on

    but + this + does


def test():
    # fmt: off
        # just for fun
    # fmt: on
    # leading comment
    """This docstring gets formatted"""  # trailing comment

    and_this + gets + formatted + too

# --- two-spaces
def test():
  # fmt: off
  """ This docstring does not
        get formatted
    """

  # fmt: on

  but + this + does


def test():
  # fmt: off
      # just for fun
  # fmt: on
  # leading comment
  """This docstring gets formatted"""  # trailing comment

  and_this + gets + formatted + too
```
