# Imports and the statements that follow them

## Continuations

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

```snapshot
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

```snapshot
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

```snapshot
def func():
    import os
    import sys

    x = 1


def func():
    import os
    import sys

    x = 1
```

```py
def func():
    import os
    import sys


    x = 1
```

```snapshot
def func():
    import os
    import sys

    x = 1
```

```py
def func():
    import os
    import sys



    x = 1
```

```snapshot
def func():
    import os
    import sys

    x = 1
```

## Comments after imports

```py
# Regression test for: https://github.com/astral-sh/ruff/issues/7604
import os

# Defaults for arguments are defined here
# args.threshold = None;


logger = logging.getLogger("FastProject")
```

```py
# Regression test for: https://github.com/astral-sh/ruff/issues/7604
import os
# comment

# comment


# comment
x = 1

```

```snapshot
# Regression test for: https://github.com/astral-sh/ruff/issues/7604
import os
# comment

# comment


# comment
x = 1
```
