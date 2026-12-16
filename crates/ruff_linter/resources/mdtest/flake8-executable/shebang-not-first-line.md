# `shebang-not-first-line` (`EXE005`)

```toml
target-version = "py315"
lint.select = ["EXE005"]
```

## Comment before the shebang

A shebang after an ordinary Python comment is ignored as an interpreter directive, even when the
file begins with a blank line.

```py

# snapshot: shebang-not-first-line
#!/usr/bin/python

```

```snapshot
error[EXE005]: Shebang should be at the beginning of the file
 --> src/mdtest_snippet.py:3:1
  |
3 | #!/usr/bin/python
  | ^^^^^^^^^^^^^^^^^
```

## Code before the shebang

A preceding statement also prevents the shebang from being recognized as the interpreter directive.

```py
print("code prior to shebang")

# snapshot: shebang-not-first-line
#!/usr/bin/python

```

```snapshot
error[EXE005]: Shebang should be at the beginning of the file
 --> src/mdtest_snippet.py:4:1
  |
4 | #!/usr/bin/python
  | ^^^^^^^^^^^^^^^^^
```

## Docstring before the shebang

A module docstring is another non-whitespace prefix. Code written inside it remains string content.

```py
"""
With a docstring
print("commented out code")
"""
# snapshot: shebang-not-first-line
#!/usr/bin/python

```

```snapshot
error[EXE005]: Shebang should be at the beginning of the file
 --> src/mdtest_snippet.py:6:1
  |
6 | #!/usr/bin/python
  | ^^^^^^^^^^^^^^^^^
```
