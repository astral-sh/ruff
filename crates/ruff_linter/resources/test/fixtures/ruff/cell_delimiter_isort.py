import os

# %% Directly after imports


# %% Not directly after imports
x = os.sep


import sys

# %% After imports, before a definition
def f():
    return sys


import json
# %% Within an import block
import re


# %% No statement follows, so neither isort nor the formatter constrains the blank lines
