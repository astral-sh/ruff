# `empty-percent-format-cell`

```toml
lint.preview = true
lint.select = ["empty-percent-format-cell"]
```

## Empty cells

A `# %%` delimiter followed only by blank lines up to the next delimiter starts an empty cell. The
fix removes the delimiter and the cell's blank lines, keeping the blank lines before it.

```py
data = [1, 2, 3]


# snapshot: empty-percent-format-cell
# %%


# %% Plot
print(data)
```

```snapshot
error[empty-percent-format-cell]: Cell delimiter starts an empty cell
 --> src/mdtest_snippet.py:5:1
  |
5 | # %%
  | ^^^^
help: Remove empty cell
  |
4 | # snapshot: empty-percent-format-cell
  - # %%
  -
  -
5 | # %% Plot
  |
```

## Empty last cell

VS Code adds an empty cell at the end of the file when running the last cell, so the last delimiter
isn't flagged. This also keeps tools like Jupytext reading the file as a notebook.

```py
# %% Load
data = [1, 2, 3]

# error: [empty-percent-format-cell]
# %%

# %%
```

## Empty first cell and empty cell before an untitled delimiter

```py
# error: [empty-percent-format-cell]
# %%

# %% Load
data = [1, 2, 3]

# error: [empty-percent-format-cell]
# %%

# %%
print(data)
```

## Delimiter spellings

The rule recognizes `# %%` and `#%%`, and trailing whitespace doesn't make a title.

<!-- fmt:off -->

```py
data = [1, 2, 3]

# error: [empty-percent-format-cell]
#%%

# %% Load
data = [1, 2, 3]

# snapshot: empty-percent-format-cell
# %%  

# %% Plot
print(data)
```

```snapshot
error[empty-percent-format-cell]: Cell delimiter starts an empty cell
  --> src/mdtest_snippet.py:10:1
   |
10 | # %%  
   | ^^^^
help: Remove empty cell
   |
9  | # snapshot: empty-percent-format-cell
   - # %%  
   -
10 | # %% Plot
   |
```

<!-- fmt:on -->

## Unicode whitespace

Both delimiters have a non-breaking space (U+00A0) after `%%`. Only the second has a title.

<!-- fmt:off -->

```py
# error: [empty-percent-format-cell]
# %% 

# %% Plot
print(1)
```

<!-- fmt:on -->

## Spellings that aren't delimiters everywhere

PyCharm and Spyder don't treat `#   %%` as a delimiter, so removing the empty `# %%` above it would
merge the `Load` and `Plot` cells in those editors. The rule treats it as cell content instead.
Jupytext doesn't treat `# %%time`, a commented-out cell magic, as a delimiter either.

<!-- fmt:off -->

```py
# %% Load
data = [1, 2, 3]
# %%
#   %% Plot
print(data)

# %%
# %%time

# %% Plot
print(data)
```

<!-- fmt:on -->

## Cells that aren't empty

```py
# %%
data = [1, 2, 3]

# %%
# TODO: plot the data

# %% Plot
print(data)
```

## Empty cells with a title

An empty cell with a title can serve as a section heading. Jupytext and Spyder accept titles that
start with `#`.

```py
# %% Analysis

# %% [markdown]

# %% # Results

# %% # nosecone geometry

# %% Plot
print(1)
```

## Suppression comments after the delimiter

A suppression comment after `%%` isn't a title, so it suppresses the diagnostic instead of hiding
it.

```toml
lint.preview = true
lint.select = ["empty-percent-format-cell", "RUF100"]
```

```py
# %% Load
data = [1, 2, 3]

# %%  # ruff: ignore[empty-percent-format-cell]

# %%  # noqa

# %% Plot
print(data)
```

## Fix safety

### Suppression comments

Removing a delimiter also removes a suppression comment after it, which can change the reported
diagnostics, so the fix is unsafe.

```py
# %% Load
data = [1, 2, 3]

# snapshot: empty-percent-format-cell
# %% # ruff: noqa: F401

# %% Setup
print(data)
```

```snapshot
error[empty-percent-format-cell]: Cell delimiter starts an empty cell
 --> src/mdtest_snippet.py:5:1
  |
5 | # %% # ruff: noqa: F401
  | ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove empty cell
  |
4 | # snapshot: empty-percent-format-cell
  - # %% # ruff: noqa: F401
  -
5 | # %% Setup
  |
note: This is an unsafe fix and may change runtime behavior
```

`# flake8: noqa` is a suppression comment too.

```py
# error: [empty-percent-format-cell]
# %% # flake8: noqa: F401

# %% Plot
print(data)
```

### Encoding declarations

Python reads an encoding declaration from the first two lines of a file (PEP 263). Removing the
first cell moves the `Encoding: categorical variables` title, which matches the declaration
pattern, into the second line, so the fix is unsafe.

```py
# snapshot: empty-percent-format-cell
# %%

# %% Encoding: categorical variables
print(1)
```

```snapshot
error[empty-percent-format-cell]: Cell delimiter starts an empty cell
 --> src/mdtest_snippet.py:2:1
  |
2 | # %%
  | ^^^^
help: Remove empty cell
  |
1 | # snapshot: empty-percent-format-cell
  - # %%
  -
2 | # %% Encoding: categorical variables
  |
note: This is an unsafe fix and may change runtime behavior
```

### Encoding declarations below the second line

The fix is safe when the title stays below the second line.

```py
data = [1, 2, 3]

# snapshot: empty-percent-format-cell
# %%

# %% Encoding: categorical variables
print(data)
```

```snapshot
error[empty-percent-format-cell]: Cell delimiter starts an empty cell
 --> src/mdtest_snippet.py:4:1
  |
4 | # %%
  | ^^^^
help: Remove empty cell
  |
3 | # snapshot: empty-percent-format-cell
  - # %%
  -
4 | # %% Encoding: categorical variables
  |
```

## Known problems

Other languages use `%%` in comments, like the comment lines of a Mermaid diagram. The rule can't
tell these comments apart from cell delimiters.

```py
# %% Load data
data = [1, 2, 3]

# Mermaid diagram of the data flow:
# flowchart LR
#     A --> B
# error: [empty-percent-format-cell]
# %%
# %% Error handling
#     B --> C
```

## Comments that aren't delimiters

A comment after a line continuation belongs to the continued line. Indented comments and comments
inside f-strings aren't delimiters for all editors.

```toml
lint.preview = true
lint.select = ["empty-percent-format-cell"]
target-version = "py312"
```

<!-- fmt:off -->

```py
def plot():
    return 1
    # %%

# %% Plot
value = f"""{
# %%

# %%
1}"""


x = 1 \
# %%

# %% End
```

<!-- fmt:on -->

## Byte order mark

Jupytext doesn't treat a delimiter right after a byte order mark as a delimiter.

```py
﻿# %%

# %% Load
data = [1, 2, 3]
```

## Stubs and notebooks

The rule only applies to `.py` files. Comments in notebooks don't delimit cells, and stubs aren't
run as notebooks.

`stub.pyi`:

```pyi
# %%

# %% Types
x: int
```

`notebook.ipynb`:

```ipynb
{
  "cells": [
    {
      "cell_type": "code",
      "execution_count": null,
      "metadata": {},
      "outputs": [],
      "source": ["# %%\n", "\n", "# %% Setup\n", "x = 1\n"]
    }
  ],
  "metadata": {},
  "nbformat": 4,
  "nbformat_minor": 4
}
```
