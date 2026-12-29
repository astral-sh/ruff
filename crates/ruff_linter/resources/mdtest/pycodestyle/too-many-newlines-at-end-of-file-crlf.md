# A single trailing CRLF (`W391`)

```toml
target-version = "py315"
lint.select = ["W391"]
lint.preview = true
```

The final `\r\n` ends the last line. It doesn't introduce a blank line at the end of the file.

```py
def foo() -> None:
    pass


def bar() -> None:
    pass


if __name__ == "__main__":
    foo()
    bar()
```
