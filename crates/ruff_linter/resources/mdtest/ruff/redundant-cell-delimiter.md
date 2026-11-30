# `redundant-cell-delimiter`

```toml
lint.preview = true
lint.select = ["redundant-cell-delimiter"]
```

## Empty cells

A `# %%` delimiter followed only by blank lines up to the next delimiter starts an empty cell. The
fix removes the delimiter and the cell's blank lines, keeping the blank lines before it.

```py
data = [1, 2, 3]


# snapshot: redundant-cell-delimiter
# %%


# %% Plot
print(data)
```

```snapshot
error[redundant-cell-delimiter]: Cell delimiter starts an empty cell
 --> src/mdtest_snippet.py:5:1
  |
5 | # %%
  | ^^^^
help: Remove empty cell
  |
4 | # snapshot: redundant-cell-delimiter
  - # %%
  -
  -
5 | # %% Plot
  |
```

## Empty last cell

The fix leaves the blank lines before the delimiter to the formatter, since removing them could
leave a line continuation at the end of the file.

```py
# %% Load
data = [1, 2, 3]


# snapshot: redundant-cell-delimiter
# %%
```

```snapshot
error[redundant-cell-delimiter]: Cell delimiter starts an empty cell
 --> src/mdtest_snippet.py:6:1
  |
6 | # %%
  | ^^^^
help: Remove empty cell
  |
5 | # snapshot: redundant-cell-delimiter
  - # %%
  |
```

## Empty cell before an untitled delimiter

```py
# %% Load
data = [1, 2, 3]

# error: [redundant-cell-delimiter]
# %%

# %%
print(data)
```

## Empty first cell

```py
# error: [redundant-cell-delimiter]
# %%

# %% Load
data = [1, 2, 3]
```

## Delimiter spellings

Editors accept any whitespace between `#` and `%%`, and trailing whitespace doesn't make a title.

<!-- fmt:off -->

```py
data = [1, 2, 3]

# error: [redundant-cell-delimiter]
#%%

# %% Load
data = [1, 2, 3]

# snapshot: redundant-cell-delimiter
#   %%   

# %% Plot
print(data)
```

```snapshot
error[redundant-cell-delimiter]: Cell delimiter starts an empty cell
  --> src/mdtest_snippet.py:10:1
   |
10 | #   %%   
   | ^^^^^^
help: Remove empty cell
   |
9  | # snapshot: redundant-cell-delimiter
   - #   %%   
   -
10 | # %% Plot
   |
```

<!-- fmt:on -->

## Cells that aren't empty

Cells with code or comments aren't flagged. A comment like `# %%time`, which Jupytext writes for a
commented-out cell magic, isn't a delimiter, so it doesn't end the cell before it either.

```py
# %%
data = [1, 2, 3]

# %%
# TODO: plot the data

# %%
# %%time

# %% Plot
print(data)
```

## Empty cells with a title

An empty cell with a title can serve as a section heading.

```py
# %% Analysis

# %% [markdown]

# %% Plot
print(1)
```

## Comments after the delimiter

A comment after `%%` isn't a title, so a suppression comment there suppresses the diagnostic instead
of hiding it.

```toml
lint.preview = true
lint.select = ["redundant-cell-delimiter", "RUF100"]
```

```py
# %% Load
data = [1, 2, 3]

# %%  # ruff: ignore[redundant-cell-delimiter]

# %% Plot
print(data)
```

## Only delimiter

Removing a file's only delimiter would make tools like Jupytext stop reading the file as a notebook,
so it isn't flagged, even if its cell is empty.

```py
data = [1, 2, 3]

# %%
```

## Comments that aren't delimiters

Only comments in the first column are cell delimiters, and a comment after a line continuation
belongs to the continued line. Removing the comment below would leave the continuation at the end of
the file.

<!-- fmt:off -->

```py
def plot():
    return 1
    # %%

# %% Plot


x = 1 \
# %%
```

<!-- fmt:on -->

## Stubs and notebooks

The rule only applies to `.py` files. Comments in notebooks don't delimit cells, and stubs aren't
run as notebooks.

`stub.pyi`:

```pyi
# %% Types
x: int

# %%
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
      "source": ["# %% Setup\n", "x = 1\n", "# %%\n"]
    }
  ],
  "metadata": {},
  "nbformat": 4,
  "nbformat_minor": 4
}
```
