# `too-many-newlines-at-end-of-file` (`W391`)

```toml
target-version = "py315"
lint.select = ["W391"]
lint.preview = true
```

<!-- fmt:off -->

## One final newline

Blank lines inside the file are accepted when the final line ends in exactly one newline.

```py
# Unix style
def foo() -> None:
    pass


def bar() -> None:
    pass



if __name__ == '__main__':
    foo()
    bar()

```

## Final comment in a suite

A comment can be the last line of a suite without requiring an extra blank line.

```py
# This is fine
def foo():
    pass

    # Some comment

```

<!-- fmt:on -->
