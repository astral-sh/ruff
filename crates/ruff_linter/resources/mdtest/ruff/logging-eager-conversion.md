# `logging-eager-conversion` (`RUF065`)

```toml
lint.preview = true
lint.select = ["RUF065"]
```

## Unpacked arguments

The presence of a starred expression (`*args`) breaks the positional mapping between format string specifiers and variadic logging arguments. Ensure eager conversions *before* the starred argument are still flagged, but bail out on ambiguous cases *after* it.

```py
import logging

# 1. Starred before eager conversion (should not trigger for repr("5") because the mapping is broken)
logging.warning("%s%s%s%s %s", *"1234", repr("5"))

# 2. Eager conversion before starred (should trigger for repr("1") because it maps reliably)
logging.warning("%s %s", repr("1"), *["1234"])  # snapshot: logging-eager-conversion

# 3. Multiple starred arguments (should not trigger anywhere)
logging.warning("%s %s %s", *["1"], *["2"], repr("3"))

# 4. Mixed specifiers and eager conversion before starred (should trigger for repr("1"))
logging.warning("%s %s %s", repr("1"), *["2", "3"])  # snapshot: logging-eager-conversion
```

```snapshot
error[RUF065]: Unnecessary `repr()` conversion when formatting with `%s`. Use `%r` instead of `%s`
 --> src/mdtest_snippet.py:7:26
  |
7 | logging.warning("%s %s", repr("1"), *["1234"])  # snapshot: logging-eager-conversion
  |                          ^^^^^^^^^


error[RUF065]: Unnecessary `repr()` conversion when formatting with `%s`. Use `%r` instead of `%s`
  --> src/mdtest_snippet.py:13:29
   |
13 | logging.warning("%s %s %s", repr("1"), *["2", "3"])  # snapshot: logging-eager-conversion
   |                             ^^^^^^^^^
```

## Conversion methods

```toml
target-version = "py315"
lint.preview = false
lint.select = ["RUF065"]
```

Logging format specifiers can perform `str()` and `repr()` conversions lazily.

```py
import logging

# %s + str()
# snapshot: logging-eager-conversion
logging.info("Hello %s", str("World!"))
# snapshot: logging-eager-conversion
logging.log(logging.INFO, "Hello %s", str("World!"))

# %s + repr()
# snapshot: logging-eager-conversion
logging.info("Hello %s", repr("World!"))
# error: 39 [logging-eager-conversion] "Unnecessary `repr()` conversion when formatting with `%s`. Use `%r` instead of `%s`"
logging.log(logging.INFO, "Hello %s", repr("World!"))

# %r + str()
logging.info("Hello %r", str("World!"))
logging.log(logging.INFO, "Hello %r", str("World!"))

# %r + repr()
logging.info("Hello %r", repr("World!"))
logging.log(logging.INFO, "Hello %r", repr("World!"))
```

```snapshot
error[RUF065]: Unnecessary `str()` conversion when formatting with `%s`
 --> src/mdtest_snippet.py:5:26
  |
5 | logging.info("Hello %s", str("World!"))
  |                          ^^^^^^^^^^^^^


error[RUF065]: Unnecessary `str()` conversion when formatting with `%s`
 --> src/mdtest_snippet.py:7:39
  |
7 | logging.log(logging.INFO, "Hello %s", str("World!"))
  |                                       ^^^^^^^^^^^^^


error[RUF065]: Unnecessary `repr()` conversion when formatting with `%s`. Use `%r` instead of `%s`
  --> src/mdtest_snippet.py:11:26
   |
11 | logging.info("Hello %s", repr("World!"))
   |                          ^^^^^^^^^^^^^^
```

The same check applies to directly imported logging functions.

```py
from logging import info, log

# %s + str()
# error: 18 [logging-eager-conversion] "Unnecessary `str()` conversion when formatting with `%s`"
info("Hello %s", str("World!"))
# error: 31 [logging-eager-conversion] "Unnecessary `str()` conversion when formatting with `%s`"
log(logging.INFO, "Hello %s", str("World!"))

# %s + repr()
# error: 18 [logging-eager-conversion] "Unnecessary `repr()` conversion when formatting with `%s`. Use `%r` instead of `%s`"
info("Hello %s", repr("World!"))
# error: 31 [logging-eager-conversion] "Unnecessary `repr()` conversion when formatting with `%s`. Use `%r` instead of `%s`"
log(logging.INFO, "Hello %s", repr("World!"))

# %r + str()
info("Hello %r", str("World!"))
log(logging.INFO, "Hello %r", str("World!"))

# %r + repr()
info("Hello %r", repr("World!"))
log(logging.INFO, "Hello %r", repr("World!"))
```

A shadowed `str` function is accepted. Escaped strings and non-string values still receive the appropriate `repr` diagnostic.

```py
def str(s):
    return f"str = {s}"


# Don't flag this
logging.info("Hello %s", str("World!"))

logging.info("Debug info: %r", repr("test\nstring"))
logging.warning("Value: %r", repr(42))
logging.error("Error: %r", repr([1, 2, 3]))
# snapshot: logging-eager-conversion
logging.info("Debug info: %s", repr("test\nstring"))
# error: 30 [logging-eager-conversion] "Unnecessary `repr()` conversion when formatting with `%s`. Use `%r` instead of `%s`"
logging.warning("Value: %s", repr(42))
```

