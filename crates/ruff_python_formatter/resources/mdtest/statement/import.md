# Imports and the statements that follow them

## Continuations

A long `from` import can break inside parentheses, even when it imports just one name. We remove
explicit continuations and spaces around dots in the module path.

```py
from a import aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa
from a import aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa, aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa
from a import aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa as dfgsdfgsd, aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa as sdkjflsdjlahlfd

# Import a submodule using a line continuation.
import foo\
    .bar

from foo\
    .bar import baz

import tqdm  . tqdm
```

```py {data-mdtest="snapshot"}
from a import (
    aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa,
)
from a import (
    aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa,
    aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa,
)
from a import (
    aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa as dfgsdfgsd,
    aksjdhflsakhdflkjsadlfajkslhfdkjsaldajlahflashdfljahlfksajlhfajfjfsaahflakjslhdfkjalhdskjfa as sdkjflsdjlahlfd,
)

# Import a submodule using a line continuation.
import foo.bar

from foo.bar import baz

import tqdm.tqdm
```

## At module scope

We keep at most two blank lines between an import and the next statement and insert one if
there’s none.

```py
import os
import sys
x = 1

import os
import sys

x = 1

import os
import sys


x = 1

import os
import sys



x = 1
```

```py {data-mdtest="snapshot"}
import os
import sys

x = 1

import os
import sys

x = 1

import os
import sys


x = 1

import os
import sys


x = 1
```

## Inside a function

A single blank line separates the imports from the next statement.

```py
def func():
    import os
    import sys
    x = 1


def func():
    import os
    import sys

    x = 1
```

```py {data-mdtest="snapshot"}
def func():
    import os
    import sys

    x = 1


def func():
    import os
    import sys

    x = 1
```

Two or three blank lines after the imports both collapse to one inside a function.

```py
def func():
    import os
    import sys


    x = 1


def func():
    import os
    import sys



    x = 1
```

```py {data-mdtest="snapshot"}
def func():
    import os
    import sys

    x = 1


def func():
    import os
    import sys

    x = 1
```

## Comments after imports

The comments are separated from the assignment by two blank lines, so they belong to the
import. We [count from the last comment](https://github.com/astral-sh/ruff/issues/7604) and
keep both blank lines, even though there's only one before the comments.

```py
import os

# Defaults for arguments are defined here
# args.threshold = None;


logger = logging.getLogger("FastProject")
```

Here the last comment sits directly above the assignment. It stays with the assignment, and
we keep the two blank lines before it.

```py
import os
# comment

# comment


# comment
x = 1
```
