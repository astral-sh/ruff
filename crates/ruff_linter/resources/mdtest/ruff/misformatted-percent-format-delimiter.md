# `misformatted-percent-format-delimiter`

```toml
lint.preview = true
lint.select = ["misformatted-percent-format-delimiter"]
```

## Whitespace after `%%`

Editors ignore the whitespace before a title, so the fix is safe. Unicode whitespace, like a
non-breaking space (U+00A0), counts too.

<!-- fmt:off -->

```py
# snapshot: misformatted-percent-format-delimiter
# %%   Load
data = [1, 2, 3]

# error: [misformatted-percent-format-delimiter]
#%%  Plot
# error: [misformatted-percent-format-delimiter]
# %% # Results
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

<!-- fmt:on -->

## Unsafe fixes

PyCharm and Spyder don't recognize `#  %%` as a delimiter, so normalizing it adds a cell boundary
there. Jupytext reads files with `str.splitlines`, which splits lines at a form feed, so removing
one turns the title after it into code there.

<!-- fmt:off -->

```py
# snapshot: misformatted-percent-format-delimiter
#   %% Plot
print(1)

# error: [misformatted-percent-format-delimiter]
#  %%

# snapshot: misformatted-percent-format-delimiter
# %%Plot
print(1)
```

```snapshot
error[misformatted-percent-format-delimiter]: Cell delimiter has non-standard whitespace
 --> src/mdtest_snippet.py:2:1
  |
2 | #   %% Plot
  | ^^^^^^^^^^^
help: Write as `# %%`, with a single space before the title
  |
1 | # snapshot: misformatted-percent-format-delimiter
  - #   %% Plot
2 + # %% Plot
3 | print(1)
  |
note: This is an unsafe fix and may change runtime behavior


error[misformatted-percent-format-delimiter]: Cell delimiter has non-standard whitespace
 --> src/mdtest_snippet.py:9:1
  |
9 | # %%␌Plot
  | ^^^^^^^^^
help: Write as `# %%`, with a single space before the title
   |
8  | # snapshot: misformatted-percent-format-delimiter
   - # %%␌Plot
9  + # %% Plot
10 | print(1)
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Not flagged

`#%%` on its own is left to the formatter and `E265`, and trailing whitespace and whitespace within
a title aren't checked. Jupytext's `# %%time` comments out a cell magic, and indented comments or
comments after code aren't delimiters.

<!-- fmt:off -->

```py
#%%
# %% Plot   
# %% [markdown]  Notes
#   %%time

def plot():
    #   %% Plot
    return 1

x = 1  #   %% Plot
```

<!-- fmt:on -->

## Stubs

The rule only applies to `.py` files.

`stub.pyi`:

```pyi
#   %% Types
x: int
```
