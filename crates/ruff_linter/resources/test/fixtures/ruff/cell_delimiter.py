x = 0
# %% No blank lines
x = 1

# %% One blank line
y = x



# %% Three blank lines
z = y


#%% No space after the hash
w = z


#   %%    Extra spaces
v = w


# %%  # TODO: text after the marker is a title, even if it is a comment
u = v


# %%


# %% Empty cells with a title are kept


# %% Two blank lines and a single space
t = u


# %%
# %%
# %%
s = t


@decorator
# %% Not a delimiter: comments between a decorator and its function are part of the statement
def f():
    a = 1
# %% Not a delimiter: comments in a function body are part of the statement
    return a


r = (
# %% Not a delimiter: comments in brackets are part of the statement
    1
)
q = """
# %% Not a delimiter: strings are not comments
"""
    # %% Not a delimiter: indented comments are not cell delimiters
if q:
    p = 1
# %% Not a delimiter: comments before an `else` clause are part of the statement
else:
    p = 2
o = 1 \
# %% Not a delimiter: comments after a line continuation are part of the statement
# %%time Not a delimiter: Jupytext comments out cell magics like this
n = o


# %%
