x = 0
# %% No blank lines
x = 1

# %% One blank line
y = x



# %% Three blank lines
z = y


#%% No space after the hash
w = z


#   %%    # TODO: Titles may look like comments, and empty cells with a title are kept


# %% Two blank lines and a single space
v = w


# %%
# %%
u = v


@decorator
# %% Not a delimiter: comments inside a statement are part of it
def f():
    pass


q = """
# %% Not a delimiter: strings are not comments
"""
    # %% Not a delimiter: indented comments are not cell delimiters
o = 1 \
# %% Not a delimiter: comments after a line continuation are part of the statement
# %%time Not a delimiter: Jupytext comments out cell magics like this
n = o


# %%