```snapshot
error[RUF065]: Unnecessary `repr()` conversion when formatting with `%s`. Use `%r` instead of `%s`
  --> src/mdtest_snippet.py:54:32
   |
54 | logging.info("Debug info: %s", repr("test\nstring"))
   |                                ^^^^^^^^^^^^^^^^^^^^
```

`ascii`, `oct`, and `hex` each have a corresponding logging format specifier.

```py
# %s + ascii()
# snapshot: logging-eager-conversion
logging.info("ASCII: %s", ascii("Hello\nWorld"))
# error: 30 [logging-eager-conversion] "Unnecessary `ascii()` conversion when formatting with `%s`. Use `%a` instead of `%s`"
logging.warning("ASCII: %s", ascii("test"))

# %s + oct()
# snapshot: logging-eager-conversion
logging.info("Octal: %s", oct(42))
# error: 30 [logging-eager-conversion]
logging.warning("Octal: %s", oct(255))

# %s + hex()
# snapshot: logging-eager-conversion
logging.info("Hex: %s", hex(42))
# error: 28 [logging-eager-conversion]
logging.warning("Hex: %s", hex(255))
```

```snapshot
error[RUF065]: Unnecessary `ascii()` conversion when formatting with `%s`. Use `%a` instead of `%s`
  --> src/mdtest_snippet.py:59:27
   |
59 | logging.info("ASCII: %s", ascii("Hello\nWorld"))
   |                           ^^^^^^^^^^^^^^^^^^^^^


error[RUF065]: Unnecessary `oct()` conversion when formatting with `%s`. Use `%#o` instead of `%s`
  --> src/mdtest_snippet.py:65:27
   |
65 | logging.info("Octal: %s", oct(42))
   |                           ^^^^^^^


error[RUF065]: Unnecessary `hex()` conversion when formatting with `%s`. Use `%#x` instead of `%s`
  --> src/mdtest_snippet.py:71:25
   |
71 | logging.info("Hex: %s", hex(42))
   |                         ^^^^^^^
```

Directly imported functions receive the same conversion checks.

```py
# Test with imported functions
from logging import info, log

# error: 19 [logging-eager-conversion] "Unnecessary `ascii()` conversion when formatting with `%s`. Use `%a` instead of `%s`"
info("ASCII: %s", ascii("Hello\nWorld"))
# error: 32 [logging-eager-conversion] "Unnecessary `ascii()` conversion when formatting with `%s`. Use `%a` instead of `%s`"
log(logging.INFO, "ASCII: %s", ascii("test"))

# error: 19 [logging-eager-conversion]
info("Octal: %s", oct(42))
# error: 32 [logging-eager-conversion]
log(logging.INFO, "Octal: %s", oct(255))

# error: 17 [logging-eager-conversion]
info("Hex: %s", hex(42))
# error: 30 [logging-eager-conversion]
log(logging.INFO, "Hex: %s", hex(255))
```

## Conversion arguments and format flags

```toml
target-version = "py315"
lint.preview = false
lint.select = ["RUF065"]
```

Different `str()` call shapes are accepted unless the call supplies exactly one object. A single keyword argument still counts as an eager conversion.

```py
import logging

# Test cases for str() that should NOT be flagged (issue #21315)
# str() with no arguments - should not be flagged
logging.warning("%s", str())

# str() with multiple arguments - should not be flagged
logging.warning("%s", str(b"\xe2\x9a\xa0", "utf-8"))

# str() with starred arguments - should not be flagged
logging.warning("%s", str(*(b"\xf0\x9f\x9a\xa7", "utf-8")))

# str() with keyword unpacking - should not be flagged
logging.warning("%s", str(**{"object": b"\xf0\x9f\x9a\xa8", "encoding": "utf-8"}))

# str() with single keyword argument - should be flagged (equivalent to str("!"))
# snapshot: logging-eager-conversion
logging.warning("%s", str(object="!"))
```

```snapshot
error[RUF065]: Unnecessary `str()` conversion when formatting with `%s`
  --> src/mdtest_snippet.py:18:23
   |
18 | logging.warning("%s", str(object="!"))
   |                       ^^^^^^^^^^^^^^^
```

Width, sign, and precision flags can change the result of an octal or hexadecimal conversion, so those calls are accepted.

```py
# Complex conversion specifiers that make oct() and hex() necessary
# These should NOT be flagged because the behavior differs between %s and %#o/%#x
# https://github.com/astral-sh/ruff/issues/21458

# %06s with oct() - zero-pad flag with width (should NOT be flagged)
logging.warning("%06s", oct(123))

# % s with oct() - blank sign flag (should NOT be flagged)
logging.warning("% s", oct(123))

# %+s with oct() - sign char flag (should NOT be flagged)
logging.warning("%+s", oct(123))

# %.3s with hex() - precision (should NOT be flagged)
logging.warning("%.3s", hex(123))
```
