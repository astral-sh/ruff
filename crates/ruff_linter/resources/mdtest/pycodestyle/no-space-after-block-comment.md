# Shebang and block comments

```toml
lint.preview = false
target-version = "py315"
lint.select = ["E261", "E262", "E265", "E266"]
```

A shebang on the first line is accepted. A later `#!` is an ordinary block comment and needs a space.

```py
#!/usr/bin/python
#
# snapshot: no-space-after-block-comment
#!
#:
```

```snapshot
error[E265]: Block comment should start with `# `
 --> src/mdtest_snippet.py:4:1
  |
4 | #!
  | ^^
help: Format space
  |
3 | # snapshot: no-space-after-block-comment
  - #!
4 + # !
5 | #:
  |
```
