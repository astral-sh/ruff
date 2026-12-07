# `misformatted-percent-format-delimiter`

```toml
lint.preview = true
lint.select = ["misformatted-percent-format-delimiter"]
```

## Whitespace after `%%`

A title is separated from `%%` by a single space. The fix is safe, since editors ignore the
whitespace before a title.

```py
# snapshot: misformatted-percent-format-delimiter
# %%   Load
data = [1, 2, 3]
```

```snapshot
error[misformatted-percent-format-delimiter]: Cell delimiter has non-standard whitespace
 --> src/mdtest_snippet.py:2:1
  |
2 | # %%   Load
  | ^^^^^^^^^^^
help: Write as `# %%`, with a single space before the title
  |
1 | # snapshot: misformatted-percent-format-delimiter
  - # %%   Load
2 + # %% Load
3 | data = [1, 2, 3]
  |
```

## Whitespace before `%%`

VS Code accepts any whitespace between `#` and `%%`, but PyCharm and Spyder only recognize `# %%`
and `#%%`. The fix adds a cell boundary in PyCharm and Spyder, so it's unsafe.

```py
data = [1, 2, 3]

# snapshot: misformatted-percent-format-delimiter
#   %% Plot
print(data)
```

```snapshot
error[misformatted-percent-format-delimiter]: Cell delimiter has non-standard whitespace
 --> src/mdtest_snippet.py:4:1
  |
4 | #   %% Plot
  | ^^^^^^^^^^^
help: Write as `# %%`, with a single space before the title
  |
3 | # snapshot: misformatted-percent-format-delimiter
  - #   %% Plot
4 + # %% Plot
5 | print(data)
  |
note: This is an unsafe fix and may change runtime behavior
```

## Missing space before `%%`

Every editor recognizes `#%%`, so adding the space is safe. `#%%` on its own isn't flagged, since
the formatter and `E265` already add the space.

<!-- fmt:off -->

```py
#%%
data = [1, 2, 3]

# snapshot: misformatted-percent-format-delimiter
#%%   Plot
print(data)
```

```snapshot
error[misformatted-percent-format-delimiter]: Cell delimiter has non-standard whitespace
 --> src/mdtest_snippet.py:5:1
  |
5 | #%%   Plot
  | ^^^^^^^^^^
help: Write as `# %%`, with a single space before the title
  |
4 | # snapshot: misformatted-percent-format-delimiter
  - #%%   Plot
5 + # %% Plot
6 | print(data)
  |
```

<!-- fmt:on -->

## Tabs and Unicode whitespace

Tabs and other Unicode whitespace, like the non-breaking space (U+00A0) after `%%` in the second
delimiter, are normalized too.

<!-- fmt:off -->

```py
# snapshot: misformatted-percent-format-delimiter
#	%%	Load
data = [1, 2, 3]

# error: [misformatted-percent-format-delimiter]
# %% Plot
print(data)
```

```snapshot
error[misformatted-percent-format-delimiter]: Cell delimiter has non-standard whitespace
 --> src/mdtest_snippet.py:2:1
  |
2 | #    %%    Load
  | ^^^^^^^^^^^^^^^
help: Write as `# %%`, with a single space before the title
  |
1 | # snapshot: misformatted-percent-format-delimiter
  - #	%%	Load
2 + # %% Load
3 | data = [1, 2, 3]
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Line breaks for Python

Python's `str.splitlines`, which Jupytext reads files with, splits lines at a form feed. Jupytext
reads the title after it as a line of code, so removing the form feed is unsafe.

<!-- fmt:off -->

```py
# snapshot: misformatted-percent-format-delimiter
# %%Plot
print(1)
```

```snapshot
error[misformatted-percent-format-delimiter]: Cell delimiter has non-standard whitespace
 --> src/mdtest_snippet.py:2:1
  |
2 | # %%␌Plot
  | ^^^^^^^^^
help: Write as `# %%`, with a single space before the title
  |
1 | # snapshot: misformatted-percent-format-delimiter
  - # %%␌Plot
2 + # %% Plot
3 | print(1)
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Titles that start with `#`

```py
# %% # Results
data = [1, 2, 3]

# error: [misformatted-percent-format-delimiter]
# %%  # Plot
print(data)
```

## Formatted delimiters

Trailing whitespace is left to the formatter and `trailing-whitespace` (`W291`), and whitespace
within the title isn't checked.

<!-- fmt:off -->

```py
# %%
data = [1, 2, 3]

# %% Plot   
print(data)

# %% [markdown] Notes  with   spaces
```

<!-- fmt:on -->

## Comments that aren't delimiters

Jupytext's `# %%time` comments out a cell magic. Indented comments, comments after code or a line
continuation, and comments inside f-strings aren't delimiters either.

```toml
lint.preview = true
lint.select = ["misformatted-percent-format-delimiter"]
target-version = "py312"
```

<!-- fmt:off -->

```py
#   %%time
#   %%%

def plot():
    #   %% Plot
    return 1

x = 1  #   %% Plot

value = f"""{
#   %% Plot
1}"""

y = 1 \
#   %% Plot
```

<!-- fmt:on -->

## Known problems

Mermaid diagrams use `%%` for comments. An indented Mermaid comment in a comment block looks like a
delimiter with extra whitespace before `%%`, so the rule flags it and the unsafe fix turns it into
a cell delimiter.

```py
# Mermaid diagram of the data flow:
# flowchart LR
# error: [misformatted-percent-format-delimiter]
#     %% Load the data first
#     A --> B
```

## Stubs

The rule only applies to `.py` files.

`stub.pyi`:

```pyi
#   %% Types
x: int
```
